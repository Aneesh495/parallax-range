use crate::materials::build_city_material_palette;
use crate::scene_validator::{DeepGltfSceneAudit, validate_gltf_json_deep};
use pr_math::{Quat, Vec3};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Semantic scene collection groups preserved in hierarchical `.gltf` exports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SceneCollectionGroup {
    WalkableDecks,
    ArchitecturalObstacles,
    ProtectiveOptics,
    InteractiveTargets,
    ElevatedSkyline,
}

impl SceneCollectionGroup {
    pub const fn node_name(self) -> &'static str {
        match self {
            Self::WalkableDecks => "WalkableDecksGroup",
            Self::ArchitecturalObstacles => "ArchitecturalObstaclesGroup",
            Self::ProtectiveOptics => "ProtectiveOpticsGroup",
            Self::InteractiveTargets => "InteractiveTargetsGroup",
            Self::ElevatedSkyline => "ElevatedSkylineGroup",
        }
    }
}

/// Logical node in the exported city scene graph prior to JSON serialization.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HierarchicalSceneNode {
    pub index: usize,
    pub name: String,
    pub group: Option<SceneCollectionGroup>,
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
    pub children: Vec<usize>,
    pub has_mesh_marker: bool,
}

/// Tree representation grouping all level entities under deterministic parent collection nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HierarchicalLevelScene {
    pub level_id: String,
    pub nodes: Vec<HierarchicalSceneNode>,
    pub root_indices: Vec<usize>,
}

impl HierarchicalLevelScene {
    /// Constructs a hierarchical scene tree for `level` with root collection groups `[1..=5]`.
    pub fn from_level(level: &LevelManifest) -> Self {
        let mut nodes = Vec::new();
        let mut group_children: [Vec<usize>; 5] = Default::default();

        // Reserve indices 0..5: 0 = CityRoot, 1..=5 = semantic group containers.
        nodes.push(HierarchicalSceneNode {
            index: 0,
            name: format!("ParallaxRange_{}", level.id),
            group: None,
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            children: vec![1, 2, 3, 4, 5],
            has_mesh_marker: false,
        });

        let groups = [
            SceneCollectionGroup::WalkableDecks,
            SceneCollectionGroup::ArchitecturalObstacles,
            SceneCollectionGroup::ProtectiveOptics,
            SceneCollectionGroup::InteractiveTargets,
            SceneCollectionGroup::ElevatedSkyline,
        ];
        for (i, g) in groups.into_iter().enumerate() {
            nodes.push(HierarchicalSceneNode {
                index: i + 1,
                name: g.node_name().into(),
                group: Some(g),
                translation: Vec3::ZERO,
                rotation: Quat::IDENTITY,
                scale: Vec3::ONE,
                children: vec![],
                has_mesh_marker: false,
            });
        }

        let mut push_leaf = |grp_idx: usize,
                             name: String,
                             grp: SceneCollectionGroup,
                             t: Vec3,
                             r: Quat,
                             s: Vec3| {
            let idx = nodes.len();
            nodes.push(HierarchicalSceneNode {
                index: idx,
                name,
                group: Some(grp),
                translation: t,
                rotation: r,
                scale: s,
                children: vec![],
                has_mesh_marker: true,
            });
            group_children[grp_idx].push(idx);
        };

        for p in &level.platforms {
            push_leaf(
                0,
                p.id.clone(),
                SceneCollectionGroup::WalkableDecks,
                p.bounds.center(),
                Quat::IDENTITY,
                p.bounds.max - p.bounds.min,
            );
        }
        for o in &level.obstacles {
            push_leaf(
                1,
                o.id.clone(),
                SceneCollectionGroup::ArchitecturalObstacles,
                o.bounds.center(),
                Quat::IDENTITY,
                o.bounds.max - o.bounds.min,
            );
        }
        for scr in &level.screens {
            push_leaf(
                2,
                scr.id.clone(),
                SceneCollectionGroup::ProtectiveOptics,
                scr.obb.center,
                scr.obb.orientation,
                scr.obb.half_extents * 2.0,
            );
        }
        for rf in &level.refracting_fields {
            push_leaf(
                2,
                rf.id.clone(),
                SceneCollectionGroup::ProtectiveOptics,
                rf.bounds.center(),
                Quat::IDENTITY,
                rf.bounds.max - rf.bounds.min,
            );
        }
        for t in &level.targets {
            let s = match t.shape {
                pr_world::TargetShape::Sphere { radius } => Vec3::splat(radius),
                pr_world::TargetShape::PlateObb { half_extents } => half_extents * 2.0,
            };
            push_leaf(
                3,
                t.id.clone(),
                SceneCollectionGroup::InteractiveTargets,
                t.base_position,
                t.base_orientation,
                s,
            );
        }
        for prop in &level.skyline_props {
            push_leaf(
                4,
                prop.id.clone(),
                SceneCollectionGroup::ElevatedSkyline,
                prop.position,
                prop.rotation,
                prop.scale,
            );
        }

        for (i, ch) in group_children.into_iter().enumerate() {
            nodes[i + 1].children = ch;
        }

        Self {
            level_id: level.id.clone(),
            nodes,
            root_indices: vec![0],
        }
    }

