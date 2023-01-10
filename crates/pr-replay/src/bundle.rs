use pr_campaign::{LevelScoreBreakdown, compute_level_score};
use pr_math::CanonicalHasher;
use pr_pulse::{PlayerInputFrame, PulsePhysicsConfig, PulseTrace, ScopeSettings, SimulationWorld};
use pr_world::{LevelManifest, validate_level};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub const REPLAY_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum ReplayVerifyError {
    #[error("unsupported replay schema version {0}")]
    UnsupportedVersion(u32),
    #[error("level validation failed: {0}")]
    InvalidLevel(#[from] pr_world::LevelValidationError),
    #[error("simulation setup failed: {0}")]
    Simulation(#[from] pr_pulse::SimulationError),
    #[error("level hash mismatch (expected {expected}, computed {computed})")]
    LevelHashMismatch { expected: String, computed: String },
    #[error("inputs hash mismatch (expected {expected}, computed {computed})")]
    InputsHashMismatch { expected: String, computed: String },
    #[error("final state hash mismatch (expected {expected}, computed {computed})")]
    StateHashMismatch { expected: String, computed: String },
    #[error("bundle seal hash mismatch (expected {expected}, computed {computed})")]
    BundleHashMismatch { expected: String, computed: String },
    #[error("claimed completion ({claimed}) disagrees with simulated ({actual})")]
    CompletionMismatch { claimed: bool, actual: bool },
    #[error("claimed activated targets disagree with simulated")]
    TargetSetMismatch,
    #[error("claimed score ({claimed}) disagrees with simulated ({actual})")]
    ScoreMismatch { claimed: u64, actual: u64 },
}

/// Self-contained deterministic replay artifact verifiable without external hints.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayBundle {
    pub schema_version: u32,
    pub level: LevelManifest,
    pub physics_config: PulsePhysicsConfig,
    pub settings: ScopeSettings,
    pub inputs: Vec<PlayerInputFrame>,
    pub claimed_completed: bool,
    pub claimed_completion_tick: Option<u32>,
    pub claimed_shots_fired: u32,
    pub claimed_activated_targets: Vec<String>,
    pub claimed_score: LevelScoreBreakdown,
    pub pulse_traces: Vec<PulseTrace>,
    pub level_sha256: String,
    pub inputs_sha256: String,
    pub final_state_sha256: String,
    pub bundle_sha256: String,
}

/// Independent verification summary emitted by `verify_replay_bundle`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayVerificationReport {
    pub level_id: String,
    pub verified: bool,
    pub completed: bool,
    pub completion_tick: Option<u32>,
    pub shots_fired: u32,
    pub total_score: u64,
    pub pulse_trace_count: usize,
    pub final_state_sha256: String,
}

pub fn hash_level(level: &LevelManifest) -> String {
    let bytes = serde_json::to_vec(level).unwrap_or_default();
    let mut h = CanonicalHasher::new();
    h.update_bytes(&bytes);
    h.finish_hex()
}

pub fn hash_inputs(inputs: &[PlayerInputFrame]) -> String {
    let mut h = CanonicalHasher::new();
    h.update_u64(inputs.len() as u64);
    for f in inputs {
        h.update_u32(f.tick);
        h.update_f64_quantized(f.move_forward);
        h.update_f64_quantized(f.move_right);
        h.update_bool(f.jump);
        h.update_bool(f.sprint);
        h.update_bool(f.hold_breath);
        h.update_f64_quantized(f.yaw_delta);
        h.update_f64_quantized(f.pitch_delta);
        h.update_bool(f.fire_pulse);
        h.update_bool(f.cycle_zoom);
        h.update_f64_quantized(f.zero_delta_mrad);
        h.update_f64_quantized(f.focal_delta_u);
        h.update_bool(f.absolute_yaw.is_some());
        if let Some(y) = f.absolute_yaw {
            h.update_f64_quantized(y);
        }
        h.update_bool(f.absolute_pitch.is_some());
        if let Some(p) = f.absolute_pitch {
            h.update_f64_quantized(p);
        }
    }
    h.finish_hex()
}

fn compute_bundle_seal(
    level_sha: &str,
    inputs_sha: &str,
    state_sha: &str,
    completed: bool,
    score: u64,
) -> String {
    let mut h = CanonicalHasher::new();
    h.update_u32(REPLAY_SCHEMA_VERSION);
    h.update_str(level_sha);
    h.update_str(inputs_sha);
    h.update_str(state_sha);
    h.update_bool(completed);
    h.update_u64(score);
    h.finish_hex()
}

