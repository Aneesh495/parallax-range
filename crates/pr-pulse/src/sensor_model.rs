use crate::optics::target_scripted_pose;
use crate::sim::SimulationWorld;
use crate::sway::compute_aim_ray;
use pr_math::{Segment, Vec3, swept_sphere_aabb, swept_sphere_obb};
use pr_world::{TargetClass, TargetShape};
use serde::{Deserialize, Serialize};

/// Optical lock-on aperture evaluation for a candidate target under current scope magnification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeTargetLock {
    pub target_id: String,
    pub target_class: TargetClass,
    pub slant_distance_u: f64,
    pub angular_offset_mrad: f64,
    pub apparent_radius_mrad: f64,
    pub inside_reticle_fov: bool,
    pub direct_line_of_sight: bool,
    pub occluder_id: Option<String>,
    pub predicted_lead_velocity_u_per_t: Vec3,
    pub suggested_lead_point: Vec3,
}

/// Evaluates all non-activated targets inside the scope optical cone with direct occlusion checks.
pub fn scan_scope_aperture_targets(
    world: &SimulationWorld,
    cone_half_angle_mrad: f64,
) -> Vec<ScopeTargetLock> {
    let eye = world.player.eye_position(world.config.player_eye_height_u);
    let ray = compute_aim_ray(
        eye,
        world.player.yaw_rad,
        world.player.pitch_rad,
        &world.sway,
        &world.settings,
        &world.config,
    );
    let aim_dir = ray.dir.normalized();
    let max_mrad = cone_half_angle_mrad.max(10.0);
    let mut out = Vec::new();

    for t in &world.level.targets {
        if world.activated_targets.contains(&t.id) {
            continue;
        }
        let tf = world.tick as f64;
        let (s_off0, s_rot0) = target_scripted_pose(&world.level, t, tf, &world.gate_start_ticks);
        let (pos0, _) = t.world_pose(tf, s_off0, s_rot0);

        let (s_off1, s_rot1) =
            target_scripted_pose(&world.level, t, tf + 1.0, &world.gate_start_ticks);
        let (pos1, _) = t.world_pose(tf + 1.0, s_off1, s_rot1);
        let vel_u_per_t = (pos1 - pos0) * 60.0;

        let to_t = pos0 - eye;
        let dist = to_t.length().max(0.5);
        let cos_ang = aim_dir.dot(to_t / dist).clamp(-1.0, 1.0);
        let ang_mrad = cos_ang.acos() * 1000.0;

        let radius = match t.shape {
            TargetShape::Sphere { radius } => radius,
            TargetShape::PlateObb { half_extents } => half_extents.x.min(half_extents.y),
        };
        let app_rad_mrad = (radius / dist) * 1000.0;

        // Check line-of-sight occlusion against solid obstacles & active screens.
        let seg = Segment::new(eye, pos0);
        let mut blocker: Option<String> = None;
        let mut best_t = 0.995_f64;

        for obs in &world.level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            if let Some(hit) = swept_sphere_aabb(seg, 0.05, obs.bounds) {
                if hit.t < best_t {
                    best_t = hit.t;
                    blocker = Some(obs.id.clone());
                }
            }
        }
        for scr in &world.level.screens {
            let active = world
                .screen_states
                .get(&scr.id)
                .copied()
                .unwrap_or(scr.initially_active);
            if active {
                if let Some(hit) = swept_sphere_obb(seg, 0.05, scr.obb) {
                    if hit.t < best_t {
                        best_t = hit.t;
                        blocker = Some(scr.id.clone());
                    }
                }
            }
        }

        let flight_time_t = dist / world.config.pulse_speed_u_per_t.max(1.0);
        let suggested_lead_point = pos0 + vel_u_per_t * flight_time_t;

        out.push(ScopeTargetLock {
            target_id: t.id.clone(),
            target_class: t.class,
            slant_distance_u: dist,
            angular_offset_mrad: ang_mrad,
            apparent_radius_mrad: app_rad_mrad,
            inside_reticle_fov: ang_mrad <= max_mrad,
            direct_line_of_sight: blocker.is_none(),
            occluder_id: blocker,
            predicted_lead_velocity_u_per_t: vel_u_per_t,
            suggested_lead_point,
        });
    }

    out.sort_by(|a, b| {
        a.angular_offset_mrad
            .partial_cmp(&b.angular_offset_mrad)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PulsePhysicsConfig, ScopeSettings};
    use pr_math::{Aabb, CameraTimeline, Quat};
    use pr_world::*;

    #[test]
    fn scope_sensor_model_tracks_clear_and_occluded_targets() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "sensor_probe".into(),
            title: "Sensor".into(),
            subtitle: "Sensor".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 2,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.004,
                fog_color_rgb: [0.5, 0.5, 0.6],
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
            world_bounds: Aabb::new(Vec3::splat(-60.0), Vec3::splat(60.0)),
            platforms: vec![PlatformBlock {
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-8.0, -1.5, -8.0), Vec3::new(8.0, 0.0, 8.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![ObstacleBlock {
                id: "baffle".into(),
                kind: ObstacleKind::BlockedEasyShutter,
                bounds: Aabb::new(Vec3::new(3.0, 0.0, -16.0), Vec3::new(9.0, 6.0, -15.0)),
                color_rgb: [0.3, 0.3, 0.4],
                decorative_skyline: false,
            }],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![
                TargetEntity {
                    id: "clear_t".into(),
                    class: TargetClass::Sensor,
                    base_position: Vec3::new(0.0, 1.65, -24.0),
                    base_orientation: Quat::IDENTITY,
                    shape: TargetShape::Sphere { radius: 1.0 },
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
                        wireframe_half_extents: Vec3::splat(1.0),
                        callout_label: "C".into(),
                        always_pinned: true,
                    },
                    accent_rgb: [0.2, 0.9, 0.8],
                },
                TargetEntity {
                    id: "hidden_t".into(),
                    class: TargetClass::Sensor,
                    base_position: Vec3::new(6.0, 1.65, -26.0),
                    base_orientation: Quat::IDENTITY,
                    shape: TargetShape::Sphere { radius: 1.0 },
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
                        wireframe_half_extents: Vec3::splat(1.0),
                        callout_label: "H".into(),
                        always_pinned: true,
                    },
                    accent_rgb: [0.9, 0.4, 0.3],
                },
            ],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o1".into(),
                    label: "o1".into(),
                    required_target_ids: vec!["clear_t".into()],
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
        let locks = scan_scope_aperture_targets(&world, 350.0);
        assert_eq!(locks.len(), 2);
        assert_eq!(locks[0].target_id, "clear_t");
        assert!(locks[0].direct_line_of_sight);
        assert!(!locks[1].direct_line_of_sight);
        assert_eq!(locks[1].occluder_id.as_deref(), Some("baffle"));
    }
}
