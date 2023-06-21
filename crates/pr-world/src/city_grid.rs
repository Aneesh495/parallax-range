use crate::level::{LevelManifest, PlatformBlock};
use pr_math::{Aabb, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BinaryHeap, VecDeque};
use std::cmp::Ordering;

/// Architectural elevation stratum inside the elevated city.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ElevationTier {
    LowerConcourse,
    ViaductDeck,
    HighGantry,
    ZenithSpire,
}

impl ElevationTier {
    pub fn classify_elevation(y_u: f64) -> Self {
        if y_u < -2.0 {
            ElevationTier::LowerConcourse
        } else if y_u < 4.0 {
            ElevationTier::ViaductDeck
        } else if y_u < 14.0 {
            ElevationTier::HighGantry
        } else {
            ElevationTier::ZenithSpire
        }
    }
}

/// Wind exposure profile derived from platform location and open facade clearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindExposureBand {
    Sheltered,
    ModerateShear,
    ExposedOverpass,
}

/// Walkable spatial node wrapping one `PlatformBlock`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZoneCell {
    pub index: usize,
    pub platform_id: String,
    pub tier: ElevationTier,
    pub top_y_u: f64,
    pub area_u2: f64,
    pub bounds: Aabb,
    pub restricted_contact: bool,
    pub wind_exposure: WindExposureBand,
}

/// Traversable pedestrian/jump transition between two `ZoneCell` nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WalkableEdge {
    pub from_idx: usize,
    pub to_idx: usize,
    pub horizontal_gap_u: f64,
    pub step_delta_y_u: f64,
    pub requires_jump: bool,
    pub traversal_cost_u: f64,
}

/// Graph modeling rooftop walkability & jump reachability across an authored city stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CityZoneGraph {
    pub level_id: String,
    pub cells: Vec<ZoneCell>,
    pub edges: Vec<WalkableEdge>,
    pub spawn_cell_idx: Option<usize>,
    pub exit_cell_idx: Option<usize>,
}

/// Locomotion clearance bounds matching `pr_pulse` movement parameters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LocomotionEnvelope {
    pub max_jump_gap_u: f64,
    pub max_step_up_u: f64,
    pub max_safe_drop_u: f64,
}

impl Default for LocomotionEnvelope {
    fn default() -> Self {
        Self {
            max_jump_gap_u: 5.2,
            max_step_up_u: 1.55,
            max_safe_drop_u: 8.5,
        }
    }
}

/// Quantitative reachability & elevation-tier report for one level's walkable skyline decks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CityZoneAudit {
    pub level_id: String,
    pub cell_count: usize,
    pub safe_cell_count: usize,
    pub restricted_cell_count: usize,
    pub walkable_edge_count: usize,
    pub exit_reachable_safely: bool,
    pub shortest_safe_path_u: Option<f64>,
    pub total_walkable_area_u2: f64,
    pub elevation_tiers_used: Vec<ElevationTier>,
}

fn horizontal_gap(a: Aabb, b: Aabb) -> f64 {
    let dx = (b.min.x - a.max.x).max(a.min.x - b.max.x).max(0.0);
    let dz = (b.min.z - a.max.z).max(a.min.z - b.max.z).max(0.0);
    (dx * dx + dz * dz).sqrt()
}

fn top_center(p: &PlatformBlock) -> Vec3 {
    let c = p.bounds.center();
    Vec3::new(c.x, p.bounds.max.y, c.z)
}

fn point_inside_xz_with_margin(p: Vec3, b: Aabb, margin: f64) -> bool {
    p.x >= b.min.x - margin
        && p.x <= b.max.x + margin
        && p.z >= b.min.z - margin
        && p.z <= b.max.z + margin
}

fn classify_wind_exposure(level: &LevelManifest, p: &PlatformBlock) -> WindExposureBand {
    let wind_speed = level.weather.base_wind.length();
    if wind_speed < 0.8 {
        return WindExposureBand::Sheltered;
    }
    let sheltered_by_parapet = level.obstacles.iter().any(|o| {
        !o.decorative_skyline
            && o.bounds.max.y > p.bounds.max.y + 0.8
            && horizontal_gap(o.bounds, p.bounds) < 2.5
    });
    if sheltered_by_parapet && wind_speed < 6.0 {
        WindExposureBand::ModerateShear
    } else if wind_speed >= 4.0 {
        WindExposureBand::ExposedOverpass
    } else {
        WindExposureBand::ModerateShear
    }
}

