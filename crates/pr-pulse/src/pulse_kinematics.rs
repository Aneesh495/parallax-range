use crate::optics::PulseTrace;
use pr_math::Vec3;
use serde::{Deserialize, Serialize};

/// Decomposed leg between consecutive reflection events along a recorded pulse trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseSegmentLeg {
    pub leg_index: usize,
    pub start_tick_f: f64,
    pub end_tick_f: f64,
    pub duration_ticks: f64,
    pub chord_length_u: f64,
    pub arc_length_u: f64,
    pub lateral_drift_u: f64,
    pub vertical_sag_u: f64,
    pub mean_speed_u_per_t: f64,
}

/// Complete segmental kinematic breakdown of one pulse from launch to termination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseChainBreakdown {
    pub pulse_id: u32,
    pub leg_count: usize,
    pub bounce_count: usize,
    pub total_arc_length_u: f64,
    pub total_duration_ticks: f64,
    pub refracted_leg_count: usize,
    pub legs: Vec<PulseSegmentLeg>,
}

/// Splits a `PulseTrace` across reflection points into ballistic arc legs and quantifies
/// gravitational sag, wind/lens lateral curvature, and effective flight duration per hop.
pub fn analyze_pulse_chain(trace: &PulseTrace) -> PulseChainBreakdown {
    let mut split_ticks: Vec<f64> = vec![trace.fired_tick as f64];
    for b in &trace.bounces {
        split_ticks.push(b.tick as f64 + (b.substep as f64 / 8.0));
    }
    let last_tick = trace
        .points
        .last()
        .map(|p| p.tick_f)
        .unwrap_or(trace.fired_tick as f64);
    split_ticks.push(last_tick + 1e-4);

    let mut legs = Vec::new();
    let mut total_arc = 0.0_f64;
    let mut refracted_legs = 0usize;

    for (leg_idx, win) in split_ticks.windows(2).enumerate() {
        let t0 = win[0];
        let t1 = win[1];
        let seg_pts: Vec<_> = trace
            .points
            .iter()
            .filter(|p| p.tick_f >= t0 - 1e-6 && p.tick_f <= t1 + 1e-6)
            .collect();
        if seg_pts.len() < 2 {
            continue;
        }

        let start = seg_pts.first().unwrap();
        let end = seg_pts.last().unwrap();
        let chord = end.position - start.position;
        let chord_len = chord.length();

        let mut arc = 0.0_f64;
        let mut max_sag = 0.0_f64;
        let mut max_lat = 0.0_f64;
        let mut saw_refraction = false;
        let chord_dir = if chord_len > 1e-6 {
            chord / chord_len
        } else {
            Vec3::new(0.0, 0.0, -1.0)
        };

        for pair in seg_pts.windows(2) {
            arc += pair[0].position.distance(pair[1].position);
        }
        for pt in &seg_pts {
            if pt.inside_refracting_field.is_some() {
                saw_refraction = true;
            }
            let along = (pt.position - start.position).dot(chord_dir);
            let on_line = start.position + chord_dir * along;
            let residual = pt.position - on_line;
            max_sag = max_sag.max(residual.y.abs());
            max_lat = max_lat.max((residual.x * residual.x + residual.z * residual.z).sqrt());
        }

        if saw_refraction {
            refracted_legs += 1;
        }
        total_arc += arc;
        let dur_ticks = (end.tick_f - start.tick_f).max(0.01);
        let speed = arc / (dur_ticks / 60.0);

        legs.push(PulseSegmentLeg {
            leg_index: leg_idx,
            start_tick_f: start.tick_f,
            end_tick_f: end.tick_f,
            duration_ticks: dur_ticks,
            chord_length_u: chord_len,
            arc_length_u: arc,
            lateral_drift_u: max_lat,
            vertical_sag_u: max_sag,
            mean_speed_u_per_t: speed,
        });
    }

    let total_duration = last_tick - trace.fired_tick as f64;
    PulseChainBreakdown {
        pulse_id: trace.pulse_id,
        leg_count: legs.len(),
        bounce_count: trace.bounces.len(),
        total_arc_length_u: total_arc,
        total_duration_ticks: total_duration.max(0.0),
        refracted_leg_count: refracted_legs,
        legs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::optics::{PulseBounceEvent, PulseTrajectoryPoint};

    #[test]
    fn pulse_chain_breakdown_splits_hops_around_bounce_ticks() {
        let trace = PulseTrace {
            pulse_id: 1,
            fired_tick: 0,
            origin: Vec3::ZERO,
            initial_velocity: Vec3::new(0.0, 0.0, -110.0),
            zero_elevation_mrad: 0.0,
            focal_distance_u: 30.0,
            is_delayed_emission: false,
            points: vec![
                PulseTrajectoryPoint {
                    tick_f: 0.0,
                    position: Vec3::new(0.0, 0.0, 0.0),
                    velocity: Vec3::new(0.0, 0.0, -110.0),
                    inside_refracting_field: None,
                },
                PulseTrajectoryPoint {
                    tick_f: 5.0,
                    position: Vec3::new(0.0, -0.1, -9.0),
                    velocity: Vec3::new(0.0, 0.0, -110.0),
                    inside_refracting_field: None,
                },
                PulseTrajectoryPoint {
                    tick_f: 10.0,
                    position: Vec3::new(0.0, -0.2, -18.0),
                    velocity: Vec3::new(110.0, 0.0, 0.0),
                    inside_refracting_field: None,
                },
                PulseTrajectoryPoint {
                    tick_f: 15.0,
                    position: Vec3::new(9.0, -0.25, -18.0),
                    velocity: Vec3::new(110.0, 0.0, 0.0),
                    inside_refracting_field: None,
                },
            ],
            bounces: vec![PulseBounceEvent {
                tick: 10,
                substep: 0,
                target_id: "refl_a".into(),
                point: Vec3::new(0.0, -0.2, -18.0),
                normal: Vec3::new(1.0, 0.0, 1.0).normalized(),
                incoming_dir: Vec3::new(0.0, 0.0, -1.0),
                outgoing_dir: Vec3::new(1.0, 0.0, 0.0),
            }],
            occlusions: vec![],
            hit_targets: vec!["sens_a".into()],
            stop_reason: None,
        };

        let breakdown = analyze_pulse_chain(&trace);
        assert_eq!(breakdown.bounce_count, 1);
        assert_eq!(breakdown.leg_count, 2);
        assert!(breakdown.total_arc_length_u > 26.0);
    }
}
