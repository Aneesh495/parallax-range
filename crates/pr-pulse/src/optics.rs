use crate::config::PulsePhysicsConfig;
use pr_math::{
    DT_T, Quat, Segment, SweepHit, Vec3, Xorshift64, swept_sphere_aabb, swept_sphere_moving_sphere,
    swept_sphere_obb, value_noise_3d,
};
use pr_world::{LevelManifest, TargetClass, TargetEntity};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Cause of pulse termination.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PulseStopReason {
    ActivatedTarget(String),
    RejectedTarget { target_id: String, reason: String },
    OccludedObstacle(String),
    OccludedPlatform(String),
    OccludedScreen(String),
    OutOfBounds,
    MaxBouncesExceeded,
    ExpiredTicks,
}

/// Recorded bounce event off a SurveyReflector or reflective plate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseBounceEvent {
    pub tick: u32,
    pub substep: u32,
    pub target_id: String,
    pub point: Vec3,
    pub normal: Vec3,
    pub incoming_dir: Vec3,
    pub outgoing_dir: Vec3,
}

/// Recorded occlusion or obstacle impact event.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OcclusionEvent {
    pub tick: u32,
    pub substep: u32,
    pub occluder_id: String,
    pub kind: String,
    pub point: Vec3,
    pub normal: Vec3,
}

/// Sampled point along a pulse trajectory for per-pulse replay overlay and verification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseTrajectoryPoint {
    pub tick_f: f64,
    pub position: Vec3,
    pub velocity: Vec3,
    pub inside_refracting_field: Option<String>,
}

/// Complete replay record for a single fired or delayed-emitted pulse.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseTrace {
    pub pulse_id: u32,
    pub fired_tick: u32,
    pub origin: Vec3,
    pub initial_velocity: Vec3,
    pub zero_elevation_mrad: f64,
    pub focal_distance_u: f64,
    pub is_delayed_emission: bool,
    pub points: Vec<PulseTrajectoryPoint>,
    pub bounces: Vec<PulseBounceEvent>,
    pub occlusions: Vec<OcclusionEvent>,
    pub hit_targets: Vec<String>,
    pub stop_reason: Option<PulseStopReason>,
}

/// In-flight pulse projectile state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActivePulse {
    pub id: u32,
    pub position: Vec3,
    pub velocity: Vec3,
    pub age_ticks: u32,
    pub bounces: u32,
    pub gravity_scale: f64,
    pub last_reflector_id: Option<String>,
    pub trace_index: usize,
}

/// Evaluates the fictional crosswind acceleration at `(pos, tick_f)`.
pub fn evaluate_wind_at(level: &LevelManifest, pos: Vec3, tick_f: f64) -> Vec3 {
    let w = &level.weather;
    let period = w.gust_period_ticks.max(1) as f64;
    let gust_phase = std::f64::consts::TAU * (tick_f / period);
    let gust = w.gust_amplitude * gust_phase.sin();
    let turb = if w.spatial_turbulence > 1e-6 {
        let nx = value_noise_3d(pos.x * 0.08, pos.y * 0.08, pos.z * 0.08 + tick_f * 0.01, 0xA11CE) - 0.5;
        let nz = value_noise_3d(pos.x * 0.08 + 13.7, pos.y * 0.08, pos.z * 0.08 + tick_f * 0.01, 0xB0B) - 0.5;
        Vec3::new(nx, 0.0, nz) * (2.0 * w.spatial_turbulence)
    } else {
        Vec3::ZERO
    };
    w.base_wind + gust + turb
}

/// Evaluates scripted offset & rotation for a target at `tick_f`.
pub fn target_scripted_pose(
    level: &LevelManifest,
    target: &TargetEntity,
    tick_f: f64,
    gate_start_ticks: &HashMap<String, u32>,
) -> (Vec3, Quat) {
    let Some(route_id) = &target.scripted_route_id else {
        return (Vec3::ZERO, Quat::IDENTITY);
    };
    let Some(route) = level.scripted_routes.iter().find(|r| &r.id == route_id) else {
        return (Vec3::ZERO, Quat::IDENTITY);
    };
    let elapsed = gate_start_ticks
        .get(&route.trigger_source_id)
        .map(|start| (tick_f - *start as f64).max(0.0));
    route.evaluate(elapsed)
}

/// Closest candidate collision along one substep segment.
#[derive(Debug, Clone)]
pub enum SubstepHitKind {
    Obstacle(String),
    Platform(String),
    Screen(String),
    Target(String),
}

