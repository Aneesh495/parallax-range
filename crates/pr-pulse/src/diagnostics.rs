use crate::optics::{PulseStopReason, PulseTrace};
use pr_math::Vec3;
use serde::{Deserialize, Serialize};

/// Per-shot ballistic telemetry summary derived from a completed `PulseTrace`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShotBallisticSummary {
    pub pulse_id: u32,
    pub fired_tick: u32,
    pub arc_length_u: f64,
    pub peak_altitude_u: f64,
    pub bounce_count: usize,
    pub refracted_sample_count: usize,
    pub outcome: String,
    pub end_position: Vec3,
}

pub fn summarize_pulse_trace(trace: &PulseTrace) -> ShotBallisticSummary {
    let mut arc_length_u = 0.0_f64;
    let mut peak_altitude_u = f64::NEG_INFINITY;
    let mut refracted_sample_count = 0usize;

    for pt in &trace.points {
        peak_altitude_u = peak_altitude_u.max(pt.position.y);
        if pt.inside_refracting_field.is_some() {
            refracted_sample_count += 1;
        }
    }
    for w in trace.points.windows(2) {
        arc_length_u += w[0].position.distance(w[1].position);
    }
    if !peak_altitude_u.is_finite() {
        peak_altitude_u = trace.origin.y;
    }

    let outcome = match &trace.stop_reason {
        Some(PulseStopReason::ActivatedTarget(t)) => format!("Activated:{t}"),
        Some(PulseStopReason::RejectedTarget { target_id, reason }) => {
            format!("Rejected:{target_id} ({reason})")
        }
        Some(PulseStopReason::OccludedObstacle(o)) => format!("OccludedObstacle:{o}"),
        Some(PulseStopReason::OccludedPlatform(p)) => format!("OccludedPlatform:{p}"),
        Some(PulseStopReason::OccludedScreen(s)) => format!("OccludedScreen:{s}"),
        Some(PulseStopReason::OutOfBounds) => "OutOfBounds".into(),
        Some(PulseStopReason::MaxBouncesExceeded) => "MaxBounces".into(),
        Some(PulseStopReason::ExpiredTicks) => "Expired".into(),
        None => "InFlight".into(),
    };

    ShotBallisticSummary {
        pulse_id: trace.pulse_id,
        fired_tick: trace.fired_tick,
        arc_length_u,
        peak_altitude_u,
        bounce_count: trace.bounces.len(),
        refracted_sample_count,
        outcome,
        end_position: trace.points.last().map(|p| p.position).unwrap_or(trace.origin),
    }
}
