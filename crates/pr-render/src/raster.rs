use crate::framebuffer::{Framebuffer, RenderError};
use pr_gltf::{MeshPrimitiveData, build_box_mesh, build_dish_mesh, build_sphere_mesh};
use pr_math::{Mat4, Quat, Vec3, Vec4, direction_from_yaw_pitch};
use pr_pulse::target_scripted_pose;
use pr_world::{LevelManifest, TargetClass, TargetShape};
use std::collections::{HashMap, HashSet};

/// Camera parameters for native 3D scene rasterization.
#[derive(Debug, Clone)]
pub struct RenderCamera {
    pub position: Vec3,
    pub look_at: Vec3,
    pub fov_deg: f64,
    pub focal_distance_u: f64,
    pub dof_aperture: f64,
}

impl RenderCamera {
    pub fn from_yaw_pitch(
        position: Vec3,
        yaw_rad: f64,
        pitch_rad: f64,
        fov_deg: f64,
        focal_distance_u: f64,
        dof_aperture: f64,
    ) -> Self {
        let dir = direction_from_yaw_pitch(yaw_rad, pitch_rad);
        Self {
            position,
            look_at: position + dir * 20.0,
            fov_deg,
            focal_distance_u,
            dof_aperture,
        }
    }

    pub fn view_proj(&self, aspect: f64) -> Mat4 {
        let view = Mat4::look_at_rh(self.position, self.look_at, Vec3::UNIT_Y);
        let proj = Mat4::perspective_rh(self.fov_deg.to_radians(), aspect, 0.2, 420.0);
        proj.mul_mat4(view)
    }
}

/// Projects a 3D world point to `(screen_x, screen_y, linear_depth_u)`.
pub fn project_point_to_screen(
    vp: Mat4,
    cam_pos: Vec3,
    world_pt: Vec3,
    width: usize,
    height: usize,
) -> Option<(f32, f32, f32)> {
    let clip = vp.mul_vec4(Vec4::from_vec3(world_pt, 1.0));
    if clip.w <= 0.15 {
        return None;
    }
    let ndc_x = clip.x / clip.w;
    let ndc_y = clip.y / clip.w;
    let ndc_z = clip.z / clip.w;
    if !(-1.5..=1.5).contains(&ndc_x) || !(-1.5..=1.5).contains(&ndc_y) || ndc_z < -1.0 || ndc_z > 1.0 {
        return None;
    }
    let sx = ((ndc_x * 0.5 + 0.5) * width as f64) as f32;
    let sy = ((0.5 - ndc_y * 0.5) * height as f64) as f32;
    let depth_u = cam_pos.distance(world_pt) as f32;
    Some((sx, sy, depth_u))
}

#[derive(Debug, Clone, Copy)]
pub struct TriangleStats {
    pub meshes_drawn: usize,
    pub triangles_submitted: usize,
    pub pixels_shaded: usize,
}

