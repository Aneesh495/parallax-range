use crate::config::{PulsePhysicsConfig, ScopeSettings, ZoomStep};
use crate::sway::ScopeSwayState;
use pr_world::WeatherProfile;
use serde::{Deserialize, Serialize};

/// Discrete scope turret click-dial increments in milliradians (`0.25 mrad` per click).
pub const TURRET_CLICK_STEP_MRAD: f64 = 0.25;

/// Recommended optical scope calibration derived from rangefinder slant range & wind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeCalibrationSolution {
    pub slant_range_u: f64,
    pub crosswind_x_u_per_t: f64,
    pub raw_elevation_mrad: f64,
    pub turret_elevation_clicks: i32,
    pub snapped_zero_mrad: f64,
    pub residual_error_mrad: f64,
    pub recommended_zoom: ZoomStep,
    pub estimated_sway_rms_mrad: f64,
    pub hold_breath_budget_ticks: u32,
}

/// Computes quantized `0.25 mrad` zeroing dial clicks and optical zoom tier for a shot at
/// `(slant_range_u, crosswind_x)` under `config` and `weather`.
pub fn compute_scope_turret_calibration(
    slant_range_u: f64,
    crosswind_x: f64,
    config: &PulsePhysicsConfig,
    weather: &WeatherProfile,
) -> ScopeCalibrationSolution {
    let range = slant_range_u.clamp(4.0, 220.0);
    let speed = config.pulse_speed_u_per_t.max(1.0);
    let flight_t = range / speed;
    let drop_u = 0.5 * config.pulse_gravity_u_per_t2 * flight_t * flight_t;
    let raw_mrad = (drop_u / range).atan() * 1000.0;

    let clicks = (raw_mrad / TURRET_CLICK_STEP_MRAD).round() as i32;
    let snapped = clicks as f64 * TURRET_CLICK_STEP_MRAD;
    let residual = raw_mrad - snapped;

    let recommended_zoom = if range < 24.0 {
        ZoomStep::X1
    } else if range < 52.0 {
        ZoomStep::X2_5
    } else if range < 96.0 {
        ZoomStep::X6
    } else {
        ZoomStep::X12
    };

    let mut sway = ScopeSwayState::default();
    let settings = ScopeSettings {
        zoom: recommended_zoom,
        ..Default::default()
    };
    let mut sum_sq = 0.0_f64;
    let mut usable_breath_ticks = 0u32;
    for tick in 0..120u32 {
        sway.step(tick, true, 0.0, weather, &settings);
        if sway.breath_stamina > 0.15 {
            usable_breath_ticks += 1;
        }
        let mag_mrad = sway.current_offset_rad.length() * 1000.0;
        sum_sq += mag_mrad * mag_mrad;
    }

    ScopeCalibrationSolution {
        slant_range_u: range,
        crosswind_x_u_per_t: crosswind_x,
        raw_elevation_mrad: raw_mrad,
        turret_elevation_clicks: clicks,
        snapped_zero_mrad: snapped,
        residual_error_mrad: residual,
        recommended_zoom,
        estimated_sway_rms_mrad: (sum_sq / 120.0).sqrt(),
        hold_breath_budget_ticks: usable_breath_ticks,
    }
}

/// Applies `clicks` of discrete turret adjustment (`+` raises pulse arc, `-` lowers) clamped to `[-40..=80]`.
pub fn step_turret_zero_clicks(settings: &mut ScopeSettings, clicks: i32) -> f64 {
    let delta = clicks as f64 * TURRET_CLICK_STEP_MRAD;
    settings.zero_elevation_mrad = (settings.zero_elevation_mrad + delta).clamp(-40.0, 80.0);
    settings.zero_elevation_mrad
}

/// Estimates windage reticle lead marks (`mrad`) across current scope magnification.
pub fn windage_reticle_ticks_mrad(
    slant_range_u: f64,
    crosswind_x: f64,
    config: &PulsePhysicsConfig,
) -> f64 {
    let r = slant_range_u.clamp(4.0, 220.0);
    let t = r / config.pulse_speed_u_per_t.max(1.0);
    let drift_u = 0.5 * (crosswind_x * 0.65) * t * t;
    (-drift_u / r).atan() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Vec3;

    #[test]
    fn turret_calibration_clicks_snap_and_scale_with_range() {
        let cfg = PulsePhysicsConfig::default();
        let weather = WeatherProfile {
            base_wind: Vec3::new(4.0, 0.0, 0.0),
            gust_amplitude: Vec3::ZERO,
            gust_period_ticks: 120,
            spatial_turbulence: 0.0,
            mist_density: 0.005,
            fog_color_rgb: [0.5, 0.5, 0.6],
            sky_top_rgb: [0.1, 0.2, 0.3],
            sky_horizon_rgb: [0.6, 0.7, 0.8],
        };
        let cal_near = compute_scope_turret_calibration(20.0, 4.0, &cfg, &weather);
        let cal_far = compute_scope_turret_calibration(110.0, 4.0, &cfg, &weather);
        assert!(cal_far.turret_elevation_clicks > cal_near.turret_elevation_clicks);
        assert!(cal_near.residual_error_mrad.abs() <= TURRET_CLICK_STEP_MRAD * 0.5 + 1e-9);
        assert_eq!(cal_far.recommended_zoom, ZoomStep::X12);

        let mut settings = ScopeSettings::default();
        let z = step_turret_zero_clicks(&mut settings, cal_far.turret_elevation_clicks);
        assert!((z - cal_far.snapped_zero_mrad).abs() < 1e-9);
        assert!(windage_reticle_ticks_mrad(80.0, 6.0, &cfg) < 0.0);
    }
}
