//! Elevated city world model, versioned level schemas, target classes, refracting fields,
//! periodic/scripted motion, objective DAGs, and geometry validation for Parallax Range.

pub mod architecture;
pub mod biome_weather;
pub mod city_grid;
pub mod dag;
pub mod dag_analysis;
pub mod level;
pub mod migration;
pub mod motion;
pub mod presets;
pub mod spatial_query;
pub mod target;
pub mod telemetry_schema;
pub mod validate;
pub mod weather_field;

pub use architecture::{GantrySpanSpec, build_gantry_span};
pub use biome_weather::{
    AltitudeWeatherSlice, AtmosphericColumn, LevelAtmosphereReport, analyze_level_atmosphere,
    audit_campaign_microclimates, beer_lambert_transmittance, sample_altitude_slice,
    sample_shear_profile_wind, theme_atmospheric_column,
};
pub use city_grid::{
    CityZoneAudit, CityZoneGraph, ElevationTier, LocomotionEnvelope, WalkableEdge,
    WindExposureBand, ZoneCell,
};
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
pub use spatial_query::{LevelSpatialIndex, RaycastCorridorHit, SpatialSightlineAudit};
pub use target::{
    DelayedEmitterSpec, PinnedTargetGeometry, TargetClass, TargetEntity, TargetShape,
};
pub use telemetry_schema::{
    ChapterDifficultyEnvelope, LevelEnvelopeAudit, MechanicConsistencyFinding,
    TELEMETRY_SCHEMA_VERSION, TelemetryFrameDiff, TelemetryStateCounts, TickTelemetryPacket,
    audit_level_envelope, chapter_difficulty_envelope, summarize_chapter_difficulty_profiles,
};
pub use validate::{LevelValidationError, validate_level};
pub use weather_field::{LayeredWeatherField, WeatherCell, WeatherCellKind};