/// Executes `inputs` cleanly from tick 0 and seals a `ReplayBundle`.
pub fn record_replay_bundle(
    level: LevelManifest,
    physics_config: PulsePhysicsConfig,
    settings: ScopeSettings,
    inputs: Vec<PlayerInputFrame>,
) -> Result<ReplayBundle, ReplayVerifyError> {
    validate_level(&level)?;
    let mut world = SimulationWorld::new(level.clone(), physics_config.clone(), settings.clone())?;
    for f in &inputs {
        world.step_tick(f);
    }

    let level_sha256 = hash_level(&level);
    let inputs_sha256 = hash_inputs(&inputs);
    let final_state_sha256 = world.state_hash();
    let score = compute_level_score(&world, 0, final_state_sha256.clone());

    let mut activated: Vec<String> = world.activated_targets.iter().cloned().collect();
    activated.sort();

    let bundle_sha256 = compute_bundle_seal(
        &level_sha256,
        &inputs_sha256,
        &final_state_sha256,
        world.completed,
        score.total_score,
    );

    Ok(ReplayBundle {
        schema_version: REPLAY_SCHEMA_VERSION,
        level,
        physics_config,
        settings,
        inputs,
        claimed_completed: world.completed,
        claimed_completion_tick: world.completion_tick,
        claimed_shots_fired: world.shots_fired,
        claimed_activated_targets: activated,
        claimed_score: score,
        pulse_traces: world.pulse_traces,
        level_sha256,
        inputs_sha256,
        final_state_sha256,
        bundle_sha256,
    })
}

/// Independently re-executes a `ReplayBundle` from tick 0 and verifies every hash and outcome.
pub fn verify_replay_bundle(bundle: &ReplayBundle) -> Result<ReplayVerificationReport, ReplayVerifyError> {
    if bundle.schema_version != REPLAY_SCHEMA_VERSION {
        return Err(ReplayVerifyError::UnsupportedVersion(bundle.schema_version));
    }
    validate_level(&bundle.level)?;

    let computed_level_sha = hash_level(&bundle.level);
    if computed_level_sha != bundle.level_sha256 {
        return Err(ReplayVerifyError::LevelHashMismatch {
            expected: bundle.level_sha256.clone(),
            computed: computed_level_sha,
        });
    }

    let computed_inputs_sha = hash_inputs(&bundle.inputs);
    if computed_inputs_sha != bundle.inputs_sha256 {
        return Err(ReplayVerifyError::InputsHashMismatch {
            expected: bundle.inputs_sha256.clone(),
            computed: computed_inputs_sha,
        });
    }

    let mut world = SimulationWorld::new(
        bundle.level.clone(),
        bundle.physics_config.clone(),
        bundle.settings.clone(),
    )?;
    for f in &bundle.inputs {
        world.step_tick(f);
    }

    let computed_state_sha = world.state_hash();
    if computed_state_sha != bundle.final_state_sha256 {
        return Err(ReplayVerifyError::StateHashMismatch {
            expected: bundle.final_state_sha256.clone(),
            computed: computed_state_sha,
        });
    }

    if world.completed != bundle.claimed_completed {
        return Err(ReplayVerifyError::CompletionMismatch {
            claimed: bundle.claimed_completed,
            actual: world.completed,
        });
    }

    let mut actual_targets: Vec<String> = world.activated_targets.iter().cloned().collect();
    actual_targets.sort();
    let mut claimed_targets = bundle.claimed_activated_targets.clone();
    claimed_targets.sort();
    if actual_targets != claimed_targets {
        return Err(ReplayVerifyError::TargetSetMismatch);
    }

    let computed_score = compute_level_score(&world, 0, computed_state_sha.clone());
    if computed_score.total_score != bundle.claimed_score.total_score {
        return Err(ReplayVerifyError::ScoreMismatch {
            claimed: bundle.claimed_score.total_score,
            actual: computed_score.total_score,
        });
    }

    let computed_bundle_sha = compute_bundle_seal(
        &computed_level_sha,
        &computed_inputs_sha,
        &computed_state_sha,
        world.completed,
        computed_score.total_score,
    );
    if computed_bundle_sha != bundle.bundle_sha256 {
        return Err(ReplayVerifyError::BundleHashMismatch {
            expected: bundle.bundle_sha256.clone(),
            computed: computed_bundle_sha,
        });
    }

    Ok(ReplayVerificationReport {
        level_id: bundle.level.id.clone(),
        verified: true,
        completed: world.completed,
        completion_tick: world.completion_tick,
        shots_fired: world.shots_fired,
        total_score: computed_score.total_score,
        pulse_trace_count: world.pulse_traces.len(),
        final_state_sha256: computed_state_sha,
    })
}
