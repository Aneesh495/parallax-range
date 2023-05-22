use crate::framebuffer::{Framebuffer, RenderError};
use crate::lighting::shade_surface_lit;
use crate::postfx::aces_tonemap_rgb;
use crate::raster::RenderCamera;
use pr_math::{Aabb, Obb, Ray, Segment, Sphere, SweepHit, Vec3, direction_from_yaw_pitch, swept_sphere_aabb, swept_sphere_obb, swept_sphere_sphere};
use pr_world::{LevelManifest, TargetClass, TargetShape};

/// Configuration for the pure-Rust analytical raytracer used for high-quality hero renders.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RaytracerConfig {
    pub width: usize,
    pub height: usize,
    pub max_reflection_depth: u32,
    pub supersample_2x2: bool,
    pub enable_shadows: bool,
}

impl Default for RaytracerConfig {
    fn default() -> Self {
        Self {
            width: 640,
            height: 360,
            max_reflection_depth: 3,
            supersample_2x2: false,
            enable_shadows: true,
        }
    }
}

#[derive(Debug, Clone)]
struct RaySurfaceHit {
    dist: f64,
    point: Vec3,
    normal: Vec3,
    base_rgb: [f32; 3],
    metallic: f32,
    roughness: f32,
    is_mirror: bool,
    emissive: [f32; 3],
}

/// Traces a single ray against all elevated city geometry, reflectors, and targets.
fn trace_closest_surface(level: &LevelManifest, ray: Ray, tick_f: f64) -> Option<RaySurfaceHit> {
    let max_dist = 320.0_f64;
    let seg = Segment::new(ray.origin, ray.at(max_dist));
    let mut best: Option<RaySurfaceHit> = None;

    let mut consider = |dist: f64,
                        point: Vec3,
                        normal: Vec3,
                        base_rgb: [f32; 3],
                        metallic: f32,
                        roughness: f32,
                        is_mirror: bool,
                        emissive: [f32; 3]| {
        if dist < 1e-4 {
            return;
        }
        let take = match &best {
            None => true,
            Some(prev) => dist < prev.dist,
        };
        if take {
            best = Some(RaySurfaceHit {
                dist,
                point,
                normal,
                base_rgb,
                metallic,
                roughness,
                is_mirror,
                emissive,
            });
        }
    };

    for plat in &level.platforms {
        if let Some(hit) = swept_sphere_aabb(seg, 0.0, plat.bounds) {
            consider(
                hit.t * max_dist,
                hit.point,
                hit.normal,
                plat.color_rgb,
                0.15,
                0.78,
                false,
                [0.0, 0.0, 0.0],
            );
        }
    }

    for obs in &level.obstacles {
        if let Some(hit) = swept_sphere_aabb(seg, 0.0, obs.bounds) {
            consider(
                hit.t * max_dist,
                hit.point,
                hit.normal,
                obs.color_rgb,
                0.22,
                0.70,
                false,
                [0.0, 0.0, 0.0],
            );
        }
    }

    for prop in &level.skyline_props {
        let aabb = Aabb::from_center_half(prop.position, prop.scale * 0.5);
        if let Some(hit) = swept_sphere_aabb(seg, 0.0, aabb) {
            consider(
                hit.t * max_dist,
                hit.point,
                hit.normal,
                prop.color_rgb,
                0.20,
                0.85,
                false,
                [0.0, 0.0, 0.0],
            );
        }
    }

    let empty = std::collections::HashMap::new();
    for t in &level.targets {
        let (s_off, s_rot) = pr_pulse::target_scripted_pose(level, t, tick_f, &empty);
        let (pos, rot) = t.world_pose(tick_f, s_off, s_rot);
        let hit_opt: Option<SweepHit> = match t.shape {
            TargetShape::Sphere { radius } => {
                swept_sphere_sphere(seg, 0.0, Sphere::new(pos, radius))
            }
            TargetShape::PlateObb { half_extents } => {
                swept_sphere_obb(seg, 0.0, Obb::new(pos, half_extents, rot))
            }
        };
        if let Some(hit) = hit_opt {
            let is_mirror = t.class == TargetClass::SurveyReflector;
            let metallic = if is_mirror { 0.96 } else { 0.45 };
            let roughness = if is_mirror { 0.06 } else { 0.35 };
            let emissive = [
                t.accent_rgb[0] * 0.25,
                t.accent_rgb[1] * 0.25,
                t.accent_rgb[2] * 0.25,
            ];
            consider(
                hit.t * max_dist,
                hit.point,
                hit.normal,
                t.accent_rgb,
                metallic,
                roughness,
                is_mirror,
                emissive,
            );
        }
    }

    best
}

fn sample_sky_hdr(level: &LevelManifest, dir: Vec3) -> [f32; 3] {
    let t = (0.5 - dir.y * 0.5).clamp(0.0, 1.0) as f32;
    let top = level.weather.sky_top_rgb;
    let hor = level.weather.sky_horizon_rgb;
    let sun_dir = Vec3::new(0.45, 0.82, 0.35).normalized();
    let sun_glow = dir.dot(sun_dir).max(0.0).powf(48.0) as f32 * 0.65;
    [
        top[0] * (1.0 - t) + hor[0] * t + sun_glow,
        top[1] * (1.0 - t) + hor[1] * t + sun_glow * 0.88,
        top[2] * (1.0 - t) + hor[2] * t + sun_glow * 0.72,
    ]
}

