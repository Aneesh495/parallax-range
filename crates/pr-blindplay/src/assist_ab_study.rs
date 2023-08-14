use crate::agent::{BlindPlayConfig, run_blind_play_trial};
use crate::report::make_blind_play_variant;
use pr_campaign::{CampaignCatalog, compute_level_score, synthesize_reference_inputs};
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use serde::{Deserialize, Serialize};

/// Named accessibility & input settings cohorts compared in controlled A/B sweeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssistCohort {
    StandardOptics,
    ReducedShakeAndContrast,
    ExtendedWindowAssist,
    AimSnapAndExtendedWindow,
}

impl AssistCohort {
    pub const fn all() -> [AssistCohort; 4] {
        [
            Self::StandardOptics,
            Self::ReducedShakeAndContrast,
            Self::ExtendedWindowAssist,
            Self::AimSnapAndExtendedWindow,
        ]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::StandardOptics => "StandardOptics",
            Self::ReducedShakeAndContrast => "ReducedShake+Contrast",
            Self::ExtendedWindowAssist => "ExtendedWindow(+12T)",
            Self::AimSnapAndExtendedWindow => "AimSnap+ExtendedWindow",
        }
    }

    pub fn to_settings(self) -> ScopeSettings {
        let mut s = ScopeSettings::default();
        match self {
            Self::StandardOptics => {}
            Self::ReducedShakeAndContrast => {
                s.reduced_shake = true;
                s.high_contrast_reticle = true;
            }
            Self::ExtendedWindowAssist => {
                s.extended_window_assist = true;
            }
            Self::AimSnapAndExtendedWindow => {
                s.aim_assist_snap = true;
                s.extended_window_assist = true;
            }
        }
        s
    }
}

/// Measured completion and scoring difference for one `(level, cohort)` bucket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CohortLevelOutcome {
    pub level_id: String,
    pub chapter: u8,
    pub cohort: AssistCohort,
    pub trials: usize,
    pub completions: usize,
    pub completion_rate: f64,
    pub mean_ticks: f64,
    pub mean_assist_penalty_pts: f64,
}

/// Aggregated cross-cohort Gate G04 validation report verifying assist efficacy and score flagging.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AssistAbStudyReport {
    pub levels_tested: usize,
    pub seeds_per_level: usize,
    pub cohort_summaries: Vec<CohortAggregateSummary>,
    pub flagged_assists_recorded_penalty: bool,
    pub rows: Vec<CohortLevelOutcome>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CohortAggregateSummary {
    pub cohort: AssistCohort,
    pub total_trials: usize,
    pub total_completions: usize,
    pub completion_rate: f64,
    pub mean_penalty_pts: f64,
}

/// Runs a controlled blind-play sweep across all 4 `AssistCohort` profiles over chapter representatives.
pub fn run_assist_ab_study(
    catalog: &CampaignCatalog,
    seeds_per_level: usize,
    sample_levels: Option<usize>,
) -> AssistAbStudyReport {
    let seeds = seeds_per_level.max(1);
    let stages: Vec<_> = match sample_levels {
        Some(limit) => catalog.stages.iter().take(limit.max(1)).collect(),
        None => catalog
            .stages
            .iter()
            .filter(|s| s.level.difficulty.index_in_chapter == 1 || s.level.id == "ch06_06")
            .collect(),
    };

    let cfg = PulsePhysicsConfig::default();
    let bp_cfg = BlindPlayConfig::default();
    let mut rows = Vec::new();
    let mut cohort_summaries = Vec::new();
    let mut flagged_penalty_ok = true;

    for cohort in AssistCohort::all() {
        let settings = cohort.to_settings();
        let mut tot_trials = 0usize;
        let mut tot_comp = 0usize;
        let mut pen_sum_all = 0.0_f64;

        for (li, stage) in stages.iter().enumerate() {
            let mut comps = 0usize;
            let mut tick_sum = 0.0_f64;
            let mut pen_sum = 0.0_f64;

            // Evaluate deterministic score penalty when running under cohort's ScopeSettings.
            let ref_inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
            let cohort_penalty = match SimulationWorld::new(
                stage.level.clone(),
                cfg.clone(),
                settings.clone(),
            ) {
                Ok(mut world) => {
                    for frame in &ref_inputs {
                        world.step_tick(frame);
                    }
                    compute_level_score(&world, 0, world.state_hash()).assist_penalty_pts as f64
                }
                Err(_) => 0.0,
            };

            for si in 0..seeds {
                let seed = 9001 + (li as u64) * 37 + si as u64;
                let variant = make_blind_play_variant(&stage.level, seed);
                let trial = run_blind_play_trial(&variant, seed, &bp_cfg, &settings);
                if trial.completed {
                    comps += 1;
                    tick_sum += trial.elapsed_ticks as f64;
                }
                pen_sum += cohort_penalty;
            }

            if matches!(
                cohort,
                AssistCohort::ExtendedWindowAssist | AssistCohort::AimSnapAndExtendedWindow
            ) && comps > 0
                && pen_sum <= 0.0
            {
                flagged_penalty_ok = false;
            }

            tot_trials += seeds;
            tot_comp += comps;
            pen_sum_all += pen_sum;

            rows.push(CohortLevelOutcome {
                level_id: stage.level.id.clone(),
                chapter: stage.level.difficulty.chapter,
                cohort,
                trials: seeds,
                completions: comps,
                completion_rate: comps as f64 / seeds as f64,
                mean_ticks: if comps > 0 { tick_sum / comps as f64 } else { 0.0 },
                mean_assist_penalty_pts: pen_sum / seeds as f64,
            });
        }

        cohort_summaries.push(CohortAggregateSummary {
            cohort,
            total_trials: tot_trials,
            total_completions: tot_comp,
            completion_rate: tot_comp as f64 / tot_trials.max(1) as f64,
            mean_penalty_pts: pen_sum_all / tot_trials.max(1) as f64,
        });
    }

    AssistAbStudyReport {
        levels_tested: stages.len(),
        seeds_per_level: seeds,
        cohort_summaries,
        flagged_assists_recorded_penalty: flagged_penalty_ok,
        rows,
    }
}

/// Formats `AssistAbStudyReport` into a concise Markdown comparison table.
pub fn format_assist_ab_markdown(report: &AssistAbStudyReport) -> String {
    let mut md = String::from("# Accessibility & Assist A/B Validation Study\n\n");
    md.push_str(&format!(
        "- Levels sampled: {} ({} seeds/level)\n- Flagged assists incur score deduction: {}\n\n",
        report.levels_tested, report.seeds_per_level, report.flagged_assists_recorded_penalty
    ));
    md.push_str("| Cohort | Completed | Rate | Mean Penalty (pts) |\n");
    md.push_str("| --- | ---: | ---: | ---: |\n");
    for c in &report.cohort_summaries {
        md.push_str(&format!(
            "| {} | {}/{} | {:.1}% | {:.1} |\n",
            c.cohort.label(),
            c.total_completions,
            c.total_trials,
            c.completion_rate * 100.0,
            c.mean_penalty_pts
        ));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assist_ab_study_runs_all_cohorts_and_flags_penalties() {
        let catalog = CampaignCatalog::load_default();
        let report = run_assist_ab_study(&catalog, 2, Some(3));
        assert_eq!(report.cohort_summaries.len(), 4);
        assert!(report.flagged_assists_recorded_penalty);
        let md = format_assist_ab_markdown(&report);
        assert!(md.contains("StandardOptics"));
        assert!(md.contains("AimSnap+ExtendedWindow"));
    }
}
