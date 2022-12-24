use crate::dag::ObjectiveDag;
use crate::level::{
    CoverageLabel, DifficultyDrivers, ExitZone, LevelManifest, ObstacleBlock, PlatformBlock,
    ProtectiveScreen, RefractingField, SkylineProp, SkylineTheme, SpawnPose, WeatherProfile,
    LEVEL_SCHEMA_VERSION,
};
use crate::motion::ScriptedRoute;
use crate::target::TargetEntity;
use pr_math::{Aabb, CameraKeyframe, CameraTimeline, EasingCurve, Vec3};
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Legacy v1 level manifest retained for curriculum migration verification (G05).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelManifestV1 {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub is_campaign: bool,
    pub theme: SkylineTheme,
    pub difficulty: DifficultyDrivers,
    pub weather: WeatherProfile,
    pub spawn: SpawnPose,
    pub exit: ExitZone,
    pub world_bounds: Aabb,
    pub platforms: Vec<PlatformBlock>,
    pub obstacles: Vec<ObstacleBlock>,
    pub screens: Vec<ProtectiveScreen>,
    pub refracting_fields: Vec<RefractingField>,
    pub targets: Vec<TargetEntity>,
    pub scripted_routes: Vec<ScriptedRoute>,
    pub objective_dag: ObjectiveDag,
    pub legacy_curriculum_tag: String,
}

#[derive(Debug, Error)]
pub enum MigrationError {
    #[error("expected schema_version 1, got {0}")]
    UnexpectedVersion(u32),
    #[error("legacy level '{0}' has empty id or title")]
    InvalidMetadata(String),
}

/// Upgrades a v1 curriculum level manifest deterministically into v2 with default camera timeline,
/// inferred coverage labels, and migration provenance notes.
pub fn migrate_v1_to_v2(v1: LevelManifestV1) -> Result<LevelManifest, MigrationError> {
    if v1.schema_version != 1 {
        return Err(MigrationError::UnexpectedVersion(v1.schema_version));
    }
    if v1.id.trim().is_empty() || v1.title.trim().is_empty() {
        return Err(MigrationError::InvalidMetadata(v1.id));
    }

    let mut labels = vec![CoverageLabel::BasicSightline];
    if v1.difficulty.crosswind_magnitude > 0.05 {
        labels.push(CoverageLabel::WindDriftCompensation);
    }
    if v1.difficulty.reflector_hops > 0 {
        labels.push(CoverageLabel::SurveyReflectorBounce);
    }
    if !v1.refracting_fields.is_empty() {
        labels.push(CoverageLabel::RefractingFieldBend);
    }
    if !v1.screens.is_empty() {
        labels.push(CoverageLabel::ProtectiveScreenBypass);
    }
    labels.sort();
    labels.dedup();

    let cam_start = v1.spawn.position + Vec3::new(0.0, 4.0, 6.0);
    let cam_end = v1.exit.center + Vec3::new(0.0, 6.0, 6.0);
    let camera_timeline = CameraTimeline::new(
        format!("{}_migrated_flythrough", v1.id),
        false,
        vec![
            CameraKeyframe {
                tick: 0,
                position: cam_start,
                look_at: v1.exit.center,
                fov_deg: 60.0,
                focal_distance_u: 30.0,
                dof_aperture: 0.15,
                easing: EasingCurve::SmoothStep,
            },
            CameraKeyframe {
                tick: 120,
                position: cam_end,
                look_at: v1.spawn.position,
                fov_deg: 55.0,
                focal_distance_u: 45.0,
                dof_aperture: 0.2,
                easing: EasingCurve::SmoothStep,
            },
        ],
    );

    Ok(LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: v1.id,
        title: v1.title,
        subtitle: format!("Migrated from {}", v1.legacy_curriculum_tag),
        is_campaign: v1.is_campaign,
        theme: v1.theme,
        difficulty: v1.difficulty,
        coverage_labels: labels,
        weather: v1.weather,
        spawn: v1.spawn,
        exit: v1.exit,
        world_bounds: v1.world_bounds,
        platforms: v1.platforms,
        obstacles: v1.obstacles,
        screens: v1.screens,
        refracting_fields: v1.refracting_fields,
        targets: v1.targets,
        scripted_routes: v1.scripted_routes,
        objective_dag: v1.objective_dag,
        camera_timeline,
        skyline_props: Vec::<SkylineProp>::new(),
        author_notes: format!("Curriculum migration from v1 ({})", v1.legacy_curriculum_tag),
    })
}
