use crate::level::{LevelManifest, PlatformBlock};
use crate::target::TargetClass;
use pr_math::{Aabb, BvhEntry, Segment, StaticBvh, Vec3, swept_sphere_aabb};
use serde::{Deserialize, Serialize};

/// Result of a spatial BVH-accelerated closest obstacle / deck query inside a `LevelManifest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RaycastCorridorHit {
    pub entity_kind: String,
    pub entity_id: String,
    pub distance_u: f64,
    pub point: Vec3,
    pub normal: Vec3,
}

/// Summary metrics for an elevated-city stage's obstacle & sightline geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpatialSightlineAudit {
    pub level_id: String,
    pub direct_clear_targets: usize,
    pub occluded_targets: usize,
    pub mean_target_range_u: f64,
    pub max_target_range_u: f64,
    pub open_air_clearance_at_spawn_u: f64,
    pub feasible_reflector_pairs: usize,
}

/// Indexed BVH spatial acceleration wrapper over one authored `LevelManifest`.
#[derive(Debug, Clone)]
pub struct LevelSpatialIndex {
    pub level_id: String,
    obstacle_bvh: StaticBvh,
    obstacle_ids: Vec<String>,
    obstacle_boxes: Vec<Aabb>,
    platform_bvh: StaticBvh,
    platforms: Vec<PlatformBlock>,
}

impl LevelSpatialIndex {
    /// Builds balanced BVH indices over non-decorative solid obstacles and walkable platforms.
    pub fn build(level: &LevelManifest) -> Self {
        let mut obs_entries = Vec::new();
        let mut obs_ids = Vec::new();
        let mut obs_boxes = Vec::new();
        for o in &level.obstacles {
            if o.decorative_skyline {
                continue;
            }
            let id = obs_entries.len();
            obs_entries.push(BvhEntry { id, bounds: o.bounds });
            obs_ids.push(o.id.clone());
            obs_boxes.push(o.bounds);
        }

        let mut plat_entries = Vec::new();
        let mut plats = Vec::new();
        for p in &level.platforms {
            let id = plat_entries.len();
            plat_entries.push(BvhEntry { id, bounds: p.bounds });
            plats.push(p.clone());
        }

        Self {
            level_id: level.id.clone(),
            obstacle_bvh: StaticBvh::build(obs_entries),
            obstacle_ids: obs_ids,
            obstacle_boxes: obs_boxes,
            platform_bvh: StaticBvh::build(plat_entries),
            platforms: plats,
        }
    }

    /// Casts a swept-sphere segment through the obstacle & platform BVHs and returns the earliest hit.
    pub fn cast_segment(&self, from: Vec3, to: Vec3, radius_u: f64) -> Option<RaycastCorridorHit> {
        let seg = Segment::new(from, to);
        let len = from.distance(to);
        if len < 1e-6 {
            return None;
        }
        let q_box = Aabb::new(
            from.min(to) - Vec3::splat(radius_u + 0.05),
            from.max(to) + Vec3::splat(radius_u + 0.05),
        );

        let mut best_t = 1.0_f64;
        let mut best_hit: Option<RaycastCorridorHit> = None;

        for idx in self.obstacle_bvh.query_aabb(q_box) {
            if let Some(hit) = swept_sphere_aabb(seg, radius_u, self.obstacle_boxes[idx]) {
                if hit.t < best_t {
                    best_t = hit.t;
                    best_hit = Some(RaycastCorridorHit {
                        entity_kind: "Obstacle".into(),
                        entity_id: self.obstacle_ids[idx].clone(),
                        distance_u: hit.t * len,
                        point: hit.point,
                        normal: hit.normal,
                    });
                }
            }
        }

        for idx in self.platform_bvh.query_aabb(q_box) {
            let p = &self.platforms[idx];
            if let Some(hit) = swept_sphere_aabb(seg, radius_u, p.bounds) {
                if hit.t < best_t {
                    best_t = hit.t;
                    best_hit = Some(RaycastCorridorHit {
                        entity_kind: "Platform".into(),
                        entity_id: p.id.clone(),
                        distance_u: hit.t * len,
                        point: hit.point,
                        normal: hit.normal,
                    });
                }
            }
        }

        best_hit
    }

    /// Finds the nearest safe (`!restricted_contact`) walkable deck center to `pos`.
    pub fn nearest_safe_platform(&self, pos: Vec3) -> Option<(String, f64)> {
        let mut best: Option<(String, f64)> = None;
        for p in &self.platforms {
            if p.restricted_contact {
                continue;
            }
            let clamped = Vec3::new(
                pos.x.clamp(p.bounds.min.x, p.bounds.max.x),
                pos.y.clamp(p.bounds.min.y, p.bounds.max.y),
                pos.z.clamp(p.bounds.min.z, p.bounds.max.z),
            );
            let d = pos.distance(clamped);
            if best.as_ref().map(|b| d < b.1).unwrap_or(true) {
                best = Some((p.id.clone(), d));
            }
        }
        best
    }

    /// Casts a horizontal 12-ray visibility probe fan at `origin` to measure immediate open clearance.
    pub fn open_air_radius_at(&self, origin: Vec3, probe_dist_u: f64) -> f64 {
        let rays = 12usize;
        let mut min_d = probe_dist_u;
        for i in 0..rays {
            let ang = (i as f64 / rays as f64) * std::f64::consts::TAU;
            let dir = Vec3::new(ang.cos(), 0.0, ang.sin());
            if let Some(hit) = self.cast_segment(origin, origin + dir * probe_dist_u, 0.08) {
                if hit.distance_u < min_d {
                    min_d = hit.distance_u;
                }
            }
        }
        min_d
    }

