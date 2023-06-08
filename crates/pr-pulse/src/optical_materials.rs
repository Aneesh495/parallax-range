use pr_math::fresnel_reflectance_schlick;
use pr_world::TargetClass;
use serde::{Deserialize, Serialize};

/// Optical surface interaction properties per target or barrier class.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OpticalSurfaceMaterial {
    pub r0_reflectance: f64,
    pub dispersion_factor: f64,
    pub absorption_ratio: f64,
    pub harmonic_threshold_k: f64,
}

impl OpticalSurfaceMaterial {
    pub fn for_target_class(class: TargetClass) -> Self {
        match class {
            TargetClass::SurveyReflector => Self {
                r0_reflectance: 0.94,
                dispersion_factor: 0.02,
                absorption_ratio: 0.03,
                harmonic_threshold_k: 0.1,
            },
            TargetClass::Sensor => Self {
                r0_reflectance: 0.32,
                dispersion_factor: 0.18,
                absorption_ratio: 0.68,
                harmonic_threshold_k: 0.5,
            },
            TargetClass::Drone => Self {
                r0_reflectance: 0.45,
                dispersion_factor: 0.12,
                absorption_ratio: 0.55,
                harmonic_threshold_k: 0.4,
            },
            TargetClass::Banner => Self {
                r0_reflectance: 0.15,
                dispersion_factor: 0.35,
                absorption_ratio: 0.85,
                harmonic_threshold_k: 0.25,
            },
            TargetClass::MechanicalPlate => Self {
                r0_reflectance: 0.62,
                dispersion_factor: 0.08,
                absorption_ratio: 0.38,
                harmonic_threshold_k: 0.6,
            },
            TargetClass::PowerSwitch => Self {
                r0_reflectance: 0.40,
                dispersion_factor: 0.10,
                absorption_ratio: 0.60,
                harmonic_threshold_k: 0.3,
            },
            TargetClass::DelayedCausalTrigger => Self {
                r0_reflectance: 0.72,
                dispersion_factor: 0.22,
                absorption_ratio: 0.28,
                harmonic_threshold_k: 0.75,
            },
            TargetClass::OptionalCollectible => Self {
                r0_reflectance: 0.88,
                dispersion_factor: 0.40,
                absorption_ratio: 0.12,
                harmonic_threshold_k: 0.2,
            },
        }
    }

    pub fn reflected_energy(&self, incident: pr_math::Vec3, normal: pr_math::Vec3, input_k: f64) -> f64 {
        let fresnel = fresnel_reflectance_schlick(incident, normal, self.r0_reflectance);
        (input_k * fresnel * (1.0 - self.absorption_ratio)).max(0.0)
    }
}
