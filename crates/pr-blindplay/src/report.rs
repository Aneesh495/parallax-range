use crate::agent::{BlindPlayConfig, BlindPlayErrorKind, run_blind_play_trial};
use pr_campaign::{CampaignCatalog, compute_level_score};
use pr_math::SplitMix64;
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlindPlayLevelReport {
    pub level_id: String,
    pub chapter: u8,
    pub attempts: usize,
    pub completions: usize,
    pub median_completion_ticks: Option<u32>,
    pub mean_shots_fired: f64,
    pub error_counts: BTreeMap<BlindPlayErrorKind, u32>,
    pub onboarding_issues: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlindPlaySuiteReport {
    pub seeds_per_level: usize,
    pub total_trials: usize,
    pub total_completions: usize,
    pub levels: Vec<BlindPlayLevelReport>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AccessibilityAssistReport {
    pub level_id: String,
    pub baseline_completions: usize,
    pub assisted_completions: usize,
    pub reduced_shake_verified: bool,
    pub aim_assist_penalty_recorded: bool,
    pub extended_window_assist_recorded: bool,
    pub high_contrast_reticle_enabled: bool,
}

/// Generates a deterministic perturbed variant of `level` for blind-play robustness testing.
pub fn make_blind_play_variant(level: &LevelManifest, seed: u64) -> LevelManifest {
    let mut rng = SplitMix64::new(seed ^ 0x5A1A_9001);
    let mut out = level.clone();
    out.weather.base_wind.x += rng.range_f64(-0.9, 0.9);
    out.spawn.yaw_rad += rng.range_f64(-0.15, 0.15);
    out
}

/// Runs blind-play variants across `seeds_per_level` seeds on selected or all campaign stages (G04).
pub fn run_blind_play_suite(
    catalog: &CampaignCatalog,
    seeds_per_level: usize,
    level_limit: Option<usize>,
) -> BlindPlaySuiteReport {
    let seeds = seeds_per_level.max(1);
    let bp_cfg = BlindPlayConfig::default();
    let settings = ScopeSettings::default();
    let stages = match level_limit {
        Some(n) => &catalog.stages[..n.min(catalog.stages.len())],
        None => &catalog.stages[..],
    };

    let mut level_reports = Vec::with_capacity(stages.len());
    let mut total_trials = 0usize;
    let mut total_completions = 0usize;

    for stage in stages {
        let mut comp_ticks = Vec::new();
        let mut sum_shots = 0u64;
        let mut err_agg: BTreeMap<BlindPlayErrorKind, u32> = BTreeMap::new();

        for s in 0..seeds {
            let seed = 2026_0000 + (stage.level.difficulty.chapter as u64) * 100 + s as u64;
            let variant = make_blind_play_variant(&stage.level, seed);
            let res = run_blind_play_trial(&variant, seed, &bp_cfg, &settings);
            total_trials += 1;
            sum_shots += res.shots_fired as u64;
            if res.completed {
                total_completions += 1;
                comp_ticks.push(res.elapsed_ticks);
            }
            for (k, v) in res.errors {
                *err_agg.entry(k).or_default() += v;
            }
        }

        comp_ticks.sort_unstable();
        let median_completion_ticks = if comp_ticks.is_empty() {
            None
        } else {
            Some(comp_ticks[comp_ticks.len() / 2])
        };

        let mut onboarding_issues = Vec::new();
        if stage.level.difficulty.chapter == 1 && comp_ticks.len() < seeds {
            onboarding_issues.push(format!(
                "onboarding chapter 1 stage {} had {}/{} blind completions",
                stage.level.id,
                comp_ticks.len(),
                seeds
            ));
        }
        if err_agg.get(&BlindPlayErrorKind::OccludedByCoverOrScreen).copied().unwrap_or(0) > seeds as u32 * 2 {
            onboarding_issues.push("elevated cover/screen occlusion misses during blind approach".into());
        }
        if err_agg.get(&BlindPlayErrorKind::GateTimingMiss).copied().unwrap_or(0) > 0 {
            onboarding_issues.push("timed sequence gate requires tighter HUD countdown cue".into());
        }

        level_reports.push(BlindPlayLevelReport {
            level_id: stage.level.id.clone(),
            chapter: stage.level.difficulty.chapter,
            attempts: seeds,
            completions: comp_ticks.len(),
            median_completion_ticks,
            mean_shots_fired: sum_shots as f64 / seeds as f64,
            error_counts: err_agg,
            onboarding_issues,
        });
    }

    BlindPlaySuiteReport {
        seeds_per_level: seeds,
        total_trials,
        total_completions,
        levels: level_reports,
    }
}

/// Validates accessibility assists (`reduced_shake`, `aim_assist_snap`, `extended_window_assist`,
/// `high_contrast_reticle`) and ensures explicit score/record flags reflect assist usage.
pub fn run_accessibility_validation(catalog: &CampaignCatalog) -> Vec<AccessibilityAssistReport> {
    let mut reports = Vec::new();
    let bp_cfg = BlindPlayConfig::default();

    for id in ["ch01_03", "ch02_02", "ch03_02"] {
        let stage = match catalog.find(id) {
            Some(s) => s,
            None => continue,
        };

        let base_settings = ScopeSettings::default();
        let assist_settings = ScopeSettings {
            reduced_shake: true,
            aim_assist_snap: true,
            extended_window_assist: true,
            high_contrast_reticle: true,
            ..Default::default()
        };

        let mut base_comp = 0usize;
        let mut assist_comp = 0usize;
        for s in 0..4u64 {
            let res_b = run_blind_play_trial(&stage.level, 500 + s, &bp_cfg, &base_settings);
            let res_a = run_blind_play_trial(&stage.level, 500 + s, &bp_cfg, &assist_settings);
            if res_b.completed {
                base_comp += 1;
            }
            if res_a.completed {
                assist_comp += 1;
            }
        }

        // Verify explicit assist penalty in score breakdown using reference inputs.
        let cfg = PulsePhysicsConfig::default();
        let inputs_b = catalog.synthesize_reference_trace(id, &cfg, &base_settings).unwrap();
        let mut world_b = SimulationWorld::new(stage.level.clone(), cfg.clone(), base_settings).unwrap();
        for f in &inputs_b {
            world_b.step_tick(f);
        }
        let score_b = compute_level_score(&world_b, 0, world_b.state_hash());

        let inputs_a = catalog.synthesize_reference_trace(id, &cfg, &assist_settings).unwrap();
        let mut world_a = SimulationWorld::new(stage.level.clone(), cfg, assist_settings.clone()).unwrap();
        for f in &inputs_a {
            world_a.step_tick(f);
        }
        let score_a = compute_level_score(&world_a, 0, world_a.state_hash());

        reports.push(AccessibilityAssistReport {
            level_id: id.into(),
            baseline_completions: base_comp,
            assisted_completions: assist_comp,
            reduced_shake_verified: world_a.sway.current_offset_rad.length() <= world_b.sway.current_offset_rad.length() + 1e-4,
            aim_assist_penalty_recorded: score_a.assist_penalty_pts >= score_b.assist_penalty_pts + 250,
            extended_window_assist_recorded: score_a.assist_penalty_pts >= score_b.assist_penalty_pts + 500,
            high_contrast_reticle_enabled: assist_settings.high_contrast_reticle,
        });
    }

    reports
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blind_play_suite_and_accessibility_validation_run_cleanly() {
        let catalog = CampaignCatalog::load_default();
        let suite = run_blind_play_suite(&catalog, 3, Some(6));
        assert_eq!(suite.total_trials, 18);
        assert!(suite.total_completions >= 6);

        let a11y = run_accessibility_validation(&catalog);
        assert_eq!(a11y.len(), 3);
        assert!(a11y.iter().all(|r| r.aim_assist_penalty_recorded && r.extended_window_assist_recorded));

        let curve = crate::curriculum_audit::analyze_curriculum_curve(&catalog, &suite);
        assert!(curve.range_non_decreasing_from_ch1_to_ch6);
        let hist = crate::heatmap::summarize_error_histogram(&suite);
        assert!(hist.total_errors < 10_000);
    }
}
