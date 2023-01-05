use crate::builder::{AuthoredStage, synthesize_reference_inputs};
use crate::journal::{CampaignPlayJournal, PlayJournalEntry, RouteWaypointSummary};
use crate::levels_ch01::chapter_01_stages;
use crate::levels_ch02::chapter_02_stages;
use crate::levels_ch03::chapter_03_stages;
use crate::levels_ch04::chapter_04_stages;
use crate::levels_ch05::chapter_05_stages;
use crate::levels_ch06::chapter_06_stages;
use pr_pulse::{PlayerInputFrame, PulsePhysicsConfig, ScopeSettings};
use pr_world::{CoverageLabel, LevelManifest, validate_level};
use std::collections::{BTreeSet, HashSet};

/// Exact required number of authored campaign levels (6 chapters x 6 levels).
pub const CAMPAIGN_LEVEL_COUNT: usize = 36;

/// Full 36-level campaign catalog with reference solution plans and journal builder.
#[derive(Debug, Clone)]
pub struct CampaignCatalog {
    pub stages: Vec<AuthoredStage>,
}

impl CampaignCatalog {
    pub fn load_default() -> Self {
        let mut stages = Vec::with_capacity(CAMPAIGN_LEVEL_COUNT);
        stages.extend(chapter_01_stages());
        stages.extend(chapter_02_stages());
        stages.extend(chapter_03_stages());
        stages.extend(chapter_04_stages());
        stages.extend(chapter_05_stages());
        stages.extend(chapter_06_stages());
        Self { stages }
    }

    pub fn levels(&self) -> Vec<&LevelManifest> {
        self.stages.iter().map(|s| &s.level).collect()
    }

    pub fn ordered_ids(&self) -> Vec<String> {
        self.stages.iter().map(|s| s.level.id.clone()).collect()
    }

    pub fn find(&self, level_id: &str) -> Option<&AuthoredStage> {
        self.stages.iter().find(|s| s.level.id == level_id)
    }

    pub fn synthesize_reference_trace(
        &self,
        level_id: &str,
        config: &PulsePhysicsConfig,
        settings: &ScopeSettings,
    ) -> Option<Vec<PlayerInputFrame>> {
        let stage = self.find(level_id)?;
        Some(synthesize_reference_inputs(
            &stage.level,
            &stage.plan,
            config,
            settings,
        ))
    }

    /// Audits that all 36 campaign levels pass structural validation, have unique IDs/layouts,
    /// and cover every campaign mechanic.
    pub fn audit_catalog(&self) -> Result<BTreeSet<CoverageLabel>, String> {
        if self.stages.len() != CAMPAIGN_LEVEL_COUNT {
            return Err(format!(
                "expected {} campaign levels, found {}",
                CAMPAIGN_LEVEL_COUNT,
                self.stages.len()
            ));
        }
        let mut ids = HashSet::new();
        let mut layout_sigs = HashSet::new();
        let mut covered = BTreeSet::new();
        for stage in &self.stages {
            if !stage.level.is_campaign {
                return Err(format!("level '{}' has is_campaign=false", stage.level.id));
            }
            if !ids.insert(stage.level.id.clone()) {
                return Err(format!("duplicate level id '{}'", stage.level.id));
            }
            validate_level(&stage.level)
                .map_err(|e| format!("level '{}' failed validation: {e}", stage.level.id))?;
            // Layout uniqueness signature: spawn + exit + target base positions.
            let sig = format!(
                "{}:{:.2},{:.2}:{:.2},{:.2}:{}",
                stage.level.targets.len(),
                stage.level.spawn.position.x,
                stage.level.spawn.position.z,
                stage.level.exit.center.x,
                stage.level.exit.center.z,
                stage
                    .level
                    .targets
                    .iter()
                    .map(|t| format!(
                        "{:.1},{:.1},{:.1}",
                        t.base_position.x, t.base_position.y, t.base_position.z
                    ))
                    .collect::<Vec<_>>()
                    .join("|")
            );
            if !layout_sigs.insert(sig) {
                return Err(format!(
                    "level '{}' shares duplicate layout signature",
                    stage.level.id
                ));
            }
            for lbl in &stage.level.coverage_labels {
                covered.insert(*lbl);
            }
        }
        Ok(covered)
    }

