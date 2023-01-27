//! Deterministic 3D pulse physics, scope sway/zeroing/DOF, swept collision occlusion,
//! reflector bounces, refracting fields, start-gated windows, and delayed causal triggers.

pub mod config;
pub mod optics;
pub mod sim;
pub mod sway;

pub use config::{
    CONFIG_VERSION, PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, ZoomStep,
};
pub use optics::{
    ActivePulse, OcclusionEvent, PulseBounceEvent, PulseStopReason, PulseTrace,
    PulseTrajectoryPoint, evaluate_wind_at, target_scripted_pose,
};
pub use sim::{
    PendingDelayedEmission, PlayerState, SimEvent, SimulationError, SimulationWorld,
};
pub use sway::{ScopeSwayState, compute_aim_ray};