    /// Evaluates sightlines from `spawn` eye position to all targets & two-hop reflector clear paths.
    pub fn audit_sightlines(&self, level: &LevelManifest) -> SpatialSightlineAudit {
        let eye = level.spawn.position + Vec3::new(0.0, 1.65, 0.0);
        let mut direct_clear = 0usize;
        let mut occluded = 0usize;
        let mut range_sum = 0.0_f64;
        let mut max_range = 0.0_f64;

        for t in &level.targets {
            let d = eye.distance(t.base_position);
            range_sum += d;
            if d > max_range {
                max_range = d;
            }
            if self.cast_segment(eye, t.base_position, 0.08).is_none() {
                direct_clear += 1;
            } else {
                occluded += 1;
            }
        }

        let mut feasible_reflector_pairs = 0usize;
        let reflectors: Vec<_> = level
            .targets
            .iter()
            .filter(|t| t.class == TargetClass::SurveyReflector)
            .collect();
        for r in &reflectors {
            if self.cast_segment(eye, r.base_position, 0.08).is_none() {
                for t in &level.targets {
                    if t.id != r.id
                        && !t.optional
                        && self.cast_segment(r.base_position, t.base_position, 0.08).is_none()
                    {
                        feasible_reflector_pairs += 1;
                    }
                }
            }
        }

        let n = level.targets.len().max(1) as f64;
        SpatialSightlineAudit {
            level_id: level.id.clone(),
            direct_clear_targets: direct_clear,
            occluded_targets: occluded,
            mean_target_range_u: range_sum / n,
            max_target_range_u: max_range,
            open_air_clearance_at_spawn_u: self.open_air_radius_at(eye, 18.0),
            feasible_reflector_pairs,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::{ObjectiveDag, ObjectiveNode};
    use crate::level::*;
    use crate::target::{PinnedTargetGeometry, TargetEntity, TargetShape};
    use pr_math::{CameraTimeline, Quat};

    #[test]
    fn level_spatial_index_detects_baffle_and_open_corridors() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "spatial_probe".into(),
            title: "Spatial".into(),
            subtitle: "Spatial".into(),
            is_campaign: false,
            theme: SkylineTheme::GlassRefractor,
            difficulty: DifficultyDrivers {
                chapter: 4,
                index_in_chapter: 1,
                nominal_range_u: 35.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 1,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::SurveyReflectorBounce],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.005,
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
            world_bounds: Aabb::new(Vec3::splat(-60.0), Vec3::splat(60.0)),
            platforms: vec![PlatformBlock {
                id: "safe_deck".into(),
                bounds: Aabb::new(Vec3::new(-8.0, -1.5, -8.0), Vec3::new(8.0, 0.0, 8.0)),
                color_rgb: [0.3, 0.3, 0.35],
                restricted_contact: false,
            }],
            obstacles: vec![ObstacleBlock {
                id: "baffle_mid".into(),
                kind: ObstacleKind::BlockedEasyShutter,
                bounds: Aabb::new(Vec3::new(-2.0, -1.0, -16.0), Vec3::new(10.0, 7.0, -14.5)),
                color_rgb: [0.35, 0.35, 0.4],
                decorative_skyline: false,
            }],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![
                TargetEntity {
                    id: "r1".into(),
                    class: TargetClass::SurveyReflector,
                    base_position: Vec3::new(-8.0, 2.0, -22.0),
                    base_orientation: Quat::IDENTITY,
                    shape: TargetShape::PlateObb {
                        half_extents: Vec3::new(2.0, 2.0, 0.16),
                    },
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
                        wireframe_half_extents: Vec3::splat(2.0),
                        callout_label: "R".into(),
                        always_pinned: true,
                    },
                    accent_rgb: [0.95, 0.85, 0.25],
                },
                TargetEntity {
                    id: "s1".into(),
                    class: TargetClass::Sensor,
                    base_position: Vec3::new(6.0, 2.0, -22.0),
                    base_orientation: Quat::IDENTITY,
                    shape: TargetShape::Sphere { radius: 1.0 },
                    periodic_track: Default::default(),
                    scripted_route_id: None,
                    starts_gate_id: None,
                    required_gate_window: None,
                    toggles_screen_ids: vec![],
                    toggles_field_ids: vec![],
                    optional: false,
                    min_bounces_required: 1,
                    reflector_gain: 1.0,
                    delayed_emitter: None,
                    pinned_geometry: PinnedTargetGeometry {
                        anchor_local: Vec3::ZERO,
                        wireframe_half_extents: Vec3::splat(1.0),
                        callout_label: "S".into(),
                        always_pinned: true,
                    },
                    accent_rgb: [0.2, 0.9, 0.8],
                },
            ],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o1".into(),
                    label: "o1".into(),
                    required_target_ids: vec!["s1".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let index = LevelSpatialIndex::build(&level);
        let audit = index.audit_sightlines(&level);
        assert_eq!(audit.direct_clear_targets, 1);
        assert_eq!(audit.occluded_targets, 1);
        assert_eq!(audit.feasible_reflector_pairs, 1);
        let nearest = index.nearest_safe_platform(Vec3::new(0.0, 0.0, 2.0)).unwrap();
        assert_eq!(nearest.0, "safe_deck");
    }
}
