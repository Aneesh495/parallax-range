use crate::bitmap_font::draw_bitmap_text;
use crate::framebuffer::{Framebuffer, RenderError};
use crate::overlay::render_world_frame;
use crate::raster::{RenderCamera, render_level_scene};
use pr_pulse::SimulationWorld;

/// Composes multiple `Framebuffer` panels into a horizontal or 2-column comparison contact sheet.
pub fn compose_storyboard_grid(
    panels: &[(&str, Framebuffer)],
    columns: usize,
) -> Result<Framebuffer, RenderError> {
    if panels.is_empty() {
        return Framebuffer::new(64, 64);
    }
    let cols = columns.max(1).min(panels.len());
    let rows = (panels.len() + cols - 1) / cols;
    let pw = panels[0].1.width;
    let ph = panels[0].1.height;
    let mut out = Framebuffer::new(pw * cols, ph * rows)?;

    for (idx, (label, panel)) in panels.iter().enumerate() {
        let c = idx % cols;
        let r = idx / cols;
        let ox = c * pw;
        let oy = r * ph;
        for y in 0..panel.height.min(ph) {
            for x in 0..panel.width.min(pw) {
                let src_i = panel.idx(x, y);
                let dst_i = out.idx(ox + x, oy + y);
                out.color[dst_i] = panel.color[src_i];
            }
        }
        out.fill_rect(ox as i32 + 6, oy as i32 + 6, (label.len() as i32 * 6 + 10).min(pw as i32 - 12), 14, [10, 14, 22, 255], 0.8);
        draw_bitmap_text(&mut out, ox as i32 + 10, oy as i32 + 9, label, [240, 248, 255, 255], 1);
    }
    Ok(out)
}

/// Renders a side-by-side comparison PNG sheet between exact and mistimed simulation worlds.
pub fn render_comparison_pair(
    exact_world: &SimulationWorld,
    mistimed_world: &SimulationWorld,
    panel_w: usize,
    panel_h: usize,
) -> Result<Framebuffer, RenderError> {
    let (fb_ex, _) = render_world_frame(exact_world, panel_w, panel_h)?;
    let (fb_ms, _) = render_world_frame(mistimed_world, panel_w, panel_h)?;
    let ex_lbl = format!(
        "EXACT COMPLETED={} T={}",
        exact_world.completed, exact_world.tick
    );
    let ms_lbl = format!(
        "MISTIMED +1T COMPLETED={} T={}",
        mistimed_world.completed, mistimed_world.tick
    );
    compose_storyboard_grid(&[(&ex_lbl, fb_ex), (&ms_lbl, fb_ms)], 2)
}

/// Renders keyframe snapshots sampled along `world.level.camera_timeline`.
pub fn render_camera_timeline_strip(
    world: &SimulationWorld,
    sample_count: usize,
    panel_w: usize,
    panel_h: usize,
) -> Result<Framebuffer, RenderError> {
    let count = sample_count.clamp(1, 6);
    let dur = world.level.camera_timeline.duration_ticks().max(60) as f64;
    let mut panels: Vec<(String, Framebuffer)> = Vec::with_capacity(count);
    for i in 0..count {
        let tf = if count == 1 {
            0.0
        } else {
            (i as f64 / (count - 1) as f64) * dur
        };
        if let Some(sample) = world.level.camera_timeline.sample(tf) {
            let cam = RenderCamera {
                position: sample.position,
                look_at: sample.look_at,
                fov_deg: sample.fov_deg,
                focal_distance_u: sample.focal_distance_u,
                dof_aperture: sample.dof_aperture,
            };
            let (fb, _) = render_level_scene(
                &world.level,
                &cam,
                panel_w,
                panel_h,
                tf,
                Some(&world.screen_states),
                Some(&world.field_states),
                Some(&world.gate_start_ticks),
                Some(&world.activated_targets),
            )?;
            panels.push((format!("T={:.0}", tf), fb));
        }
    }
    let refs: Vec<(&str, Framebuffer)> = panels.iter().map(|(l, f)| (l.as_str(), f.clone())).collect();
    compose_storyboard_grid(&refs, count.min(3))
}
