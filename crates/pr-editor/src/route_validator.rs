use pr_math::{Aabb, Segment, Vec3, swept_sphere_aabb};
use pr_world::{CityZoneGraph, LevelManifest, LocomotionEnvelope, TargetClass};
use serde::{Deserialize, Serialize};

/// Jump & headroom walkability verdict for one authored `LevelManifest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteReachabilityReport {
    pub level_id: String,
    pub spawn_grounded: bool,
    pub exit_reachable: bool,
    pub safe_platform_count: usize,
    pub blocked_by_restricted_only: bool,
    pub headroom_clearance_violations: Vec<String>,
    pub shortest_safe_path_u: Option<f64>,
    pub vantage_coverage: Vec<VantageSightCheck>,
}

/// Evaluates whether a target is directly visible from spawn or requires bounce/reposition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VantageSightCheck {
    pub target_id: String,
    pub target_class: TargetClass,
    pub clear_from_spawn_eye: bool,
    pub clear_from_some_safe_deck: bool,
    pub blocking_occluder_id: Option<String>,
    pub requires_indirect_path: bool,
}

fn check_headroom_over_platforms(level: &LevelManifest, min_headroom_u: f64) -> Vec<String> {
    let mut violations = Vec::new();
    for plat in &level.platforms {
        if plat.restricted_contact {
            continue;
        }
        let head_zone = Aabb::new(
            Vec3::new(
                plat.bounds.min.x + 0.35,
                plat.bounds.max.y + 0.15,
                plat.bounds.min.z + 0.35,
            ),
            Vec3::new(
                plat.bounds.max.x - 0.35,
                plat.bounds.max.y + min_headroom_u,
                plat.bounds.max.z - 0.35,
            ),
        );
        if head_zone.max.x <= head_zone.min.x || head_zone.max.z <= head_zone.min.z {
            continue;
        }
        for obs in &level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            if head_zone.intersects_aabb(obs.bounds) {
                // Allow narrow perimeter parapets on outer edge unless spanning the full deck interior.
                let overlap_x = (head_zone.max.x.min(obs.bounds.max.x)
                    - head_zone.min.x.max(obs.bounds.min.x))
                .max(0.0);
                let overlap_z = (head_zone.max.z.min(obs.bounds.max.z)
                    - head_zone.min.z.max(obs.bounds.min.z))
                .max(0.0);
                let plat_area = ((head_zone.max.x - head_zone.min.x)
                    * (head_zone.max.z - head_zone.min.z))
                    .max(1e-3);
                if (overlap_x * overlap_z) / plat_area > 0.35 {
                    violations.push(format!("{} occluded by {}", plat.id, obs.id));
                }
            }
        }
    }
    violations
}

fn first_segment_occluder(level: &LevelManifest, from: Vec3, to: Vec3) -> Option<String> {
    let seg = Segment::new(from, to);
    let mut best_t = 1.0_f64;
    let mut best_id = None;
    for obs in &level.obstacles {
        if obs.decorative_skyline {
            continue;
        }
        if let Some(hit) = swept_sphere_aabb(seg, 0.12, obs.bounds) {
            if hit.t < best_t {
                best_t = hit.t;
                best_id = Some(obs.id.clone());
            }
        }
    }
    best_id
}

/// Validates rooftop jump reachability, deck headroom, and line-of-sight across `level`.
pub fn validate_level_routes(
    level: &LevelManifest,
    envelope: LocomotionEnvelope,
) -> RouteReachabilityReport {
    let graph = CityZoneGraph::from_level(level, envelope);
    let zone_audit = graph.audit();
    let reachable_ids = graph.reachable_safe_platforms();

    let spawn_eye = level.spawn.position + Vec3::new(0.0, 1.65, 0.0);
    let mut vantages = Vec::with_capacity(level.targets.len());

    for t in &level.targets {
        let blocker_spawn = first_segment_occluder(level, spawn_eye, t.base_position);
        let mut clear_any_deck = blocker_spawn.is_none();
        if !clear_any_deck {
            for plat in &level.platforms {
                if !reachable_ids.contains(&plat.id) {
                    continue;
                }
                let eye = Vec3::new(
                    plat.bounds.center().x,
                    plat.bounds.max.y + 1.65,
                    plat.bounds.center().z,
                );
                if first_segment_occluder(level, eye, t.base_position).is_none() {
                    clear_any_deck = true;
                    break;
                }
            }
        }

        let requires_indirect = t.min_bounces_required > 0
            || matches!(
                t.class,
                TargetClass::SurveyReflector | TargetClass::DelayedCausalTrigger
            )
            || !clear_any_deck;

        vantages.push(VantageSightCheck {
            target_id: t.id.clone(),
            target_class: t.class,
            clear_from_spawn_eye: blocker_spawn.is_none(),
            clear_from_some_safe_deck: clear_any_deck,
            blocking_occluder_id: blocker_spawn,
            requires_indirect_path: requires_indirect,
        });
    }

    let restricted_exists = zone_audit.restricted_cell_count > 0;
    RouteReachabilityReport {
        level_id: level.id.clone(),
        spawn_grounded: graph.spawn_cell_idx.is_some(),
        exit_reachable: zone_audit.exit_reachable_safely,
        safe_platform_count: zone_audit.safe_cell_count,
        blocked_by_restricted_only: restricted_exists && !zone_audit.exit_reachable_safely,
        headroom_clearance_violations: check_headroom_over_platforms(level, 1.9),
        shortest_safe_path_u: zone_audit.shortest_safe_path_u,
        vantage_coverage: vantages,
    }
}

/// Audits jump reachability & clearance across every stage in a level collection.
pub fn audit_all_stage_routes(levels: &[&LevelManifest]) -> Vec<RouteReachabilityReport> {
    let env = LocomotionEnvelope::default();
    levels
        .iter()
        .map(|lvl| validate_level_routes(lvl, env))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;

    #[test]
    fn all_campaign_levels_have_grounded_spawn_and_safe_exit_routes() {
        let catalog = CampaignCatalog::load_default();
        let levels = catalog.levels();
        let reports = audit_all_stage_routes(&levels);
        assert_eq!(reports.len(), 36);
        for rep in &reports {
            assert!(
                rep.spawn_grounded,
                "{} spawn is not grounded on a safe deck",
                rep.level_id
            );
            assert!(
                rep.exit_reachable,
                "{} exit is not safely reachable without touching restricted pads",
                rep.level_id
            );
            assert!(
                rep.headroom_clearance_violations.is_empty(),
                "{} has headroom violations: {:?}",
                rep.level_id,
                rep.headroom_clearance_violations
            );
        }
    }
}
