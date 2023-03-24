use crate::mesh::{MeshPrimitiveData, build_box_mesh, build_sphere_mesh};
use pr_math::Vec3;
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MeshLodTier {
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelTriangleBudget {
    pub level_id: String,
    pub lod: MeshLodTier,
    pub platform_tris: usize,
    pub obstacle_tris: usize,
    pub target_tris: usize,
    pub skyline_tris: usize,
    pub total_tris: usize,
}

pub fn build_sphere_lod(radius: f64, lod: MeshLodTier) -> MeshPrimitiveData {
    match lod {
        MeshLodTier::High => build_sphere_mesh(radius, 12, 18),
        MeshLodTier::Medium => build_sphere_mesh(radius, 8, 12),
        MeshLodTier::Low => build_sphere_mesh(radius, 5, 8),
    }
}

/// Estimates triangle counts across scene categories for a given LOD tier.
pub fn estimate_level_triangle_budget(level: &LevelManifest, lod: MeshLodTier) -> LevelTriangleBudget {
    let box_tris = build_box_mesh(Vec3::ONE).indices.len() / 3;
    let platform_tris = level.platforms.len() * box_tris;
    let obstacle_tris = level.obstacles.len() * box_tris;
    let skyline_tris = level.skyline_props.len() * box_tris;
    let target_tris = level
        .targets
        .iter()
        .map(|t| match t.shape {
            pr_world::TargetShape::Sphere { radius } => build_sphere_lod(radius, lod).indices.len() / 3,
            pr_world::TargetShape::PlateObb { .. } => box_tris,
        })
        .sum();
    let total_tris = platform_tris + obstacle_tris + target_tris + skyline_tris;
    LevelTriangleBudget {
        level_id: level.id.clone(),
        lod,
        platform_tris,
        obstacle_tris,
        target_tris,
        skyline_tris,
        total_tris,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::sample_target_animation_track;
    use crate::exporter::export_level_glb;
    use crate::props::build_target_class_mesh;
    use crate::reader::inspect_glb_bytes;
    use pr_math::{Aabb, CameraTimeline, Quat};
    use pr_world::*;

    #[test]
    fn gltf_props_animation_reader_and_lod_budget_work() {
        let oct = build_target_class_mesh(TargetClass::OptionalCollectible, TargetShape::Sphere { radius: 1.0 });
        assert_eq!(oct.indices.len(), 24);
        let drone_m = build_target_class_mesh(TargetClass::Drone, TargetShape::Sphere { radius: 1.0 });
        assert!(drone_m.positions.len() > 48);

        let mut moving = TargetEntity {
            id: "anim_drone".into(),
            class: TargetClass::Drone,
            base_position: Vec3::new(0.0, 3.0, -20.0),
            base_orientation: Quat::IDENTITY,
            shape: TargetShape::Sphere { radius: 1.0 },
            periodic_track: PeriodicTrack {
                waveform: PeriodicWaveform::LinearShuttle {
                    amplitude: Vec3::new(4.0, 0.0, 0.0),
                    period_ticks: 120,
                    phase_ticks: 0,
                },
                ..Default::default()
            },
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
                callout_label: "AD".into(),
                always_pinned: true,
            },
            accent_rgb: [0.9, 0.5, 0.2],
        };
        let track = sample_target_animation_track(&moving, 8).unwrap();
        assert_eq!(track.times_sec.len(), 9);
        moving.periodic_track = PeriodicTrack::default();
        assert!(sample_target_animation_track(&moving, 8).is_none());

        let lvl = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "lod_lvl".into(),
            title: "LOD Scene".into(),
            subtitle: "".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 20.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 100,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 60,
                spatial_turbulence: 0.0,
                mist_density: 0.0,
                fog_color_rgb: [0.5, 0.5, 0.6],
                sky_top_rgb: [0.2, 0.3, 0.5],
                sky_horizon_rgb: [0.6, 0.6, 0.6],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.0),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-20.0, -10.0, -30.0), Vec3::new(20.0, 20.0, 10.0)),
            platforms: vec![PlatformBlock {
                id: "p".into(),
                bounds: Aabb::new(Vec3::new(-5.0, -1.0, -6.0), Vec3::new(5.0, 0.0, 5.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![moving],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o".into(),
                    label: "o".into(),
                    required_target_ids: vec!["anim_drone".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: "".into(),
        };
        let high = estimate_level_triangle_budget(&lvl, MeshLodTier::High);
        let low = estimate_level_triangle_budget(&lvl, MeshLodTier::Low);
        assert!(high.total_tris > low.total_tris);

        let (glb, _) = export_level_glb(&lvl);
        let summary = inspect_glb_bytes(&glb).unwrap();
        assert_eq!(summary.scene_name, "LOD Scene");
        assert!(summary.node_names.iter().any(|n| n == "anim_drone"));
    }
}
