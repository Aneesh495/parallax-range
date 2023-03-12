//! Elevated city world model, versioned level schemas, target classes, refracting fields,
//! periodic/scripted motion, objective DAGs, and geometry validation for Parallax Range.

pub mod architecture;
pub mod dag;
pub mod dag_analysis;
pub mod level;
pub mod migration;
pub mod motion;
pub mod presets;
pub mod target;
pub mod validate;
pub mod weather_field;

pub use architecture::{GantrySpanSpec, build_gantry_span};
pub use dag::{DagError, ObjectiveDag, ObjectiveNode, ObjectiveStatus};
pub use dag_analysis::{DagTopologyReport, analyze_dag_topology, collect_prerequisites};
pub use level::{
    CoverageLabel, DifficultyDrivers, ExitZone, LevelManifest, ObstacleBlock, ObstacleKind,
    PlatformBlock, ProtectiveScreen, RefractingField, SkylineProp, SkylineTheme, SpawnPose,
    WeatherProfile, LEVEL_SCHEMA_VERSION,
};
pub use migration::{LevelManifestV1, migrate_v1_to_v2};
pub use motion::{PeriodicTrack, PeriodicWaveform, ScriptedRoute, ScriptedWaypoint};
pub use presets::{ScopeHardwarePreset, ScopeHardwareProfile};
pub use target::{
    DelayedEmitterSpec, PinnedTargetGeometry, TargetClass, TargetEntity, TargetShape,
};
pub use validate::{LevelValidationError, validate_level};
pub use weather_field::{LayeredWeatherField, WeatherCell, WeatherCellKind};
