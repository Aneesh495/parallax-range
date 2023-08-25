use crate::exporter::{export_level_glb, export_level_gltf_json};
use crate::lod::{LevelTriangleBudget, MeshLodTier, estimate_level_triangle_budget};
use crate::scene_validator::{DeepGltfSceneAudit, validate_gltf_json_deep};
use crate::validator::{GlbValidationReport, validate_glb_bytes};
use pr_world::LevelManifest;
use serde::Serialize;

/// Comprehensive glTF 2.0 binary + ASCII JSON + LOD audit record for one city level.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LevelGltfBundleReport {
    pub level_id: String,
    pub glb_bytes: usize,
    pub gltf_json_bytes: usize,
    pub glb_report: GlbValidationReport,
    pub deep_audit: DeepGltfSceneAudit,
    pub lod_budgets: Vec<LevelTriangleBudget>,
}

/// Cross-campaign glTF export verification summary across all authored stages.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CampaignGltfSuiteReport {
    pub levels_audited: usize,
    pub total_glb_bytes: usize,
    pub total_meshes_exported: usize,
    pub all_valid: bool,
    pub rows: Vec<LevelGltfBundleReport>,
}

/// Exports and validates both `.glb` binary and `.gltf` JSON bundles for `level` across LOD tiers.
pub fn audit_level_gltf_bundle(level: &LevelManifest) -> Result<LevelGltfBundleReport, String> {
    let (glb, _) = export_level_glb(level);
    let glb_report = validate_glb_bytes(&glb).map_err(|e| format!("{}: glb err: {e}", level.id))?;
    let json_str = export_level_gltf_json(level);
    let deep_audit = validate_gltf_json_deep(&level.id, &json_str)
        .map_err(|e| format!("{}: deep json err: {e}", level.id))?;

    let lod_budgets = [MeshLodTier::High, MeshLodTier::Medium, MeshLodTier::Low]
        .into_iter()
        .map(|tier| estimate_level_triangle_budget(level, tier))
        .collect();

    Ok(LevelGltfBundleReport {
        level_id: level.id.clone(),
        glb_bytes: glb.len(),
        gltf_json_bytes: json_str.len(),
        glb_report,
        deep_audit,
        lod_budgets,
    })
}

/// Runs binary + structural + LOD budget audits across every provided `LevelManifest`.
pub fn audit_campaign_gltf_bundles(levels: &[&LevelManifest]) -> Result<CampaignGltfSuiteReport, String> {
    let mut rows = Vec::with_capacity(levels.len());
    let mut total_bytes = 0usize;
    let mut total_meshes = 0usize;
    let mut all_valid = true;

    for lvl in levels {
        let row = audit_level_gltf_bundle(lvl)?;
        total_bytes += row.glb_bytes;
        total_meshes += row.glb_report.mesh_count;
        if !row.deep_audit.pbr_materials_valid || !row.deep_audit.node_dag_acyclic {
            all_valid = false;
        }
        rows.push(row);
    }

    Ok(CampaignGltfSuiteReport {
        levels_audited: rows.len(),
        total_glb_bytes: total_bytes,
        total_meshes_exported: total_meshes,
        all_valid,
        rows,
    })
}

/// Formats `CampaignGltfSuiteReport` into a concise Markdown size & mesh breakdown table.
pub fn format_gltf_suite_markdown(report: &CampaignGltfSuiteReport) -> String {
    let mut md = String::from("# Khronos glTF 2.0 City Export Audit\n\n");
    md.push_str(&format!(
        "- Levels validated: {}\n- Total binary `.glb` payload: {} bytes\n- Total meshes: {}\n\n",
        report.levels_audited, report.total_glb_bytes, report.total_meshes_exported
    ));
    md.push_str("| Level | GLB (B) | JSON (B) | Nodes | Meshes | High LOD Tris |\n");
    md.push_str("| --- | ---: | ---: | ---: | ---: | ---: |\n");
    for r in &report.rows {
        let high_tris = r.lod_budgets.first().map(|b| b.total_tris).unwrap_or(0);
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            r.level_id,
            r.glb_bytes,
            r.gltf_json_bytes,
            r.glb_report.node_count,
            r.glb_report.mesh_count,
            high_tris
        ));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::{Aabb, CameraTimeline, Quat, Vec3};
    use pr_world::*;

    #[test]
    fn gltf_bundle_audit_validates_binary_json_and_lod_tiers() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "gltf_audit_lvl".into(),
            title: "Audit".into(),
            subtitle: "Audit".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.004,
                fog_color_rgb: [0.5, 0.5, 0.5],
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
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, -6.0), Vec3::new(6.0, 0.0, 6.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "t".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 2.0, -20.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 1.0 },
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
                    wireframe_half_extents: Vec3::splat(1.0),
                    callout_label: "T".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.8, 0.9],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag { nodes: vec![] },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let suit = audit_campaign_gltf_bundles(&[&level]).expect("audit runs");
        assert_eq!(suit.levels_audited, 1);
        assert!(suit.all_valid);
        assert!(suit.total_glb_bytes > 200);
        let md = format_gltf_suite_markdown(&suit);
        assert!(md.contains("gltf_audit_lvl"));
    }
}
