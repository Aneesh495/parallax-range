use pr_math::{
    CameraKeyframe, CameraTimeline, EasingCurve, Quat, SplitMix64, Vec3, direction_from_yaw_pitch,
    yaw_pitch_from_direction,
};
use pr_pulse::{
    PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, SimulationWorld, target_scripted_pose,
};
use pr_world::*;
use serde::{Deserialize, Serialize};

/// High-level action inside an authored reference solution plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ReferenceAction {
    /// Walk/sprint (and optionally jump across gaps) toward `destination`.
    MoveTo {
        destination: Vec3,
        sprint: bool,
        jump_midway: bool,
    },
    /// Wait `ticks` simulation frames (e.g. for delayed causal pulse or periodic alignment).
    WaitTicks(u32),
    /// Wait until `tick >= target_tick`.
    WaitUntilTick(u32),
    /// Wait until a start-gate has elapsed `offset_ticks`.
    WaitGateElapsed { gate_id: String, offset_ticks: u32 },
    /// Cycle zoom step `steps` times.
    CycleZoom(u8),
    /// Aim at `target_id` (optionally leading by `lead_ticks`) and fire one pulse.
    AimAndFireTarget {
        target_id: String,
        lead_ticks: u32,
        hold_breath: bool,
    },
    /// Aim at explicit world point `point` and fire one pulse.
    AimAndFirePoint {
        point: Vec3,
        hold_breath: bool,
    },
    /// Walk into the level exit beacon once unlocked.
    WalkToExit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReferenceSolutionPlan {
    pub actions: Vec<ReferenceAction>,
    pub field_note: String,
}

#[derive(Debug, Clone)]
pub struct AuthoredStage {
    pub level: LevelManifest,
    pub plan: ReferenceSolutionPlan,
}

pub fn weather_preset(theme: SkylineTheme) -> WeatherProfile {
    match theme {
        SkylineTheme::DawnViaduct => WeatherProfile {
            base_wind: Vec3::ZERO,
            gust_amplitude: Vec3::ZERO,
            gust_period_ticks: 180,
            spatial_turbulence: 0.0,
            mist_density: 0.004,
            fog_color_rgb: [0.68, 0.72, 0.82],
            sky_top_rgb: [0.16, 0.28, 0.52],
            sky_horizon_rgb: [0.85, 0.68, 0.56],
        },
        SkylineTheme::MistGantry => WeatherProfile {
            base_wind: Vec3::new(4.5, 0.0, 0.0),
            gust_amplitude: Vec3::new(1.5, 0.0, 0.0),
            gust_period_ticks: 160,
            spatial_turbulence: 0.8,
            mist_density: 0.011,
            fog_color_rgb: [0.62, 0.69, 0.75],
            sky_top_rgb: [0.22, 0.34, 0.44],
            sky_horizon_rgb: [0.70, 0.76, 0.80],
        },
        SkylineTheme::AmberFoundry => WeatherProfile {
            base_wind: Vec3::new(-3.0, 0.0, 0.0),
            gust_amplitude: Vec3::new(1.2, 0.0, 0.5),
            gust_period_ticks: 140,
            spatial_turbulence: 0.6,
            mist_density: 0.009,
            fog_color_rgb: [0.76, 0.58, 0.42],
            sky_top_rgb: [0.24, 0.19, 0.26],
            sky_horizon_rgb: [0.86, 0.56, 0.32],
        },
        SkylineTheme::GlassRefractor => WeatherProfile {
            base_wind: Vec3::new(2.0, 0.0, 0.0),
            gust_amplitude: Vec3::new(0.8, 0.0, 0.0),
            gust_period_ticks: 200,
            spatial_turbulence: 0.4,
            mist_density: 0.006,
            fog_color_rgb: [0.64, 0.78, 0.84],
            sky_top_rgb: [0.10, 0.26, 0.42],
            sky_horizon_rgb: [0.66, 0.84, 0.90],
        },
        SkylineTheme::SodiumOverpass => WeatherProfile {
            base_wind: Vec3::new(-5.8, 0.0, 0.6),
            gust_amplitude: Vec3::new(2.1, 0.0, 0.8),
            gust_period_ticks: 130,
            spatial_turbulence: 1.2,
            mist_density: 0.010,
            fog_color_rgb: [0.72, 0.62, 0.44],
            sky_top_rgb: [0.12, 0.14, 0.24],
            sky_horizon_rgb: [0.82, 0.62, 0.32],
        },
        SkylineTheme::ZenithDusk => WeatherProfile {
            base_wind: Vec3::new(5.2, 0.0, -0.8),
            gust_amplitude: Vec3::new(1.8, 0.0, 0.6),
            gust_period_ticks: 150,
            spatial_turbulence: 1.0,
            mist_density: 0.008,
            fog_color_rgb: [0.46, 0.42, 0.58],
            sky_top_rgb: [0.06, 0.08, 0.18],
            sky_horizon_rgb: [0.68, 0.38, 0.52],
        },
    }
}

