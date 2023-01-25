use pr_campaign::{
    CampaignCatalog, CampaignPlayJournal, CampaignSaveState, LevelScoreBreakdown, PracticeKind,
    compute_level_score, generate_practice_lane,
};
use pr_editor::EditorSession;
use pr_math::{Quat, Vec3};
use pr_pulse::{
    PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, SimulationWorld, target_scripted_pose,
};
use pr_replay::{
    MistimedComparison, PulseOverlayFrame, ReplayBundle, ReplayPlayer,
    build_one_tick_mistimed_variant, compare_exact_and_mistimed, extract_pulse_overlays,
    record_replay_bundle,
};
use pr_world::{LevelManifest, ObjectiveStatus, TargetClass};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetPoseSnapshot {
    pub id: String,
    pub class: TargetClass,
    pub position: Vec3,
    pub orientation: Quat,
    pub activated: bool,
    pub optional: bool,
    pub callout: String,
    pub accent_rgb: [f32; 3],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivePulseSnapshot {
    pub id: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub bounces: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorldSnapshot {
    pub tick: u32,
    pub level_id: String,
    pub title: String,
    pub player_position: Vec3,
    pub player_yaw: f64,
    pub player_pitch: f64,
    pub sway_offset: [f64; 2],
    pub breath_stamina: f64,
    pub settings: ScopeSettings,
    pub shots_fired: u32,
    pub shots_hit: u32,
    pub remaining_capacitor: Option<u32>,
    pub noncontact_violated: bool,
    pub exit_unlocked: bool,
    pub completed: bool,
    pub completion_tick: Option<u32>,
    pub failed_reason: Option<String>,
    pub target_poses: Vec<TargetPoseSnapshot>,
    pub active_pulses: Vec<ActivePulseSnapshot>,
    pub screen_states: HashMap<String, bool>,
    pub field_states: HashMap<String, bool>,
    pub objective_statuses: HashMap<String, ObjectiveStatus>,
    pub pulse_overlays: Vec<PulseOverlayFrame>,
    pub score: LevelScoreBreakdown,
    pub recent_events: Vec<pr_pulse::SimEvent>,
    pub state_sha256: String,
}

impl WorldSnapshot {
    pub fn from_world(world: &SimulationWorld) -> Self {
        let exit_unlocked = world
            .level
            .objective_dag
            .is_exit_unlocked(&world.activated_targets, world.noncontact_violated);
        let objective_statuses = world
            .level
            .objective_dag
            .evaluate_statuses(&world.activated_targets, world.noncontact_violated);
        let target_poses = world
            .level
            .targets
            .iter()
            .map(|t| {
                let (s_off, s_rot) = target_scripted_pose(
                    &world.level,
                    t,
                    world.tick as f64,
                    &world.gate_start_ticks,
                );
                let (position, orientation) = t.world_pose(world.tick as f64, s_off, s_rot);
                TargetPoseSnapshot {
                    id: t.id.clone(),
                    class: t.class,
                    position,
                    orientation,
                    activated: world.activated_targets.contains(&t.id),
                    optional: t.optional,
                    callout: t.pinned_geometry.callout_label.clone(),
                    accent_rgb: t.accent_rgb,
                }
            })
            .collect();
        let active_pulses = world
            .active_pulses
            .iter()
            .map(|p| ActivePulseSnapshot {
                id: p.id,
                position: p.position,
                velocity: p.velocity,
                bounces: p.bounces,
            })
            .collect();
        let pulse_overlays = extract_pulse_overlays(&world.pulse_traces);
        let state_sha256 = world.state_hash();
        let score = compute_level_score(world, 0, state_sha256.clone());
        let event_start = world.events.len().saturating_sub(12);
        Self {
            tick: world.tick,
            level_id: world.level.id.clone(),
            title: world.level.title.clone(),
            player_position: world.player.position,
            player_yaw: world.player.yaw_rad,
            player_pitch: world.player.pitch_rad,
            sway_offset: [world.sway.current_offset_rad.x, world.sway.current_offset_rad.y],
            breath_stamina: world.sway.breath_stamina,
            settings: world.settings.clone(),
            shots_fired: world.shots_fired,
            shots_hit: world.shots_hit,
            remaining_capacitor: world.remaining_capacitor(),
            noncontact_violated: world.noncontact_violated,
            exit_unlocked,
            completed: world.completed,
            completion_tick: world.completion_tick,
            failed_reason: world.failed_reason.clone(),
            target_poses,
            active_pulses,
            screen_states: world.screen_states.clone(),
            field_states: world.field_states.clone(),
            objective_statuses,
            pulse_overlays,
            score,
            recent_events: world.events[event_start..].to_vec(),
            state_sha256,
        }
    }
}

pub struct ServerRuntime {
    pub catalog: CampaignCatalog,
    pub save: CampaignSaveState,
    pub journal: CampaignPlayJournal,
    pub settings: ScopeSettings,
    pub physics_config: PulsePhysicsConfig,
    pub world: SimulationWorld,
    pub recorded_inputs: Vec<PlayerInputFrame>,
    pub replay_player: Option<ReplayPlayer>,
    pub mistimed_comparison: Option<MistimedComparison>,
    pub mistimed_bundle: Option<ReplayBundle>,
    pub editor: EditorSession,
    pub web_root: PathBuf,
}

impl ServerRuntime {
    pub fn new(web_root: PathBuf) -> Self {
        let catalog = CampaignCatalog::load_default();
        let ordered_ids = catalog.ordered_ids();
        let save = CampaignSaveState::new_clean_start("local_operator", &ordered_ids);
        let journal = catalog.build_initial_journal();
        let settings = ScopeSettings::default();
        let physics_config = PulsePhysicsConfig::default();
        let first = catalog.stages[0].clone();
        let world = SimulationWorld::new(
            first.level.clone(),
            physics_config.clone(),
            settings.clone(),
        )
        .expect("ch01_01 initializes");
        let editor = EditorSession::new(first.level, first.plan);
        Self {
            catalog,
            save,
            journal,
            settings,
            physics_config,
            world,
            recorded_inputs: Vec::new(),
            replay_player: None,
            mistimed_comparison: None,
            mistimed_bundle: None,
            editor,
            web_root,
        }
    }

    pub fn load_level(&mut self, level: LevelManifest) -> Result<WorldSnapshot, String> {
        let world = SimulationWorld::new(
            level,
            self.physics_config.clone(),
            self.settings.clone(),
        )
        .map_err(|e| e.to_string())?;
        self.world = world;
        self.recorded_inputs.clear();
        Ok(WorldSnapshot::from_world(&self.world))
    }

    pub fn start_practice(&mut self, kind: PracticeKind, seed: u64) -> Result<WorldSnapshot, String> {
        let stage = generate_practice_lane(seed, kind);
        self.load_level(stage.level)
    }

    pub fn load_reference_replay(&mut self, level_id: &str, with_mistimed: bool) -> Result<(ReplayBundle, Option<MistimedComparison>), String> {
        let stage = self
            .catalog
            .find(level_id)
            .ok_or_else(|| format!("unknown level '{level_id}'"))?
            .clone();
        let inputs = self
            .catalog
            .synthesize_reference_trace(level_id, &self.physics_config, &self.settings)
            .ok_or_else(|| "failed to synthesize trace".to_string())?;
        let exact = record_replay_bundle(
            stage.level.clone(),
            self.physics_config.clone(),
            self.settings.clone(),
            inputs,
        )
        .map_err(|e| e.to_string())?;

        let mut cmp_opt = None;
        if with_mistimed {
            let shot_idx = if level_id == "ch06_06" { 2 } else { 0 };
            if let Ok((mistimed, exact_t, mis_t)) = build_one_tick_mistimed_variant(&exact, shot_idx, 1) {
                let cmp = compare_exact_and_mistimed(&exact, &mistimed, shot_idx, exact_t, mis_t);
                cmp_opt = Some(cmp.clone());
                self.mistimed_comparison = Some(cmp);
                self.mistimed_bundle = Some(mistimed);
            }
        }

        let player = ReplayPlayer::new(exact.clone(), 20).map_err(|e| e.to_string())?;
        self.replay_player = Some(player);
        Ok((exact, cmp_opt))
    }
}

pub type AppState = Arc<Mutex<ServerRuntime>>;
