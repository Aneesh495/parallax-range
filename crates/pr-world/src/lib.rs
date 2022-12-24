//! Elevated city world model, versioned level schemas, target classes, refracting fields,
//! periodic/scripted motion, objective DAGs, and geometry validation for Parallax Range.

pub mod dag;
pub mod level;
pub mod migration;
pub mod motion;
pub mod target;
pub mod validate;

pub use dag::{DagError, ObjectiveDag, ObjectiveNode, ObjectiveStatus};
pub use level::{
    CoverageLabel, DifficultyDrivers, ExitZone, LevelManifest, ObstacleBlock, ObstacleKind,
    PlatformBlock, ProtectiveScreen, RefractingField, SkylineProp, SkylineTheme, SpawnPose,
    WeatherProfile, LEVEL_SCHEMA_VERSION,
};
pub use migration::{LevelManifestV1, migrate_v1_to_v2};
pub use motion::{PeriodicTrack, PeriodicWaveform, ScriptedRoute, ScriptedWaypoint};
pub use target::{
    DelayedEmitterSpec, PinnedTargetGeometry, TargetClass, TargetEntity, TargetShape,
};
pub use validate::{LevelValidationError, validate_level};
