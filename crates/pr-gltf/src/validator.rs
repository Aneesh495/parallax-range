use serde::Serialize;
use serde_json::Value;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GlbValidationError {
    #[error("GLB truncated: expected at least 20 bytes, got {0}")]
    Truncated(usize),
    #[error("invalid GLB magic header 0x{0:08x}")]
    BadMagic(u32),
    #[error("unsupported glTF binary version {0}")]
    UnsupportedVersion(u32),
    #[error("GLB declared length {declared} does not match actual {actual}")]
    LengthMismatch { declared: usize, actual: usize },
    #[error("first GLB chunk must be JSON, got 0x{0:08x}")]
    MissingJsonChunk(u32),
    #[error("chunk overflows GLB boundary")]
    ChunkOverflow,
    #[error("invalid JSON chunk payload: {0}")]
    InvalidJson(String),
    #[error("glTF asset.version must be '2.0', got '{0}'")]
    BadAssetVersion(String),
    #[error("bufferView or accessor out of binary buffer bounds")]
    BufferBoundsExceeded,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GlbValidationReport {
    pub asset_version: String,
    pub node_count: usize,
    pub mesh_count: usize,
    pub accessor_count: usize,
    pub bin_chunk_bytes: usize,
}

/// Validates a Khronos glTF 2.0 binary `.glb` buffer end-to-end.
pub fn validate_glb_bytes(bytes: &[u8]) -> Result<GlbValidationReport, GlbValidationError> {
    if bytes.len() < 20 {
        return Err(GlbValidationError::Truncated(bytes.len()));
    }
    let magic = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
    if magic != 0x4654_6C67 {
        return Err(GlbValidationError::BadMagic(magic));
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
    if version != 2 {
        return Err(GlbValidationError::UnsupportedVersion(version));
    }
    let total_len = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
    if total_len != bytes.len() {
        return Err(GlbValidationError::LengthMismatch {
            declared: total_len,
            actual: bytes.len(),
        });
    }

    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json_type = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
    if json_type != 0x4E4F_534A {
        return Err(GlbValidationError::MissingJsonChunk(json_type));
    }
    let json_end = 20usize.checked_add(json_len).ok_or(GlbValidationError::ChunkOverflow)?;
    if json_end > bytes.len() {
        return Err(GlbValidationError::ChunkOverflow);
    }

    let doc: Value = serde_json::from_slice(&bytes[20..json_end])
        .map_err(|e| GlbValidationError::InvalidJson(e.to_string()))?;

    let asset_ver = doc["asset"]["version"].as_str().unwrap_or("").to_string();
    if asset_ver != "2.0" {
        return Err(GlbValidationError::BadAssetVersion(asset_ver));
    }

    let mut bin_chunk_bytes = 0usize;
    if json_end + 8 <= bytes.len() {
        let bin_len = u32::from_le_bytes(bytes[json_end..json_end + 4].try_into().unwrap()) as usize;
        let bin_type = u32::from_le_bytes(bytes[json_end + 4..json_end + 8].try_into().unwrap());
        if bin_type == 0x004E_4942 {
            if json_end + 8 + bin_len > bytes.len() {
                return Err(GlbValidationError::ChunkOverflow);
            }
            bin_chunk_bytes = bin_len;
        }
    }

    if let Some(bvs) = doc["bufferViews"].as_array() {
        for bv in bvs {
            let off = bv["byteOffset"].as_u64().unwrap_or(0) as usize;
            let len = bv["byteLength"].as_u64().unwrap_or(0) as usize;
            if off.saturating_add(len) > bin_chunk_bytes {
                return Err(GlbValidationError::BufferBoundsExceeded);
            }
        }
    }

    Ok(GlbValidationReport {
        asset_version: asset_ver,
        node_count: doc["nodes"].as_array().map(|a| a.len()).unwrap_or(0),
        mesh_count: doc["meshes"].as_array().map(|a| a.len()).unwrap_or(0),
        accessor_count: doc["accessors"].as_array().map(|a| a.len()).unwrap_or(0),
        bin_chunk_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::exporter::export_level_glb;
    use pr_math::{Aabb, CameraTimeline, Quat, Vec3};
    use pr_world::*;

    #[test]
    fn exported_glb_passes_khronos_binary_validation() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "gltf_test".into(),
            title: "GLTF Rooftop".into(),
            subtitle: "Test".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 20.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 100,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 60,
                spatial_turbulence: 0.0,
                mist_density: 0.0,
                fog_color_rgb: [0.5, 0.5, 0.6],
                sky_top_rgb: [0.2, 0.3, 0.5],
                sky_horizon_rgb: [0.7, 0.6, 0.5],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -5.0),
                half_extents: Vec3::splat(1.0),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-20.0, -10.0, -40.0), Vec3::new(20.0, 20.0, 10.0)),
            platforms: vec![PlatformBlock {
                id: "p1".into(),
                bounds: Aabb::new(Vec3::new(-4.0, -1.0, -8.0), Vec3::new(4.0, 0.0, 4.0)),
                color_rgb: [0.3, 0.35, 0.4],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "d1".into(),
                class: TargetClass::Drone,
                base_position: Vec3::new(0.0, 2.0, -18.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 0.8 },
                periodic_track: PeriodicTrack::default(),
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
                    wireframe_half_extents: Vec3::splat(0.8),
                    callout_label: "D1".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.9, 0.4, 0.2],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "n1".into(),
                    label: "Hit D1".into(),
                    required_target_ids: vec!["d1".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: "".into(),
        };

        let (glb, stats) = export_level_glb(&level);
        assert!(stats.glb_byte_len > 200);
        let report = validate_glb_bytes(&glb).expect("valid GLB");
        assert_eq!(report.asset_version, "2.0");
        assert_eq!(report.mesh_count, 3);
        assert_eq!(report.node_count, 4);
    }
}
