use pr_math::{Segment, Vec3, swept_sphere_aabb};
use pr_world::LevelManifest;

/// Computes directional sun + sky hemisphere + Blinn-Phong specular surface shading.
pub fn shade_surface_lit(
    world_pos: Vec3,
    normal: Vec3,
    cam_pos: Vec3,
    base_rgb: [f32; 3],
    metallic: f32,
    roughness: f32,
    sun_dir: Vec3,
    shadow_factor: f32,
) -> [f32; 3] {
    let n = normal.normalized();
    let l = sun_dir.normalized();
    let v = (cam_pos - world_pos).normalized();
    let h = (l + v).normalized();

    let ndotl = n.dot(l).max(0.0) as f32 * shadow_factor.clamp(0.25, 1.0);
    let hemi = (0.5 + 0.5 * n.y as f32).clamp(0.15, 1.0);
    let spec_pow = ((1.0 - roughness.clamp(0.05, 0.98)) * 64.0).max(2.0);
    let ndoth = n.dot(h).max(0.0) as f32;
    let spec = ndoth.powf(spec_pow) * (0.2 + 0.8 * metallic) * shadow_factor;

    let ambient = 0.26 * hemi;
    [
        (base_rgb[0] * (ambient + 0.72 * ndotl) + spec).clamp(0.0, 1.5),
        (base_rgb[1] * (ambient + 0.72 * ndotl) + spec).clamp(0.0, 1.5),
        (base_rgb[2] * (ambient + 0.72 * ndotl) + spec).clamp(0.0, 1.5),
    ]
}

/// Evaluates hard/soft shadow factor `[0.35, 1.0]` along a ray from `world_pos` toward `sun_dir`.
pub fn sample_sun_shadow(level: &LevelManifest, world_pos: Vec3, sun_dir: Vec3) -> f32 {
    let seg = Segment::new(world_pos + sun_dir * 0.15, world_pos + sun_dir * 85.0);
    for obs in &level.obstacles {
        if obs.decorative_skyline {
            continue;
        }
        if swept_sphere_aabb(seg, 0.01, obs.bounds).is_some() {
            return 0.42;
        }
    }
    for plat in &level.platforms {
        if swept_sphere_aabb(seg, 0.01, plat.bounds).is_some() {
            return 0.48;
        }
    }
    1.0
}
