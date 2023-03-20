//! Deterministic 3D pulse physics, scope sway/zeroing/DOF, swept collision occlusion,
//! reflector bounces, refracting fields, start-gated windows, and delayed causal triggers.

pub mod config;
pub mod diagnostics;
pub mod optics;
pub mod rangefinder;
pub mod sim;
pub mod spectacle;
pub mod sway;

pub use config::{
    CONFIG_VERSION, PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, ZoomStep,
};
pub use diagnostics::{ShotBallisticSummary, summarize_pulse_trace};
pub use optics::{
    ActivePulse, OcclusionEvent, PulseBounceEvent, PulseStopReason, PulseTrace,
    PulseTrajectoryPoint, evaluate_wind_at, target_scripted_pose,
};
pub use rangefinder::{RangefinderReading, sample_scope_rangefinder};
pub use sim::{
    PendingDelayedEmission, PlayerState, SimEvent, SimulationError, SimulationWorld,
};
pub use spectacle::{SpectacleBurstKind, SpectacleCue, extract_spectacle_cues};
pub use sway::{ScopeSwayState, compute_aim_ray};
