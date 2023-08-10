use crate::framebuffer::{Framebuffer, RenderError};
use crate::raster::{RenderCamera, render_level_scene};
use pr_math::Vec3;
use pr_world::{LevelManifest, WeatherProfile};
use serde::{Deserialize, Serialize};

/// Equirectangular panoramic environment radiance lookup map generated from chapter sky & skyline props.
#[derive(Debug, Clone)]
pub struct PanoramaEnvironmentMap {
    pub width: usize,
    pub height: usize,
    pub texels_rgb: Vec<[f32; 3]>,
}

/// Summary report emitted alongside multi-angle diorama contact sheet generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanoramaRenderStats {
    pub level_id: String,
    pub total_angles: usize,
    pub sheet_width: usize,
    pub sheet_height: usize,
    pub mean_sky_luminance: f32,
    pub total_triangles_across_views: usize,
}

fn eval_rayleigh_mie_sky(dir: Vec3, sun_dir: Vec3, weather: &WeatherProfile) -> [f32; 3] {
    let elev = dir.y.clamp(-1.0, 1.0);
    let t_sky = (elev.max(0.0)).powf(0.62) as f32;
    let base_r = weather.sky_horizon_rgb[0] * (1.0 - t_sky) + weather.sky_top_rgb[0] * t_sky;
    let base_g = weather.sky_horizon_rgb[1] * (1.0 - t_sky) + weather.sky_top_rgb[1] * t_sky;
    let base_b = weather.sky_horizon_rgb[2] * (1.0 - t_sky) + weather.sky_top_rgb[2] * t_sky;

    let cos_theta = dir.dot(sun_dir).clamp(-1.0, 1.0);
    let mie = if cos_theta > 0.0 {
        (cos_theta.powi(24) * 0.65 + cos_theta.powi(220) * 1.1) as f32
    } else {
        0.0
    };

    let mut r = base_r + mie * 1.05;
    let mut g = base_g + mie * 0.88;
    let mut b = base_b + mie * 0.64;

    // Below-rooftop warm urban sodium haze gradient in deeper canyon levels.
    if elev < 0.0 {
        let down = (-elev).clamp(0.0, 1.0) as f32;
        let canyon_r = weather.fog_color_rgb[0] * 0.55 + 0.14;
        let canyon_g = weather.fog_color_rgb[1] * 0.48 + 0.10;
        let canyon_b = weather.fog_color_rgb[2] * 0.45 + 0.08;
        r = r * (1.0 - down * 0.72) + canyon_r * (down * 0.72);
        g = g * (1.0 - down * 0.72) + canyon_g * (down * 0.72);
        b = b * (1.0 - down * 0.72) + canyon_b * (down * 0.72);
    }

    [r.clamp(0.0, 2.5), g.clamp(0.0, 2.5), b.clamp(0.0, 2.5)]
}

