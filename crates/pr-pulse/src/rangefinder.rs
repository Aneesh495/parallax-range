use crate::sim::SimulationWorld;
use crate::sway::compute_aim_ray;
use pr_math::{Segment, estimate_scope_zeroing, swept_sphere_aabb, swept_sphere_moving_sphere, swept_sphere_obb};
use pr_world::TargetShape;
use serde::{Deserialize, Serialize};

/// Live scope rangefinder reading returned to HUD and server API.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RangefinderReading {
    pub hit_kind: String,
    pub hit_id: Option<String>,
    pub distance_u: f64,
    pub suggested_zero_mrad: f64,
    pub estimated_wind_drift_u: f64,
    pub suggested_dof_focal_u: f64,
    pub occluded_by_screen: bool,
}

/// Casts an optical laser-rangefinder ray along the current scope reticle and computes
/// recommended zeroing `mrad`, wind drift estimate, and focal distance `U`.
pub fn sample_scope_rangefinder(world: &SimulationWorld) -> RangefinderReading {
    let eye = world.player.eye_position(world.config.player_eye_height_u);
    let ray = compute_aim_ray(
        eye,
        world.player.yaw_rad,
        world.player.pitch_rad,
        &world.sway,
        &world.settings,
        &world.config,
    );
    let max_range = 180.0_f64;
    let seg = Segment::new(ray.origin, ray.at(max_range));
    let mut best_t = 1.0_f64;
    let mut hit_kind = "Sky".to_string();
    let mut hit_id: Option<String> = None;
    let mut occluded_by_screen = false;

    for obs in &world.level.obstacles {
        if obs.decorative_skyline {
            continue;
        }
        if let Some(hit) = swept_sphere_aabb(seg, 0.02, obs.bounds) {
            if hit.t < best_t {
                best_t = hit.t;
                hit_kind = "Obstacle".into();
                hit_id = Some(obs.id.clone());
            }
        }
    }

    for scr in &world.level.screens {
        let active = world.screen_states.get(&scr.id).copied().unwrap_or(scr.initially_active);
        if active {
            if let Some(hit) = swept_sphere_obb(seg, 0.02, scr.obb) {
                if hit.t < best_t {
                    best_t = hit.t;
                    hit_kind = "ProtectiveScreen".into();
                    hit_id = Some(scr.id.clone());
                    occluded_by_screen = true;
                }
            }
        }
    }

    for t in &world.level.targets {
        let (s_off, s_rot) = crate::optics::target_scripted_pose(
            &world.level,
            t,
            world.tick as f64,
            &world.gate_start_ticks,
        );
        let hit_opt = match t.shape {
            TargetShape::Sphere { radius } => {
                let (pos, _) = t.world_pose(world.tick as f64, s_off, s_rot);
                swept_sphere_moving_sphere(seg, 0.02, pos, pos, radius)
            }
            TargetShape::PlateObb { .. } => {
                let obb = t.world_obb(world.tick as f64, s_off, s_rot).unwrap();
                swept_sphere_obb(seg, 0.02, obb)
            }
        };
        if let Some(hit) = hit_opt {
            if hit.t < best_t {
                best_t = hit.t;
                hit_kind = format!("{:?}", t.class);
                hit_id = Some(t.id.clone());
                occluded_by_screen = false;
            }
        }
    }

    let dist = (best_t * max_range).max(1.0);
    let lateral_wind = world.level.weather.base_wind.x;
    let sol = estimate_scope_zeroing(
        dist,
        world.config.pulse_speed_u_per_t,
        world.config.pulse_gravity_u_per_t2,
        lateral_wind,
    );

    RangefinderReading {
        hit_kind,
        hit_id,
        distance_u: dist,
        suggested_zero_mrad: sol.recommended_zero_mrad,
        estimated_wind_drift_u: sol.wind_drift_u,
        suggested_dof_focal_u: dist,
        occluded_by_screen,
    }
}
