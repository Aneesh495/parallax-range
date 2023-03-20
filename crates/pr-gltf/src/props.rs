use crate::mesh::{MeshPrimitiveData, build_box_mesh, build_dish_mesh, build_sphere_mesh};
use pr_math::Vec3;
use pr_world::{TargetClass, TargetShape};

/// Merges multiple `MeshPrimitiveData` parts into a single vertex/index mesh.
pub fn merge_primitives(parts: &[(MeshPrimitiveData, Vec3)]) -> MeshPrimitiveData {
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for (mesh, offset) in parts {
        let base = positions.len() as u16;
        for p in &mesh.positions {
            positions.push([
                p[0] + offset.x as f32,
                p[1] + offset.y as f32,
                p[2] + offset.z as f32,
            ]);
        }
        normals.extend_from_slice(&mesh.normals);
        uvs.extend_from_slice(&mesh.uvs);
        for &idx in &mesh.indices {
            indices.push(base + idx);
        }
    }

    let mut out = MeshPrimitiveData {
        positions,
        normals,
        uvs,
        indices,
        min_pos: [0.0; 3],
        max_pos: [0.0; 3],
    };
    out.compute_bounds();
    out
}

/// Builds a double-pyramid calibration octahedron mesh for `OptionalCollectible` prisms.
pub fn build_octahedron_prism(radius: f64) -> MeshPrimitiveData {
    let r = radius as f32;
    let top = [0.0, r * 1.25, 0.0];
    let bot = [0.0, -r * 1.25, 0.0];
    let ring = [[r, 0.0, 0.0], [0.0, 0.0, r], [-r, 0.0, 0.0], [0.0, 0.0, -r]];

    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    let mut push_tri = |a: [f32; 3], b: [f32; 3], c: [f32; 3]| {
        let base = positions.len() as u16;
        let ab = Vec3::new((b[0] - a[0]) as f64, (b[1] - a[1]) as f64, (b[2] - a[2]) as f64);
        let ac = Vec3::new((c[0] - a[0]) as f64, (c[1] - a[1]) as f64, (c[2] - a[2]) as f64);
        let n = ab.cross(ac).normalized().to_f32_array();
        positions.extend_from_slice(&[a, b, c]);
        normals.extend_from_slice(&[n, n, n]);
        uvs.extend_from_slice(&[[0.5, 1.0], [0.0, 0.0], [1.0, 0.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2]);
    };

    for i in 0..4 {
        let p0 = ring[i];
        let p1 = ring[(i + 1) % 4];
        push_tri(top, p0, p1);
        push_tri(bot, p1, p0);
    }

    let mut out = MeshPrimitiveData {
        positions,
        normals,
        uvs,
        indices,
        min_pos: [-r, -r * 1.25, -r],
        max_pos: [r, r * 1.25, r],
    };
    out.compute_bounds();
    out
}

/// Builds a class-distinct 3D mesh for any Parallax Range target class.
pub fn build_target_class_mesh(class: TargetClass, shape: TargetShape) -> MeshPrimitiveData {
    match (class, shape) {
        (TargetClass::OptionalCollectible, TargetShape::Sphere { radius }) => {
            build_octahedron_prism(radius)
        }
        (TargetClass::Drone, TargetShape::Sphere { radius }) => {
            let core = build_sphere_mesh(radius * 0.65, 8, 12);
            let strut_x = build_box_mesh(Vec3::new(radius * 1.05, radius * 0.12, radius * 0.12));
            let strut_z = build_box_mesh(Vec3::new(radius * 0.12, radius * 0.12, radius * 1.05));
            merge_primitives(&[
                (core, Vec3::ZERO),
                (strut_x, Vec3::ZERO),
                (strut_z, Vec3::ZERO),
            ])
        }
        (TargetClass::DelayedCausalTrigger, TargetShape::Sphere { radius }) => {
            let core = build_sphere_mesh(radius * 0.72, 8, 12);
            let ring_top = build_box_mesh(Vec3::new(radius * 0.85, radius * 0.14, radius * 0.85));
            let ring_bot = build_box_mesh(Vec3::new(radius * 0.85, radius * 0.14, radius * 0.85));
            merge_primitives(&[
                (core, Vec3::ZERO),
                (ring_top, Vec3::new(0.0, radius * 0.55, 0.0)),
                (ring_bot, Vec3::new(0.0, -radius * 0.55, 0.0)),
            ])
        }
        (TargetClass::Sensor, TargetShape::Sphere { radius }) => {
            build_dish_mesh(radius, radius * 0.45, 14)
        }
        (TargetClass::SurveyReflector, TargetShape::PlateObb { half_extents }) => {
            let plate = build_box_mesh(half_extents);
            let bezel_top = build_box_mesh(Vec3::new(half_extents.x * 1.04, 0.1, half_extents.z * 1.4));
            merge_primitives(&[
                (plate, Vec3::ZERO),
                (bezel_top, Vec3::new(0.0, half_extents.y, 0.0)),
            ])
        }
        (_, TargetShape::Sphere { radius }) => build_sphere_mesh(radius, 8, 14),
        (_, TargetShape::PlateObb { half_extents }) => build_box_mesh(half_extents),
    }
}
