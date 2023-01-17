use crate::framebuffer::{Framebuffer, RenderError};
use crate::raster::{RenderCamera, TriangleStats, project_point_to_screen, render_level_scene};
use pr_math::Vec3;
use pr_pulse::{SimulationWorld, target_scripted_pose};

/// Renders a live `SimulationWorld` frame including 3D scene, pinned target markers,
/// per-pulse replay trails, bounce rings, occlusion impacts, and Parallax Pulse Scope reticle.
pub fn render_world_frame(
    world: &SimulationWorld,
    width: usize,
    height: usize,
) -> Result<(Framebuffer, TriangleStats), RenderError> {
    let eye = world.player.eye_position(world.config.player_eye_height_u);
    let cam = RenderCamera::from_yaw_pitch(
        eye,
        world.player.yaw_rad + world.sway.current_offset_rad.x,
        world.player.pitch_rad
            + world.sway.current_offset_rad.y
            + world.sway.recoil_pitch_rad,
        world.settings.zoom.fov_deg(),
        world.settings.dof_focal_distance_u,
        world.settings.dof_aperture,
    );

    let (mut fb, stats) = render_level_scene(
        &world.level,
        &cam,
        width,
        height,
        world.tick as f64,
        Some(&world.screen_states),
        Some(&world.field_states),
        Some(&world.gate_start_ticks),
        Some(&world.activated_targets),
    )?;

    draw_hud_and_pulse_overlays(&mut fb, world, &cam);
    Ok((fb, stats))
}

