use crate::builder::{AuthoredStage, ReferenceAction};
use crate::catalog::CampaignCatalog;
use pr_pulse::{BallisticLookupTable, PulsePhysicsConfig, ScopeSettings};
use pr_world::{LevelSpatialIndex, TargetClass, analyze_level_atmosphere};
use serde::{Deserialize, Serialize};

/// Tactical calibration data point for one required target inside a campaign stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetCalibrationEntry {
    pub target_id: String,
    pub class: TargetClass,
    pub callout_label: String,
    pub slant_range_u: f64,
    pub recommended_zero_mrad: f64,
    pub windage_hold_mrad: f64,
    pub est_flight_ticks: f64,
    pub requires_indirect_path: bool,
    pub optional: bool,
}

/// Complete optical field card & route briefing for one authored campaign stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageOpticalFieldCard {
    pub level_id: String,
    pub chapter: u8,
    pub index_in_chapter: u8,
    pub title: String,
    pub clarity_ratio: f64,
    pub peak_wind_u_per_t: f64,
    pub direct_targets: usize,
    pub indirect_targets: usize,
    pub par_shots: u32,
    pub par_ticks: u32,
    pub step_summary: Vec<String>,
    pub target_calibrations: Vec<TargetCalibrationEntry>,
    pub author_note: String,
}

fn summarize_reference_action(act: &ReferenceAction) -> String {
    match act {
        ReferenceAction::MoveTo {
            destination,
            sprint,
            jump_midway,
        } => format!(
            "Reposition to ({:.1}, {:.1}, {:.1}){}{}",
            destination.x,
            destination.y,
            destination.z,
            if *sprint { " [sprint]" } else { "" },
            if *jump_midway { " [jump]" } else { "" }
        ),
        ReferenceAction::WaitTicks(t) => format!("Hold timing interval for {t} ticks"),
        ReferenceAction::WaitUntilTick(t) => format!("Wait until simulation tick {t}"),
        ReferenceAction::WaitGateElapsed {
            gate_id,
            offset_ticks,
        } => format!("Track start-gate '{gate_id}' to +{offset_ticks}T"),
        ReferenceAction::CycleZoom(steps) => format!("Cycle scope magnification +{steps} step(s)"),
        ReferenceAction::AimAndFireTarget {
            target_id,
            lead_ticks,
            hold_breath,
        } => format!(
            "Acquire '{target_id}' (lead {lead_ticks}T{}) and fire pulse",
            if *hold_breath { ", hold breath" } else { "" }
        ),
        ReferenceAction::AimAndFirePoint { point, hold_breath } => format!(
            "Aim optical bounce point ({:.1}, {:.1}, {:.1}){} and fire",
            point.x,
            point.y,
            point.z,
            if *hold_breath { " [breath hold]" } else { "" }
        ),
        ReferenceAction::WalkToExit => "Proceed onto unlocked elevated exit pad".into(),
    }
}

/// Builds a calibrated tactical optical field card for any `AuthoredStage`.
pub fn generate_stage_field_card(stage: &AuthoredStage) -> StageOpticalFieldCard {
    let lvl = &stage.level;
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();
    let table = BallisticLookupTable::build_standard(&cfg);
    let atmo = analyze_level_atmosphere(lvl);
    let spatial = LevelSpatialIndex::build(lvl);
    let sight = spatial.audit_sightlines(lvl);

    let eye = lvl.spawn.position + pr_math::Vec3::new(0.0, cfg.player_eye_height_u, 0.0);
    let mut target_calibrations = Vec::with_capacity(lvl.targets.len());

    for t in &lvl.targets {
        let dist = eye.distance(t.base_position);
        let sol = table.query(dist, lvl.weather.base_wind.x, &settings);
        let blocked = spatial.cast_segment(eye, t.base_position, 0.08).is_some()
            || t.min_bounces_required > 0
            || t.class == TargetClass::DelayedCausalTrigger;
        target_calibrations.push(TargetCalibrationEntry {
            target_id: t.id.clone(),
            class: t.class,
            callout_label: t.pinned_geometry.callout_label.clone(),
            slant_range_u: dist,
            recommended_zero_mrad: sol.recommended_zero_mrad,
            windage_hold_mrad: sol.windage_hold_mrad,
            est_flight_ticks: sol.flight_ticks,
            requires_indirect_path: blocked,
            optional: t.optional,
        });
    }

    let step_summary = stage
        .plan
        .actions
        .iter()
        .map(summarize_reference_action)
        .collect();

    StageOpticalFieldCard {
        level_id: lvl.id.clone(),
        chapter: lvl.difficulty.chapter,
        index_in_chapter: lvl.difficulty.index_in_chapter,
        title: lvl.title.clone(),
        clarity_ratio: atmo.effective_sightline_clarity,
        peak_wind_u_per_t: atmo.wind_gust_peak_u_per_t,
        direct_targets: sight.direct_clear_targets,
        indirect_targets: sight.occluded_targets,
        par_shots: lvl.difficulty.par_shots,
        par_ticks: lvl.difficulty.par_ticks,
        step_summary,
        target_calibrations,
        author_note: lvl.author_notes.clone(),
    }
}

/// Builds optical field cards for every stage in the 36-level campaign catalog.
pub fn build_all_campaign_field_cards(catalog: &CampaignCatalog) -> Vec<StageOpticalFieldCard> {
    catalog
        .stages
        .iter()
        .map(generate_stage_field_card)
        .collect()
}

/// Renders a Markdown field handbook covering all 36 campaign stages with calibrated range tables.
pub fn format_field_cards_markdown(cards: &[StageOpticalFieldCard]) -> String {
    let mut md = String::from("# Parallax Range Tactical Field Cards\n\n");
    for c in cards {
        md.push_str(&format!(
            "## {}.{} {} (`{}`)\n",
            c.chapter, c.index_in_chapter, c.title, c.level_id
        ));
        md.push_str(&format!(
            "- Par: {} shots / {} ticks | Peak Wind: {:.1} U/T | Clarity: {:.1}%\n",
            c.par_shots,
            c.par_ticks,
            c.peak_wind_u_per_t,
            c.clarity_ratio * 100.0
        ));
        for tc in &c.target_calibrations {
            md.push_str(&format!(
                "  - `{}` ({}): {:.1} U, zero {:+.2} mrad, windage {:+.2} mrad, ~{:.1}T{}\n",
                tc.target_id,
                tc.callout_label,
                tc.slant_range_u,
                tc.recommended_zero_mrad,
                tc.windage_hold_mrad,
                tc.est_flight_ticks,
                if tc.optional { " [Optional]" } else { "" }
            ));
        }
        md.push('\n');
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_36_campaign_field_cards_build_with_finite_calibrations() {
        let catalog = CampaignCatalog::load_default();
        let cards = build_all_campaign_field_cards(&catalog);
        assert_eq!(cards.len(), 36);
        for c in &cards {
            assert!(!c.target_calibrations.is_empty());
            assert!(!c.step_summary.is_empty());
            assert!(c.clarity_ratio > 0.1 && c.clarity_ratio <= 1.0);
        }
        let md = format_field_cards_markdown(&cards);
        assert!(md.contains("Zenith Overpass Finale"));
    }
}
