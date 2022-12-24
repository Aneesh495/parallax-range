use crate::dag::DagError;
use crate::level::{LevelManifest, LEVEL_SCHEMA_VERSION};
use pr_math::{Aabb, Vec3};
use std::collections::HashSet;
use thiserror::Error;

/// Structural, clipping, and contract validation errors for authored and edited levels.
#[derive(Debug, Error, PartialEq)]
pub enum LevelValidationError {
    #[error("unsupported schema version {found}, expected {expected}")]
    UnsupportedSchemaVersion { found: u32, expected: u32 },
    #[error("level id '{0}' is invalid")]
    InvalidId(String),
    #[error("spawn position is outside world bounds")]
    SpawnOutOfBounds,
    #[error("spawn position is not supported above any platform")]
    SpawnUnsupported,
    #[error("spawn position clips inside solid obstacle '{0}'")]
    SpawnClipped(String),
    #[error("exit zone is outside world bounds")]
    ExitOutOfBounds,
    #[error("exit zone clips inside solid obstacle '{0}'")]
    ExitClipped(String),
    #[error("target '{target_id}' has invalid zero/negative dimension")]
    InvalidTargetShape { target_id: String },
    #[error("target '{target_id}' clips inside solid obstacle '{obstacle_id}'")]
    TargetClippedInObstacle {
        target_id: String,
        obstacle_id: String,
    },
    #[error("duplicate target id '{0}'")]
    DuplicateTargetId(String),
    #[error("objective node '{node_id}' references unknown target '{target_id}'")]
    UnknownObjectiveTarget { node_id: String, target_id: String },
    #[error("invalid objective DAG: {0}")]
    InvalidDag(#[from] DagError),
    #[error("refracting field '{0}' has invalid refractive index {1}")]
    InvalidRefractiveIndex(String, f64),
    #[error("level has empty coverage labels")]
    MissingCoverageLabels,
}

/// Validates schema version, bounds, anti-clipping invariants, target references, and DAG acyclicity.
pub fn validate_level(level: &LevelManifest) -> Result<(), LevelValidationError> {
    if level.schema_version != LEVEL_SCHEMA_VERSION {
        return Err(LevelValidationError::UnsupportedSchemaVersion {
            found: level.schema_version,
            expected: LEVEL_SCHEMA_VERSION,
        });
    }
    if level.id.trim().is_empty() {
        return Err(LevelValidationError::InvalidId(level.id.clone()));
    }
    if level.coverage_labels.is_empty() {
        return Err(LevelValidationError::MissingCoverageLabels);
    }
    if !level.world_bounds.contains_point(level.spawn.position) {
        return Err(LevelValidationError::SpawnOutOfBounds);
    }
    let exit_aabb = level.exit.aabb();
    if !level.world_bounds.contains_point(exit_aabb.min)
        || !level.world_bounds.contains_point(exit_aabb.max)
    {
        return Err(LevelValidationError::ExitOutOfBounds);
    }

    // Spawn must stand near or above at least one walkable platform.
    let spawn_supported = level.platforms.iter().any(|p| {
        level.spawn.position.x >= p.bounds.min.x - 0.5
            && level.spawn.position.x <= p.bounds.max.x + 0.5
            && level.spawn.position.z >= p.bounds.min.z - 0.5
            && level.spawn.position.z <= p.bounds.max.z + 0.5
            && level.spawn.position.y >= p.bounds.max.y - 0.25
            && level.spawn.position.y <= p.bounds.max.y + 4.0
    });
    if !spawn_supported {
        return Err(LevelValidationError::SpawnUnsupported);
    }

    let player_aabb = Aabb::from_center_half(
        level.spawn.position + Vec3::new(0.0, 0.9, 0.0),
        Vec3::new(0.35, 0.85, 0.35),
    );
    for obs in &level.obstacles {
        if obs.decorative_skyline {
            continue;
        }
        if obs.bounds.intersects_aabb(player_aabb) {
            return Err(LevelValidationError::SpawnClipped(obs.id.clone()));
        }
        if obs.bounds.intersects_aabb(exit_aabb) {
            return Err(LevelValidationError::ExitClipped(obs.id.clone()));
        }
    }

    for field in &level.refracting_fields {
        if !field.refractive_index_i.is_finite() || field.refractive_index_i <= 0.1 {
            return Err(LevelValidationError::InvalidRefractiveIndex(
                field.id.clone(),
                field.refractive_index_i,
            ));
        }
    }

    let mut target_ids = HashSet::new();
    for t in &level.targets {
        if !target_ids.insert(t.id.clone()) {
            return Err(LevelValidationError::DuplicateTargetId(t.id.clone()));
        }
        match t.shape {
            crate::target::TargetShape::Sphere { radius } if radius <= 0.05 => {
                return Err(LevelValidationError::InvalidTargetShape {
                    target_id: t.id.clone(),
                });
            }
            crate::target::TargetShape::PlateObb { half_extents }
                if half_extents.x <= 0.01
                    || half_extents.y <= 0.01
                    || half_extents.z <= 0.01 =>
            {
                return Err(LevelValidationError::InvalidTargetShape {
                    target_id: t.id.clone(),
                });
            }
            _ => {}
        }
        let t_aabb = t.bounding_aabb_at(0.0, Vec3::ZERO, pr_math::Quat::IDENTITY);
        for obs in &level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            // Check center containment or deep penetration (> 0.05U) so flush surface-mounted switches/plates work
            // while clipped/embedded targets inside solid blocks are rejected (G05).
            let shrunk = obs.bounds.expand(-0.08);
            if shrunk.min.x < shrunk.max.x
                && shrunk.min.y < shrunk.max.y
                && shrunk.min.z < shrunk.max.z
                && shrunk.intersects_aabb(t_aabb)
            {
                return Err(LevelValidationError::TargetClippedInObstacle {
                    target_id: t.id.clone(),
                    obstacle_id: obs.id.clone(),
                });
            }
        }
    }

