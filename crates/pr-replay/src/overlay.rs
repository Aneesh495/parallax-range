use pr_math::Vec3;
use pr_pulse::{PulseStopReason, PulseTrace};
use serde::{Deserialize, Serialize};

/// Overlay view of one pulse trajectory for 3D UI arc drawing and native frame rendering.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseOverlayFrame {
    pub pulse_id: u32,
    pub fired_tick: u32,
    pub is_delayed_emission: bool,
    pub polyline_world: Vec<Vec3>,
    pub bounce_points: Vec<Vec3>,
    pub occlusion_points: Vec<Vec3>,
    pub hit_targets: Vec<String>,
    pub outcome_label: String,
}

pub fn extract_pulse_overlays(traces: &[PulseTrace]) -> Vec<PulseOverlayFrame> {
    traces
        .iter()
        .map(|tr| {
            let outcome_label = match &tr.stop_reason {
                Some(PulseStopReason::ActivatedTarget(t)) => format!("HIT {t}"),
                Some(PulseStopReason::RejectedTarget { target_id, reason }) => {
                    format!("REJECT {target_id}: {reason}")
                }
                Some(PulseStopReason::OccludedObstacle(o)) => format!("BLOCKED {o}"),
                Some(PulseStopReason::OccludedPlatform(p)) => format!("DECK {p}"),
                Some(PulseStopReason::OccludedScreen(s)) => format!("SCREEN {s}"),
                Some(PulseStopReason::OutOfBounds) => "OUT OF BOUNDS".into(),
                Some(PulseStopReason::MaxBouncesExceeded) => "MAX BOUNCES".into(),
                Some(PulseStopReason::ExpiredTicks) => "EXPIRED".into(),
                None => "IN FLIGHT".into(),
            };
            PulseOverlayFrame {
                pulse_id: tr.pulse_id,
                fired_tick: tr.fired_tick,
                is_delayed_emission: tr.is_delayed_emission,
                polyline_world: tr.points.iter().map(|p| p.position).collect(),
                bounce_points: tr.bounces.iter().map(|b| b.point).collect(),
                occlusion_points: tr.occlusions.iter().map(|o| o.point).collect(),
                hit_targets: tr.hit_targets.clone(),
                outcome_label,
            }
        })
        .collect()
}
