use crate::bundle::{ReplayBundle, ReplayVerifyError, record_replay_bundle};
use pr_pulse::PlayerInputFrame;
use serde::{Deserialize, Serialize};

/// Result comparing a passing exact replay with a one-tick mistimed variant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MistimedComparison {
    pub level_id: String,
    pub shot_index_shifted: usize,
    pub exact_fire_tick: u32,
    pub mistimed_fire_tick: u32,
    pub exact_completed: bool,
    pub mistimed_completed: bool,
    pub exact_state_sha256: String,
    pub mistimed_state_sha256: String,
    pub mistimed_rejection_events: Vec<String>,
    pub valid_distinct_outcomes: bool,
}

/// Shifts a specific firing input (`fire_shot_ordinal`, 0-based) by `tick_delta` (`+1` or `-1`)
/// while padding or trimming idle wait frames so the rest of the input timeline stays aligned,
/// and records the resulting `ReplayBundle`.
pub fn build_one_tick_mistimed_variant(
    exact: &ReplayBundle,
    fire_shot_ordinal: usize,
    tick_delta: i32,
) -> Result<(ReplayBundle, u32, u32), ReplayVerifyError> {
    let fire_positions: Vec<usize> = exact
        .inputs
        .iter()
        .enumerate()
        .filter_map(|(i, f)| if f.fire_pulse { Some(i) } else { None })
        .collect();

    let orig_idx = *fire_positions
        .get(fire_shot_ordinal)
        .unwrap_or_else(|| fire_positions.last().unwrap_or(&0));

    let mut shifted_inputs = exact.inputs.clone();
    let new_idx = (orig_idx as isize + tick_delta as isize)
        .clamp(0, (shifted_inputs.len().saturating_sub(1)) as isize) as usize;

    if new_idx != orig_idx && orig_idx < shifted_inputs.len() {
        let mut fire_frame = shifted_inputs[orig_idx].clone();
        shifted_inputs[orig_idx].fire_pulse = false;
        shifted_inputs[orig_idx].hold_breath = true;
        fire_frame.tick = new_idx as u32;
        shifted_inputs[new_idx].fire_pulse = true;
        shifted_inputs[new_idx].hold_breath = fire_frame.hold_breath;
        shifted_inputs[new_idx].absolute_yaw = fire_frame.absolute_yaw;
        shifted_inputs[new_idx].absolute_pitch = fire_frame.absolute_pitch;
    }

    for (i, f) in shifted_inputs.iter_mut().enumerate() {
        f.tick = i as u32;
    }
    // Ensure trailing idle ticks allow any delayed pulse to resolve cleanly.
    let last_tick = shifted_inputs.len() as u32;
    for extra in 0..8 {
        shifted_inputs.push(PlayerInputFrame {
            tick: last_tick + extra,
            ..Default::default()
        });
    }

    let mistimed = record_replay_bundle(
        exact.level.clone(),
        exact.physics_config.clone(),
        exact.settings.clone(),
        shifted_inputs,
    )?;

    Ok((mistimed, orig_idx as u32, new_idx as u32))
}

/// Compares exact and mistimed bundles and checks for distinct valid deterministic outcomes.
pub fn compare_exact_and_mistimed(
    exact: &ReplayBundle,
    mistimed: &ReplayBundle,
    shot_index_shifted: usize,
    exact_fire_tick: u32,
    mistimed_fire_tick: u32,
) -> MistimedComparison {
    let mut rejections = Vec::new();
    for tr in &mistimed.pulse_traces {
        if let Some(pr_pulse::PulseStopReason::RejectedTarget { target_id, reason }) = &tr.stop_reason {
            rejections.push(format!("{target_id}: {reason}"));
        }
    }
    let valid_distinct_outcomes = exact.claimed_completed
        && !mistimed.claimed_completed
        && exact.final_state_sha256 != mistimed.final_state_sha256;

    MistimedComparison {
        level_id: exact.level.id.clone(),
        shot_index_shifted,
        exact_fire_tick,
        mistimed_fire_tick,
        exact_completed: exact.claimed_completed,
        mistimed_completed: mistimed.claimed_completed,
        exact_state_sha256: exact.final_state_sha256.clone(),
        mistimed_state_sha256: mistimed.final_state_sha256.clone(),
        mistimed_rejection_events: rejections,
        valid_distinct_outcomes,
    }
}