impl CityZoneGraph {
    /// Builds a walkable deck connectivity graph from `level` using `envelope` jump constraints.
    pub fn from_level(level: &LevelManifest, envelope: LocomotionEnvelope) -> Self {
        let mut cells = Vec::with_capacity(level.platforms.len());
        for (index, p) in level.platforms.iter().enumerate() {
            let span_x = (p.bounds.max.x - p.bounds.min.x).max(0.0);
            let span_z = (p.bounds.max.z - p.bounds.min.z).max(0.0);
            cells.push(ZoneCell {
                index,
                platform_id: p.id.clone(),
                tier: ElevationTier::classify_elevation(p.bounds.max.y),
                top_y_u: p.bounds.max.y,
                area_u2: span_x * span_z,
                bounds: p.bounds,
                restricted_contact: p.restricted_contact,
                wind_exposure: classify_wind_exposure(level, p),
            });
        }

        let mut edges = Vec::new();
        for i in 0..cells.len() {
            for j in 0..cells.len() {
                if i == j {
                    continue;
                }
                let a = &cells[i];
                let b = &cells[j];
                let gap = horizontal_gap(a.bounds, b.bounds);
                let dy = b.top_y_u - a.top_y_u;
                if gap <= envelope.max_jump_gap_u
                    && dy <= envelope.max_step_up_u
                    && dy >= -envelope.max_safe_drop_u
                {
                    let ca = a.bounds.center();
                    let cb = b.bounds.center();
                    let center_dist = ((ca.x - cb.x).powi(2) + (ca.z - cb.z).powi(2)).sqrt();
                    edges.push(WalkableEdge {
                        from_idx: i,
                        to_idx: j,
                        horizontal_gap_u: gap,
                        step_delta_y_u: dy,
                        requires_jump: gap > 0.35 || dy > 0.4,
                        traversal_cost_u: center_dist + if gap > 0.35 { 1.5 } else { 0.0 },
                    });
                }
            }
        }

        let spawn_cell_idx = cells
            .iter()
            .filter(|c| !c.restricted_contact)
            .find(|c| {
                point_inside_xz_with_margin(level.spawn.position, c.bounds, 0.4)
                    && (level.spawn.position.y - c.top_y_u).abs() <= 1.2
            })
            .map(|c| c.index);

        let exit_cell_idx = cells
            .iter()
            .filter(|c| !c.restricted_contact)
            .min_by(|a, b| {
                let da = top_center(&level.platforms[a.index]).distance(level.exit.center);
                let db = top_center(&level.platforms[b.index]).distance(level.exit.center);
                da.partial_cmp(&db).unwrap_or(Ordering::Equal)
            })
            .filter(|c| {
                point_inside_xz_with_margin(level.exit.center, c.bounds, 2.0)
                    && (level.exit.center.y - c.top_y_u).abs() <= 2.6
            })
            .map(|c| c.index);

        Self {
            level_id: level.id.clone(),
            cells,
            edges,
            spawn_cell_idx,
            exit_cell_idx,
        }
    }

    /// Runs Dijkstra shortest-path from `spawn_cell_idx` to `exit_cell_idx` skipping `restricted_contact` pads.
    pub fn shortest_safe_path_cost(&self) -> Option<f64> {
        let start = self.spawn_cell_idx?;
        let goal = self.exit_cell_idx?;
        if start == goal {
            return Some(0.0);
        }

        #[derive(Copy, Clone, PartialEq)]
        struct State {
            cost: f64,
            node: usize,
        }
        impl Eq for State {}
        impl Ord for State {
            fn cmp(&self, other: &Self) -> Ordering {
                other
                    .cost
                    .partial_cmp(&self.cost)
                    .unwrap_or(Ordering::Equal)
            }
        }
        impl PartialOrd for State {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }

        let mut dist = vec![f64::INFINITY; self.cells.len()];
        dist[start] = 0.0;
        let mut heap = BinaryHeap::new();
        heap.push(State {
            cost: 0.0,
            node: start,
        });

        while let Some(State { cost, node }) = heap.pop() {
            if node == goal {
                return Some(cost);
            }
            if cost > dist[node] {
                continue;
            }
            for edge in self.edges.iter().filter(|e| e.from_idx == node) {
                if self.cells[edge.to_idx].restricted_contact {
                    continue;
                }
                let next = cost + edge.traversal_cost_u;
                if next < dist[edge.to_idx] {
                    dist[edge.to_idx] = next;
                    heap.push(State {
                        cost: next,
                        node: edge.to_idx,
                    });
                }
            }
        }
        None
    }

