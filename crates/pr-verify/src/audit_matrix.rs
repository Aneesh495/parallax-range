use pr_campaign::CampaignCatalog;
use pr_world::{
    CityZoneGraph, CoverageLabel, LocomotionEnvelope, PeriodicWaveform, TargetClass,
    audit_level_envelope,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Complete 20-variant list of authored campaign coverage labels.
pub const ALL_COVERAGE_LABELS: [CoverageLabel; 20] = [
    CoverageLabel::BasicSightline,
    CoverageLabel::ZoomAndZeroing,
    CoverageLabel::CameraSwayHold,
    CoverageLabel::MovingDroneLead,
    CoverageLabel::WindDriftCompensation,
    CoverageLabel::BannerHarmonicTiming,
    CoverageLabel::ProtectiveScreenBypass,
    CoverageLabel::PowerSwitchCircuit,
    CoverageLabel::StartGatedSequence,
    CoverageLabel::ScriptedMechanicalRoute,
    CoverageLabel::SurveyReflectorBounce,
    CoverageLabel::MultiReflectorChain,
    CoverageLabel::RefractingFieldBend,
    CoverageLabel::NoncontactConstraint,
    CoverageLabel::ResourceCapPar,
    CoverageLabel::TimeWindowChallenge,
    CoverageLabel::OptionalCollectible,
    CoverageLabel::DelayedCausalTrigger,
    CoverageLabel::RooftopReposition,
    CoverageLabel::BlockedEasyPath,
];

/// Complete 8-variant list of puzzle target classes.
pub const ALL_TARGET_CLASSES: [TargetClass; 8] = [
    TargetClass::Drone,
    TargetClass::Sensor,
    TargetClass::Banner,
    TargetClass::MechanicalPlate,
    TargetClass::SurveyReflector,
    TargetClass::PowerSwitch,
    TargetClass::DelayedCausalTrigger,
    TargetClass::OptionalCollectible,
];

/// Per-level verification row summarizing envelope, route safety, and feature diversity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignLevelMatrixRow {
    pub level_id: String,
    pub chapter: u8,
    pub title: String,
    pub nominal_range_u: f64,
    pub crosswind_magnitude: f64,
    pub par_shots: u32,
    pub has_capacitor_limit: bool,
    pub target_count: usize,
    pub obstacle_count: usize,
    pub safe_walk_area_u2: f64,
    pub exit_reachable_safely: bool,
    pub envelope_ok: bool,
    pub has_optional_prism: bool,
}

/// Cross-campaign completeness & diversity verification matrix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignAuditMatrixReport {
    pub total_campaign_levels: usize,
    pub all_envelopes_ok: bool,
    pub all_exits_safely_reachable: bool,
    pub covered_label_counts: BTreeMap<String, usize>,
    pub missing_coverage_labels: Vec<String>,
    pub target_class_counts: BTreeMap<String, usize>,
    pub missing_target_classes: Vec<String>,
    pub periodic_waveform_counts: BTreeMap<String, usize>,
    pub levels_with_capacitor_cap: usize,
    pub levels_with_optional_collectible: usize,
    pub rows: Vec<CampaignLevelMatrixRow>,
}

fn waveform_key(wf: &PeriodicWaveform) -> &'static str {
    match wf {
        PeriodicWaveform::Static => "Static",
        PeriodicWaveform::LinearShuttle { .. } => "LinearShuttle",
        PeriodicWaveform::EllipticalOrbit { .. } => "EllipticalOrbit",
        PeriodicWaveform::FigureEight { .. } => "FigureEight",
        PeriodicWaveform::PendulumSway { .. } => "PendulumSway",
        PeriodicWaveform::DwellShuttle { .. } => "DwellShuttle",
    }
}

