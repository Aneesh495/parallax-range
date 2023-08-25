//! Deterministic 3D pulse physics, scope sway/zeroing/DOF, swept collision occlusion,
//! reflector bounces, refracting fields, start-gated windows, and delayed causal triggers.

pub mod acoustics;
pub mod ballistic_table;
pub mod calibration_profile;
pub mod config;
pub mod controller_map;
pub mod diagnostics;
pub mod inverse_solver;
pub mod optical_materials;
pub mod optics;
pub mod pulse_kinematics;
pub mod rangefinder;
pub mod refraction_optics;
pub mod replay_synth;
pub mod sensor_model;
pub mod sim;
pub mod spectacle;
pub mod sway;
pub mod sway_harmonics;
pub mod wind_field_3d;
pub mod wind_shear;

pub use acoustics::{DelayedBufferStatus, compute_optimal_gate_delay_offset, inspect_delayed_resonators};
pub use ballistic_table::{BallisticLookupTable, BallisticTableRow, InterpolatedHoldSolution};
pub use calibration_profile::{
    ScopeCalibrationSolution, TURRET_CLICK_STEP_MRAD, compute_scope_turret_calibration,
    step_turret_zero_clicks, windage_reticle_ticks_mrad,
};
pub use config::{
    CONFIG_VERSION, PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, ZoomStep,
};
pub use controller_map::{ControllerProfile, StickCurveMode};
pub use diagnostics::{ShotBallisticSummary, summarize_pulse_trace};
pub use inverse_solver::{MovingInterceptSolution, solve_moving_target_intercept};
pub use optical_materials::OpticalSurfaceMaterial;
pub use optics::{
    ActivePulse, OcclusionEvent, PulseBounceEvent, PulseStopReason, PulseTrace,
    PulseTrajectoryPoint, evaluate_wind_at, target_scripted_pose,
};
pub use pulse_kinematics::{PulseChainBreakdown, PulseSegmentLeg, analyze_pulse_chain};
pub use rangefinder::{RangefinderReading, sample_scope_rangefinder};
pub use refraction_optics::{
    SnellInterfaceResult, VolumetricBendingReport, estimate_field_dispersion_mrad,
    evaluate_snell_interface, trace_volumetric_refraction,
};
pub use replay_synth::{InverseAimSolution, solve_refined_shot_for_target};
pub use sensor_model::{ScopeTargetLock, scan_scope_aperture_targets};
pub use sim::{
    PendingDelayedEmission, PlayerState, SimEvent, SimulationError, SimulationWorld,
};
pub use spectacle::{SpectacleBurstKind, SpectacleCue, extract_spectacle_cues};
pub use sway::{ScopeSwayState, compute_aim_ray};
pub use sway_harmonics::{SwayStabilityProfile, analyze_sway_stability};
pub use wind_field_3d::{
    AirflowGridSlice, CanyonWindSample, evaluate_obstacle_wake_factor, generate_airflow_slice,
    sample_canyon_wind_3d, sample_curl_vortex,
};
pub use wind_shear::{WindShearSample, sample_boundary_layer_wind, sample_wind_column};
