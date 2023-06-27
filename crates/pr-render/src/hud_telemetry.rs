use crate::bitmap_font::draw_bitmap_text;
use crate::framebuffer::Framebuffer;
use crate::raster::RenderCamera;
use pr_math::Vec3;
use pr_pulse::{
    BallisticLookupTable, PulsePhysicsConfig, ScopeSettings, SimulationWorld, sample_scope_rangefinder,
};
use pr_world::ObjectiveStatus;
use serde::{Deserialize, Serialize};

/// Visual styling options for the detailed tactical scope HUD overlay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeHudOptions {
    pub show_mil_stadia: bool,
    pub show_wind_compass: bool,
    pub show_ballistic_drop_marker: bool,
    pub show_objective_strip: bool,
    pub high_contrast: bool,
}

impl Default for ScopeHudOptions {
    fn default() -> Self {
        Self {
            show_mil_stadia: true,
            show_wind_compass: true,
            show_ballistic_drop_marker: true,
            show_objective_strip: true,
            high_contrast: false,
        }
    }
}

/// Extracted numeric HUD metrics synchronized with rendered glyphs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HudTelemetryReadout {
    pub magnification_x: f64,
    pub zero_elevation_mrad: f64,
    pub focal_distance_u: f64,
    pub slant_range_u: Option<f64>,
    pub predicted_drop_u: Option<f64>,
    pub recommended_zero_mrad: Option<f64>,
    pub wind_speed_u_per_t: f64,
    pub remaining_capacitor: Option<u32>,
    pub completed_objectives: usize,
    pub total_objectives: usize,
}

fn reticle_colors(settings: &ScopeSettings, opts: &ScopeHudOptions) -> ([u8; 4], [u8; 4], [u8; 4]) {
    if settings.high_contrast_reticle || opts.high_contrast {
        (
            [255, 255, 90, 255],
            [255, 200, 50, 255],
            [95, 255, 165, 255],
        )
    } else {
        (
            [140, 245, 255, 255],
            [255, 215, 85, 255],
            [90, 240, 150, 255],
        )
    }
}

fn draw_mil_stadia_grid(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    radius: i32,
    zoom_mag: f64,
    primary: [u8; 4],
    amber: [u8; 4],
    drop_px_offset: Option<i32>,
) {
    let px_per_mrad = (2.8 * zoom_mag.sqrt()).clamp(2.2, 8.0);
    // Horizontal & vertical mil hash marks.
    for mil in 1..=5 {
        let off = (mil as f64 * px_per_mrad).round() as i32;
        let tick_h = if mil % 2 == 0 { 5 } else { 3 };
        if off < radius {
            fb.draw_line(cx - off, cy - tick_h, cx - off, cy + tick_h, primary, 1);
            fb.draw_line(cx + off, cy - tick_h, cx + off, cy + tick_h, primary, 1);
            fb.draw_line(cx - tick_h, cy + off, cx + tick_h, cy + off, primary, 1);
            fb.draw_line(cx - tick_h, cy - off, cx + tick_h, cy - off, primary, 1);
        }
    }

    // Ballistic drop compensation diamond along lower vertical crosshair.
    if let Some(dy) = drop_px_offset {
        let mark_y = (cy + dy).clamp(cy + 4, cy + radius - 4);
        fb.draw_line(cx - 6, mark_y, cx, mark_y - 5, amber, 1);
        fb.draw_line(cx, mark_y - 5, cx + 6, mark_y, amber, 1);
        fb.draw_line(cx + 6, mark_y, cx, mark_y + 5, amber, 1);
        fb.draw_line(cx, mark_y + 5, cx - 6, mark_y, amber, 1);
    }
}

