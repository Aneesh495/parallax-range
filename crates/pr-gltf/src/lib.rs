//! Khronos glTF 2.0 (.gltf and .glb) geometry exporter and structural validator
//! for Parallax Range elevated city levels and puzzle props.

pub mod animation;
pub mod city_meshes;
pub mod exporter;
pub mod exporter_report;
pub mod hierarchy_builder;
pub mod lod;
pub mod materials;
pub mod mesh;
pub mod props;
pub mod reader;
pub mod scene_validator;
pub mod validator;

pub use animation::{GltfAnimationTrack, sample_target_animation_track};
pub use city_meshes::{
    build_anemometer_mast_mesh, build_parabolic_arch_mesh, build_setback_spire_mesh,
    build_suspension_pylon_mesh,
};
pub use exporter::{GltfExportStats, export_level_glb, export_level_gltf_json};
pub use exporter_report::{
    CampaignGltfSuiteReport, LevelGltfBundleReport, audit_campaign_gltf_bundles,
    audit_level_gltf_bundle, format_gltf_suite_markdown,
};
pub use hierarchy_builder::{
    HierarchicalLevelScene, HierarchicalSceneNode, SceneCollectionGroup,
};
pub use lod::{LevelTriangleBudget, MeshLodTier, build_sphere_lod, estimate_level_triangle_budget};
pub use materials::{
    CityMaterialPalette, GltfPbrMaterialSpec, build_city_material_palette,
    material_index_for_obstacle, material_index_for_target,
};
pub use mesh::{MeshPrimitiveData, build_box_mesh, build_dish_mesh, build_sphere_mesh};
pub use props::{build_octahedron_prism, build_target_class_mesh, merge_primitives};
pub use reader::{ParsedGlbSummary, inspect_glb_bytes};
pub use scene_validator::{
    DeepGltfSceneAudit, DeepSceneError, PrimitiveGeometryReport, audit_exported_level_gltf,
    validate_gltf_json_deep, validate_mesh_winding_and_bounds,
};
pub use validator::{GlbValidationError, GlbValidationReport, validate_glb_bytes};
