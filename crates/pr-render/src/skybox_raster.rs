use crate::framebuffer::Framebuffer;
use crate::raster::RenderCamera;
use pr_math::value_noise_3d;
use pr_world::WeatherProfile;
use serde::{Deserialize, Serialize};

/// Configuration controlling procedural sky dome gradient, distant city haze, and weather streaks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkyboxConfig {
    pub sun_azimuth_rad: f64,
    pub sun_elevation_rad: f64,
    pub cloud_density: f64,
    pub silhouette_layers: usize,
    pub draw_wind_streaks: bool,
    pub seed: u64,
}

impl Default for SkyboxConfig {
    fn default() -> Self {
        Self {
            sun_azimuth_rad: -0.45,
            sun_elevation_rad: 0.34,
            cloud_density: 0.52,
            silhouette_layers: 3,
            draw_wind_streaks: true,
            seed: 2026,
        }
    }
}

/// Statistics describing skybox pixels populated before foreground geometry compositing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkyboxPassMetrics {
    pub sky_pixels: usize,
    pub silhouette_pixels: usize,
    pub cloud_band_intensity_avg: f32,
    pub sun_halo_visible: bool,
}

fn f32_to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Renders procedural sky dome gradient, sun disk + corona halo, multi-octave cloud bands,
/// and multi-ridge elevated city silhouette horizons directly into background pixels (`depth == INFINITY`).
pub fn render_procedural_skybox(
    fb: &mut Framebuffer,
    cam: &RenderCamera,
    weather: &WeatherProfile,
    cfg: &SkyboxConfig,
    tick: u32,
) -> SkyboxPassMetrics {
    let w = fb.width.max(1);
    let h = fb.height.max(1);
    let aspect = w as f64 / h as f64;
    let half_tan_v = (cam.fov_deg.to_radians() * 0.5).tan().max(0.1);
    let half_tan_h = half_tan_v * aspect;

    let fwd = (cam.look_at - cam.position).normalized();
    let right = fwd.cross(pr_math::Vec3::UNIT_Y);
    let right = if right.length_sq() > 1e-9 {
        right.normalized()
    } else {
        pr_math::Vec3::UNIT_X
    };
    let up = right.cross(fwd).normalized();

    let sun_dir = pr_math::Vec3::new(
        cfg.sun_azimuth_rad.sin() * cfg.sun_elevation_rad.cos(),
        cfg.sun_elevation_rad.sin(),
        -cfg.sun_azimuth_rad.cos() * cfg.sun_elevation_rad.cos(),
    )
    .normalized();

    let sun_halo_visible = fwd.dot(sun_dir) > 0.25;
    let tick_drift = tick as f64 * 0.008;
    let mut sky_pixels = 0usize;
    let mut silhouette_pixels = 0usize;
    let mut cloud_sum = 0.0_f64;

    for py in 0..h {
        let ndc_y = 1.0 - 2.0 * ((py as f64 + 0.5) / h as f64);
        for px in 0..w {
            let idx = py * w + px;
            if fb.depth_u[idx].is_finite() {
                continue;
            }
            let ndc_x = 2.0 * ((px as f64 + 0.5) / w as f64) - 1.0;
            let ray = (fwd + right * (ndc_x * half_tan_h) + up * (ndc_y * half_tan_v)).normalized();

            let elev = ray.y.clamp(-1.0, 1.0);
            let t_sky = (elev * 0.5 + 0.5).powf(0.75) as f32;
            let mut r = weather.sky_horizon_rgb[0] * (1.0 - t_sky) + weather.sky_top_rgb[0] * t_sky;
            let mut g = weather.sky_horizon_rgb[1] * (1.0 - t_sky) + weather.sky_top_rgb[1] * t_sky;
            let mut b = weather.sky_horizon_rgb[2] * (1.0 - t_sky) + weather.sky_top_rgb[2] * t_sky;

            // Sun disk & soft atmospheric scatter corona.
            let cos_sun = ray.dot(sun_dir).clamp(-1.0, 1.0);
            if cos_sun > 0.0 {
                let halo = cos_sun.powi(18) as f32 * 0.55 + cos_sun.powi(180) as f32 * 0.85;
                r = (r + halo * 1.05).min(1.0);
                g = (g + halo * 0.86).min(1.0);
                b = (b + halo * 0.62).min(1.0);
            }

            // Procedural drifting alto-stratus cloud strata above the horizon.
            if elev > 0.02 && cfg.cloud_density > 0.01 {
                let inv_y = (1.0 / (elev + 0.14)).min(6.0);
                let cx = ray.x * inv_y * 1.2 + tick_drift;
                let cz = ray.z * inv_y * 1.2;
                let n1 = value_noise_3d(cx, elev * 4.0, cz, cfg.seed);
                let n2 = value_noise_3d(cx * 2.3 + 7.1, elev * 7.0, cz * 2.3, cfg.seed ^ 0x55AA);
                let cloud = ((n1 * 0.68 + n2 * 0.32) - (0.66 - cfg.cloud_density * 0.32)) * 2.8;
                let alpha = (cloud.clamp(0.0, 1.0) * (1.0 - elev * 0.35)) as f32;
                cloud_sum += alpha as f64;
                r = r * (1.0 - alpha) + weather.fog_color_rgb[0] * 1.08 * alpha;
                g = g * (1.0 - alpha) + weather.fog_color_rgb[1] * 1.06 * alpha;
                b = b * (1.0 - alpha) + weather.fog_color_rgb[2] * 1.04 * alpha;
            }

            // Distant background city silhouette stepped ridge layers along lower horizon.
            let az = ray.x.atan2(-ray.z);
            for layer in 0..cfg.silhouette_layers.min(4) {
                let freq = 7.0 + layer as f64 * 6.0;
                let h_noise = value_noise_3d(
                    (az * freq).floor() * 0.45,
                    layer as f64 * 11.0,
                    0.0,
                    cfg.seed ^ (layer as u64 + 19),
                );
                let ridge_top = -0.06 + h_noise * (0.14 - layer as f64 * 0.025);
                if elev < ridge_top {
                    let shade = 0.22 + layer as f32 * 0.14;
                    r = weather.fog_color_rgb[0] * shade + 0.06;
                    g = weather.fog_color_rgb[1] * shade + 0.07;
                    b = weather.fog_color_rgb[2] * shade + 0.09;
                    silhouette_pixels += 1;
                    break;
                }
            }

            // Below-horizon fog basin gradient.
            if elev < -0.18 {
                let abyss = ((-elev - 0.18) / 0.82).clamp(0.0, 1.0) as f32;
                r = r * (1.0 - abyss * 0.55) + weather.fog_color_rgb[0] * abyss * 0.4;
                g = g * (1.0 - abyss * 0.55) + weather.fog_color_rgb[1] * abyss * 0.4;
                b = b * (1.0 - abyss * 0.55) + weather.fog_color_rgb[2] * abyss * 0.4;
            }

            fb.color[idx] = [f32_to_u8(r), f32_to_u8(g), f32_to_u8(b), 255];
            sky_pixels += 1;
        }
    }

    // Translucent wind-driven mist / rain streaks when crosswind is non-trivial.
    let wind_speed = weather.base_wind.length();
    if cfg.draw_wind_streaks && wind_speed > 2.0 {
        let streak_count = ((wind_speed * 3.0) as usize).clamp(8, 36);
        let slope_x = (weather.base_wind.x.clamp(-14.0, 14.0) * 1.6) as i32;
        for i in 0..streak_count {
            let hx = ((i as u64).wrapping_mul(2654435761) ^ (tick as u64 * 131)) % w as u64;
            let hy = ((i as u64).wrapping_mul(19349663) ^ (tick as u64 * 409)) % h as u64;
            let x0 = hx as i32;
            let y0 = hy as i32;
            fb.draw_line(
                x0,
                y0,
                x0 + slope_x,
                y0 + 18,
                [215, 226, 238, 96],
                1,
            );
        }
    }

    SkyboxPassMetrics {
        sky_pixels,
        silhouette_pixels,
        cloud_band_intensity_avg: if sky_pixels > 0 {
            (cloud_sum / sky_pixels as f64) as f32
        } else {
            0.0
        },
        sun_halo_visible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Vec3;

    #[test]
    fn procedural_skybox_fills_horizon_and_silhouettes() {
        let mut fb = Framebuffer::new(160, 90).expect("valid framebuffer");
        let cam = RenderCamera::from_yaw_pitch(Vec3::new(0.0, 3.0, 8.0), 0.0, 0.0, 62.0, 28.0, 0.2);
        let weather = WeatherProfile {
            base_wind: Vec3::new(7.5, 0.0, 0.0),
            gust_amplitude: Vec3::ZERO,
            gust_period_ticks: 150,
            spatial_turbulence: 0.4,
            mist_density: 0.01,
            fog_color_rgb: [0.64, 0.72, 0.78],
            sky_top_rgb: [0.14, 0.26, 0.46],
            sky_horizon_rgb: [0.82, 0.64, 0.48],
        };
        let metrics = render_procedural_skybox(&mut fb, &cam, &weather, &SkyboxConfig::default(), 42);
        assert_eq!(metrics.sky_pixels, 160 * 90);
        assert!(metrics.silhouette_pixels > 100);
        assert!(metrics.sun_halo_visible);
    }
}
