use crate::config::ScopeSettings;
use crate::sway::ScopeSwayState;
use pr_world::WeatherProfile;
use serde::{Deserialize, Serialize};

/// Statistical stability audit comparing sway excursions under free aim, hold breath, and reduced shake.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SwayStabilityProfile {
    pub ticks_sampled: u32,
    pub free_aim_rms_mrad: f64,
    pub breath_hold_rms_mrad: f64,
    pub reduced_shake_rms_mrad: f64,
    pub hold_stabilization_gain: f64,
    pub reduced_shake_attenuation: f64,
}

fn measure_sway_rms_mrad(
    ticks: u32,
    hold_breath: bool,
    horizontal_speed: f64,
    weather: &WeatherProfile,
    settings: &ScopeSettings,
) -> f64 {
    let mut sway = ScopeSwayState::default();
    let mut sum_sq = 0.0_f64;
    let n = ticks.max(1);
    for t in 0..n {
        sway.step(t, hold_breath, horizontal_speed, weather, settings);
        let mag_mrad = sway.current_offset_rad.length() * 1000.0;
        sum_sq += mag_mrad * mag_mrad;
    }
    (sum_sq / n as f64).sqrt()
}

/// Evaluates empirical RMS scope micro-tremor across free-aim, breath-hold, and reduced-shake modes.
pub fn analyze_sway_stability(
    weather: &WeatherProfile,
    base_settings: &ScopeSettings,
    sample_ticks: u32,
) -> SwayStabilityProfile {
    let n = sample_ticks.max(60);
    let mut std_settings = base_settings.clone();
    std_settings.reduced_shake = false;

    let mut reduced_settings = base_settings.clone();
    reduced_settings.reduced_shake = true;

    let free_rms = measure_sway_rms_mrad(n, false, 0.0, weather, &std_settings);
    let hold_rms = measure_sway_rms_mrad(n, true, 0.0, weather, &std_settings);
    let red_rms = measure_sway_rms_mrad(n, false, 0.0, weather, &reduced_settings);

    SwayStabilityProfile {
        ticks_sampled: n,
        free_aim_rms_mrad: free_rms,
        breath_hold_rms_mrad: hold_rms,
        reduced_shake_rms_mrad: red_rms,
        hold_stabilization_gain: free_rms / hold_rms.max(1e-6),
        reduced_shake_attenuation: red_rms / free_rms.max(1e-6),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Vec3;

    #[test]
    fn hold_breath_and_reduced_shake_measurably_reduce_scope_sway_rms() {
        let weather = WeatherProfile {
            base_wind: Vec3::new(6.0, 0.0, 0.0),
            gust_amplitude: Vec3::new(2.0, 0.0, 0.0),
            gust_period_ticks: 140,
            spatial_turbulence: 0.8,
            mist_density: 0.01,
            fog_color_rgb: [0.5, 0.5, 0.6],
            sky_top_rgb: [0.1, 0.2, 0.3],
            sky_horizon_rgb: [0.6, 0.7, 0.8],
        };
        let profile = analyze_sway_stability(&weather, &ScopeSettings::default(), 180);
        assert!(profile.breath_hold_rms_mrad < profile.free_aim_rms_mrad);
        assert!(profile.reduced_shake_rms_mrad < profile.free_aim_rms_mrad);
        assert!(profile.hold_stabilization_gain > 1.2);
    }
}