impl PanoramaEnvironmentMap {
    /// Bakes a 360-degree equirectangular radiance map incorporating skyline spire azimuth shadows.
    pub fn build(level: &LevelManifest, width: usize, height: usize, sun_dir: Vec3) -> Self {
        let w = width.clamp(32, 1024);
        let h = height.clamp(16, 512);
        let sun = sun_dir.normalized();
        let mut texels = vec![[0.0_f32; 3]; w * h];

        // Precompute angular silhouette envelope contributed by `level.skyline_props`.
        let mut spire_az_ranges: Vec<(f64, f64, f64, [f32; 3])> = Vec::with_capacity(level.skyline_props.len());
        for p in &level.skyline_props {
            let horiz = (p.position.x * p.position.x + p.position.z * p.position.z).sqrt().max(1.0);
            let az = p.position.z.atan2(p.position.x);
            let half_ang = ((p.scale.x.max(p.scale.z) * 0.6) / horiz).clamp(0.02, 0.45);
            let top_y = p.position.y + p.scale.y * 0.5;
            let elev_top = (top_y / horiz).atan();
            spire_az_ranges.push((az, half_ang, elev_top, p.color_rgb));
        }

        for py in 0..h {
            let v = (py as f64 + 0.5) / h as f64;
            let phi = (0.5 - v) * std::f64::consts::PI;
            let cos_p = phi.cos();
            let sin_p = phi.sin();

            for px in 0..w {
                let u = (px as f64 + 0.5) / w as f64;
                let theta = (u - 0.5) * std::f64::consts::TAU;
                let dir = Vec3::new(theta.cos() * cos_p, sin_p, theta.sin() * cos_p).normalized();
                let mut col = eval_rayleigh_mie_sky(dir, sun, &level.weather);

                for &(az, half_ang, elev_top, tint) in &spire_az_ranges {
                    let mut d_az = theta - az;
                    while d_az > std::f64::consts::PI {
                        d_az -= std::f64::consts::TAU;
                    }
                    while d_az < -std::f64::consts::PI {
                        d_az += std::f64::consts::TAU;
                    }
                    if d_az.abs() <= half_ang && phi <= elev_top {
                        let haze = 0.45_f32;
                        col = [
                            tint[0] * (1.0 - haze) + level.weather.fog_color_rgb[0] * haze,
                            tint[1] * (1.0 - haze) + level.weather.fog_color_rgb[1] * haze,
                            tint[2] * (1.0 - haze) + level.weather.fog_color_rgb[2] * haze,
                        ];
                    }
                }
                texels[py * w + px] = col;
            }
        }

        Self {
            width: w,
            height: h,
            texels_rgb: texels,
        }
    }

    /// Bilinearly samples panoramic irradiance along world direction `dir`.
    pub fn sample_direction(&self, dir: Vec3) -> [f32; 3] {
        let d = dir.normalized();
        let theta = d.z.atan2(d.x);
        let phi = d.y.clamp(-1.0, 1.0).asin();
        let u = (theta / std::f64::consts::TAU + 0.5).rem_euclid(1.0);
        let v = (0.5 - phi / std::f64::consts::PI).clamp(0.0, 1.0);

        let fx = u * (self.width - 1) as f64;
        let fy = v * (self.height - 1) as f64;
        let x0 = fx.floor() as usize;
        let y0 = fy.floor() as usize;
        let x1 = (x0 + 1).min(self.width - 1);
        let y1 = (y0 + 1).min(self.height - 1);
        let tx = (fx - x0 as f64) as f32;
        let ty = (fy - y0 as f64) as f32;

        let c00 = self.texels_rgb[y0 * self.width + x0];
        let c10 = self.texels_rgb[y0 * self.width + x1];
        let c01 = self.texels_rgb[y1 * self.width + x0];
        let c11 = self.texels_rgb[y1 * self.width + x1];

        let mut out = [0.0_f32; 3];
        for k in 0..3 {
            let top = c00[k] * (1.0 - tx) + c10[k] * tx;
            let bot = c01[k] * (1.0 - tx) + c11[k] * tx;
            out[k] = top * (1.0 - ty) + bot * ty;
        }
        out
    }

    /// Converts the baked equirectangular map into an inspection `Framebuffer`.
    pub fn to_framebuffer(&self) -> Result<Framebuffer, RenderError> {
        let mut fb = Framebuffer::new(self.width, self.height)?;
        for (i, rgb) in self.texels_rgb.iter().enumerate() {
            let r = (rgb[0] / (1.0 + rgb[0])).clamp(0.0, 1.0);
            let g = (rgb[1] / (1.0 + rgb[1])).clamp(0.0, 1.0);
            let b = (rgb[2] / (1.0 + rgb[2])).clamp(0.0, 1.0);
            fb.color[i] = [
                (r * 255.0) as u8,
                (g * 255.0) as u8,
                (b * 255.0) as u8,
                255,
            ];
        }
        Ok(fb)
    }
}

