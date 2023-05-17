use crate::optics::target_scripted_pose;
use crate::sim::SimulationWorld;
use pr_math::{DT_T, Vec3, solve_ballistic_launch, yaw_pitch_from_direction};
use pr_world::TargetEntity;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MovingInterceptSolution {
    pub target_id: String,
    pub intercept_tick: f64,
    pub intercept_point: Vec3,
    pub yaw_rad: f64,
    pub pitch_rad: f64,
    pub residual_error_u: f64,
}

/// Solves an intercept `(yaw_rad, pitch_rad)` for a moving target (`PeriodicTrack` + `ScriptedRoute`)
/// using fixed-point flight-time iteration paired with analytical ballistic launch under base wind.
pub fn solve_moving_target_intercept(
    world: &SimulationWorld,
    target: &TargetEntity,
    max_iters: usize,
) -> Option<MovingInterceptSolution> {
    let eye = world.player.eye_position(world.config.player_eye_height_u);
    let accel = Vec3::new(0.0, -world.config.pulse_gravity_u_per_t2, 0.0) + world.level.weather.base_wind;
    let speed = world.config.pulse_speed_u_per_t;

    let mut est_flight_t = 0.25_f64;
    let mut best_pos = target.base_position;
    let mut best_yaw = 0.0;
    let mut best_pitch = 0.0;

    for _ in 0..max_iters.max(4) {
        let future_tick = world.tick as f64 + est_flight_t / DT_T;
        let (s_off, s_rot) = target_scripted_pose(
            &world.level,
            target,
            future_tick,
            &world.gate_start_ticks,
        );
        let (p, _) = target.world_pose(future_tick, s_off, s_rot);
        let muzzle_guess = eye + (p - eye).normalized() * 0.45;
        let sol = solve_ballistic_launch(muzzle_guess, p, speed, accel)?;
        est_flight_t = sol.flight_time_t;
        best_pos = p;
        let (y, pt) = yaw_pitch_from_direction(sol.launch_velocity.normalized());
        best_yaw = y - world.sway.current_offset_rad.x;
        best_pitch = pt - world.sway.current_offset_rad.y - world.settings.zero_elevation_mrad * 0.001;
    }

    let mut probe = world.clone();
    probe.player.yaw_rad = best_yaw;
    probe.player.pitch_rad = best_pitch;
    let trace = probe.preview_sightline(((est_flight_t / DT_T).ceil() as u32 + 12).min(180));
    let min_dist = trace
        .points
        .iter()
        .map(|pt| pt.position.distance(best_pos))
        .fold(f64::INFINITY, f64::min);

    Some(MovingInterceptSolution {
        target_id: target.id.clone(),
        intercept_tick: world.tick as f64 + est_flight_t / DT_T,
        intercept_point: best_pos,
        yaw_rad: best_yaw,
        pitch_rad: best_pitch,
        residual_error_u: min_dist,
    })
}
