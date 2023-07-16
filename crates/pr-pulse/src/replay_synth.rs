use crate::config::PlayerInputFrame;
use crate::sim::SimulationWorld;
use pr_math::{Vec3, yaw_pitch_from_direction};
use serde::{Deserialize, Serialize};

/// Converged inverse aiming solution yielding direct or bounced activation of `desired_target_id`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InverseAimSolution {
    pub desired_target_id: String,
    pub yaw_rad: f64,
    pub pitch_rad: f64,
    pub hold_breath: bool,
    pub hit_achieved: bool,
    pub min_miss_distance_u: f64,
    pub evaluations_used: usize,
    pub ticks_to_impact: Option<u32>,
}

fn evaluate_candidate_aim(
    base_world: &SimulationWorld,
    yaw_rad: f64,
    pitch_rad: f64,
    desired_target_id: &str,
    hold_breath: bool,
    max_sim_ticks: u32,
) -> (bool, f64, Option<u32>) {
    let mut probe = base_world.clone();
    while probe.player.fire_cooldown_ticks > 0 {
        probe.step_tick(&PlayerInputFrame {
            tick: probe.tick,
            hold_breath,
            ..Default::default()
        });
    }

    let fire = PlayerInputFrame {
        tick: probe.tick,
        hold_breath,
        fire_pulse: true,
        absolute_yaw: Some(yaw_rad),
        absolute_pitch: Some(pitch_rad),
        ..Default::default()
    };
    let traces_before = probe.pulse_traces.len();
    probe.step_tick(&fire);

    for t in 0..max_sim_ticks {
        if probe.activated_targets.contains(desired_target_id) {
            return (true, 0.0, Some(t));
        }
        probe.step_tick(&PlayerInputFrame {
            tick: probe.tick,
            hold_breath,
            ..Default::default()
        });
        if probe.activated_targets.contains(desired_target_id) {
            return (true, 0.0, Some(t + 1));
        }
        if probe.active_pulses.is_empty() && probe.pending_delayed.is_empty() {
            break;
        }
    }

    let target_pos = probe
        .level
        .targets
        .iter()
        .find(|t| t.id == desired_target_id)
        .map(|t| t.base_position)
        .unwrap_or(Vec3::ZERO);

    let mut min_d = f64::INFINITY;
    for tr in &probe.pulse_traces[traces_before..] {
        for pt in &tr.points {
            let d = pt.position.distance(target_pos);
            if d < min_d {
                min_d = d;
            }
        }
    }
    (false, min_d, None)
}