    /// Exports hierarchical glTF 2.0 JSON metadata including named PBR materials and tree nodes.
    pub fn to_hierarchical_gltf_json(&self, level: &LevelManifest) -> String {
        let palette = build_city_material_palette(level.theme);
        let materials_json: Vec<Value> = palette.specs.iter().map(|s| s.to_gltf_json()).collect();

        let nodes_json: Vec<Value> = self
            .nodes
            .iter()
            .map(|n| {
                let mut obj = json!({
                    "name": n.name,
                    "translation": [n.translation.x, n.translation.y, n.translation.z],
                    "rotation": [n.rotation.x, n.rotation.y, n.rotation.z, n.rotation.w],
                    "scale": [n.scale.x, n.scale.y, n.scale.z],
                });
                if !n.children.is_empty() {
                    obj["children"] = json!(n.children);
                }
                obj
            })
            .collect();

        let doc = json!({
            "asset": {
                "version": "2.0",
                "generator": "parallax-range-pr-gltf-hierarchy"
            },
            "scene": 0,
            "scenes": [{
                "name": format!("Scene_{}", level.id),
                "nodes": self.root_indices,
            }],
            "materials": materials_json,
            "nodes": nodes_json,
        });
        serde_json::to_string_pretty(&doc).unwrap_or_default()
    }

    /// Exports and deeply checks node hierarchy acyclicity and PBR materials.
    pub fn validate_hierarchy(&self, level: &LevelManifest) -> Result<DeepGltfSceneAudit, String> {
        let json_str = self.to_hierarchical_gltf_json(level);
        validate_gltf_json_deep(&self.level_id, &json_str).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Aabb;
    use pr_world::*;

    #[test]
    fn hierarchical_scene_organizes_collections_with_acyclic_nodes() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "hier_test".into(),
            title: "Hier".into(),
            subtitle: "Hier".into(),
            is_campaign: false,
            theme: SkylineTheme::GlassRefractor,
            difficulty: DifficultyDrivers {
                chapter: 4,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![],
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
                position: Vec3::ZERO,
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
                id: "deck0".into(),
                bounds: Aabb::new(Vec3::new(-5.0, -1.0, -5.0), Vec3::new(5.0, 0.0, 5.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![ObstacleBlock {
                id: "obs0".into(),
                kind: ObstacleKind::Parapet,
                bounds: Aabb::new(Vec3::new(-2.0, 0.0, -3.0), Vec3::new(2.0, 2.0, -2.5)),
                color_rgb: [0.4, 0.4, 0.4],
                decorative_skyline: false,
            }],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag { nodes: vec![] },
            camera_timeline: pr_math::CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![SkylineProp {
                id: "spire0".into(),
                position: Vec3::new(60.0, 10.0, -40.0),
                scale: Vec3::new(10.0, 60.0, 10.0),
                rotation: Quat::IDENTITY,
                color_rgb: [0.2, 0.3, 0.4],
            }],
            author_notes: String::new(),
        };

        let tree = HierarchicalLevelScene::from_level(&level);
        assert_eq!(tree.nodes.len(), 6 + 3);
        let audit = tree.validate_hierarchy(&level).expect("valid deep gltf tree");
        assert!(audit.node_dag_acyclic);
        assert!(audit.pbr_materials_valid);
        assert_eq!(audit.node_count, 9);
    }
}
