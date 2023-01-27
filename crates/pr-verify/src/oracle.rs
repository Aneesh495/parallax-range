use pr_math::{
    DT_T, Segment, SweepHit, Vec3, direction_from_yaw_pitch, swept_sphere_aabb,
    swept_sphere_moving_sphere, swept_sphere_obb,
};
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld, evaluate_wind_at, target_scripted_pose};
use pr_world::{LevelManifest, TargetClass, TargetShape};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OracleComparisonReport {
    pub case_name: String,
    pub main_endpoint: Vec3,
    pub oracle_endpoint: Vec3,
    pub endpoint_error_u: f64,
    pub main_bounces: usize,
    pub oracle_bounces: usize,
    pub main_hit_target: Option<String>,
    pub oracle_hit_target: Option<String>,
    pub passed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OraclePropertyReport {
    pub cases_checked: usize,
    pub all_passed: bool,
    pub max_endpoint_error_u: f64,
    pub cases: Vec<OracleComparisonReport>,
}

#[derive(Debug, Clone)]
struct OraclePulseOutcome {
    endpoint: Vec3,
    bounces: usize,
    hit_target: Option<String>,
    occluded_by: Option<String>,
}

/// Independent fine-substep RK4 pulse trajectory & occlusion oracle (64 substeps/tick).
fn oracle_trace_pulse(
    level: &LevelManifest,
    cfg: &PulsePhysicsConfig,
    origin: Vec3,
    initial_vel: Vec3,
    start_tick: u32,
    max_ticks: u32,
) -> OraclePulseOutcome {
    let substeps = 64u32;
    let h = DT_T / substeps as f64;
    let mut pos = origin;
    let mut vel = initial_vel;
    let mut bounces = 0usize;
    let mut last_refl: Option<String> = None;
    let empty_gates = HashMap::new();

    let accel_at = |p: Vec3, tf: f64| -> (Vec3, f64) {
        let mut a = Vec3::new(0.0, -cfg.pulse_gravity_u_per_t2, 0.0) + evaluate_wind_at(level, p, tf);
        let mut drag = 1.0;
        for f in &level.refracting_fields {
            if f.initially_active && f.bounds.contains_point(p) {
                a += f.deflection_accel * f.refractive_index_i;
                drag = 1.0 / f.refractive_index_i.max(0.5);
            }
        }
        (a, drag)
    };

    for tick_off in 0..max_ticks {
        let cur_tick = start_tick + tick_off;
        for s in 0..substeps {
            let t0 = cur_tick as f64 + (s as f64 / substeps as f64);
            let t1 = cur_tick as f64 + ((s + 1) as f64 / substeps as f64);
            let tm = 0.5 * (t0 + t1);

            // Classic RK4 velocity + position step.
            let (a1, d1) = accel_at(pos, t0);
            let k1_x = vel * d1;
            let k1_v = a1;

            let p2 = pos + k1_x * (0.5 * h);
            let v2 = vel + k1_v * (0.5 * h);
            let (a2, d2) = accel_at(p2, tm);
            let k2_x = v2 * d2;
            let k2_v = a2;

            let p3 = pos + k2_x * (0.5 * h);
            let v3 = vel + k2_v * (0.5 * h);
            let (a3, d3) = accel_at(p3, tm);
            let k3_x = v3 * d3;
            let k3_v = a3;

            let p4 = pos + k3_x * h;
            let v4 = vel + k3_v * h;
            let (a4, d4) = accel_at(p4, t1);
            let k4_x = v4 * d4;
            let k4_v = a4;

            let next_pos = pos + (k1_x + k2_x * 2.0 + k3_x * 2.0 + k4_x) * (h / 6.0);
            let next_vel = vel + (k1_v + k2_v * 2.0 + k3_v * 2.0 + k4_v) * (h / 6.0);
            let seg = Segment::new(pos, next_pos);

            enum Kind {
                Obs(String),
                Scr(String),
                Tgt(String),
            }
            let mut best: Option<(Kind, SweepHit)> = None;
            let mut consider = |k: Kind, sw: SweepHit| {
                let take = match &best {
                    None => true,
                    Some((_, p)) => sw.t < p.t,
                };
                if take {
                    best = Some((k, sw));
                }
            };

            for obs in &level.obstacles {
                if obs.decorative_skyline {
                    continue;
                }
                if let Some(hit) = swept_sphere_aabb(seg, cfg.pulse_radius_u, obs.bounds) {
                    consider(Kind::Obs(obs.id.clone()), hit);
                }
            }
            for plat in &level.platforms {
                if let Some(hit) = swept_sphere_aabb(seg, cfg.pulse_radius_u, plat.bounds) {
                    consider(Kind::Obs(plat.id.clone()), hit);
                }
            }
            for scr in &level.screens {
                if scr.initially_active {
                    if let Some(hit) = swept_sphere_obb(seg, cfg.pulse_radius_u, scr.obb) {
                        consider(Kind::Scr(scr.id.clone()), hit);
                    }
                }
            }
            for t in &level.targets {
                if last_refl.as_deref() == Some(t.id.as_str()) {
                    continue;
                }
                let (so0, sr0) = target_scripted_pose(level, t, t0, &empty_gates);
                let (so1, sr1) = target_scripted_pose(level, t, t1, &empty_gates);
                let hit_opt = match t.shape {
                    TargetShape::Sphere { radius } => {
                        let (p0, _) = t.world_pose(t0, so0, sr0);
                        let (p1, _) = t.world_pose(t1, so1, sr1);
                        swept_sphere_moving_sphere(seg, cfg.pulse_radius_u, p0, p1, radius)
                    }
                    TargetShape::PlateObb { .. } => {
                        let obb = t
                            .world_obb(0.5 * (t0 + t1), so0.lerp(so1, 0.5), sr0.slerp(sr1, 0.5))
                            .unwrap();
                        swept_sphere_obb(seg, cfg.pulse_radius_u, obb)
                    }
                };
                if let Some(hit) = hit_opt {
                    consider(Kind::Tgt(t.id.clone()), hit);
                }
            }

            if let Some((kind, hit)) = best {
                match kind {
                    Kind::Obs(id) => {
                        return OraclePulseOutcome {
                            endpoint: hit.point,
                            bounces,
                            hit_target: None,
                            occluded_by: Some(id),
                        };
                    }
                    Kind::Scr(id) => {
                        return OraclePulseOutcome {
                            endpoint: hit.point,
                            bounces,
                            hit_target: None,
                            occluded_by: Some(id),
                        };
                    }
                    Kind::Tgt(tid) => {
                        let t = level.targets.iter().find(|x| x.id == tid).unwrap();
                        if t.class == TargetClass::SurveyReflector {
                            let hit_tf = t0 + hit.t / substeps as f64;
                            let n = t.reflector_normal(hit_tf, pr_math::Quat::IDENTITY);
                            let aligned_n = if next_vel.dot(n) > 0.0 { -n } else { n };
                            let speed = next_vel.length() * t.reflector_gain;
                            let out_dir = next_vel.normalized().reflect(aligned_n).normalized();
                            pos = hit.point + aligned_n * (cfg.pulse_radius_u + 0.04);
                            vel = out_dir * speed;
                            bounces += 1;
                            last_refl = Some(tid);
                            continue;
                        }
                        return OraclePulseOutcome {
                            endpoint: hit.point,
                            bounces,
                            hit_target: Some(tid),
                            occluded_by: None,
                        };
                    }
                }
            }

            pos = next_pos;
            vel = next_vel;
            last_refl = None;
            if !level.world_bounds.contains_point(pos) {
                return OraclePulseOutcome {
                    endpoint: pos,
                    bounces,
                    hit_target: None,
                    occluded_by: None,
                };
            }
        }
    }

    OraclePulseOutcome {
        endpoint: pos,
        bounces,
        hit_target: None,
        occluded_by: None,
    }
}

/// Property-tests `pr-pulse` against the independent 64-substep RK4 segment oracle across
/// ballistic arcs, crosswind shear, thin obstacles (`ch03_04`), reflector bounces (`ch04_03`),
/// refracting fields (`ch04_02`), and moving target edges (`ch02_02`).
pub fn run_oracle_property_suite(catalog: &pr_campaign::CampaignCatalog) -> OraclePropertyReport {
    let cfg = PulsePhysicsConfig::default();
    let mut settings = ScopeSettings::default();
    settings.reduced_shake = true;

    let probe_specs = [
        ("ch01_01_direct_arc", "ch01_01", 0.0, 0.08, 0),
        ("ch02_01_crosswind_arc", "ch02_01", -0.05, 0.06, 0),
        ("ch02_02_moving_drone_edge", "ch02_02", -0.02, 0.09, 14),
        ("ch03_04_thin_louver_clip", "ch03_04", 0.0, 0.03, 0),
        ("ch03_04_thin_louver_gap", "ch03_04", 0.08, 0.095, 0),
        ("ch04_01_reflector_bounce", "ch04_01", -0.29, 0.03, 0),
        ("ch04_02_refracting_curve", "ch04_02", -0.17, 0.065, 0),
        ("ch04_03_two_bounce_chain", "ch04_03", -0.31, 0.035, 0),
    ];

    let mut cases = Vec::new();
    let mut max_err = 0.0_f64;

    for (name, lid, yaw, pitch, tick_off) in probe_specs {
        let stage = catalog.find(lid).unwrap();
        let mut world = SimulationWorld::new(stage.level.clone(), cfg.clone(), settings.clone()).unwrap();
        world.tick = tick_off;
        world.player.yaw_rad = yaw;
        world.player.pitch_rad = pitch;
        world.sway.current_offset_rad = pr_math::Vec2::ZERO;

        let trace = world.preview_sightline(120);
        let main_end = trace.points.last().map(|p| p.position).unwrap_or_default();
        let main_target = match &trace.stop_reason {
            Some(pr_pulse::PulseStopReason::ActivatedTarget(t)) => Some(t.clone()),
            _ => None,
        };

        let eye = world.player.eye_position(cfg.player_eye_height_u);
        let dir = direction_from_yaw_pitch(yaw, pitch);
        let origin = eye + dir * 0.45;
        let vel = dir * cfg.pulse_speed_u_per_t;
        let oracle = oracle_trace_pulse(&stage.level, &cfg, origin, vel, tick_off, 120);

        let err = main_end.distance(oracle.endpoint);
        max_err = max_err.max(err);
        let passed = err < 0.35
            && trace.bounces.len() == oracle.bounces
            && main_target == oracle.hit_target;
        let _ = oracle.occluded_by;

        cases.push(OracleComparisonReport {
            case_name: name.into(),
            main_endpoint: main_end,
            oracle_endpoint: oracle.endpoint,
            endpoint_error_u: err,
            main_bounces: trace.bounces.len(),
            oracle_bounces: oracle.bounces,
            main_hit_target: main_target,
            oracle_hit_target: oracle.hit_target,
            passed,
        });
    }

    let all_passed = cases.iter().all(|c| c.passed);
    OraclePropertyReport {
        cases_checked: cases.len(),
        all_passed,
        max_endpoint_error_u: max_err,
        cases,
    }
}
