use serde::{Deserialize, Serialize};

/// Named fictional Parallax Pulse Scope hardware presets selectable in campaign & practice modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScopeHardwarePreset {
    ParallaxMk1Standard,
    LongSpanSurvey,
    StormGantryStabilized,
    ZenithHarmonicOptic,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeHardwareProfile {
    pub preset: ScopeHardwarePreset,
    pub display_name: String,
    pub default_focal_u: f64,
    pub default_aperture: f64,
    pub sway_damping_factor: f64,
    pub zeroing_step_mrad: f64,
    pub controller_curve_exponent: f64,
}

impl ScopeHardwareProfile {
    pub fn from_preset(preset: ScopeHardwarePreset) -> Self {
        match preset {
            ScopeHardwarePreset::ParallaxMk1Standard => Self {
                preset,
                display_name: "Parallax Mk.I Standard".into(),
                default_focal_u: 32.0,
                default_aperture: 0.25,
                sway_damping_factor: 1.0,
                zeroing_step_mrad: 1.0,
                controller_curve_exponent: 1.4,
            },
            ScopeHardwarePreset::LongSpanSurvey => Self {
                preset,
                display_name: "Long-Span Survey 12x".into(),
                default_focal_u: 58.0,
                default_aperture: 0.35,
                sway_damping_factor: 0.92,
                zeroing_step_mrad: 0.5,
                controller_curve_exponent: 1.8,
            },
            ScopeHardwarePreset::StormGantryStabilized => Self {
                preset,
                display_name: "Storm-Gantry Stabilized".into(),
                default_focal_u: 40.0,
                default_aperture: 0.18,
                sway_damping_factor: 0.78,
                zeroing_step_mrad: 1.0,
                controller_curve_exponent: 1.3,
            },
            ScopeHardwarePreset::ZenithHarmonicOptic => Self {
                preset,
                display_name: "Zenith Harmonic Optic".into(),
                default_focal_u: 48.0,
                default_aperture: 0.22,
                sway_damping_factor: 0.85,
                zeroing_step_mrad: 0.5,
                controller_curve_exponent: 1.6,
            },
        }
    }

    /// Maps raw stick axis `[-1, 1]` through deadzone and exponential sensitivity curve.
    pub fn shape_controller_axis(&self, raw: f64, deadzone: f64) -> f64 {
        let dz = deadzone.clamp(0.0, 0.45);
        let mag = raw.abs();
        if mag <= dz {
            return 0.0;
        }
        let norm = ((mag - dz) / (1.0 - dz)).clamp(0.0, 1.0);
        raw.signum() * norm.powf(self.controller_curve_exponent)
    }
}
