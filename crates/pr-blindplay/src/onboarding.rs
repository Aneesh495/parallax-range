use pr_world::{CoverageLabel, LevelManifest, TargetClass};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Contextual player hint derived automatically from level geometry and target types.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AdaptivePlayerHint {
    pub priority: u8,
    pub category: String,
    pub text: String,
}

/// Quantitative onboarding difficulty and pacing score for a single campaign level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnboardingLevelAssessment {
    pub level_id: String,
    pub chapter: u8,
    pub new_mechanics_introduced: Vec<CoverageLabel>,
    pub angular_target_tolerance_mrad: f64,
    pub timing_slack_ticks: u32,
    pub friction_score: f64,
    pub onboarding_smooth: bool,
    pub hints: Vec<AdaptivePlayerHint>,
}

/// Campaign-wide onboarding curve audit across all 6 elevated-city chapters.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OnboardingCurveAudit {
    pub level_count: usize,
    pub mean_friction_score: f64,
    pub max_single_step_spike: f64,
    pub spike_level_ids: Vec<String>,
    pub assessments: Vec<OnboardingLevelAssessment>,
}

/// Generates concise, plain-language in-world hints aligned with level mechanics and hazards.
pub fn generate_level_hints(level: &LevelManifest) -> Vec<AdaptivePlayerHint> {
    let mut hints = Vec::new();
    if level.weather.base_wind.length() > 2.5 {
        hints.push(AdaptivePlayerHint {
            priority: 1,
            category: "wind".into(),
            text: format!(
                "Crosswind active ({:.1} U/T): read wind-compass ticks and offset horizontal lead.",
                level.weather.base_wind.length()
            ),
        });
    }
    if level.targets.iter().any(|t| t.class == TargetClass::SurveyReflector) {
        hints.push(AdaptivePlayerHint {
            priority: 1,
            category: "reflector".into(),
            text: "Locate angled Survey Reflector plates to route pulses behind shutter baffles."
                .into(),
        });
    }
    if !level.refracting_fields.is_empty() {
        hints.push(AdaptivePlayerHint {
            priority: 2,
            category: "optics".into(),
            text: "Refracting fields curve pulse arcs smoothly; trace exit deflection or trip their circuit switch."
                .into(),
        });
    }
    if level.targets.iter().any(|t| t.class == TargetClass::DelayedCausalTrigger) {
        hints.push(AdaptivePlayerHint {
            priority: 1,
            category: "timing".into(),
            text: "Delayed resonators store charge before firing; synchronize start-gates to match their delay."
                .into(),
        });
    }
    if level.platforms.iter().any(|p| p.restricted_contact) {
        hints.push(AdaptivePlayerHint {
            priority: 2,
            category: "footing".into(),
            text: "Crimson restricted pads fail noncontact rules; flank along suspended perimeter walkways."
                .into(),
        });
    }
    if let Some(cap) = level.difficulty.pulse_capacitor_limit {
        hints.push(AdaptivePlayerHint {
            priority: 1,
            category: "capacitor".into(),
            text: format!(
                "Pulse capacitor limited to {} charges; align multi-target bounces before firing.",
                cap
            ),
        });
    }
    if hints.is_empty() {
        hints.push(AdaptivePlayerHint {
            priority: 3,
            category: "optics".into(),
            text: "Use scope magnification and Hold Breath stabilization to lock elevation zeroing."
                .into(),
        });
    }
    hints
}

fn smallest_target_angular_mrad(level: &LevelManifest) -> f64 {
    let eye = level.spawn.position + pr_math::Vec3::new(0.0, 1.65, 0.0);
    let mut min_mrad = 80.0_f64;
    for t in &level.targets {
        if t.optional {
            continue;
        }
        let dist = eye.distance(t.base_position).max(4.0);
        let radius = match t.shape {
            pr_world::TargetShape::Sphere { radius } => radius,
            pr_world::TargetShape::PlateObb { half_extents } => half_extents.x.min(half_extents.y),
        };
        let mrad = (radius / dist) * 1000.0;
        min_mrad = min_mrad.min(mrad);
    }
    min_mrad
}