pub fn make_standard_skyline(seed: u64, theme: SkylineTheme) -> Vec<SkylineProp> {
    let mut rng = SplitMix64::new(seed ^ 0x51A7_1234);
    let base_tint = match theme {
        SkylineTheme::DawnViaduct => [0.24, 0.28, 0.38],
        SkylineTheme::MistGantry => [0.26, 0.32, 0.38],
        SkylineTheme::AmberFoundry => [0.30, 0.24, 0.22],
        SkylineTheme::GlassRefractor => [0.22, 0.32, 0.38],
        SkylineTheme::SodiumOverpass => [0.25, 0.22, 0.20],
        SkylineTheme::ZenithDusk => [0.18, 0.18, 0.28],
    };
    let mut props = Vec::new();
    for i in 0..18 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = side * rng.range_f64(55.0, 125.0);
        let z = rng.range_f64(-150.0, 45.0);
        let h = rng.range_f64(36.0, 120.0);
        let w = rng.range_f64(8.0, 22.0);
        let d = rng.range_f64(8.0, 22.0);
        let shade = 0.85 + rng.next_f64() as f32 * 0.35;
        props.push(SkylineProp {
            id: format!("spire_{i}"),
            position: Vec3::new(x, h * 0.5 - 38.0, z),
            scale: Vec3::new(w, h, d),
            rotation: Quat::IDENTITY,
            color_rgb: [
                (base_tint[0] * shade).min(1.0),
                (base_tint[1] * shade).min(1.0),
                (base_tint[2] * shade).min(1.0),
            ],
        });
    }
    props
}

pub fn default_camera_timeline(id: &str, spawn: Vec3, focus: Vec3) -> CameraTimeline {
    CameraTimeline::new(
        format!("{id}_cam"),
        false,
        vec![
            CameraKeyframe {
                tick: 0,
                position: spawn + Vec3::new(-6.0, 6.0, 8.0),
                look_at: focus,
                fov_deg: 64.0,
                focal_distance_u: spawn.distance(focus),
                dof_aperture: 0.22,
                easing: EasingCurve::CatmullRom,
            },
            CameraKeyframe {
                tick: 90,
                position: spawn.lerp(focus, 0.45) + Vec3::new(7.0, 9.0, 0.0),
                look_at: focus,
                fov_deg: 56.0,
                focal_distance_u: 30.0,
                dof_aperture: 0.18,
                easing: EasingCurve::CatmullRom,
            },
            CameraKeyframe {
                tick: 180,
                position: focus + Vec3::new(4.0, 5.0, 12.0),
                look_at: spawn,
                fov_deg: 60.0,
                focal_distance_u: 26.0,
                dof_aperture: 0.2,
                easing: EasingCurve::SmoothStep,
            },
        ],
    )
}

