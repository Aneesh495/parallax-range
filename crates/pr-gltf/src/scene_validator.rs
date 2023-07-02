use crate::exporter::export_level_gltf_json;
use crate::mesh::MeshPrimitiveData;
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

/// Structural or geometric error identified during deep glTF 2.0 inspection.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DeepSceneError {
    #[error("invalid glTF JSON document: {0}")]
    InvalidJson(String),
    #[error("missing required glTF asset version 2.0")]
    BadVersion,
    #[error("material {index} has out-of-range PBR scalar '{field}'")]
    BadMaterialScalar { index: usize, field: &'static str },
    #[error("accessor {index} has missing or mismatched finite bounds")]
    InvalidAccessorBounds { index: usize },
    #[error("mesh buffer out-of-bounds index at vertex {index}")]
    IndexOutOfRange { index: usize },
    #[error("node cycle detected involving index {node_index}")]
    NodeCycle { node_index: usize },
}

/// Summary report covering glTF materials, accessors, and scene DAG invariants.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeepGltfSceneAudit {
    pub level_id: String,
    pub scene_count: usize,
    pub node_count: usize,
    pub mesh_count: usize,
    pub material_count: usize,
    pub accessor_count: usize,
    pub pbr_materials_valid: bool,
    pub accessors_finite: bool,
    pub node_dag_acyclic: bool,
}

/// Geometric sanity audit for a `MeshPrimitiveData` triangle buffer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrimitiveGeometryReport {
    pub vertex_count: usize,
    pub triangle_count: usize,
    pub degenerate_triangles: usize,
    pub inverted_winding_triangles: usize,
    pub bounding_volume_u3: f64,
    pub indices_valid: bool,
}

fn check_scalar_01(val: &Value, index: usize, field: &'static str) -> Result<(), DeepSceneError> {
    if let Some(n) = val.as_f64() {
        if !(0.0..=1.0).contains(&n) || !n.is_finite() {
            return Err(DeepSceneError::BadMaterialScalar { index, field });
        }
    }
    Ok(())
}

fn dfs_node_acyclic(
    idx: usize,
    nodes: &[Value],
    state: &mut [u8],
) -> Result<(), DeepSceneError> {
    match state[idx] {
        1 => return Err(DeepSceneError::NodeCycle { node_index: idx }),
        2 => return Ok(()),
        _ => {}
    }
    state[idx] = 1;
    if let Some(children) = nodes[idx]["children"].as_array() {
        for c in children {
            if let Some(ci) = c.as_u64().map(|v| v as usize) {
                if ci < nodes.len() {
                    dfs_node_acyclic(ci, nodes, state)?;
                }
            }
        }
    }
    state[idx] = 2;
    Ok(())
}

/// Performs deep structural, PBR range, accessor bounds, and node DAG validation on `.gltf` JSON.
pub fn validate_gltf_json_deep(level_id: &str, json_str: &str) -> Result<DeepGltfSceneAudit, DeepSceneError> {
    let doc: Value = serde_json::from_str(json_str)
        .map_err(|e| DeepSceneError::InvalidJson(e.to_string()))?;

    if doc["asset"]["version"].as_str() != Some("2.0") {
        return Err(DeepSceneError::BadVersion);
    }

    let materials = doc["materials"].as_array().map(|v| v.as_slice()).unwrap_or(&[]);
    for (idx, mat) in materials.iter().enumerate() {
        let pbr = &mat["pbrMetallicRoughness"];
        check_scalar_01(&pbr["metallicFactor"], idx, "metallicFactor")?;
        check_scalar_01(&pbr["roughnessFactor"], idx, "roughnessFactor")?;
        if let Some(arr) = pbr["baseColorFactor"].as_array() {
            for c in arr {
                check_scalar_01(c, idx, "baseColorFactor")?;
            }
        }
    }

    let accessors = doc["accessors"].as_array().map(|v| v.as_slice()).unwrap_or(&[]);
    for (idx, acc) in accessors.iter().enumerate() {
        if let Some(min_arr) = acc["min"].as_array() {
            if min_arr.iter().any(|v| !v.as_f64().map(|n| n.is_finite()).unwrap_or(false)) {
                return Err(DeepSceneError::InvalidAccessorBounds { index: idx });
            }
        }
        if let Some(max_arr) = acc["max"].as_array() {
            if max_arr.iter().any(|v| !v.as_f64().map(|n| n.is_finite()).unwrap_or(false)) {
                return Err(DeepSceneError::InvalidAccessorBounds { index: idx });
            }
        }
    }

    let nodes = doc["nodes"].as_array().map(|v| v.as_slice()).unwrap_or(&[]);
    let mut state = vec![0u8; nodes.len()];
    for i in 0..nodes.len() {
        if state[i] == 0 {
            dfs_node_acyclic(i, nodes, &mut state)?;
        }
    }

    Ok(DeepGltfSceneAudit {
        level_id: level_id.to_string(),
        scene_count: doc["scenes"].as_array().map(|v| v.len()).unwrap_or(0),
        node_count: nodes.len(),
        mesh_count: doc["meshes"].as_array().map(|v| v.len()).unwrap_or(0),
        material_count: materials.len(),
        accessor_count: accessors.len(),
        pbr_materials_valid: true,
        accessors_finite: true,
        node_dag_acyclic: true,
    })
}