fn draw_wind_compass(
    fb: &mut Framebuffer,
    cx: i32,
    cy: i32,
    wind: Vec3,
    yaw_rad: f64,
    primary: [u8; 4],
    amber: [u8; 4],
) {
    let r = 18;
    fb.fill_rect(cx - r - 6, cy - r - 6, (r + 6) * 2, (r + 12) * 2, [12, 18, 28, 255], 0.78);
    fb.draw_circle_outline(cx, cy, r, primary);

    // Transform horizontal wind vector into view-local X/Z frame.
    let cos_y = yaw_rad.cos();
    let sin_y = yaw_rad.sin();
    let wx = wind.x * cos_y - wind.z * sin_y;
    let wz = wind.x * sin_y + wind.z * cos_y;
    let mag = (wx * wx + wz * wz).sqrt();
    if mag > 0.1 {
        let nx = wx / mag;
        let nz = wz / mag;
        let len = (mag * 1.4).clamp(6.0, (r - 2) as f64);
        let tip_x = cx + (nx * len).round() as i32;
        let tip_y = cy - (-nz * len).round() as i32;
        fb.draw_line(cx, cy, tip_x, tip_y, amber, 2);
    }
    let label = format!("W:{:.1}", mag);
    draw_bitmap_text(fb, cx - 18, cy + r + 3, &label, primary, 1);
}

fn draw_objective_strip(
    fb: &mut Framebuffer,
    world: &SimulationWorld,
    primary: [u8; 4],
    green: [u8; 4],
) -> (usize, usize) {
    let statuses = world
        .level
        .objective_dag
        .evaluate_statuses(&world.activated_targets, world.noncontact_violated);
    let total = world.level.objective_dag.nodes.len();
    let done = statuses
        .values()
        .filter(|&&s| s == ObjectiveStatus::Completed)
        .count();

    let box_w = 190.min(fb.width as i32 - 20);
    let rows = total.min(4);
    let box_h = 20 + rows as i32 * 13;
    fb.fill_rect(10, 10, box_w, box_h, [12, 17, 26, 255], 0.78);

    let header = format!("OBJ {}/{} T:{}", done, total, world.tick);
    draw_bitmap_text(fb, 16, 15, &header, primary, 1);

    for (idx, node) in world.level.objective_dag.nodes.iter().take(4).enumerate() {
        let st = statuses.get(&node.id).copied().unwrap_or(ObjectiveStatus::Locked);
        let (mark, col) = match st {
            ObjectiveStatus::Completed => ("[+]", green),
            ObjectiveStatus::Available => ("[>]", [255, 220, 90, 255]),
            ObjectiveStatus::Locked => ("[ ]", [140, 150, 165, 255]),
        };
        let short_lbl: String = node.id.chars().take(16).collect();
        let line = format!("{mark} {short_lbl}");
        draw_bitmap_text(fb, 16, 28 + idx as i32 * 12, &line, col, 1);
    }

    (done, total)
}