    /// Performs BFS from `spawn_cell_idx` across non-restricted decks and returns reachable platform IDs.
    pub fn reachable_safe_platforms(&self) -> Vec<String> {
        let Some(start) = self.spawn_cell_idx else {
            return Vec::new();
        };
        let mut visited = vec![false; self.cells.len()];
        let mut q = VecDeque::new();
        visited[start] = true;
        q.push_back(start);
        let mut out = Vec::new();

        while let Some(u) = q.pop_front() {
            out.push(self.cells[u].platform_id.clone());
            for edge in self.edges.iter().filter(|e| e.from_idx == u) {
                if !visited[edge.to_idx] && !self.cells[edge.to_idx].restricted_contact {
                    visited[edge.to_idx] = true;
                    q.push_back(edge.to_idx);
                }
            }
        }
        out
    }

    /// Summarizes zone topology, safe area, elevation strata, and spawn-to-exit reachability.
    pub fn audit(&self) -> CityZoneAudit {
        let safe_cells: Vec<&ZoneCell> = self
            .cells
            .iter()
            .filter(|c| !c.restricted_contact)
            .collect();
        let mut tiers: Vec<ElevationTier> = safe_cells.iter().map(|c| c.tier).collect();
        tiers.sort();
        tiers.dedup();
        let shortest = self.shortest_safe_path_cost();

        CityZoneAudit {
            level_id: self.level_id.clone(),
            cell_count: self.cells.len(),
            safe_cell_count: safe_cells.len(),
            restricted_cell_count: self.cells.len() - safe_cells.len(),
            walkable_edge_count: self.edges.len(),
            exit_reachable_safely: shortest.is_some(),
            shortest_safe_path_u: shortest,
            total_walkable_area_u2: safe_cells.iter().map(|c| c.area_u2).sum(),
            elevation_tiers_used: tiers,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::{ObjectiveDag, ObjectiveNode};
    use crate::level::*;
    use pr_math::{CameraKeyframe, CameraTimeline, EasingCurve};

    #[test]
    fn city_zone_graph_routes_around_restricted_apron() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "city_route_test".into(),
            title: "Route".into(),
            subtitle: "Route".into(),
            is_campaign: false,
            theme: SkylineTheme::SodiumOverpass,
            difficulty: DifficultyDrivers {
                chapter: 5,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 5.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 200,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::NoncontactConstraint],
            weather: WeatherProfile {
                base_wind: Vec3::new(5.0, 0.0, 0.0),
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.008,
                fog_color_rgb: [0.5, 0.5, 0.5],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.7, 0.6, 0.4],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 4.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -14.0),
                half_extents: Vec3::splat(1.6),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-50.0), Vec3::splat(50.0)),
            platforms: vec![
                PlatformBlock {
                    id: "spawn_pad".into(),
                    bounds: Aabb::new(Vec3::new(-6.0, -1.0, 0.0), Vec3::new(6.0, 0.0, 8.0)),
                    color_rgb: [0.3, 0.3, 0.35],
                    restricted_contact: false,
                },
                PlatformBlock {
                    id: "restricted_mid".into(),
                    bounds: Aabb::new(Vec3::new(-4.0, -1.0, -10.0), Vec3::new(4.0, 0.0, -0.5)),
                    color_rgb: [0.8, 0.2, 0.2],
                    restricted_contact: true,
                },
                PlatformBlock {
                    id: "flank_catwalk".into(),
                    bounds: Aabb::new(Vec3::new(5.5, -1.0, -10.5), Vec3::new(8.5, 0.5, 0.5)),
                    color_rgb: [0.35, 0.35, 0.4],
                    restricted_contact: false,
                },
                PlatformBlock {
                    id: "exit_pad".into(),
                    bounds: Aabb::new(Vec3::new(-6.0, -1.0, -18.0), Vec3::new(9.0, 0.0, -10.2)),
                    color_rgb: [0.3, 0.3, 0.35],
                    restricted_contact: false,
                },
            ],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "exit".into(),
                    label: "exit".into(),
                    required_target_ids: vec![],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: true,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new(
                "cam",
                false,
                vec![CameraKeyframe {
                    tick: 0,
                    position: Vec3::new(0.0, 6.0, 10.0),
                    look_at: Vec3::ZERO,
                    fov_deg: 60.0,
                    focal_distance_u: 20.0,
                    dof_aperture: 0.2,
                    easing: EasingCurve::Linear,
                }],
            ),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let graph = CityZoneGraph::from_level(&level, LocomotionEnvelope::default());
        let audit = graph.audit();
        assert!(audit.exit_reachable_safely);
        assert_eq!(audit.restricted_cell_count, 1);
        assert_eq!(audit.safe_cell_count, 3);
        let reached = graph.reachable_safe_platforms();
        assert!(reached.contains(&"flank_catwalk".to_string()));
        assert!(!reached.contains(&"restricted_mid".to_string()));
    }
}