fn trace_ray_hdr(
    level: &LevelManifest,
    ray: Ray,
    tick_f: f64,
    depth: u32,
    cfg: &RaytracerConfig,
) -> [f32; 3] {
    let mut color = if let Some(hit) = trace_closest_surface(level, ray, tick_f) {
        let sun_dir = Vec3::new(0.45, 0.82, 0.35).normalized();
        let shadow = if cfg.enable_shadows {
            crate::lighting::sample_sun_shadow(level, hit.point + hit.normal * 0.04, sun_dir)
        } else {
            1.0
        };
        let mut lit = shade_surface_lit(
            hit.point,
            hit.normal,
            ray.origin,
            hit.base_rgb,
            hit.metallic,
            hit.roughness,
            sun_dir,
            shadow,
        );
        lit[0] += hit.emissive[0];
        lit[1] += hit.emissive[1];
        lit[2] += hit.emissive[2];

        if hit.is_mirror && depth < cfg.max_reflection_depth {
            let refl_dir = ray.dir.reflect(hit.normal).normalized();
            let refl_ray = Ray::new(hit.point + hit.normal * 0.05, refl_dir);
            let refl_col = trace_ray_hdr(level, refl_ray, tick_f, depth + 1, cfg);
            lit[0] = lit[0] * 0.25 + refl_col[0] * 0.75;
            lit[1] = lit[1] * 0.25 + refl_col[1] * 0.75;
            lit[2] = lit[2] * 0.25 + refl_col[2] * 0.75;
        }

        let fog = (1.0 - (-hit.dist as f32 * level.weather.mist_density as f32)).clamp(0.0, 0.88);
        let fog_c = level.weather.fog_color_rgb;
        [
            lit[0] * (1.0 - fog) + fog_c[0] * fog,
            lit[1] * (1.0 - fog) + fog_c[1] * fog,
            lit[2] * (1.0 - fog) + fog_c[2] * fog,
        ]
    } else {
        sample_sky_hdr(level, ray.dir)
    };

    // Volumetric tint pass through active refracting fields & protective screens.
    let seg = Segment::new(ray.origin, ray.at(160.0));
    for rf in &level.refracting_fields {
        if rf.initially_active && swept_sphere_aabb(seg, 0.0, rf.bounds).is_some() {
            color[0] = color[0] * 0.86 + rf.color_rgb[0] * 0.14;
            color[1] = color[1] * 0.86 + rf.color_rgb[1] * 0.14;
            color[2] = color[2] * 0.86 + rf.color_rgb[2] * 0.14;
        }
    }
    for scr in &level.screens {
        if scr.initially_active && swept_sphere_obb(seg, 0.0, scr.obb).is_some() {
            color[0] = color[0] * 0.76 + scr.color_rgb[0] * 0.24;
            color[1] = color[1] * 0.76 + scr.color_rgb[1] * 0.24;
            color[2] = color[2] * 0.76 + scr.color_rgb[2] * 0.24;
        }
    }
    color
}

/// Raytraces an elevated city level with recursive mirror reflections, sun shadows,
/// volumetric screen/refractor tinting, and ACES filmic tone mapping.
pub fn raytrace_level_scene(
    level: &LevelManifest,
    cam: &RenderCamera,
    tick_f: f64,
    cfg: &RaytracerConfig,
) -> Result<Framebuffer, RenderError> {
    let mut fb = Framebuffer::new(cfg.width, cfg.height)?;
    let fwd = (cam.look_at - cam.position).normalized();
    let right = fwd.cross(Vec3::UNIT_Y).normalized();
    let up = right.cross(fwd).normalized();
    let (yaw, pitch) = pr_math::yaw_pitch_from_direction(fwd);
    let _ = direction_from_yaw_pitch(yaw, pitch);

    let aspect = cfg.width as f64 / cfg.height as f64;
    let half_h = (cam.fov_deg.to_radians() * 0.5).tan();
    let half_w = half_h * aspect;

    let sub_offsets: &[(f64, f64)] = if cfg.supersample_2x2 {
        &[(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)]
    } else {
        &[(0.5, 0.5)]
    };

    for py in 0..cfg.height {
        for px in 0..cfg.width {
            let mut accum = [0.0_f32; 3];
            for &(ox, oy) in sub_offsets {
                let u = ((px as f64 + ox) / cfg.width as f64) * 2.0 - 1.0;
                let v = 1.0 - ((py as f64 + oy) / cfg.height as f64) * 2.0;
                let dir = (fwd + right * (u * half_w) + up * (v * half_h)).normalized();
                let c = trace_ray_hdr(level, Ray::new(cam.position, dir), tick_f, 0, cfg);
                accum[0] += c[0];
                accum[1] += c[1];
                accum[2] += c[2];
            }
            let inv = 1.0 / sub_offsets.len() as f32;
            let ldr = aces_tonemap_rgb([accum[0] * inv, accum[1] * inv, accum[2] * inv]);
            let idx = fb.idx(px, py);
            fb.color[idx] = [ldr[0], ldr[1], ldr[2], 255];
        }
    }

    Ok(fb)
}
