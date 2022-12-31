use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Versioned physics configuration identifier.
pub const CONFIG_VERSION: u32 = 1;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("unsupported physics config version {0}")]
    UnsupportedVersion(u32),
    #[error("invalid non-positive physics parameter '{0}'")]
    InvalidParameter(&'static str),
}

/// Fictional physics parameters in arbitrary units `U` and ticks `T`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulsePhysicsConfig {
    pub version: u32,
    pub pulse_speed_u_per_t: f64,
    pub pulse_gravity_u_per_t2: f64,
    pub pulse_radius_u: f64,
    pub max_bounces: u32,
    pub max_pulse_ticks: u32,
    pub substeps_per_tick: u32,
    pub fire_cooldown_ticks: u32,
    pub player_walk_speed_u_per_t: f64,
    pub player_sprint_speed_u_per_t: f64,
    pub player_jump_vel_u_per_t: f64,
    pub player_gravity_u_per_t2: f64,
    pub player_eye_height_u: f64,
    pub player_radius_u: f64,
}

impl Default for PulsePhysicsConfig {
    fn default() -> Self {
        Self {
            version: CONFIG_VERSION,
            pulse_speed_u_per_t: 110.0,
            pulse_gravity_u_per_t2: 14.0,
            pulse_radius_u: 0.14,
            max_bounces: 8,
            max_pulse_ticks: 240,
            substeps_per_tick: 8,
            fire_cooldown_ticks: 18,
            player_walk_speed_u_per_t: 9.0,
            player_sprint_speed_u_per_t: 14.0,
            player_jump_vel_u_per_t: 7.2,
            player_gravity_u_per_t2: 20.0,
            player_eye_height_u: 1.65,
            player_radius_u: 0.4,
        }
    }
}

impl PulsePhysicsConfig {
    pub fn validate(&self) -> Result<(), ConfigError> {
        if self.version != CONFIG_VERSION {
            return Err(ConfigError::UnsupportedVersion(self.version));
        }
        if self.pulse_speed_u_per_t <= 0.0 || !self.pulse_speed_u_per_t.is_finite() {
            return Err(ConfigError::InvalidParameter("pulse_speed_u_per_t"));
        }
        if self.substeps_per_tick == 0 {
            return Err(ConfigError::InvalidParameter("substeps_per_tick"));
        }
        if self.pulse_radius_u <= 0.0 {
            return Err(ConfigError::InvalidParameter("pulse_radius_u"));
        }
        Ok(())
    }
}

/// Discrete optical magnification levels on the Parallax Pulse Scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ZoomStep {
    X1,
    X2_5,
    X6,
    X12,
}

impl ZoomStep {
    pub fn next(self) -> Self {
        match self {
            Self::X1 => Self::X2_5,
            Self::X2_5 => Self::X6,
            Self::X6 => Self::X12,
            Self::X12 => Self::X1,
        }
    }

    pub fn magnification(self) -> f64 {
        match self {
            Self::X1 => 1.0,
            Self::X2_5 => 2.5,
            Self::X6 => 6.0,
            Self::X12 => 12.0,
        }
    }

    pub fn fov_deg(self) -> f64 {
        match self {
            Self::X1 => 68.0,
            Self::X2_5 => 32.0,
            Self::X6 => 14.0,
            Self::X12 => 7.5,
        }
    }
}

/// Player optics, input sensitivity, spectacle, and accessibility settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeSettings {
    pub zoom: ZoomStep,
    /// Sight zeroing dial in milliradians (`mrad`) compensating for pulse arc drop.
    pub zero_elevation_mrad: f64,
    pub aim_sensitivity: f64,
    pub controller_sensitivity: f64,
    pub controller_deadzone: f64,
    /// Depth-of-field focal distance in units `U`.
    pub dof_focal_distance_u: f64,
    /// Depth-of-field aperture blur strength (`0.0` disables DOF blur).
    pub dof_aperture: f64,
    /// Accessibility: attenuates camera harmonic sway and impact recoil.
    pub reduced_shake: bool,
    /// Enables visual spectacle trails, hit shockwaves, and weather particles.
    pub spectacle_effects: bool,
    /// Accessibility assist: gentle sight snap within 1.2 deg of pinned target core.
    pub aim_assist_snap: bool,
    /// Accessibility assist: extends narrow timing windows by +12 ticks (flagged in records).
    pub extended_window_assist: bool,
    /// Accessibility assist: high-contrast scope reticle and pinned wireframes.
    pub high_contrast_reticle: bool,
}

impl Default for ScopeSettings {
    fn default() -> Self {
        Self {
            zoom: ZoomStep::X1,
            zero_elevation_mrad: 0.0,
            aim_sensitivity: 1.0,
            controller_sensitivity: 1.0,
            controller_deadzone: 0.12,
            dof_focal_distance_u: 32.0,
            dof_aperture: 0.25,
            reduced_shake: false,
            spectacle_effects: true,
            aim_assist_snap: false,
            extended_window_assist: false,
            high_contrast_reticle: false,
        }
    }
}

/// Single deterministic 60 Hz player input frame (shared across mouse/keyboard, gamepad,
/// replay playback, and autonomous blind-play agents).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct PlayerInputFrame {
    pub tick: u32,
    pub move_forward: f64,
    pub move_right: f64,
    pub jump: bool,
    pub sprint: bool,
    pub hold_breath: bool,
    pub yaw_delta: f64,
    pub pitch_delta: f64,
    pub fire_pulse: bool,
    pub cycle_zoom: bool,
    pub zero_delta_mrad: f64,
    pub focal_delta_u: f64,
    /// Optional absolute yaw/pitch override for deterministic scripted/blind-play replays.
    pub absolute_yaw: Option<f64>,
    pub absolute_pitch: Option<f64>,
}