#[derive(Debug, Clone)]
pub struct SubstepHit {
    pub kind: SubstepHitKind,
    pub sweep: SweepHit,
}

/// Advances an active pulse through one full simulation tick using `cfg.substeps_per_tick`
/// continuous swept collision checks, ordered strictly by earliest contact `t`.
#[allow(clippy::too_many_arguments)]
pub fn step_pulse_one_tick(
    pulse: &mut ActivePulse,
    trace: &mut PulseTrace,
    level: &LevelManifest,
    cfg: &PulsePhysicsConfig,
    current_tick: u32,
    screen_states: &HashMap<String, bool>,
    field_states: &HashMap<String, bool>,
    gate_start_ticks: &HashMap<String, u32>,
    activated_targets: &HashSetSnapshot,
    extended_window_assist: bool,
) -> Vec<PulseHitOutcome> {
    let mut outcomes = Vec::new();
    let substeps = cfg.substeps_per_tick.max(1);
    let sub_dt = DT_T / substeps as f64;

    for s in 0..substeps {
        let tick_f0 = current_tick as f64 + (s as f64 / substeps as f64);
        let tick_f1 = current_tick as f64 + ((s + 1) as f64 / substeps as f64);

        // Compute deterministic forces: fictional gravity + crosswind + refracting field deflection.
        let mut accel = Vec3::new(0.0, -cfg.pulse_gravity_u_per_t2 * pulse.gravity_scale, 0.0);
        accel += evaluate_wind_at(level, pulse.position, tick_f0);

        let mut active_field_id = None;
        let mut index_drag = 1.0_f64;
        for field in &level.refracting_fields {
            let active = field_states.get(&field.id).copied().unwrap_or(field.initially_active);
            if active && field.bounds.contains_point(pulse.position) {
                accel += field.deflection_accel * field.refractive_index_i;
                index_drag = 1.0 / field.refractive_index_i.max(0.5);
                active_field_id = Some(field.id.clone());
            }
        }

        let next_vel = pulse.velocity + accel * sub_dt;
        let step_vel = (pulse.velocity + next_vel) * 0.5 * index_drag;
        let next_pos = pulse.position + step_vel * sub_dt;
        let seg = Segment::new(pulse.position, next_pos);

        // Find strictly closest swept collision across obstacles, platforms, screens, and targets.
        let mut best: Option<SubstepHit> = None;
        let mut update_best = |cand: SubstepHit| {
            let take = match &best {
                None => true,
                Some(prev) => cand.sweep.t < prev.sweep.t,
            };
            if take {
                best = Some(cand);
            }
        };

        for obs in &level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            if let Some(hit) = swept_sphere_aabb(seg, cfg.pulse_radius_u, obs.bounds) {
                update_best(SubstepHit {
                    kind: SubstepHitKind::Obstacle(obs.id.clone()),
                    sweep: hit,
                });
            }
        }

        for plat in &level.platforms {
            if let Some(hit) = swept_sphere_aabb(seg, cfg.pulse_radius_u, plat.bounds) {
                update_best(SubstepHit {
                    kind: SubstepHitKind::Platform(plat.id.clone()),
                    sweep: hit,
                });
            }
        }

        for scr in &level.screens {
            let active = screen_states.get(&scr.id).copied().unwrap_or(scr.initially_active);
            if active {
                if let Some(hit) = swept_sphere_obb(seg, cfg.pulse_radius_u, scr.obb) {
                    update_best(SubstepHit {
                        kind: SubstepHitKind::Screen(scr.id.clone()),
                        sweep: hit,
                    });
                }
            }
        }

        for target in &level.targets {
            if pulse.last_reflector_id.as_deref() == Some(target.id.as_str()) {
                continue;
            }
            // Optional collectibles that are already collected do not occlude subsequent shots.
            if target.class == TargetClass::OptionalCollectible
                && activated_targets.contains(&target.id)
            {
                continue;
            }
            let (s_off0, s_rot0) = target_scripted_pose(level, target, tick_f0, gate_start_ticks);
            let (s_off1, s_rot1) = target_scripted_pose(level, target, tick_f1, gate_start_ticks);
            let sweep_opt = match target.shape {
                pr_world::TargetShape::Sphere { radius } => {
                    let (p0, _) = target.world_pose(tick_f0, s_off0, s_rot0);
                    let (p1, _) = target.world_pose(tick_f1, s_off1, s_rot1);
                    swept_sphere_moving_sphere(seg, cfg.pulse_radius_u, p0, p1, radius)
                }
                pr_world::TargetShape::PlateObb { .. } => {
                    let mid_t = 0.5 * (tick_f0 + tick_f1);
                    let (s_off_m, s_rot_m) = (s_off0.lerp(s_off1, 0.5), s_rot0.slerp(s_rot1, 0.5));
                    let obb = target
                        .world_obb(mid_t, s_off_m, s_rot_m)
                        .expect("plate shape yields OBB");
                    swept_sphere_obb(seg, cfg.pulse_radius_u, obb)
                }
            };
            if let Some(hit) = sweep_opt {
                update_best(SubstepHit {
                    kind: SubstepHitKind::Target(target.id.clone()),
                    sweep: hit,
                });
            }
        }

        if let Some(hit) = best {
            match hit.kind {
                SubstepHitKind::Obstacle(id) => {
                    trace.occlusions.push(OcclusionEvent {
                        tick: current_tick,
                        substep: s,
                        occluder_id: id.clone(),
                        kind: "Obstacle".into(),
                        point: hit.sweep.point,
                        normal: hit.sweep.normal,
                    });
                    trace.points.push(PulseTrajectoryPoint {
                        tick_f: tick_f0 + hit.sweep.t / substeps as f64,
                        position: hit.sweep.point,
                        velocity: next_vel,
                        inside_refracting_field: active_field_id,
                    });
                    trace.stop_reason = Some(PulseStopReason::OccludedObstacle(id));
                    return outcomes;
                }
                SubstepHitKind::Platform(id) => {
                    trace.occlusions.push(OcclusionEvent {
                        tick: current_tick,
                        substep: s,
                        occluder_id: id.clone(),
                        kind: "Platform".into(),
                        point: hit.sweep.point,
                        normal: hit.sweep.normal,
                    });
                    trace.points.push(PulseTrajectoryPoint {
                        tick_f: tick_f0 + hit.sweep.t / substeps as f64,
                        position: hit.sweep.point,
                        velocity: next_vel,
                        inside_refracting_field: active_field_id,
                    });
                    trace.stop_reason = Some(PulseStopReason::OccludedPlatform(id));
                    return outcomes;
                }
                SubstepHitKind::Screen(id) => {
                    trace.occlusions.push(OcclusionEvent {
                        tick: current_tick,
                        substep: s,
                        occluder_id: id.clone(),
                        kind: "ProtectiveScreen".into(),
                        point: hit.sweep.point,
                        normal: hit.sweep.normal,
                    });
                    trace.points.push(PulseTrajectoryPoint {
                        tick_f: tick_f0 + hit.sweep.t / substeps as f64,
                        position: hit.sweep.point,
                        velocity: next_vel,
                        inside_refracting_field: active_field_id,
                    });
                    trace.stop_reason = Some(PulseStopReason::OccludedScreen(id));
                    return outcomes;
                }
                SubstepHitKind::Target(tid) => {
                    let target = level
                        .targets
                        .iter()
                        .find(|t| t.id == tid)
                        .expect("hit target exists");
                    let hit_tick_f = tick_f0 + hit.sweep.t / substeps as f64;
                    if target.class == TargetClass::SurveyReflector {
                        if pulse.bounces >= cfg.max_bounces {
                            trace.stop_reason = Some(PulseStopReason::MaxBouncesExceeded);
                            return outcomes;
                        }
                        let (_, s_rot) = target_scripted_pose(level, target, hit_tick_f, gate_start_ticks);
                        let normal = target.reflector_normal(hit_tick_f, s_rot);
                        // Ensure normal faces incoming pulse.
                        let aligned_n = if next_vel.dot(normal) > 0.0 {
                            -normal
                        } else {
                            normal
                        };
                        let in_dir = next_vel.normalized();
                        let speed = next_vel.length() * target.reflector_gain;
                        let out_dir = in_dir.reflect(aligned_n).normalized();
                        let new_pos = hit.sweep.point + aligned_n * (cfg.pulse_radius_u + 0.04);

                        trace.bounces.push(PulseBounceEvent {
                            tick: current_tick,
                            substep: s,
                            target_id: tid.clone(),
                            point: hit.sweep.point,
                            normal: aligned_n,
                            incoming_dir: in_dir,
                            outgoing_dir: out_dir,
                        });
                        trace.hit_targets.push(tid.clone());
                        trace.points.push(PulseTrajectoryPoint {
                            tick_f: hit_tick_f,
                            position: hit.sweep.point,
                            velocity: out_dir * speed,
                            inside_refracting_field: active_field_id,
                        });

                        pulse.position = new_pos;
                        pulse.velocity = out_dir * speed;
                        pulse.bounces += 1;
                        pulse.last_reflector_id = Some(tid.clone());
                        outcomes.push(PulseHitOutcome::Reflected {
                            target_id: tid,
                            point: hit.sweep.point,
                        });
                        continue;
                    }

                    // Non-reflector target activation checks.
                    if pulse.bounces < target.min_bounces_required {
                        let reason = format!(
                            "requires >= {} reflector bounce(s), got {}",
                            target.min_bounces_required, pulse.bounces
                        );
                        trace.stop_reason = Some(PulseStopReason::RejectedTarget {
                            target_id: tid.clone(),
                            reason: reason.clone(),
                        });
                        outcomes.push(PulseHitOutcome::Rejected {
                            target_id: tid,
                            reason,
                        });
                        return outcomes;
                    }

                    if let Some((gate_id, win_min, win_max)) = &target.required_gate_window {
                        let assist_pad = if extended_window_assist { 12 } else { 0 };
                        match gate_start_ticks.get(gate_id) {
                            None => {
                                let reason = format!("gate '{}' has not been started", gate_id);
                                trace.stop_reason = Some(PulseStopReason::RejectedTarget {
                                    target_id: tid.clone(),
                                    reason: reason.clone(),
                                });
                                outcomes.push(PulseHitOutcome::Rejected {
                                    target_id: tid,
                                    reason,
                                });
                                return outcomes;
                            }
                            Some(start_tick) => {
                                let dt = current_tick.saturating_sub(*start_tick);
                                if dt < *win_min || dt > win_max.saturating_add(assist_pad) {
                                    let reason = format!(
                                        "window missed for gate '{}': dt={} not in [{}..={}]",
                                        gate_id,
                                        dt,
                                        win_min,
                                        win_max.saturating_add(assist_pad)
                                    );
                                    trace.stop_reason = Some(PulseStopReason::RejectedTarget {
                                        target_id: tid.clone(),
                                        reason: reason.clone(),
                                    });
                                    outcomes.push(PulseHitOutcome::Rejected {
                                        target_id: tid,
                                        reason,
                                    });
                                    return outcomes;
                                }
                            }
                        }
                    }

                    trace.hit_targets.push(tid.clone());
                    trace.points.push(PulseTrajectoryPoint {
                        tick_f: hit_tick_f,
                        position: hit.sweep.point,
                        velocity: next_vel,
                        inside_refracting_field: active_field_id,
                    });
                    trace.stop_reason = Some(PulseStopReason::ActivatedTarget(tid.clone()));
                    outcomes.push(PulseHitOutcome::Activated {
                        target_id: tid,
                        point: hit.sweep.point,
                    });
                    return outcomes;
                }
            }
        }

        pulse.position = next_pos;
        pulse.velocity = next_vel;
        pulse.last_reflector_id = None;

        if !level.world_bounds.contains_point(pulse.position) {
            trace.points.push(PulseTrajectoryPoint {
                tick_f: tick_f1,
                position: pulse.position,
                velocity: pulse.velocity,
                inside_refracting_field: active_field_id,
            });
            trace.stop_reason = Some(PulseStopReason::OutOfBounds);
            return outcomes;
        }
    }

    trace.points.push(PulseTrajectoryPoint {
        tick_f: (current_tick + 1) as f64,
        position: pulse.position,
        velocity: pulse.velocity,
        inside_refracting_field: None,
    });
    pulse.age_ticks += 1;
    if pulse.age_ticks >= cfg.max_pulse_ticks {
        trace.stop_reason = Some(PulseStopReason::ExpiredTicks);
    }
    let _ = Xorshift64::new(current_tick as u64); // Keeps rng import referenced cleanly if needed.
    outcomes
}

/// Snapshot helper avoiding `std::collections::HashSet` import churn in optics signature.
pub struct HashSetSnapshot<'a>(pub &'a std::collections::HashSet<String>);

impl<'a> HashSetSnapshot<'a> {
    pub fn contains(&self, k: &str) -> bool {
        self.0.contains(k)
    }
}

/// Event emitted during substep integration.
#[derive(Debug, Clone, PartialEq)]
pub enum PulseHitOutcome {
    Reflected { target_id: String, point: Vec3 },
    Activated { target_id: String, point: Vec3 },
    Rejected { target_id: String, reason: String },
}
