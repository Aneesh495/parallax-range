use pr_math::{Segment, swept_sphere_aabb};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

/// Sightline diagnostic for a single target relative to the level's spawn eye pose.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetSightlineReport {
    pub target_id: String,
    pub range_u: f64,
    pub direct_line_clear: bool,
    pub occluding_obstacle_id: Option<String>,
}

/// Designer-facing sightline & jump-gap diagnostics for editor feedback.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelDesignDiagnostics {
    pub level_id: String,
    pub platform_count: usize,
    pub target_count: usize,
    pub target_sightlines: Vec<TargetSightlineReport>,
    pub exit_distance_from_spawn_u: f64,
}

pub fn analyze_level_design(level: &LevelManifest) -> LevelDesignDiagnostics {
    let eye = level.spawn.position + pr_math::Vec3::new(0.0, 1.65, 0.0);
    let mut target_sightlines = Vec::with_capacity(level.targets.len());

    for t in &level.targets {
        let seg = Segment::new(eye, t.base_position);
        let mut blocker: Option<String> = None;
        let mut best_t = 1.0_f64;
        for obs in &level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            if let Some(hit) = swept_sphere_aabb(seg, 0.05, obs.bounds) {
                if hit.t < best_t {
                    best_t = hit.t;
                    blocker = Some(obs.id.clone());
                }
            }
        }
        target_sightlines.push(TargetSightlineReport {
            target_id: t.id.clone(),
            range_u: eye.distance(t.base_position),
            direct_line_clear: blocker.is_none(),
            occluding_obstacle_id: blocker,
        });
    }

    LevelDesignDiagnostics {
        level_id: level.id.clone(),
        platform_count: level.platforms.len(),
        target_count: level.targets.len(),
        target_sightlines,
        exit_distance_from_spawn_u: level.spawn.position.distance(level.exit.center),
    }
}
