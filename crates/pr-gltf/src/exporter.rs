use crate::mesh::{MeshPrimitiveData, build_box_mesh, build_dish_mesh, build_sphere_mesh};
use pr_math::Vec3;
use pr_world::{LevelManifest, TargetClass, TargetShape};
use serde::Serialize;
use serde_json::json;

/// Summary metrics for an exported Khronos glTF 2.0 level bundle.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GltfExportStats {
    pub level_id: String,
    pub node_count: usize,
    pub mesh_count: usize,
    pub material_count: usize,
    pub total_vertices: usize,
    pub total_triangles: usize,
    pub glb_byte_len: usize,
}

#[derive(Default)]
struct GltfBuilder {
    bin_buf: Vec<u8>,
    buffer_views: Vec<serde_json::Value>,
    accessors: Vec<serde_json::Value>,
    meshes: Vec<serde_json::Value>,
    materials: Vec<serde_json::Value>,
    nodes: Vec<serde_json::Value>,
    total_vertices: usize,
    total_triangles: usize,
}

impl GltfBuilder {
    fn align4(&mut self) {
        while self.bin_buf.len() % 4 != 0 {
            self.bin_buf.push(0);
        }
    }

    fn push_bytes(&mut self, bytes: &[u8], target: u32) -> usize {
        self.align4();
        let offset = self.bin_buf.len();
        self.bin_buf.extend_from_slice(bytes);
        let bv_idx = self.buffer_views.len();
        self.buffer_views.push(json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": bytes.len(),
            "target": target
        }));
        bv_idx
    }

    fn add_material(
        &mut self,
        name: &str,
        rgb: [f32; 3],
        alpha: f32,
        metallic: f32,
        roughness: f32,
        emissive: [f32; 3],
    ) -> usize {
        let idx = self.materials.len();
        let mut mat = json!({
            "name": name,
            "pbrMetallicRoughness": {
                "baseColorFactor": [rgb[0], rgb[1], rgb[2], alpha],
                "metallicFactor": metallic,
                "roughnessFactor": roughness
            },
            "emissiveFactor": emissive
        });
        if alpha < 0.99 {
            mat["alphaMode"] = json!("BLEND");
        }
        self.materials.push(mat);
        idx
    }

    fn add_mesh(&mut self, name: &str, mesh: &MeshPrimitiveData, material_idx: usize) -> usize {
        let pos_bytes = f32_triples_to_le(&mesh.positions);
        let pos_bv = self.push_bytes(&pos_bytes, 34962);
        let pos_acc = self.accessors.len();
        self.accessors.push(json!({
            "bufferView": pos_bv,
            "componentType": 5126,
            "count": mesh.positions.len(),
            "type": "VEC3",
            "min": mesh.min_pos,
            "max": mesh.max_pos
        }));

        let norm_bytes = f32_triples_to_le(&mesh.normals);
        let norm_bv = self.push_bytes(&norm_bytes, 34962);
        let norm_acc = self.accessors.len();
        self.accessors.push(json!({
            "bufferView": norm_bv,
            "componentType": 5126,
            "count": mesh.normals.len(),
            "type": "VEC3"
        }));

        let uv_bytes = f32_pairs_to_le(&mesh.uvs);
        let uv_bv = self.push_bytes(&uv_bytes, 34962);
        let uv_acc = self.accessors.len();
        self.accessors.push(json!({
            "bufferView": uv_bv,
            "componentType": 5126,
            "count": mesh.uvs.len(),
            "type": "VEC2"
        }));

        let idx_bytes = u16_to_le(&mesh.indices);
        let idx_bv = self.push_bytes(&idx_bytes, 34963);
        let idx_acc = self.accessors.len();
        self.accessors.push(json!({
            "bufferView": idx_bv,
            "componentType": 5123,
            "count": mesh.indices.len(),
            "type": "SCALAR"
        }));

        self.total_vertices += mesh.positions.len();
        self.total_triangles += mesh.indices.len() / 3;

        let mesh_idx = self.meshes.len();
        self.meshes.push(json!({
            "name": name,
            "primitives": [{
                "attributes": {
                    "POSITION": pos_acc,
                    "NORMAL": norm_acc,
                    "TEXCOORD_0": uv_acc
                },
                "indices": idx_acc,
                "material": material_idx
            }]
        }));
        mesh_idx
    }

    fn add_node(
        &mut self,
        name: &str,
        translation: [f32; 3],
        rotation: [f32; 4],
        mesh_idx: usize,
        extras: serde_json::Value,
    ) -> usize {
        let idx = self.nodes.len();
        self.nodes.push(json!({
            "name": name,
            "translation": translation,
            "rotation": rotation,
            "mesh": mesh_idx,
            "extras": extras
        }));
        idx
    }
}