/// Rasterizes the full elevated city scene (sky gradient, skyline props, platforms, obstacles,
/// targets, translucent screens/fields, exit beacon, and DOF post-pass).
#[allow(clippy::too_many_arguments)]
pub fn render_level_scene(
    level: &LevelManifest,
    cam: &RenderCamera,
    width: usize,
    height: usize,
    tick_f: f64,
    screen_states: Option<&HashMap<String, bool>>,
    field_states: Option<&HashMap<String, bool>>,
    gate_start_ticks: Option<&HashMap<String, u32>>,
    activated_targets: Option<&HashSet<String>>,
) -> Result<(Framebuffer, TriangleStats), RenderError> {
    let mut fb = Framebuffer::new(width, height)?;
    paint_sky_gradient(&mut fb, level);

    let aspect = width as f64 / height as f64;
    let vp = cam.view_proj(aspect);
    let sun_dir = Vec3::new(0.45, 0.82, 0.35).normalized();
    let mut stats = TriangleStats {
        meshes_drawn: 0,
        triangles_submitted: 0,
        pixels_shaded: 0,
    };

    // 1. Distant elevated city spires.
    for prop in &level.skyline_props {
        let mesh = build_box_mesh(prop.scale * 0.5);
        let model = Mat4::from_trs(prop.position, prop.rotation, Vec3::ONE);
        raster_mesh(&mut fb, &mesh, model, vp, cam.position, prop.color_rgb, 1.0, sun_dir, level, &mut stats);
    }

    // 2. Walkable rooftop platforms and bridge gantries.
    for plat in &level.platforms {
        let mesh = build_box_mesh(plat.bounds.half_extents());
        let model = Mat4::from_trs(plat.bounds.center(), Quat::IDENTITY, Vec3::ONE);
        raster_mesh(&mut fb, &mesh, model, vp, cam.position, plat.color_rgb, 1.0, sun_dir, level, &mut stats);
    }

    // 3. Solid obstacles (parapets, louvers, shutters, towers).
    for obs in &level.obstacles {
        let mesh = build_box_mesh(obs.bounds.half_extents());
        let model = Mat4::from_trs(obs.bounds.center(), Quat::IDENTITY, Vec3::ONE);
        raster_mesh(&mut fb, &mesh, model, vp, cam.position, obs.color_rgb, 1.0, sun_dir, level, &mut stats);
    }

    // 4. Target entities across all 8 target classes.
    let empty_gates = HashMap::new();
    let gates = gate_start_ticks.unwrap_or(&empty_gates);
    for t in &level.targets {
        let (s_off, s_rot) = target_scripted_pose(level, t, tick_f, gates);
        let (pos, rot) = t.world_pose(tick_f, s_off, s_rot);
        let is_hit = activated_targets.map(|s| s.contains(&t.id)).unwrap_or(false);
        let mut color = t.accent_rgb;
        if is_hit {
            color = [0.25, 0.95, 0.55];
        }
        let mesh = match t.shape {
            TargetShape::Sphere { radius } => {
                if t.class == TargetClass::Sensor {
                    build_dish_mesh(radius, radius * 0.45, 10)
                } else {
                    build_sphere_mesh(radius, 8, 12)
                }
            }
            TargetShape::PlateObb { half_extents } => build_box_mesh(half_extents),
        };
        let model = Mat4::from_trs(pos, rot, Vec3::ONE);
        raster_mesh(&mut fb, &mesh, model, vp, cam.position, color, 1.0, sun_dir, level, &mut stats);
    }

    // 5. Exit beacon.
    let exit_unlocked = activated_targets
        .map(|s| level.objective_dag.is_exit_unlocked(s, false))
        .unwrap_or(false);
    let exit_rgb = if exit_unlocked {
        [0.20, 0.96, 0.52]
    } else {
        [0.55, 0.58, 0.65]
    };
    let exit_mesh = build_box_mesh(level.exit.half_extents * 0.55);
    let exit_model = Mat4::from_trs(level.exit.center, Quat::IDENTITY, Vec3::ONE);
    raster_mesh(&mut fb, &exit_mesh, exit_model, vp, cam.position, exit_rgb, 0.65, sun_dir, level, &mut stats);

    // 6. Translucent protective screens & refracting fields.
    for scr in &level.screens {
        let active = screen_states
            .and_then(|m| m.get(&scr.id).copied())
            .unwrap_or(scr.initially_active);
        if active {
            let mesh = build_box_mesh(scr.obb.half_extents);
            let model = Mat4::from_trs(scr.obb.center, scr.obb.orientation, Vec3::ONE);
            raster_mesh(&mut fb, &mesh, model, vp, cam.position, scr.color_rgb, 0.42, sun_dir, level, &mut stats);
        }
    }
    for field in &level.refracting_fields {
        let active = field_states
            .and_then(|m| m.get(&field.id).copied())
            .unwrap_or(field.initially_active);
        if active {
            let mesh = build_box_mesh(field.bounds.half_extents());
            let model = Mat4::from_trs(field.bounds.center(), Quat::IDENTITY, Vec3::ONE);
            raster_mesh(&mut fb, &mesh, model, vp, cam.position, field.color_rgb, 0.25, sun_dir, level, &mut stats);
        }
    }

    // 7. Depth-of-field post pass.
    fb.apply_depth_of_field(cam.focal_distance_u, cam.dof_aperture);

    Ok((fb, stats))
}

