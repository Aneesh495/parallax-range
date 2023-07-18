use crate::bloom_dof::compute_coc_factor;
use crate::framebuffer::{Framebuffer, RenderError};
use crate::raster::RenderCamera;
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

/// Diagnostic false-color visualization modes supported by the renderer debug pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderDebugView {
    LinearDepthHeatmap,
    DofCircleOfConfusion,
    TargetDensityTiles,
}

fn turbo_colormap(t: f32) -> [u8; 4] {
    let u = t.clamp(0.0, 1.0);
    let r = (0.135 + 3.2 * (u - 0.35).max(0.0)).min(1.0);
    let g = (1.0 - ((u - 0.52).abs() * 2.1)).clamp(0.05, 1.0);
    let b = (1.0 - 2.4 * (u - 0.15).max(0.0)).clamp(0.05, 1.0);
    [(r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8, 255]
}

/// Converts linear depth buffer (`depth_u`) into a false-color turbo depth visualization.
pub fn render_depth_heatmap(src: &Framebuffer, max_range_u: f32) -> Result<Framebuffer, RenderError> {
    let mut out = Framebuffer::new(src.width, src.height)?;
    let max_d = max_range_u.max(5.0);
    for (i, &d) in src.depth_u.iter().enumerate() {
        out.depth_u[i] = d;
        out.color[i] = if d.is_finite() {
            let norm = 1.0 - (d / max_d).clamp(0.0, 1.0);
            turbo_colormap(norm)
        } else {
            [14, 18, 28, 255]
        };
    }
    Ok(out)
}

/// Visualizes Circle-of-Confusion focus zone: green=sharp focal plane, cyan=near, amber=far.
pub fn render_coc_focus_map(
    src: &Framebuffer,
    cam: &RenderCamera,
) -> Result<Framebuffer, RenderError> {
    let mut out = Framebuffer::new(src.width, src.height)?;
    let focal = cam.focal_distance_u as f32;
    let aperture = cam.dof_aperture as f32;

    for (i, &d) in src.depth_u.iter().enumerate() {
        out.depth_u[i] = d;
        if !d.is_finite() {
            out.color[i] = [18, 22, 34, 255];
            continue;
        }
        let coc = compute_coc_factor(d, focal, aperture);
        if coc < 0.08 {
            out.color[i] = [65, 240, 130, 255];
        } else if d < focal {
            let k = coc.clamp(0.0, 1.0);
            out.color[i] = [
                (65.0 * (1.0 - k)) as u8,
                (190.0 + 50.0 * k) as u8,
                255,
                255,
            ];
        } else {
            let k = coc.clamp(0.0, 1.0);
            out.color[i] = [255, (215.0 - 110.0 * k) as u8, (90.0 * (1.0 - k)) as u8, 255];
        }
    }
    Ok(out)
}

/// Estimates coarse screen-space scene complexity tiles (`16x16` px blocks) for level entities.
pub fn render_complexity_tile_heatmap(
    level: &LevelManifest,
    cam: &RenderCamera,
    width: usize,
    height: usize,
) -> Result<Framebuffer, RenderError> {
    let mut fb = Framebuffer::new(width, height)?;
    let tile = 16usize;
    let cols = width.div_ceil(tile);
    let rows = height.div_ceil(tile);
    let mut counts = vec![0usize; cols * rows];

    let vp = cam.view_proj(width as f64 / height.max(1) as f64);
    for t in &level.targets {
        if let Some((sx, sy, _)) = crate::raster::project_point_to_screen(
            vp,
            cam.position,
            t.base_position,
            width,
            height,
        ) {
            let cx = ((sx as isize / tile as isize).clamp(0, cols as isize - 1)) as usize;
            let cy = ((sy as isize / tile as isize).clamp(0, rows as isize - 1)) as usize;
            counts[cy * cols + cx] += 2;
        }
    }
    for o in &level.obstacles {
        if let Some((sx, sy, _)) = crate::raster::project_point_to_screen(
            vp,
            cam.position,
            o.bounds.center(),
            width,
            height,
        ) {
            let cx = ((sx as isize / tile as isize).clamp(0, cols as isize - 1)) as usize;
            let cy = ((sy as isize / tile as isize).clamp(0, rows as isize - 1)) as usize;
            counts[cy * cols + cx] += 1;
        }
    }

    let max_c = counts.iter().copied().max().unwrap_or(1).max(1) as f32;
    for ry in 0..rows {
        for rx in 0..cols {
            let heat = counts[ry * cols + rx] as f32 / max_c;
            let rgba = turbo_colormap(heat);
            fb.fill_rect(
                (rx * tile) as i32,
                (ry * tile) as i32,
                tile as i32,
                tile as i32,
                rgba,
                0.9,
            );
        }
    }
    Ok(fb)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raster::render_level_scene;
    use pr_math::{Aabb, CameraTimeline, Quat, Vec3};
    use pr_world::*;

    #[test]
    fn debug_views_generate_depth_coc_and_complexity_buffers() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "dbg_view".into(),
            title: "Dbg".into(),
            subtitle: "Dbg".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 25.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 120,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.004,
                fog_color_rgb: [0.5, 0.6, 0.7],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.6, 0.7, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 5.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-60.0), Vec3::splat(60.0)),
            platforms: vec![PlatformBlock {
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-8.0, -1.5, -8.0), Vec3::new(8.0, 0.0, 8.0)),
                color_rgb: [0.3, 0.3, 0.35],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "s".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 2.0, -20.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 1.0 },
                periodic_track: Default::default(),
                scripted_route_id: None,
                starts_gate_id: None,
                required_gate_window: None,
                toggles_screen_ids: vec![],
                toggles_field_ids: vec![],
                optional: false,
                min_bounces_required: 0,
                reflector_gain: 1.0,
                delayed_emitter: None,
                pinned_geometry: PinnedTargetGeometry {
                    anchor_local: Vec3::ZERO,
                    wireframe_half_extents: Vec3::splat(1.0),
                    callout_label: "S".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.8, 0.9],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag { nodes: vec![] },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let cam = RenderCamera::from_yaw_pitch(Vec3::new(0.0, 1.65, 5.0), 0.0, 0.0, 62.0, 25.0, 0.35);
        let (fb, _) = render_level_scene(&level, &cam, 128, 72, 0.0, None, None, None, None)
            .expect("render");
        let depth_fb = render_depth_heatmap(&fb, 60.0).expect("depth heatmap");
        let coc_fb = render_coc_focus_map(&fb, &cam).expect("coc map");
        let tiles_fb = render_complexity_tile_heatmap(&level, &cam, 128, 72).expect("tiles");
        assert_eq!(depth_fb.color.len(), 128 * 72);
        assert_eq!(coc_fb.color.len(), 128 * 72);
        assert_eq!(tiles_fb.color.len(), 128 * 72);
    }
}
