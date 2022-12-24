use crate::dag::ObjectiveDag;
use crate::motion::ScriptedRoute;
use crate::target::TargetEntity;
use pr_math::{Aabb, CameraTimeline, Obb, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Current level manifest schema version.
pub const LEVEL_SCHEMA_VERSION: u32 = 2;

/// Elevated city architectural & atmospheric chapter palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkylineTheme {
    DawnViaduct,
    MistGantry,
    AmberFoundry,
    GlassRefractor,
    SodiumOverpass,
    ZenithDusk,
}

/// Mechanic coverage labels audited across authored levels by the editor and verifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CoverageLabel {
    BasicSightline,
    ZoomAndZeroing,
    CameraSwayHold,
    MovingDroneLead,
    WindDriftCompensation,
    BannerHarmonicTiming,
    ProtectiveScreenBypass,
    PowerSwitchCircuit,
    StartGatedSequence,
    ScriptedMechanicalRoute,
    SurveyReflectorBounce,
    MultiReflectorChain,
    RefractingFieldBend,
    NoncontactConstraint,
    ResourceCapPar,
    TimeWindowChallenge,
    OptionalCollectible,
    DelayedCausalTrigger,
    RooftopReposition,
    BlockedEasyPath,
}

/// Quantitative difficulty drivers recorded on each authored level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DifficultyDrivers {
    pub chapter: u8,
    pub index_in_chapter: u8,
    pub nominal_range_u: f64,
    pub crosswind_magnitude: f64,
    pub timing_window_ticks: u32,
    pub reflector_hops: u32,
    pub par_shots: u32,
    pub par_ticks: u32,
    pub pulse_capacitor_limit: Option<u32>,
}

/// Weather and fictional wind-field settings for a level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherProfile {
    pub base_wind: Vec3,
    pub gust_amplitude: Vec3,
    pub gust_period_ticks: u32,
    pub spatial_turbulence: f64,
    pub mist_density: f64,
    pub fog_color_rgb: [f32; 3],
    pub sky_top_rgb: [f32; 3],
    pub sky_horizon_rgb: [f32; 3],
}

/// Player starting pose and initial scope configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpawnPose {
    pub position: Vec3,
    pub yaw_rad: f64,
    pub pitch_rad: f64,
}

/// Playable exit beacon zone unlocked once the Objective DAG's exit nodes complete.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExitZone {
    pub center: Vec3,
    pub half_extents: Vec3,
    pub label: String,
}

impl ExitZone {
    pub fn aabb(&self) -> Aabb {
        Aabb::from_center_half(self.center, self.half_extents)
    }
}

/// Walkable elevated rooftop, tower deck, bridge gantry, or weather-laden platform.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformBlock {
    pub id: String,
    pub bounds: Aabb,
    pub color_rgb: [f32; 3],
    /// If `true`, stepping onto this block violates noncontact puzzle rules.
    pub restricted_contact: bool,
}

/// Structural obstacle categories rendered in the elevated city.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObstacleKind {
    Parapet,
    GantryBeam,
    TowerPillar,
    ThinLouver,
    BlockedEasyShutter,
    SkylineSpire,
}

/// Solid occluder block (wall, parapet, girder, thin louver, or distant skyline tower).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ObstacleBlock {
    pub id: String,
    pub kind: ObstacleKind,
    pub bounds: Aabb,
    pub color_rgb: [f32; 3],
    /// Decorative skyline towers far outside play bounds do not trigger interior clip checks.
    pub decorative_skyline: bool,
}

/// Protective translucent screen blocking direct pulses until disabled by a PowerSwitch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProtectiveScreen {
    pub id: String,
    pub obb: Obb,
    pub initially_active: bool,
    pub color_rgb: [f32; 3],
}

/// Volumetric refracting field bending pulse arcs via fictional refractive index `index_i`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RefractingField {
    pub id: String,
    pub bounds: Aabb,
    pub initially_active: bool,
    /// Dimensionless refractive index `I` (> 1.0 pulls arc toward `field_axis`).
    pub refractive_index_i: f64,
    /// Directional optical pull / curl vector applied per tick inside field.
    pub deflection_accel: Vec3,
    pub color_rgb: [f32; 3],
}

/// Background elevated city prop exported to glTF and rendered in software/WebGL2 passes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkylineProp {
    pub id: String,
    pub position: Vec3,
    pub scale: Vec3,
    pub rotation: Quat,
    pub color_rgb: [f32; 3],
}

/// Full versioned authored level (or procedural practice lane) manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelManifest {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub is_campaign: bool,
    pub theme: SkylineTheme,
    pub difficulty: DifficultyDrivers,
    pub coverage_labels: Vec<CoverageLabel>,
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
    pub camera_timeline: CameraTimeline,
    pub skyline_props: Vec<SkylineProp>,
    pub author_notes: String,
}