pub fn make_target_sphere(
    id: &str,
    class: TargetClass,
    pos: Vec3,
    radius: f64,
    callout: &str,
    rgb: [f32; 3],
) -> TargetEntity {
    TargetEntity {
        id: id.into(),
        class,
        base_position: pos,
        base_orientation: Quat::IDENTITY,
        shape: TargetShape::Sphere { radius },
        periodic_track: PeriodicTrack::default(),
        scripted_route_id: None,
        starts_gate_id: None,
        required_gate_window: None,
        toggles_screen_ids: vec![],
        toggles_field_ids: vec![],
        optional: class == TargetClass::OptionalCollectible,
        min_bounces_required: 0,
        reflector_gain: 1.0,
        delayed_emitter: None,
        pinned_geometry: PinnedTargetGeometry {
            anchor_local: Vec3::ZERO,
            wireframe_half_extents: Vec3::splat(radius * 1.08),
            callout_label: callout.into(),
            always_pinned: true,
        },
        accent_rgb: rgb,
    }
}

/// Computes the quaternion rotating local `+Z` onto the exact bisector normal between
/// incoming origin `in_from` and desired downstream target `out_to` at `refl_pos`.
pub fn bisector_orientation_for_bounce(in_from: Vec3, refl_pos: Vec3, out_to: Vec3) -> Quat {
    let dir_to_in = (in_from - refl_pos).normalized();
    let dir_to_out = (out_to - refl_pos).normalized();
    let target_n = (dir_to_in + dir_to_out).normalized();
    let from = Vec3::UNIT_Z;
    let dot = from.dot(target_n).clamp(-1.0, 1.0);
    if dot > 0.999999 {
        return Quat::IDENTITY;
    }
    if dot < -0.999999 {
        return Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::PI);
    }
    let axis = from.cross(target_n).normalized();
    Quat::from_axis_angle(axis, dot.acos())
}

pub fn make_target_plate(
    id: &str,
    class: TargetClass,
    pos: Vec3,
    rot: Quat,
    half_extents: Vec3,
    callout: &str,
    rgb: [f32; 3],
) -> TargetEntity {
    TargetEntity {
        id: id.into(),
        class,
        base_position: pos,
        base_orientation: rot,
        shape: TargetShape::PlateObb { half_extents },
        periodic_track: PeriodicTrack::default(),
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
            wireframe_half_extents: half_extents,
            callout_label: callout.into(),
            always_pinned: true,
        },
        accent_rgb: rgb,
    }
}