/// Evaluates how steeply a stage escalates mechanics and aiming precision relative to `seen_labels`.
pub fn assess_level_onboarding(
    level: &LevelManifest,
    seen_labels: &mut BTreeSet<CoverageLabel>,
) -> OnboardingLevelAssessment {
    let mut new_mechs = Vec::new();
    for &lbl in &level.coverage_labels {
        if seen_labels.insert(lbl) {
            new_mechs.push(lbl);
        }
    }

    let ang_mrad = smallest_target_angular_mrad(level);
    let timing_slack = if level.difficulty.timing_window_ticks > 0 {
        level.difficulty.timing_window_ticks
    } else {
        120
    };

    // Friction rises with simultaneous new concepts, wind speed, bounce depth, and narrow windows.
    let concept_load = new_mechs.len() as f64 * 1.4;
    let wind_load = level.weather.base_wind.length() * 0.25;
    let precision_load = (35.0 / ang_mrad.max(6.0)).clamp(0.4, 3.8);
    let bounce_load = level.difficulty.reflector_hops as f64 * 1.25;
    let window_load = if timing_slack < 24 {
        2.6
    } else if timing_slack < 50 {
        1.2
    } else {
        0.2
    };
    let friction_score =
        ((concept_load + wind_load + precision_load + bounce_load + window_load) / 1.4).min(10.0);

    let max_budget_new = if level.difficulty.chapter <= 1 { 3 } else { 4 };
    let onboarding_smooth = new_mechs.len() <= max_budget_new && ang_mrad >= 8.0;

    OnboardingLevelAssessment {
        level_id: level.id.clone(),
        chapter: level.difficulty.chapter,
        new_mechanics_introduced: new_mechs,
        angular_target_tolerance_mrad: ang_mrad,
        timing_slack_ticks: timing_slack,
        friction_score,
        onboarding_smooth,
        hints: generate_level_hints(level),
    }
}

/// Audits onboarding progression smoothness across ordered campaign levels.
pub fn audit_onboarding_progression(levels: &[&LevelManifest]) -> OnboardingCurveAudit {
    let mut seen = BTreeSet::new();
    let mut assessments = Vec::with_capacity(levels.len());
    let mut prev_score = 0.0_f64;
    let mut max_spike = 0.0_f64;
    let mut spike_ids = Vec::new();
    let mut sum = 0.0_f64;

    for (idx, lvl) in levels.iter().enumerate() {
        let a = assess_level_onboarding(lvl, &mut seen);
        sum += a.friction_score;
        if idx > 0 {
            let delta = (a.friction_score - prev_score).max(0.0);
            if delta > max_spike {
                max_spike = delta;
            }
            if delta > 4.2 {
                spike_ids.push(lvl.id.clone());
            }
        }
        prev_score = a.friction_score;
        assessments.push(a);
    }

    OnboardingCurveAudit {
        level_count: assessments.len(),
        mean_friction_score: if assessments.is_empty() {
            0.0
        } else {
            sum / assessments.len() as f64
        },
        max_single_step_spike: max_spike,
        spike_level_ids: spike_ids,
        assessments,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;

    #[test]
    fn onboarding_progression_across_36_campaign_levels_stays_well_behaved() {
        let catalog = CampaignCatalog::load_default();
        let levels = catalog.levels();
        let audit = audit_onboarding_progression(&levels);
        assert_eq!(audit.level_count, 36);
        assert!(audit.mean_friction_score > 1.0 && audit.mean_friction_score < 8.5);
        assert!(
            audit.spike_level_ids.len() <= 4,
            "excessive unpaced onboarding spikes: {:?}",
            audit.spike_level_ids
        );
        assert!(!audit.assessments[35].hints.is_empty());
    }
}
