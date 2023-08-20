use pr_math::{Aabb, Obb, Quat, Vec3};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

/// Diagnostic report summarizing geometric transforms applied across a `LevelManifest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransformOperationReport {
    pub operation: String,
    pub platforms_modified: usize,
    pub obstacles_modified: usize,
    pub targets_modified: usize,
    pub screens_modified: usize,
    pub bounds_preserved: bool,
}

#[inline]
fn mirror_vec_x(v: Vec3, axis_x: f64) -> Vec3 {
    Vec3::new(2.0 * axis_x - v.x, v.y, v.z)
}

#[inline]
fn mirror_aabb_x(b: Aabb, axis_x: f64) -> Aabb {
    let x0 = 2.0 * axis_x - b.max.x;
    let x1 = 2.0 * axis_x - b.min.x;
    Aabb::new(
        Vec3::new(x0.min(x1), b.min.y, b.min.z),
        Vec3::new(x0.max(x1), b.max.y, b.max.z),
    )
}

#[inline]
fn mirror_quat_x(q: Quat) -> Quat {
    // Reflection across X plane reverses handedness of rotation around Y/Z while preserving X.
    Quat::new(q.x, -q.y, -q.z, q.w).normalized()
}

#[inline]
fn snap_scalar(v: f64, step: f64) -> f64 {
    (v / step).round() * step
}

/// Mirrors interactive level geometry across vertical plane `x = axis_x` (platforms, obstacles,
/// screens, refracting fields, targets, spawn, exit, and lateral crosswind X component).
pub fn mirror_level_across_x(level: &LevelManifest, axis_x: f64) -> (LevelManifest, TransformOperationReport) {
    let mut out = level.clone();
    out.spawn.position = mirror_vec_x(out.spawn.position, axis_x);
    out.spawn.yaw_rad = -out.spawn.yaw_rad;
    out.exit.center = mirror_vec_x(out.exit.center, axis_x);
    out.weather.base_wind.x = -out.weather.base_wind.x;
    out.weather.gust_amplitude.x = -out.weather.gust_amplitude.x;
    out.world_bounds = mirror_aabb_x(out.world_bounds, axis_x);

    for p in &mut out.platforms {
        p.bounds = mirror_aabb_x(p.bounds, axis_x);
    }
    for o in &mut out.obstacles {
        o.bounds = mirror_aabb_x(o.bounds, axis_x);
    }
    for s in &mut out.screens {
        s.obb = Obb::new(
            mirror_vec_x(s.obb.center, axis_x),
            s.obb.half_extents,
            mirror_quat_x(s.obb.orientation),
        );
    }
    for rf in &mut out.refracting_fields {
        rf.bounds = mirror_aabb_x(rf.bounds, axis_x);
        rf.deflection_accel.x = -rf.deflection_accel.x;
    }
    for t in &mut out.targets {
        t.base_position = mirror_vec_x(t.base_position, axis_x);
        t.base_orientation = mirror_quat_x(t.base_orientation);
        if let Some(em) = &mut t.delayed_emitter {
            em.emit_direction.x = -em.emit_direction.x;
            em.muzzle_offset.x = -em.muzzle_offset.x;
        }
    }

    let valid = pr_world::validate_level(&out).is_ok();
    let report = TransformOperationReport {
        operation: format!("mirror_x@{axis_x:.2}"),
        platforms_modified: out.platforms.len(),
        obstacles_modified: out.obstacles.len(),
        targets_modified: out.targets.len(),
        screens_modified: out.screens.len(),
        bounds_preserved: valid,
    };
    (out, report)
}

/// Translates all non-decorative play geometry cohesively by `delta` while expanding `world_bounds`.
pub fn translate_level_sector(level: &LevelManifest, delta: Vec3) -> (LevelManifest, TransformOperationReport) {
    let mut out = level.clone();
    out.spawn.position += delta;
    out.exit.center += delta;
    out.world_bounds = Aabb::new(out.world_bounds.min + delta, out.world_bounds.max + delta);

    for p in &mut out.platforms {
        p.bounds = Aabb::new(p.bounds.min + delta, p.bounds.max + delta);
    }
    for o in &mut out.obstacles {
        o.bounds = Aabb::new(o.bounds.min + delta, o.bounds.max + delta);
    }
    for s in &mut out.screens {
        s.obb.center += delta;
    }
    for rf in &mut out.refracting_fields {
        rf.bounds = Aabb::new(rf.bounds.min + delta, rf.bounds.max + delta);
    }
    for t in &mut out.targets {
        t.base_position += delta;
    }

    let valid = pr_world::validate_level(&out).is_ok();
    let report = TransformOperationReport {
        operation: format!("translate({:.2},{:.2},{:.2})", delta.x, delta.y, delta.z),
        platforms_modified: out.platforms.len(),
        obstacles_modified: out.obstacles.len(),
        targets_modified: out.targets.len(),
        screens_modified: out.screens.len(),
        bounds_preserved: valid,
    };
    (out, report)
}

/// Snaps structural platforms and obstacle bounding coordinates onto an architectural grid module `step_u`.
pub fn snap_level_geometry_to_grid(
    level: &LevelManifest,
    step_u: f64,
) -> (LevelManifest, TransformOperationReport) {
    let step = step_u.clamp(0.05, 4.0);
    let mut out = level.clone();

    let snap_box = |b: Aabb| -> Aabb {
        let mn = Vec3::new(
            snap_scalar(b.min.x, step),
            snap_scalar(b.min.y, step),
            snap_scalar(b.min.z, step),
        );
        let mut mx = Vec3::new(
            snap_scalar(b.max.x, step),
            snap_scalar(b.max.y, step),
            snap_scalar(b.max.z, step),
        );
        if mx.x - mn.x < step {
            mx.x = mn.x + step;
        }
        if mx.y - mn.y < step {
            mx.y = mn.y + step;
        }
        if mx.z - mn.z < step {
            mx.z = mn.z + step;
        }
        Aabb::new(mn, mx)
    };

    for p in &mut out.platforms {
        p.bounds = snap_box(p.bounds);
    }
    for o in &mut out.obstacles {
        if !o.decorative_skyline {
            o.bounds = snap_box(o.bounds);
        }
    }

    let valid = pr_world::validate_level(&out).is_ok();
    let report = TransformOperationReport {
        operation: format!("grid_snap@{step:.2}U"),
        platforms_modified: out.platforms.len(),
        obstacles_modified: out.obstacles.len(),
        targets_modified: 0,
        screens_modified: 0,
        bounds_preserved: valid,
    };
    (out, report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;

    #[test]
    fn mirror_and_translate_transforms_preserve_valid_level_geometry() {
        let catalog = CampaignCatalog::load_default();
        let lvl = &catalog.find("ch04_01").expect("ch04_01 exists").level;

        let (mirrored, rep_m) = mirror_level_across_x(lvl, 0.0);
        assert!(rep_m.bounds_preserved);
        assert!((mirrored.weather.base_wind.x + lvl.weather.base_wind.x).abs() < 1e-9);

        let (shifted, rep_t) = translate_level_sector(lvl, Vec3::new(12.0, 4.0, -8.0));
        assert!(rep_t.bounds_preserved);
        assert!((shifted.spawn.position - (lvl.spawn.position + Vec3::new(12.0, 4.0, -8.0))).length() < 1e-9);

        let (_snapped, rep_g) = snap_level_geometry_to_grid(lvl, 0.25);
        assert_eq!(rep_g.platforms_modified, lvl.platforms.len());
    }
}