/// Computes `(yaw_rad, pitch_rad)` on `world` so a pulse fired on the current tick
/// passes as close as possible to `target_point`, compensating for gravity, wind,
/// refracting fields, zeroing, and scope sway.
pub fn solve_aim_angles_for_point(
    world: &SimulationWorld,
    target_point: Vec3,
    max_flight_ticks: u32,
) -> (f64, f64) {
    let eye = world.player.eye_position(world.config.player_eye_height_u);
    let direct = (target_point - eye).normalized();
    let (mut yaw, mut pitch) = yaw_pitch_from_direction(direct);
    // Cancel active sway/zeroing offset in initial guess.
    yaw -= world.sway.current_offset_rad.x;
    pitch -= world.sway.current_offset_rad.y + world.settings.zero_elevation_mrad * 0.001;

    let dist = eye.distance(target_point);
    let est_ticks = ((dist / world.config.pulse_speed_u_per_t) * 60.0).ceil() as u32 + 24;
    let preview_ticks = est_ticks.min(max_flight_ticks).max(16);

    for _iter in 0..10 {
        let mut probe = world.clone();
        probe.player.yaw_rad = yaw;
        probe.player.pitch_rad = pitch;
        let trace = probe.preview_sightline(preview_ticks);

        // Find closest trajectory point to `target_point`.
        let mut best_pt = trace.points.last().map(|p| p.position).unwrap_or(eye);
        let mut best_d2 = f64::INFINITY;
        for w in trace.points.windows(2) {
            let a = w[0].position;
            let b = w[1].position;
            let ab = b - a;
            let l2 = ab.length_sq();
            let t = if l2 > 1e-12 {
                ((target_point - a).dot(ab) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let proj = a + ab * t;
            let d2 = proj.distance_sq(target_point);
            if d2 < best_d2 {
                best_d2 = d2;
                best_pt = proj;
            }
        }
        if best_d2 < 0.0025 {
            break;
        }
        let (pt_yaw, pt_pitch) = yaw_pitch_from_direction((best_pt - eye).normalized());
        let (tgt_yaw, tgt_pitch) = yaw_pitch_from_direction((target_point - eye).normalized());
        let dy = wrap_angle(tgt_yaw - pt_yaw);
        let dp = tgt_pitch - pt_pitch;
        yaw += dy * 0.85;
        pitch = (pitch + dp * 0.85).clamp(-1.42, 1.42);
    }

    (yaw, pitch)
}

fn wrap_angle(mut a: f64) -> f64 {
    while a > std::f64::consts::PI {
        a -= std::f64::consts::TAU;
    }
    while a < -std::f64::consts::PI {
        a += std::f64::consts::TAU;
    }
    a
}

/// Converts a high-level `ReferenceSolutionPlan` into deterministic raw `PlayerInputFrame`s
/// by running through `SimulationWorld` step-by-step.
pub fn synthesize_reference_inputs(
    level: &LevelManifest,
    plan: &ReferenceSolutionPlan,
    config: &PulsePhysicsConfig,
    settings: &ScopeSettings,
) -> Vec<PlayerInputFrame> {
    let mut world = SimulationWorld::new(level.clone(), config.clone(), settings.clone())
        .expect("authored level must validate");
    let mut frames = Vec::new();
    let max_total_ticks = 3600u32;

    for action in &plan.actions {
        if world.completed || world.tick >= max_total_ticks {
            break;
        }
        match action {
            ReferenceAction::MoveTo {
                destination,
                sprint,
                jump_midway,
            } => {
                let mut local_ticks = 0u32;
                let start_dist = Vec3::new(
                    destination.x - world.player.position.x,
                    0.0,
                    destination.z - world.player.position.z,
                )
                .length();
                while local_ticks < 600 && !world.completed {
                    let dx = destination.x - world.player.position.x;
                    let dz = destination.z - world.player.position.z;
                    let dist = (dx * dx + dz * dz).sqrt();
                    if dist < 0.45 {
                        break;
                    }
                    let dir = Vec3::new(dx, 0.0, dz).normalized();
                    let (yaw, _) = yaw_pitch_from_direction(dir);
                    let jump = *jump_midway
                        && world.player.on_ground
                        && dist < start_dist * 0.68
                        && dist > start_dist * 0.25;
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        move_forward: 1.0,
                        sprint: *sprint,
                        jump,
                        absolute_yaw: Some(yaw),
                        absolute_pitch: Some(0.0),
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                    local_ticks += 1;
                }
            }
            ReferenceAction::WaitTicks(n) => {
                for _ in 0..*n {
                    if world.completed {
                        break;
                    }
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        hold_breath: true,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                }
            }
            ReferenceAction::WaitUntilTick(target_tick) => {
                while world.tick < *target_tick && !world.completed {
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        hold_breath: true,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                }
            }
            ReferenceAction::WaitGateElapsed {
                gate_id,
                offset_ticks,
            } => {
                let mut guard = 0u32;
                while guard < 400 && !world.completed {
                    if let Some(start) = world.gate_start_ticks.get(gate_id) {
                        if world.tick.saturating_sub(*start) >= *offset_ticks {
                            break;
                        }
                    }
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        hold_breath: true,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                    guard += 1;
                }
            }
            ReferenceAction::CycleZoom(steps) => {
                for _ in 0..*steps {
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        cycle_zoom: true,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                }
            }
            ReferenceAction::AimAndFireTarget {
                target_id,
                lead_ticks,
                hold_breath,
            } => {
                // Wait out fire cooldown if any.
                while world.player.fire_cooldown_ticks > 0 {
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        hold_breath: *hold_breath,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                }
                // Stabilize one tick with hold_breath so sway state matches fire tick.
                if *hold_breath {
                    let prep = PlayerInputFrame {
                        tick: world.tick,
                        hold_breath: true,
                        ..Default::default()
                    };
                    world.step_tick(&prep);
                    frames.push(prep);
                }
                let target = world
                    .level
                    .targets
                    .iter()
                    .find(|t| &t.id == target_id)
                    .expect("reference target exists")
                    .clone();
                let eye = world.player.eye_position(world.config.player_eye_height_u);
                // First estimate travel ticks for lead prediction.
                let (s_off0, s_rot0) = target_scripted_pose(
                    &world.level,
                    &target,
                    world.tick as f64,
                    &world.gate_start_ticks,
                );
                let (p0, _) = target.world_pose(world.tick as f64, s_off0, s_rot0);
                let auto_lead = if *lead_ticks > 0 {
                    *lead_ticks
                } else {
                    ((eye.distance(p0) / world.config.pulse_speed_u_per_t) * 60.0).round() as u32
                };
                let pred_tick = world.tick as f64 + auto_lead as f64;
                let (s_off, s_rot) = target_scripted_pose(
                    &world.level,
                    &target,
                    pred_tick,
                    &world.gate_start_ticks,
                );
                let (pred_pos, _) = target.world_pose(pred_tick, s_off, s_rot);
                let (yaw, pitch) = solve_aim_angles_for_point(&world, pred_pos, 180);

                let fire = PlayerInputFrame {
                    tick: world.tick,
                    hold_breath: *hold_breath,
                    fire_pulse: true,
                    absolute_yaw: Some(yaw),
                    absolute_pitch: Some(pitch),
                    ..Default::default()
                };
                world.step_tick(&fire);
                frames.push(fire);
            }
            ReferenceAction::AimAndFirePoint { point, hold_breath } => {
                while world.player.fire_cooldown_ticks > 0 {
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        hold_breath: *hold_breath,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                }
                let (yaw, pitch) = solve_aim_angles_for_point(&world, *point, 180);
                let fire = PlayerInputFrame {
                    tick: world.tick,
                    hold_breath: *hold_breath,
                    fire_pulse: true,
                    absolute_yaw: Some(yaw),
                    absolute_pitch: Some(pitch),
                    ..Default::default()
                };
                world.step_tick(&fire);
                frames.push(fire);
            }
            ReferenceAction::WalkToExit => {
                // Allow any in-flight or delayed pulses to resolve before walking to exit if needed.
                let mut wait_guard = 0u32;
                while (!world.active_pulses.is_empty() || !world.pending_delayed.is_empty())
                    && wait_guard < 300
                    && !world.completed
                {
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                    wait_guard += 1;
                }
                let dest = world.level.exit.center;
                let mut walk_guard = 0u32;
                while walk_guard < 600 && !world.completed {
                    let dx = dest.x - world.player.position.x;
                    let dz = dest.z - world.player.position.z;
                    let dist = (dx * dx + dz * dz).sqrt();
                    let dir = if dist > 0.05 {
                        Vec3::new(dx, 0.0, dz).normalized()
                    } else {
                        direction_from_yaw_pitch(world.player.yaw_rad, 0.0)
                    };
                    let (yaw, _) = yaw_pitch_from_direction(dir);
                    let frame = PlayerInputFrame {
                        tick: world.tick,
                        move_forward: if dist > 0.25 { 1.0 } else { 0.0 },
                        sprint: dist > 2.0,
                        absolute_yaw: Some(yaw),
                        absolute_pitch: Some(0.0),
                        ..Default::default()
                    };
                    world.step_tick(&frame);
                    frames.push(frame);
                    walk_guard += 1;
                }
            }
        }
    }

    frames
}
