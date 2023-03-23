use crate::validator::{GlbValidationError, validate_glb_bytes};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Parsed inspection view of a binary Khronos `.glb` asset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedGlbSummary {
    pub generator: String,
    pub scene_name: String,
    pub node_names: Vec<String>,
    pub material_names: Vec<String>,
    pub camera_names: Vec<String>,
    pub total_accessor_elements: usize,
    pub bin_bytes: usize,
}

/// Parses and validates a `.glb` byte stream and extracts scene hierarchy metadata.
pub fn inspect_glb_bytes(bytes: &[u8]) -> Result<ParsedGlbSummary, GlbValidationError> {
    let report = validate_glb_bytes(bytes)?;
    let json_len = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let doc: Value = serde_json::from_slice(&bytes[20..20 + json_len])
        .map_err(|e| GlbValidationError::InvalidJson(e.to_string()))?;

    let generator = doc["asset"]["generator"]
        .as_str()
        .unwrap_or("unknown")
        .to_string();
    let scene_name = doc["scenes"][0]["name"]
        .as_str()
        .unwrap_or("default")
        .to_string();
    let node_names = doc["nodes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|n| n["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let material_names = doc["materials"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|m| m["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let camera_names = doc["cameras"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|c| c["name"].as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let total_accessor_elements = doc["accessors"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .map(|a| a["count"].as_u64().unwrap_or(0) as usize)
                .sum()
        })
        .unwrap_or(0);

    Ok(ParsedGlbSummary {
        generator,
        scene_name,
        node_names,
        material_names,
        camera_names,
        total_accessor_elements,
        bin_bytes: report.bin_chunk_bytes,
    })
}