/// Builds a comprehensive campaign-wide matrix checking mechanics, classes, routes, and difficulty bounds.
pub fn build_campaign_audit_matrix(catalog: &CampaignCatalog) -> CampaignAuditMatrixReport {
    let mut covered_label_counts: BTreeMap<String, usize> = BTreeMap::new();
    for lbl in ALL_COVERAGE_LABELS {
        covered_label_counts.insert(format!("{lbl:?}"), 0);
    }
    let mut target_class_counts: BTreeMap<String, usize> = BTreeMap::new();
    for cls in ALL_TARGET_CLASSES {
        target_class_counts.insert(format!("{cls:?}"), 0);
    }
    let mut periodic_waveform_counts: BTreeMap<String, usize> = BTreeMap::new();

    let mut rows = Vec::with_capacity(catalog.stages.len());
    let mut all_envelopes_ok = true;
    let mut all_exits_safely_reachable = true;
    let mut levels_with_capacitor_cap = 0usize;
    let mut levels_with_optional_collectible = 0usize;

    let env = LocomotionEnvelope::default();

    for stage in &catalog.stages {
        let lvl = &stage.level;
        for lbl in &lvl.coverage_labels {
            *covered_label_counts.entry(format!("{lbl:?}")).or_insert(0) += 1;
        }
        let mut has_optional_prism = false;
        for t in &lvl.targets {
            *target_class_counts.entry(format!("{:?}", t.class)).or_insert(0) += 1;
            let wf_k = waveform_key(&t.periodic_track.waveform);
            *periodic_waveform_counts.entry(wf_k.to_string()).or_insert(0) += 1;
            if t.class == TargetClass::OptionalCollectible || t.optional {
                has_optional_prism = true;
            }
        }
        if has_optional_prism {
            levels_with_optional_collectible += 1;
        }
        let has_cap = lvl.difficulty.pulse_capacitor_limit.is_some();
        if has_cap {
            levels_with_capacitor_cap += 1;
        }

        let env_audit = audit_level_envelope(lvl);
        if !env_audit.within_envelope {
            all_envelopes_ok = false;
        }

        let zone = CityZoneGraph::from_level(lvl, env).audit();
        if !zone.exit_reachable_safely {
            all_exits_safely_reachable = false;
        }

        rows.push(CampaignLevelMatrixRow {
            level_id: lvl.id.clone(),
            chapter: lvl.difficulty.chapter,
            title: lvl.title.clone(),
            nominal_range_u: lvl.difficulty.nominal_range_u,
            crosswind_magnitude: lvl.difficulty.crosswind_magnitude,
            par_shots: lvl.difficulty.par_shots,
            has_capacitor_limit: has_cap,
            target_count: lvl.targets.len(),
            obstacle_count: lvl.obstacles.len(),
            safe_walk_area_u2: zone.total_walkable_area_u2,
            exit_reachable_safely: zone.exit_reachable_safely,
            envelope_ok: env_audit.within_envelope,
            has_optional_prism,
        });
    }

    let missing_coverage_labels = covered_label_counts
        .iter()
        .filter(|(_, c)| **c == 0)
        .map(|(k, _)| k.clone())
        .collect();
    let missing_target_classes = target_class_counts
        .iter()
        .filter(|(_, c)| **c == 0)
        .map(|(k, _)| k.clone())
        .collect();

    CampaignAuditMatrixReport {
        total_campaign_levels: catalog.stages.len(),
        all_envelopes_ok,
        all_exits_safely_reachable,
        covered_label_counts,
        missing_coverage_labels,
        target_class_counts,
        missing_target_classes,
        periodic_waveform_counts,
        levels_with_capacitor_cap,
        levels_with_optional_collectible,
        rows,
    }
}

/// Renders `CampaignAuditMatrixReport` as a compact Markdown audit table.
pub fn format_audit_matrix_markdown(report: &CampaignAuditMatrixReport) -> String {
    let mut md = String::new();
    md.push_str("# Campaign Audit Matrix\n\n");
    md.push_str(&format!(
        "- Campaign levels audited: {}\n- Missing coverage labels: {}\n- Missing target classes: {}\n- Levels with capacitor limit: {}\n- Levels with optional collectibles: {}\n- All exits safely reachable: {}\n\n",
        report.total_campaign_levels,
        report.missing_coverage_labels.len(),
        report.missing_target_classes.len(),
        report.levels_with_capacitor_cap,
        report.levels_with_optional_collectible,
        report.all_exits_safely_reachable
    ));
    md.push_str("| Level | Ch | Range (U) | Wind | Targets | Walkable (U^2) | Safe Exit | Cap |\n");
    md.push_str("| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |\n");
    for r in &report.rows {
        md.push_str(&format!(
            "| {} | {} | {:.1} | {:.1} | {} | {:.1} | {} | {} |\n",
            r.level_id,
            r.chapter,
            r.nominal_range_u,
            r.crosswind_magnitude,
            r.target_count,
            r.safe_walk_area_u2,
            if r.exit_reachable_safely { "yes" } else { "NO" },
            if r.has_capacitor_limit { "yes" } else { "-" }
        ));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_matrix_covers_all_20_labels_and_8_target_classes() {
        let catalog = CampaignCatalog::load_default();
        let report = build_campaign_audit_matrix(&catalog);
        assert_eq!(report.total_campaign_levels, 36);
        assert!(
            report.missing_coverage_labels.is_empty(),
            "missing labels: {:?}",
            report.missing_coverage_labels
        );
        assert!(
            report.missing_target_classes.is_empty(),
            "missing target classes: {:?}",
            report.missing_target_classes
        );
        assert!(report.all_exits_safely_reachable);
        assert!(report.levels_with_capacitor_cap >= 3);
        assert!(report.levels_with_optional_collectible >= 4);
        let md = format_audit_matrix_markdown(&report);
        assert!(md.contains("ch06_06"));
    }
}
