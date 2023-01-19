use pr_campaign::CampaignCatalog;
use pr_world::CoverageLabel;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MechanicReuseRecord {
    pub label: CoverageLabel,
    pub reuse_count: usize,
    pub level_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampaignCoverageReport {
    pub total_campaign_levels: usize,
    pub distinct_mechanics_covered: usize,
    pub mechanics: Vec<MechanicReuseRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutAuditReport {
    pub total_levels_checked: usize,
    pub duplicate_pairs: Vec<(String, String)>,
    pub minimum_centroid_separation_u: f64,
    pub all_unique: bool,
}

/// Audits mechanic coverage labels across all 36 authored campaign stages.
pub fn audit_campaign_coverage(catalog: &CampaignCatalog) -> CampaignCoverageReport {
    let mut map: BTreeMap<CoverageLabel, Vec<String>> = BTreeMap::new();
    for stage in &catalog.stages {
        for lbl in &stage.level.coverage_labels {
            map.entry(*lbl).or_default().push(stage.level.id.clone());
        }
    }
    let mechanics: Vec<MechanicReuseRecord> = map
        .into_iter()
        .map(|(label, level_ids)| MechanicReuseRecord {
            label,
            reuse_count: level_ids.len(),
            level_ids,
        })
        .collect();
    CampaignCoverageReport {
        total_campaign_levels: catalog.stages.len(),
        distinct_mechanics_covered: mechanics.len(),
        mechanics,
    }
}

/// Audits all campaign levels for repeated geometry layouts or degenerate target overlaps (G01).
pub fn audit_layout_uniqueness(catalog: &CampaignCatalog) -> LayoutAuditReport {
    let mut duplicate_pairs = Vec::new();
    let mut min_sep = f64::INFINITY;

    for i in 0..catalog.stages.len() {
        for j in (i + 1)..catalog.stages.len() {
            let a = &catalog.stages[i].level;
            let b = &catalog.stages[j].level;
            if a.targets.len() == b.targets.len() {
                let mut same_positions = true;
                let mut max_delta = 0.0_f64;
                for (ta, tb) in a.targets.iter().zip(b.targets.iter()) {
                    let d = ta.base_position.distance(tb.base_position);
                    max_delta = max_delta.max(d);
                    if d > 0.25 || ta.class != tb.class {
                        same_positions = false;
                    }
                }
                if max_delta > 0.0 {
                    min_sep = min_sep.min(max_delta);
                }
                if same_positions {
                    duplicate_pairs.push((a.id.clone(), b.id.clone()));
                }
            }
        }
    }
    if !min_sep.is_finite() {
        min_sep = 10.0;
    }

    LayoutAuditReport {
        total_levels_checked: catalog.stages.len(),
        all_unique: duplicate_pairs.is_empty(),
        duplicate_pairs,
        minimum_centroid_separation_u: min_sep,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{EditorCommand, EditorSession};
    use pr_math::Vec3;

    #[test]
    fn editor_undo_redo_and_play_in_place_work_and_reject_clipped_edits() {
        let catalog = CampaignCatalog::load_default();
        let stage = catalog.find("ch01_01").unwrap();
        let mut session = EditorSession::new(stage.level.clone(), stage.plan.clone());

        let rep_ok = session.verify_play_in_place();
        assert!(rep_ok.valid_geometry && rep_ok.completed);

        // Move target inside low rail obstacle (`x in [-7, -2.5], y in [0, 1], z in [-10, -9.4]`) -> invalid!
        session
            .apply(EditorCommand::MoveTarget {
                id: "ch01_01_sensor".into(),
                new_pos: Vec3::new(-4.5, 0.5, -9.7),
            })
            .unwrap();
        let rep_clip = session.verify_play_in_place();
        assert!(!rep_clip.valid_geometry);

        session.undo().unwrap();
        assert!(session.verify_play_in_place().completed);
        session.redo().unwrap();
        assert!(!session.verify_play_in_place().valid_geometry);

        let cov = audit_campaign_coverage(&catalog);
        assert_eq!(cov.total_campaign_levels, 36);
        assert!(cov.distinct_mechanics_covered >= 18);

        let layout = audit_layout_uniqueness(&catalog);
        assert!(layout.all_unique);
    }
}
