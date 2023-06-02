use pr_math::{Vec3, value_noise_2d};
use pr_world::WeatherProfile;
use serde::{Deserialize, Serialize};

/// Evaluates height-dependent boundary-layer wind shear and vortex eddies across rooftops.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindShearSample {
    pub position: Vec3,
    pub velocity_u_per_t2: Vec3,
    pub boundary_layer_factor: f64,
    pub turbulence_magnitude: f64,
}

/// Computes boundary-layer scaled wind shear above rooftop altitude `deck_y`.
pub fn sample_boundary_layer_wind(
    weather: &WeatherProfile,
    pos: Vec3,
    deck_y: f64,
    tick_f: f64,
) -> WindShearSample {
    let h = (pos.y - deck_y).max(0.0);
    // Logarithmic-like shear profile saturating around +12 U above deck.
    let bl_factor = 0.55 + 0.45 * (1.0 - (-h / 4.5).exp());
    let period = weather.gust_period_ticks.max(1) as f64;
    let gust = weather.gust_amplitude * (std::f64::consts::TAU * (tick_f / period)).sin();
    let eddy_x = value_noise_2d(pos.x * 0.06 + tick_f * 0.008, pos.z * 0.06, 0xE001) - 0.5;
    let eddy_z = value_noise_2d(pos.x * 0.06, pos.z * 0.06 + tick_f * 0.008, 0xE002) - 0.5;
    let turb = Vec3::new(eddy_x, 0.0, eddy_z) * (2.0 * weather.spatial_turbulence);

    let vel = (weather.base_wind + gust + turb) * bl_factor;
    WindShearSample {
        position: pos,
        velocity_u_per_t2: vel,
        boundary_layer_factor: bl_factor,
        turbulence_magnitude: turb.length(),
    }
}

/// Samples a vertical wind-vane profile from `y_start` to `y_end` for HUD & editor overlays.
pub fn sample_wind_column(
    weather: &WeatherProfile,
    x: f64,
    z: f64,
    y_start: f64,
    y_end: f64,
    steps: usize,
    tick_f: f64,
) -> Vec<WindShearSample> {
    let n = steps.max(2);
    (0..n)
        .map(|i| {
            let y = y_start + (y_end - y_start) * (i as f64 / (n - 1) as f64);
            sample_boundary_layer_wind(weather, Vec3::new(x, y, z), y_start, tick_f)
        })
        .collect()
}