/// Renders a 2x2 elevated-city oblique contact sheet across 4 vantage azimuths around `level`.
pub fn render_district_contact_sheet(
    level: &LevelManifest,
    tile_w: usize,
    tile_h: usize,
) -> Result<(Framebuffer, PanoramaRenderStats), RenderError> {
    let w = tile_w.clamp(96, 640);
    let h = tile_h.clamp(54, 360);
    let mut sheet = Framebuffer::new(w * 2, h * 2)?;

    let focus = level
        .targets
        .first()
        .map(|t| (t.base_position + level.spawn.position) * 0.5)
        .unwrap_or(Vec3::new(0.0, 2.0, -20.0));

    let vantages = [
        level.spawn.position + Vec3::new(-16.0, 12.0, 16.0),
        level.spawn.position + Vec3::new(18.0, 14.0, 14.0),
        focus + Vec3::new(-22.0, 16.0, -18.0),
        focus + Vec3::new(22.0, 18.0, -20.0),
    ];

    let mut total_tris = 0usize;
    for (idx, pos) in vantages.into_iter().enumerate() {
        let cam = RenderCamera {
            position: pos,
            look_at: focus,
            fov_deg: 62.0,
            focal_distance_u: pos.distance(focus),
            dof_aperture: 0.14,
        };
        let (tile, stats) =
            render_level_scene(level, &cam, w, h, 0.0, None, None, None, None)?;
        total_tris += stats.triangles_submitted;

        let ox = (idx % 2) * w;
        let oy = (idx / 2) * h;
        for y in 0..h {
            for x in 0..w {
                let src_idx = y * w + x;
                let dst_idx = (oy + y) * sheet.width + (ox + x);
                sheet.color[dst_idx] = tile.color[src_idx];
            }
        }
    }

    let env = PanoramaEnvironmentMap::build(
        level,
        96,
        48,
        Vec3::new(0.45, 0.82, 0.35),
    );
    let mean_lum = env
        .texels_rgb
        .iter()
        .map(|c| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2])
        .sum::<f32>()
        / env.texels_rgb.len().max(1) as f32;

    let sheet_width = sheet.width;
    let sheet_height = sheet.height;

    Ok((
        sheet,
        PanoramaRenderStats {
            level_id: level.id.clone(),
            total_angles: 4,
            sheet_width,
            sheet_height,
            mean_sky_luminance: mean_lum,
            total_triangles_across_views: total_tris,
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::{Aabb, CameraTimeline, Quat};
    use pr_world::*;

    #[test]
    fn panorama_environment_and_contact_sheet_render_cleanly() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "pano_test".into(),
            title: "Pano".into(),
            subtitle: "Pano".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.005,
                fog_color_rgb: [0.6, 0.68, 0.78],
                sky_top_rgb: [0.16, 0.28, 0.50],
                sky_horizon_rgb: [0.84, 0.68, 0.56],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 6.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-80.0), Vec3::splat(80.0)),
            platforms: vec![PlatformBlock {
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-8.0, -1.5, -8.0), Vec3::new(8.0, 0.0, 8.0)),
                color_rgb: [0.3, 0.3, 0.35],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag { nodes: vec![] },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![SkylineProp {
                id: "spire0".into(),
                position: Vec3::new(60.0, 12.0, -40.0),
                scale: Vec3::new(12.0, 60.0, 12.0),
                rotation: Quat::IDENTITY,
                color_rgb: [0.22, 0.28, 0.36],
            }],
            author_notes: String::new(),
        };

        let pano = PanoramaEnvironmentMap::build(&level, 96, 48, Vec3::new(0.4, 0.8, 0.3));
        let zenith = pano.sample_direction(Vec3::UNIT_Y);
        assert!(zenith[2] > 0.1);
        let fb = pano.to_framebuffer().expect("fb");
        assert_eq!(fb.width, 96);

        let (sheet, stats) = render_district_contact_sheet(&level, 128, 72).expect("contact sheet");
        assert_eq!(sheet.width, 256);
        assert_eq!(sheet.height, 144);
        assert_eq!(stats.total_angles, 4);
    }
}