fn f32_triples_to_le(vals: &[[f32; 3]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 12);
    for v in vals {
        for c in v {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    out
}

fn f32_pairs_to_le(vals: &[[f32; 2]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 8);
    for v in vals {
        for c in v {
            out.extend_from_slice(&c.to_le_bytes());
        }
    }
    out
}

fn u16_to_le(vals: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(vals.len() * 2);
    for v in vals {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

fn build_level_gltf_parts(level: &LevelManifest) -> (serde_json::Value, Vec<u8>, GltfExportStats) {
    let mut b = GltfBuilder::default();
    let mut root_children = Vec::new();

    for plat in &level.platforms {
        let mat = b.add_material(
            &format!("mat_plat_{}", plat.id),
            plat.color_rgb,
            1.0,
            0.15,
            0.78,
            [0.0, 0.0, 0.0],
        );
        let mesh = build_box_mesh(plat.bounds.half_extents());
        let mesh_idx = b.add_mesh(&format!("mesh_plat_{}", plat.id), &mesh, mat);
        let node_idx = b.add_node(
            &plat.id,
            plat.bounds.center().to_f32_array(),
            [0.0, 0.0, 0.0, 1.0],
            mesh_idx,
            json!({"kind": "platform", "restricted_contact": plat.restricted_contact}),
        );
        root_children.push(node_idx);
    }

    for obs in &level.obstacles {
        let mat = b.add_material(
            &format!("mat_obs_{}", obs.id),
            obs.color_rgb,
            1.0,
            0.25,
            0.72,
            [0.0, 0.0, 0.0],
        );
        let mesh = build_box_mesh(obs.bounds.half_extents());
        let mesh_idx = b.add_mesh(&format!("mesh_obs_{}", obs.id), &mesh, mat);
        let node_idx = b.add_node(
            &obs.id,
            obs.bounds.center().to_f32_array(),
            [0.0, 0.0, 0.0, 1.0],
            mesh_idx,
            json!({"kind": "obstacle", "decorative_skyline": obs.decorative_skyline}),
        );
        root_children.push(node_idx);
    }

    for scr in &level.screens {
        let mat = b.add_material(
            &format!("mat_scr_{}", scr.id),
            scr.color_rgb,
            0.38,
            0.1,
            0.2,
            [scr.color_rgb[0] * 0.4, scr.color_rgb[1] * 0.4, scr.color_rgb[2] * 0.4],
        );
        let mesh = build_box_mesh(scr.obb.half_extents);
        let mesh_idx = b.add_mesh(&format!("mesh_scr_{}", scr.id), &mesh, mat);
        let node_idx = b.add_node(
            &scr.id,
            scr.obb.center.to_f32_array(),
            scr.obb.orientation.to_f32_array(),
            mesh_idx,
            json!({"kind": "protective_screen", "initially_active": scr.initially_active}),
        );
        root_children.push(node_idx);
    }

    for field in &level.refracting_fields {
        let mat = b.add_material(
            &format!("mat_field_{}", field.id),
            field.color_rgb,
            0.26,
            0.0,
            0.12,
            [field.color_rgb[0] * 0.2, field.color_rgb[1] * 0.2, field.color_rgb[2] * 0.2],
        );
        let mesh = build_box_mesh(field.bounds.half_extents());
        let mesh_idx = b.add_mesh(&format!("mesh_field_{}", field.id), &mesh, mat);
        let node_idx = b.add_node(
            &field.id,
            field.bounds.center().to_f32_array(),
            [0.0, 0.0, 0.0, 1.0],
            mesh_idx,
            json!({"kind": "refracting_field", "refractive_index_i": field.refractive_index_i}),
        );
        root_children.push(node_idx);
    }

    for t in &level.targets {
        let metallic = if t.class == TargetClass::SurveyReflector {
            0.95
        } else {
            0.45
        };
        let roughness = if t.class == TargetClass::SurveyReflector {
            0.08
        } else {
            0.35
        };
        let mat = b.add_material(
            &format!("mat_tgt_{}", t.id),
            t.accent_rgb,
            1.0,
            metallic,
            roughness,
            [t.accent_rgb[0] * 0.3, t.accent_rgb[1] * 0.3, t.accent_rgb[2] * 0.3],
        );
        let mesh = match t.shape {
            TargetShape::Sphere { radius } => {
                if t.class == TargetClass::Sensor {
                    build_dish_mesh(radius, radius * 0.45, 14)
                } else {
                    build_sphere_mesh(radius, 10, 16)
                }
            }
            TargetShape::PlateObb { half_extents } => build_box_mesh(half_extents),
        };
        let mesh_idx = b.add_mesh(&format!("mesh_tgt_{}", t.id), &mesh, mat);
        let node_idx = b.add_node(
            &t.id,
            t.base_position.to_f32_array(),
            t.base_orientation.to_f32_array(),
            mesh_idx,
            json!({
                "kind": "target",
                "class": t.class,
                "optional": t.optional,
                "callout": t.pinned_geometry.callout_label
            }),
        );
        root_children.push(node_idx);
    }

    for prop in &level.skyline_props {
        let mat = b.add_material(
            &format!("mat_prop_{}", prop.id),
            prop.color_rgb,
            1.0,
            0.2,
            0.85,
            [0.0, 0.0, 0.0],
        );
        let mesh = build_box_mesh(Vec3::new(prop.scale.x * 0.5, prop.scale.y * 0.5, prop.scale.z * 0.5));
        let mesh_idx = b.add_mesh(&format!("mesh_prop_{}", prop.id), &mesh, mat);
        let node_idx = b.add_node(
            &prop.id,
            prop.position.to_f32_array(),
            prop.rotation.to_f32_array(),
            mesh_idx,
            json!({"kind": "skyline_prop"}),
        );
        root_children.push(node_idx);
    }

    // Exit beacon node.
    let exit_mat = b.add_material("mat_exit_beacon", [0.2, 0.95, 0.55], 0.7, 0.2, 0.2, [0.1, 0.45, 0.2]);
    let exit_mesh = build_box_mesh(level.exit.half_extents);
    let exit_mesh_idx = b.add_mesh("mesh_exit_beacon", &exit_mesh, exit_mat);
    let exit_node = b.add_node(
        "exit_beacon",
        level.exit.center.to_f32_array(),
        [0.0, 0.0, 0.0, 1.0],
        exit_mesh_idx,
        json!({"kind": "exit_zone", "label": level.exit.label}),
    );
    root_children.push(exit_node);

    // Camera node attached to scope spawn.
    let cam_node_idx = b.nodes.len();
    b.nodes.push(json!({
        "name": "scope_camera_spawn",
        "translation": [
            level.spawn.position.x as f32,
            (level.spawn.position.y + 1.65) as f32,
            level.spawn.position.z as f32
        ],
        "camera": 0
    }));
    root_children.push(cam_node_idx);

    b.align4();
    let bin_len = b.bin_buf.len();

    let doc = json!({
        "asset": {
            "version": "2.0",
            "generator": "parallax-range pr-gltf exporter"
        },
        "scene": 0,
        "scenes": [{
            "name": level.title,
            "nodes": root_children,
            "extras": {
                "level_id": level.id,
                "schema_version": level.schema_version,
                "is_campaign": level.is_campaign
            }
        }],
        "cameras": [{
            "name": "ParallaxPulseScope",
            "type": "perspective",
            "perspective": {
                "aspectRatio": 1.777778,
                "yfov": 1.1868,
                "znear": 0.1,
                "zfar": 1000.0
            }
        }],
        "nodes": b.nodes,
        "meshes": b.meshes,
        "materials": b.materials,
        "accessors": b.accessors,
        "bufferViews": b.buffer_views,
        "buffers": [{
            "byteLength": bin_len
        }]
    });

    let stats = GltfExportStats {
        level_id: level.id.clone(),
        node_count: doc["nodes"].as_array().map(|a| a.len()).unwrap_or(0),
        mesh_count: doc["meshes"].as_array().map(|a| a.len()).unwrap_or(0),
        material_count: doc["materials"].as_array().map(|a| a.len()).unwrap_or(0),
        total_vertices: b.total_vertices,
        total_triangles: b.total_triangles,
        glb_byte_len: 0,
    };

    (doc, b.bin_buf, stats)
}

/// Exports a `LevelManifest` as a standalone Khronos glTF 2.0 JSON document (with base64-free buffer summary).
pub fn export_level_gltf_json(level: &LevelManifest) -> String {
    let (doc, _, _) = build_level_gltf_parts(level);
    serde_json::to_string_pretty(&doc).unwrap_or_else(|_| "{}".to_string())
}

/// Exports a `LevelManifest` as a binary Khronos `.glb` container and returns `(glb_bytes, stats)`.
pub fn export_level_glb(level: &LevelManifest) -> (Vec<u8>, GltfExportStats) {
    let (doc, mut bin_buf, mut stats) = build_level_gltf_parts(level);
    let mut json_bytes = serde_json::to_vec(&doc).expect("valid glTF JSON");
    while json_bytes.len() % 4 != 0 {
        json_bytes.push(b' ');
    }
    while bin_buf.len() % 4 != 0 {
        bin_buf.push(0);
    }

    let total_len = 12 + 8 + json_bytes.len() + 8 + bin_buf.len();
    let mut glb = Vec::with_capacity(total_len);
    // GLB header: magic "glTF", version 2, total length.
    glb.extend_from_slice(&0x4654_6C67u32.to_le_bytes());
    glb.extend_from_slice(&2u32.to_le_bytes());
    glb.extend_from_slice(&(total_len as u32).to_le_bytes());

    // Chunk 0: JSON.
    glb.extend_from_slice(&(json_bytes.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x4E4F_534Au32.to_le_bytes());
    glb.extend_from_slice(&json_bytes);

    // Chunk 1: BIN.
    glb.extend_from_slice(&(bin_buf.len() as u32).to_le_bytes());
    glb.extend_from_slice(&0x004E_4942u32.to_le_bytes());
    glb.extend_from_slice(&bin_buf);

    stats.glb_byte_len = glb.len();
    (glb, stats)
}
