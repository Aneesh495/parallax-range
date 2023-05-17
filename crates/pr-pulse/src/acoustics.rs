use crate::sim::PendingDelayedEmission;
use serde::{Deserialize, Serialize};

/// Telemetry snapshot for an active delayed causal resonator queue entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DelayedBufferStatus {
    pub source_target_id: String,
    pub emit_at_tick: u32,
    pub ticks_remaining: u32,
    pub progress_ratio: f64,
}

/// Computes remaining countdown ticks and normalized charge ratio for all active `PendingDelayedEmission`s.
pub fn inspect_delayed_resonators(
    pending: &[PendingDelayedEmission],
    current_tick: u32,
    nominal_delay_ticks: u32,
) -> Vec<DelayedBufferStatus> {
    let denom = nominal_delay_ticks.max(1) as f64;
    pending
        .iter()
        .map(|p| {
            let rem = p.emit_at_tick.saturating_sub(current_tick);
            let prog = (1.0 - rem as f64 / denom).clamp(0.0, 1.0);
            DelayedBufferStatus {
                source_target_id: p.source_target_id.clone(),
                emit_at_tick: p.emit_at_tick,
                ticks_remaining: rem,
                progress_ratio: prog,
            }
        })
        .collect()
}

/// Computes exact required wait ticks between triggering a delayed resonator and a start-gate
/// so the delayed emission arrives at the center of `[gate_min, gate_max]`.
pub fn compute_optimal_gate_delay_offset(
    resonator_delay_ticks: u32,
    delayed_beam_flight_ticks: u32,
    gate_shot_flight_ticks: u32,
    gate_window_min: u32,
    gate_window_max: u32,
) -> i32 {
    let arrival_from_res_hit = resonator_delay_ticks + delayed_beam_flight_ticks;
    let target_dt = (gate_window_min + gate_window_max) / 2;
    let desired_gate_hit_after_res_hit = arrival_from_res_hit as i32 - target_dt as i32;
    desired_gate_hit_after_res_hit - gate_shot_flight_ticks as i32
}