/// Validates index safety, triangle degeneracy, and winding order alignment against stored normals.
pub fn validate_mesh_winding_and_bounds(mesh: &MeshPrimitiveData) -> PrimitiveGeometryReport {
    let v_count = mesh.positions.len();
    let tri_count = mesh.indices.len() / 3;
    let mut degenerate = 0usize;
    let mut inverted = 0usize;
    let mut indices_valid = mesh.indices.len().is_multiple_of(3);

    for tri in mesh.indices.chunks_exact(3) {
        let i0 = tri[0] as usize;
        let i1 = tri[1] as usize;
        let i2 = tri[2] as usize;
        if i0 >= v_count || i1 >= v_count || i2 >= v_count {
            indices_valid = false;
            continue;
        }
        let p0 = mesh.positions[i0];
        let p1 = mesh.positions[i1];
        let p2 = mesh.positions[i2];

        let e1 = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
        let e2 = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
        let cx = e1[1] * e2[2] - e1[2] * e2[1];
        let cy = e1[2] * e2[0] - e1[0] * e2[2];
        let cz = e1[0] * e2[1] - e1[1] * e2[0];
        let area2 = (cx * cx + cy * cy + cz * cz).sqrt();

        if area2 < 1e-7 {
            degenerate += 1;
            continue;
        }
        if mesh.normals.len() == v_count {
            let n0 = mesh.normals[i0];
            let dot = (cx * n0[0] + cy * n0[1] + cz * n0[2]) / area2;
            if dot < -0.35 {
                inverted += 1;
            }
        }
    }

    let dx = (mesh.max_pos[0] - mesh.min_pos[0]).max(0.0) as f64;
    let dy = (mesh.max_pos[1] - mesh.min_pos[1]).max(0.0) as f64;
    let dz = (mesh.max_pos[2] - mesh.min_pos[2]).max(0.0) as f64;

    PrimitiveGeometryReport {
        vertex_count: v_count,
        triangle_count: tri_count,
        degenerate_triangles: degenerate,
        inverted_winding_triangles: inverted,
        bounding_volume_u3: dx * dy * dz,
        indices_valid,
    }
}

/// Exports `level` to glTF JSON and runs deep scene structural validation.
pub fn audit_exported_level_gltf(level: &LevelManifest) -> Result<DeepGltfSceneAudit, DeepSceneError> {
    let json_str = export_level_gltf_json(level);
    validate_gltf_json_deep(&level.id, &json_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::{build_box_mesh, build_sphere_mesh};
    use crate::props::build_octahedron_prism;
    use pr_math::Vec3;

    #[test]
    fn primitive_winding_and_bounds_pass_on_standard_shapes() {
        let bx = build_box_mesh(Vec3::new(1.5, 1.0, 2.0));
        let sp = build_sphere_mesh(1.0, 12, 8);
        let oct = build_octahedron_prism(0.8);

        for m in [bx, sp, oct] {
            let rep = validate_mesh_winding_and_bounds(&m);
            assert!(rep.indices_valid);
            assert_eq!(rep.degenerate_triangles, 0);
            assert_eq!(rep.inverted_winding_triangles, 0);
            assert!(rep.bounding_volume_u3 > 0.5);
        }
    }

    #[test]
    fn deep_validator_rejects_bad_pbr_scalar_and_cycles() {
        let cyclic_json = r#"{
            "asset": { "version": "2.0" },
            "nodes": [
                { "children": [1] },
                { "children": [0] }
            ]
        }"#;
        let err = validate_gltf_json_deep("bad_cycle", cyclic_json).unwrap_err();
        assert!(matches!(err, DeepSceneError::NodeCycle { .. }));

        let bad_mat = r#"{
            "asset": { "version": "2.0" },
            "materials": [
                { "pbrMetallicRoughness": { "metallicFactor": 1.8 } }
            ]
        }"#;
        let err2 = validate_gltf_json_deep("bad_mat", bad_mat).unwrap_err();
        assert!(matches!(err2, DeepSceneError::BadMaterialScalar { .. }));
    }
}