/// Renders the detailed tactical HUD layer onto `fb` and returns structured metrics matching the drawn readout.
pub fn render_detailed_scope_hud(
    fb: &mut Framebuffer,
    world: &SimulationWorld,
    _cam: &RenderCamera,
    opts: &ScopeHudOptions,
) -> HudTelemetryReadout {
    let (primary, amber, green) = reticle_colors(&world.settings, opts);
    let rf = sample_scope_rangefinder(world);
    let hit_dist_opt = if rf.hit_kind != "Sky" {
        Some(rf.distance_u)
    } else {
        None
    };

    let table = BallisticLookupTable::build_standard(&PulsePhysicsConfig::default());
    let wind_speed = world.level.weather.base_wind.length();
    let (pred_drop, rec_zero, drop_px) = if let Some(hit_dist) = hit_dist_opt {
        let sol = table.query(hit_dist, world.level.weather.base_wind.x, &world.settings);
        let mil_diff = (sol.recommended_zero_mrad - world.settings.zero_elevation_mrad).max(0.0);
        let px_per_mrad = 2.8 * world.settings.zoom.magnification().sqrt();
        (
            Some(sol.gravity_drop_u),
            Some(sol.recommended_zero_mrad),
            Some((mil_diff * px_per_mrad).round() as i32),
        )
    } else {
        (None, None, None)
    };

    let cx = (fb.width / 2) as i32;
    let cy = (fb.height / 2) as i32;
    let radius = (fb.height as i32 / 4).max(24);

    if opts.show_mil_stadia {
        draw_mil_stadia_grid(
            fb,
            cx,
            cy,
            radius,
            world.settings.zoom.magnification(),
            primary,
            amber,
            if opts.show_ballistic_drop_marker {
                drop_px
            } else {
                None
            },
        );
    }

    if opts.show_wind_compass && fb.width >= 180 {
        draw_wind_compass(
            fb,
            fb.width as i32 - 36,
            40,
            world.level.weather.base_wind,
            world.player.yaw_rad,
            primary,
            amber,
        );
    }

    let (done_obj, total_obj) = if opts.show_objective_strip {
        draw_objective_strip(fb, world, primary, green)
    } else {
        let tot = world.level.objective_dag.nodes.len();
        (0, tot)
    };

    // Scope optics status strip in top-center / bottom-right.
    let scope_line = format!(
        "{:.1}X Z:{:+.1}MR F:{:.0}U",
        world.settings.zoom.magnification(),
        world.settings.zero_elevation_mrad,
        world.settings.dof_focal_distance_u
    );
    draw_bitmap_text(fb, (cx - 60).max(12), fb.height as i32 - 16, &scope_line, primary, 1);

    if let Some(dist_u) = hit_dist_opt {
        let rf_text = format!("RNG:{:.1}U", dist_u);
        draw_bitmap_text(fb, fb.width as i32 - 96, fb.height as i32 - 28, &rf_text, amber, 1);
    }

    let remaining_cap = world.remaining_capacitor();
    if let Some(rem) = remaining_cap {
        let cap_text = format!("CAP:{rem}");
        draw_bitmap_text(fb, fb.width as i32 - 96, fb.height as i32 - 16, &cap_text, green, 1);
    }

    HudTelemetryReadout {
        magnification_x: world.settings.zoom.magnification(),
        zero_elevation_mrad: world.settings.zero_elevation_mrad,
        focal_distance_u: world.settings.dof_focal_distance_u,
        slant_range_u: hit_dist_opt,
        predicted_drop_u: pred_drop,
        recommended_zero_mrad: rec_zero,
        wind_speed_u_per_t: wind_speed,
        remaining_capacitor: remaining_cap,
        completed_objectives: done_obj,
        total_objectives: total_obj,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::{Aabb, CameraKeyframe, CameraTimeline, EasingCurve, Quat};
    use pr_world::*;

    #[test]
    fn detailed_scope_hud_draws_metrics_without_panics() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "hud_probe".into(),
            title: "HUD".into(),
            subtitle: "HUD".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 2.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: Some(3),
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::new(2.0, 0.0, 0.0),
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.004,
                fog_color_rgb: [0.5, 0.6, 0.7],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.6, 0.7, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 4.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-50.0), Vec3::splat(50.0)),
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
                id: "dish_0".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 1.65, -24.0),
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
                accent_rgb: [0.2, 0.9, 0.8],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o1".into(),
                    label: "o1".into(),
                    required_target_ids: vec!["dish_0".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new(
                "cam",
                false,
                vec![CameraKeyframe {
                    tick: 0,
                    position: Vec3::new(0.0, 5.0, 8.0),
                    look_at: Vec3::ZERO,
                    fov_deg: 60.0,
                    focal_distance_u: 28.0,
                    dof_aperture: 0.2,
                    easing: EasingCurve::Linear,
                }],
            ),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let world = SimulationWorld::new(
            level,
            PulsePhysicsConfig::default(),
            ScopeSettings::default(),
        )
        .expect("sim constructs");
        let mut fb = Framebuffer::new(320, 180).expect("fb");
        let eye = world.player.eye_position(world.config.player_eye_height_u);
        let cam = RenderCamera::from_yaw_pitch(
            eye,
            world.player.yaw_rad,
            world.player.pitch_rad,
            world.settings.zoom.fov_deg(),
            world.settings.dof_focal_distance_u,
            world.settings.dof_aperture,
        );
        let readout = render_detailed_scope_hud(&mut fb, &world, &cam, &ScopeHudOptions::default());
        assert_eq!(readout.magnification_x, 1.0);
        assert_eq!(readout.remaining_capacitor, Some(3));
        assert!(readout.slant_range_u.is_some());
        assert!(readout.total_objectives >= 1);
    }
}