    pub fn build_initial_journal(&self) -> CampaignPlayJournal {
        let entries = self
            .stages
            .iter()
            .map(|s| {
                let route_summary = s
                    .plan
                    .actions
                    .iter()
                    .enumerate()
                    .map(|(i, act)| {
                        let (action, target_or_zone) = match act {
                            crate::builder::ReferenceAction::MoveTo { destination, .. } => (
                                "Move".to_string(),
                                format!("({:.1}, {:.1}, {:.1})", destination.x, destination.y, destination.z),
                            ),
                            crate::builder::ReferenceAction::WaitTicks(n) => {
                                ("Wait".to_string(), format!("{n} ticks"))
                            }
                            crate::builder::ReferenceAction::WaitUntilTick(t) => {
                                ("WaitUntil".to_string(), format!("tick {t}"))
                            }
                            crate::builder::ReferenceAction::WaitGateElapsed {
                                gate_id,
                                offset_ticks,
                            } => (
                                "WaitGate".to_string(),
                                format!("{gate_id}+{offset_ticks}"),
                            ),
                            crate::builder::ReferenceAction::CycleZoom(steps) => {
                                ("CycleZoom".to_string(), format!("{steps} step(s)"))
                            }
                            crate::builder::ReferenceAction::AimAndFireTarget {
                                target_id,
                                lead_ticks,
                                ..
                            } => (
                                format!("Fire(lead={lead_ticks})"),
                                target_id.clone(),
                            ),
                            crate::builder::ReferenceAction::AimAndFirePoint { point, .. } => (
                                "FirePoint".to_string(),
                                format!("({:.1}, {:.1}, {:.1})", point.x, point.y, point.z),
                            ),
                            crate::builder::ReferenceAction::WalkToExit => {
                                ("Exit".to_string(), s.level.exit.label.clone())
                            }
                        };
                        RouteWaypointSummary {
                            step_index: i,
                            action,
                            target_or_zone,
                        }
                    })
                    .collect();

                PlayJournalEntry {
                    chapter: s.level.difficulty.chapter,
                    index_in_chapter: s.level.difficulty.index_in_chapter,
                    level_id: s.level.id.clone(),
                    title: s.level.title.clone(),
                    mechanics: s.level.coverage_labels.clone(),
                    par_shots: s.level.difficulty.par_shots,
                    par_ticks: s.level.difficulty.par_ticks,
                    best_score: None,
                    route_summary,
                    field_note: s.plan.field_note.clone(),
                }
            })
            .collect();

        CampaignPlayJournal {
            campaign_name: "Parallax Range".into(),
            entries,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_pulse::SimulationWorld;

    #[test]
    fn all_36_campaign_levels_validate_and_complete_via_reference_inputs() {
        let catalog = CampaignCatalog::load_default();
        let covered = catalog.audit_catalog().expect("catalog audit passes");
        assert!(covered.len() >= 18);

        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();

        let mut failures = Vec::new();
        for stage in &catalog.stages {
            let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
            let mut world =
                SimulationWorld::new(stage.level.clone(), cfg.clone(), settings.clone())
                    .expect("world constructs");
            for f in &inputs {
                world.step_tick(f);
            }
            if !world.completed || world.noncontact_violated {
                let trace_info: Vec<String> = world
                    .pulse_traces
                    .iter()
                    .map(|tr| {
                        let last = tr.points.last().map(|p| p.position).unwrap_or_default();
                        format!(
                            "p#{}(bounces={}, stop={:?}, end=({:.2},{:.2},{:.2}))",
                            tr.pulse_id, tr.bounces.len(), tr.stop_reason, last.x, last.y, last.z
                        )
                    })
                    .collect();
                failures.push(format!(
                    "{}: completed={}, noncontact={}, activated={:?}, traces=[{}]",
                    stage.level.id,
                    world.completed,
                    world.noncontact_violated,
                    world.activated_targets,
                    trace_info.join("; ")
                ));
            }
        }
        assert!(
            failures.is_empty(),
            "failed campaign levels ({}):\n{}",
            failures.len(),
            failures.join("\n")
        );
    }

    #[test]
    fn practice_lanes_are_excluded_from_campaign_and_solvable() {
        use crate::practice::{PracticeKind, generate_practice_lane};
        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        for kind in [
            PracticeKind::WindDriftLane,
            PracticeKind::MovingDroneLane,
            PracticeKind::ReflectorBounceLane,
            PracticeKind::DelayedResonatorLane,
        ] {
            let stage = generate_practice_lane(20261221, kind);
            assert!(!stage.level.is_campaign);
            validate_level(&stage.level).expect("practice lane validates");
            let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
            let mut world = SimulationWorld::new(stage.level, cfg.clone(), settings.clone()).unwrap();
            for f in &inputs {
                world.step_tick(f);
            }
            assert!(world.completed, "practice lane {:?} failed", kind);
        }
    }

    #[test]
    fn clean_start_unlock_progression_and_atomic_save_recovery() {
        use crate::persistence::*;
        use crate::scoring::compute_level_score;
        let catalog = CampaignCatalog::load_default();
        let ids = catalog.ordered_ids();
        let mut save = CampaignSaveState::new_clean_start("pilot_alpha", &ids);
        assert!(save.progress["ch01_01"].unlocked);
        assert!(!save.progress["ch01_02"].unlocked);
        assert!(!save.credits_unlocked);

        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        let inputs = catalog.synthesize_reference_trace("ch01_01", &cfg, &settings).unwrap();
        let mut world = SimulationWorld::new(catalog.find("ch01_01").unwrap().level.clone(), cfg, settings).unwrap();
        for f in &inputs {
            world.step_tick(f);
        }
        let score = compute_level_score(&world, 0, world.state_hash());
        save.record_level_result(&ids, "ch01_01", true, score.tie_key);
        assert!(save.progress["ch01_02"].unlocked);
        assert!(save.verify_integrity().is_ok());

        let tmp_dir = std::env::temp_dir().join("pr_save_test");
        let _ = std::fs::create_dir_all(&tmp_dir);
        let save_path = tmp_dir.join("campaign.json");
        save_state_atomic(&save_path, &mut save).unwrap();
        // Second save creates .bak, then corrupt primary to test recovery.
        save_state_atomic(&save_path, &mut save).unwrap();
        std::fs::write(&save_path, b"{truncated_corrupt_json").unwrap();
        let (recovered, used_bak) = load_or_recover_save(&save_path).unwrap();
        assert!(used_bak);
        assert_eq!(recovered.profile_id, "pilot_alpha");
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