    level.objective_dag.validate()?;
    for node in &level.objective_dag.nodes {
        for req in &node.required_target_ids {
            if !target_ids.contains(req) {
                return Err(LevelValidationError::UnknownObjectiveTarget {
                    node_id: node.id.clone(),
                    target_id: req.clone(),
                });
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::{ObjectiveDag, ObjectiveNode};
    use crate::level::*;
    use crate::motion::PeriodicTrack;
    use crate::target::*;
    use pr_math::{CameraTimeline, Quat};

    fn sample_valid_level() -> LevelManifest {
        LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "test_01".into(),
            title: "Test Deck".into(),
            subtitle: "Unit validation".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 24.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.01,
                fog_color_rgb: [0.6, 0.7, 0.8],
                sky_top_rgb: [0.2, 0.3, 0.5],
                sky_horizon_rgb: [0.7, 0.65, 0.6],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 0.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -8.0),
                half_extents: Vec3::new(1.5, 1.5, 1.5),
                label: "Exit Beacon".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-40.0, -10.0, -80.0), Vec3::new(40.0, 40.0, 20.0)),
            platforms: vec![PlatformBlock {
                id: "roof_a".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.0, -12.0), Vec3::new(6.0, 0.0, 6.0)),
                color_rgb: [0.3, 0.32, 0.36],
                restricted_contact: false,
            }],
            obstacles: vec![ObstacleBlock {
                id: "wall_mid".into(),
                kind: ObstacleKind::Parapet,
                bounds: Aabb::new(Vec3::new(-3.0, 0.0, -20.0), Vec3::new(3.0, 3.0, -19.0)),
                color_rgb: [0.4, 0.4, 0.45],
                decorative_skyline: false,
            }],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "sensor_1".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 2.5, -26.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 0.7 },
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
                    wireframe_half_extents: Vec3::splat(0.8),
                    callout_label: "S1".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.9, 0.8],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "obj_1".into(),
                    label: "Activate sensor".into(),
                    required_target_ids: vec!["sensor_1".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("cam", false, vec![]),
            skyline_props: vec![],
            author_notes: "Test".into(),
        }
    }

    #[test]
    fn valid_level_passes_and_clipped_target_fails() {
        let mut lvl = sample_valid_level();
        assert!(validate_level(&lvl).is_ok());

        lvl.targets[0].base_position = Vec3::new(0.0, 1.5, -19.5);
        let err = validate_level(&lvl).unwrap_err();
        assert!(matches!(err, LevelValidationError::TargetClippedInObstacle { .. }));
    }
}