fn paint_sky_gradient(fb: &mut Framebuffer, level: &LevelManifest) {
    let top = level.weather.sky_top_rgb;
    let hor = level.weather.sky_horizon_rgb;
    let h = fb.height.max(2) as f32;
    for y in 0..fb.height {
        let t = (y as f32 / (h - 1.0)).clamp(0.0, 1.0);
        let s = t.powf(0.85);
        let r = ((top[0] * (1.0 - s) + hor[0] * s) * 255.0).clamp(0.0, 255.0) as u8;
        let g = ((top[1] * (1.0 - s) + hor[1] * s) * 255.0).clamp(0.0, 255.0) as u8;
        let b = ((top[2] * (1.0 - s) + hor[2] * s) * 255.0).clamp(0.0, 255.0) as u8;
        let row_start = y * fb.width;
        for px in &mut fb.color[row_start..row_start + fb.width] {
            *px = [r, g, b, 255];
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn raster_mesh(
    fb: &mut Framebuffer,
    mesh: &MeshPrimitiveData,
    model: Mat4,
    vp: Mat4,
    cam_pos: Vec3,
    base_rgb: [f32; 3],
    alpha: f32,
    sun_dir: Vec3,
    level: &LevelManifest,
    stats: &mut TriangleStats,
) {
    stats.meshes_drawn += 1;
    let mvp = vp.mul_mat4(model);
    let w_f = fb.width as f32;
    let h_f = fb.height as f32;

    let fog_rgb = level.weather.fog_color_rgb;
    let fog_density = level.weather.mist_density as f32;

    for tri in mesh.indices.chunks_exact(3) {
        stats.triangles_submitted += 1;
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;

        let p0 = Vec3::new(mesh.positions[i0][0] as f64, mesh.positions[i0][1] as f64, mesh.positions[i0][2] as f64);
        let p1 = Vec3::new(mesh.positions[i1][0] as f64, mesh.positions[i1][1] as f64, mesh.positions[i1][2] as f64);
        let p2 = Vec3::new(mesh.positions[i2][0] as f64, mesh.positions[i2][1] as f64, mesh.positions[i2][2] as f64);

        let c0 = mvp.mul_vec4(Vec4::from_vec3(p0, 1.0));
        let c1 = mvp.mul_vec4(Vec4::from_vec3(p1, 1.0));
        let c2 = mvp.mul_vec4(Vec4::from_vec3(p2, 1.0));

        // Near-plane trivial clip.
        if c0.w <= 0.25 || c1.w <= 0.25 || c2.w <= 0.25 {
            continue;
        }

        let s0 = [
            ((c0.x / c0.w) * 0.5 + 0.5) as f32 * w_f,
            (0.5 - (c0.y / c0.w) * 0.5) as f32 * h_f,
        ];
        let s1 = [
            ((c1.x / c1.w) * 0.5 + 0.5) as f32 * w_f,
            (0.5 - (c1.y / c1.w) * 0.5) as f32 * h_f,
        ];
        let s2 = [
            ((c2.x / c2.w) * 0.5 + 0.5) as f32 * w_f,
            (0.5 - (c2.y / c2.w) * 0.5) as f32 * h_f,
        ];

        let area = (s1[0] - s0[0]) * (s2[1] - s0[1]) - (s1[1] - s0[1]) * (s2[0] - s0[0]);
        if area.abs() < 0.25 {
            continue;
        }

        let wp0 = model.transform_point(p0);
        let wp1 = model.transform_point(p1);
        let wp2 = model.transform_point(p2);
        let face_n = (wp1 - wp0).cross(wp2 - wp0).normalized();
        let ndotl = face_n.dot(sun_dir).abs().max(0.18) as f32;

        let min_x = s0[0].min(s1[0]).min(s2[0]).floor().max(0.0) as i32;
        let max_x = s0[0].max(s1[0]).max(s2[0]).ceil().min(w_f - 1.0) as i32;
        let min_y = s0[1].min(s1[1]).min(s2[1]).floor().max(0.0) as i32;
        let max_y = s0[1].max(s1[1]).max(s2[1]).ceil().min(h_f - 1.0) as i32;

        let d0 = cam_pos.distance(wp0) as f32;
        let d1 = cam_pos.distance(wp1) as f32;
        let d2 = cam_pos.distance(wp2) as f32;
        let inv_area = 1.0 / area;

        for py in min_y..=max_y {
            let fy = py as f32 + 0.5;
            for px in min_x..=max_x {
                let fx = px as f32 + 0.5;
                let w0 = ((s1[0] - fx) * (s2[1] - fy) - (s1[1] - fy) * (s2[0] - fx)) * inv_area;
                let w1 = ((s2[0] - fx) * (s0[1] - fy) - (s2[1] - fy) * (s0[0] - fx)) * inv_area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let depth = w0 * d0 + w1 * d1 + w2 * d2;
                let idx = fb.idx(px as usize, py as usize);
                if depth >= fb.depth_u[idx] {
                    continue;
                }

                let fog = (1.0 - (-depth * fog_density).exp()).clamp(0.0, 0.88);
                let lit_r = base_rgb[0] * (0.35 + 0.65 * ndotl);
                let lit_g = base_rgb[1] * (0.35 + 0.65 * ndotl);
                let lit_b = base_rgb[2] * (0.35 + 0.65 * ndotl);
                let out_r = ((lit_r * (1.0 - fog) + fog_rgb[0] * fog) * 255.0).clamp(0.0, 255.0) as u8;
                let out_g = ((lit_g * (1.0 - fog) + fog_rgb[1] * fog) * 255.0).clamp(0.0, 255.0) as u8;
                let out_b = ((lit_b * (1.0 - fog) + fog_rgb[2] * fog) * 255.0).clamp(0.0, 255.0) as u8;

                if alpha >= 0.99 {
                    fb.depth_u[idx] = depth;
                    fb.color[idx] = [out_r, out_g, out_b, 255];
                } else {
                    fb.blend_pixel_checked(px, py, [out_r, out_g, out_b, 255], alpha);
                }
                stats.pixels_shaded += 1;
            }
        }
    }
}