/// Draws pulse trajectory overlays, bounce rings, pinned target geometry brackets, and scope HUD.
pub fn draw_hud_and_pulse_overlays(
    fb: &mut Framebuffer,
    world: &SimulationWorld,
    cam: &RenderCamera,
) {
    let vp = cam.view_proj(fb.width as f64 / fb.height as f64);

    // 1. Pinned target wireframe brackets.
    let bracket_col = if world.settings.high_contrast_reticle {
        [255, 255, 64, 255]
    } else {
        [110, 235, 255, 255]
    };
    for t in &world.level.targets {
        if !t.pinned_geometry.always_pinned {
            continue;
        }
        let (s_off, s_rot) = target_scripted_pose(
            &world.level,
            t,
            world.tick as f64,
            &world.gate_start_ticks,
        );
        let (pos, _) = t.world_pose(world.tick as f64, s_off, s_rot);
        if let Some((sx, sy, depth)) = project_point_to_screen(vp, cam.position, pos, fb.width, fb.height) {
            let idx = fb.idx(
                (sx as i32).clamp(0, fb.width as i32 - 1) as usize,
                (sy as i32).clamp(0, fb.height as i32 - 1) as usize,
            );
            let occluded = fb.depth_u[idx] + 1.5 < depth;
            let col = if world.activated_targets.contains(&t.id) {
                [70, 245, 130, 255]
            } else if occluded {
                [180, 140, 120, 255]
            } else {
                bracket_col
            };
            let cx = sx.round() as i32;
            let cy = sy.round() as i32;
            let r = (240.0 / depth.max(8.0)).clamp(6.0, 20.0) as i32;
            fb.draw_line(cx - r, cy - r, cx - r + 4, cy - r, col, 1);
            fb.draw_line(cx - r, cy - r, cx - r, cy - r + 4, col, 1);
            fb.draw_line(cx + r, cy - r, cx + r - 4, cy - r, col, 1);
            fb.draw_line(cx + r, cy - r, cx + r, cy - r + 4, col, 1);
            fb.draw_line(cx - r, cy + r, cx - r + 4, cy + r, col, 1);
            fb.draw_line(cx - r, cy + r, cx - r, cy + r - 4, col, 1);
            fb.draw_line(cx + r, cy + r, cx + r - 4, cy + r, col, 1);
            fb.draw_line(cx + r, cy + r, cx + r, cy + r - 4, col, 1);
        }
    }

    // 2. Per-pulse replay arcs, bounce halos, and occlusion sparks.
    for tr in &world.pulse_traces {
        let arc_col = if tr.is_delayed_emission {
            [225, 115, 255, 255]
        } else {
            [70, 245, 220, 255]
        };
        for w in tr.points.windows(2) {
            if let (Some((x0, y0, _)), Some((x1, y1, _))) = (
                project_point_to_screen(vp, cam.position, w[0].position, fb.width, fb.height),
                project_point_to_screen(vp, cam.position, w[1].position, fb.width, fb.height),
            ) {
                fb.draw_line(
                    x0.round() as i32,
                    y0.round() as i32,
                    x1.round() as i32,
                    y1.round() as i32,
                    arc_col,
                    2,
                );
            }
        }
        for b in &tr.bounces {
            if let Some((bx, by, _)) =
                project_point_to_screen(vp, cam.position, b.point, fb.width, fb.height)
            {
                fb.draw_circle_outline(bx.round() as i32, by.round() as i32, 7, [255, 220, 80, 255]);
            }
        }
        for o in &tr.occlusions {
            if let Some((ox, oy, _)) =
                project_point_to_screen(vp, cam.position, o.point, fb.width, fb.height)
            {
                let cx = ox.round() as i32;
                let cy = oy.round() as i32;
                fb.draw_line(cx - 5, cy - 5, cx + 5, cy + 5, [255, 85, 85, 255], 1);
                fb.draw_line(cx - 5, cy + 5, cx + 5, cy - 5, [255, 85, 85, 255], 1);
            }
        }
    }

    // 3. Scope reticle and clean numeric status bars.
    let cx = (fb.width / 2) as i32;
    let cy = (fb.height / 2) as i32;
    let reticle_col = if world.settings.high_contrast_reticle {
        [255, 255, 255, 255]
    } else {
        [150, 248, 255, 255]
    };
    let ring_r = (fb.height as i32 / 4).max(24);
    fb.draw_circle_outline(cx, cy, ring_r, reticle_col);
    fb.draw_line(cx - ring_r - 12, cy, cx - 8, cy, reticle_col, 1);
    fb.draw_line(cx + 8, cy, cx + ring_r + 12, cy, reticle_col, 1);
    fb.draw_line(cx, cy - ring_r - 12, cx, cy - 8, reticle_col, 1);
    fb.draw_line(cx, cy + 8, cx, cy + ring_r + 12, reticle_col, 1);

    // Zeroing tick marks below reticle center.
    let zero_px = (world.settings.zero_elevation_mrad * 0.8).round() as i32;
    fb.draw_line(cx - 10, cy + zero_px.clamp(-30, 40), cx + 10, cy + zero_px.clamp(-30, 40), [255, 210, 75, 255], 1);

    // Bottom-left stamina / objective progress strip.
    let panel_w = (fb.width as i32 / 4).max(80);
    fb.fill_rect(12, fb.height as i32 - 36, panel_w, 24, [15, 20, 30, 255], 0.72);
    let stam_w = ((panel_w - 8) as f64 * world.sway.breath_stamina.clamp(0.0, 1.0)) as i32;
    fb.fill_rect(16, fb.height as i32 - 30, stam_w.max(2), 5, [75, 230, 255, 255], 0.95);

    let req_total = world.level.targets.iter().filter(|t| !t.optional && t.class != pr_world::TargetClass::SurveyReflector).count().max(1);
    let req_done = world.activated_targets.len().min(req_total);
    let obj_w = ((panel_w - 8) as f64 * (req_done as f64 / req_total as f64)) as i32;
    fb.fill_rect(16, fb.height as i32 - 20, obj_w.max(2), 5, [85, 245, 145, 255], 0.95);

    // Silence unused Vec3 warning if needed.
    let _ = Vec3::ZERO;
}