/// Refines `(yaw_rad, pitch_rad)` over real `SimulationWorld` physics using multi-scale pattern search
/// toward activating `desired_target_id` (optionally aiming initially via an intermediate reflector anchor).
pub fn solve_refined_shot_for_target(
    world: &SimulationWorld,
    desired_target_id: &str,
    initial_aim_point: Vec3,
    hold_breath: bool,
    max_flight_ticks: u32,
) -> InverseAimSolution {
    let eye = world.player.eye_position(world.config.player_eye_height_u);
    let (mut best_yaw, mut best_pitch) = yaw_pitch_from_direction((initial_aim_point - eye).normalized());
    best_yaw -= world.sway.current_offset_rad.x;
    best_pitch -= world.sway.current_offset_rad.y + world.settings.zero_elevation_mrad * 0.001;

    let mut evals = 0usize;
    let (mut hit, mut best_err, mut impact_t) = evaluate_candidate_aim(
        world,
        best_yaw,
        best_pitch,
        desired_target_id,
        hold_breath,
        max_flight_ticks,
    );
    evals += 1;

    if hit {
        return InverseAimSolution {
            desired_target_id: desired_target_id.into(),
            yaw_rad: best_yaw,
            pitch_rad: best_pitch,
            hold_breath,
            hit_achieved: true,
            min_miss_distance_u: 0.0,
            evaluations_used: evals,
            ticks_to_impact: impact_t,
        };
    }

    // Coarse-to-fine coordinate pattern search handling wind shear, gravity drop, and lens curvature.
    let mut step_rad = 0.045_f64;
    for _round in 0..8 {
        let mut improved = false;
        let candidates = [
            (best_yaw + step_rad, best_pitch),
            (best_yaw - step_rad, best_pitch),
            (best_yaw, best_pitch + step_rad),
            (best_yaw, best_pitch - step_rad),
            (best_yaw + step_rad, best_pitch + step_rad),
            (best_yaw - step_rad, best_pitch + step_rad),
            (best_yaw + step_rad, best_pitch - step_rad),
            (best_yaw - step_rad, best_pitch - step_rad),
        ];

        for (cy, cp) in candidates {
            let clamped_p = cp.clamp(-1.42, 1.42);
            let (ok, err, t_hit) = evaluate_candidate_aim(
                world,
                cy,
                clamped_p,
                desired_target_id,
                hold_breath,
                max_flight_ticks,
            );
            evals += 1;
            if ok || err < best_err {
                best_yaw = cy;
                best_pitch = clamped_p;
                best_err = err;
                hit = ok;
                impact_t = t_hit;
                improved = true;
                if ok {
                    return InverseAimSolution {
                        desired_target_id: desired_target_id.into(),
                        yaw_rad: best_yaw,
                        pitch_rad: best_pitch,
                        hold_breath,
                        hit_achieved: true,
                        min_miss_distance_u: 0.0,
                        evaluations_used: evals,
                        ticks_to_impact: impact_t,
                    };
                }
            }
        }
        if !improved {
            step_rad *= 0.45;
        }
    }

    InverseAimSolution {
        desired_target_id: desired_target_id.into(),
        yaw_rad: best_yaw,
        pitch_rad: best_pitch,
        hold_breath,
        hit_achieved: hit,
        min_miss_distance_u: best_err,
        evaluations_used: evals,
        ticks_to_impact: impact_t,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PulsePhysicsConfig, ScopeSettings};
    use pr_math::{Aabb, CameraTimeline, Quat};
    use pr_world::*;

    #[test]
    fn pattern_solver_compensates_strong_crosswind_and_lens_curvature() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "synth_solver".into(),
            title: "Solver".into(),
            subtitle: "Solver".into(),
            is_campaign: false,
            theme: SkylineTheme::GlassRefractor,
            difficulty: DifficultyDrivers {
                chapter: 4,
                index_in_chapter: 1,
                nominal_range_u: 58.0,
                crosswind_magnitude: 9.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![
                CoverageLabel::WindDriftCompensation,
                CoverageLabel::RefractingFieldBend,
            ],
            weather: WeatherProfile {
                base_wind: Vec3::new(9.0, 0.0, 0.0),
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 150,
                spatial_turbulence: 0.0,
                mist_density: 0.005,
                fog_color_rgb: [0.5, 0.6, 0.7],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.6, 0.7, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 4.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-80.0), Vec3::splat(80.0)),
            platforms: vec![PlatformBlock {
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-8.0, -1.5, -8.0), Vec3::new(8.0, 0.0, 8.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![RefractingField {
                id: "lens".into(),
                bounds: Aabb::new(Vec3::new(-14.0, -4.0, -44.0), Vec3::new(14.0, 12.0, -14.0)),
                initially_active: true,
                refractive_index_i: 1.35,
                deflection_accel: Vec3::new(-6.0, 0.0, 0.0),
                color_rgb: [0.3, 0.8, 0.95],
            }],
            targets: vec![TargetEntity {
                id: "target_s".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 2.2, -52.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 0.85 },
                periodic_track: Default::default(),
                scripted_route_id: None,
                starts_gate_id: None,
                required_gate_window: None,
                toggles_screen_ids: vec![],
                toggles_field_ids: vec![],
                optional: false,
                min_bounces_required: 0,
                reflector_gain: 1.0,
                delayed_emitter: None,
                pinned_geometry: PinnedTargetGeometry {
                    anchor_local: Vec3::ZERO,
                    wireframe_half_extents: Vec3::splat(0.9),
                    callout_label: "T".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.9, 0.8],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o".into(),
                    label: "o".into(),
                    required_target_ids: vec!["target_s".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let world = SimulationWorld::new(
            level,
            PulsePhysicsConfig::default(),
            ScopeSettings::default(),
        )
        .expect("init sim");

        let sol = solve_refined_shot_for_target(
            &world,
            "target_s",
            Vec3::new(0.0, 2.2, -52.0),
            true,
            120,
        );
        assert!(sol.hit_achieved, "solver failed with err={}", sol.min_miss_distance_u);
        assert!(sol.ticks_to_impact.is_some());
    }
}
