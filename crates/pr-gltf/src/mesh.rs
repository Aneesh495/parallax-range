use pr_math::Vec3;

/// Indexed triangle mesh buffers ready for glTF 2.0 packing or software rasterization.
#[derive(Debug, Clone)]
pub struct MeshPrimitiveData {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u16>,
    pub min_pos: [f32; 3],
    pub max_pos: [f32; 3],
}

impl MeshPrimitiveData {
    pub fn compute_bounds(&mut self) {
        if self.positions.is_empty() {
            self.min_pos = [0.0; 3];
            self.max_pos = [0.0; 3];
            return;
        }
        let mut mn = [f32::INFINITY; 3];
        let mut mx = [f32::NEG_INFINITY; 3];
        for p in &self.positions {
            for k in 0..3 {
                mn[k] = mn[k].min(p[k]);
                mx[k] = mx[k].max(p[k]);
            }
        }
        self.min_pos = mn;
        self.max_pos = mx;
    }
}

/// Builds a sharp-edged unit-normalized box mesh with half-extents `(hx, hy, hz)`.
pub fn build_box_mesh(half_extents: Vec3) -> MeshPrimitiveData {
    let hx = half_extents.x as f32;
    let hy = half_extents.y as f32;
    let hz = half_extents.z as f32;

    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        // +Z
        ([0.0, 0.0, 1.0], [[-hx, -hy, hz], [hx, -hy, hz], [hx, hy, hz], [-hx, hy, hz]]),
        // -Z
        ([0.0, 0.0, -1.0], [[hx, -hy, -hz], [-hx, -hy, -hz], [-hx, hy, -hz], [hx, hy, -hz]]),
        // +X
        ([1.0, 0.0, 0.0], [[hx, -hy, hz], [hx, -hy, -hz], [hx, hy, -hz], [hx, hy, hz]]),
        // -X
        ([-1.0, 0.0, 0.0], [[-hx, -hy, -hz], [-hx, -hy, hz], [-hx, hy, hz], [-hx, hy, -hz]]),
        // +Y
        ([0.0, 1.0, 0.0], [[-hx, hy, hz], [hx, hy, hz], [hx, hy, -hz], [-hx, hy, -hz]]),
        // -Y
        ([0.0, -1.0, 0.0], [[-hx, -hy, -hz], [hx, -hy, -hz], [hx, -hy, hz], [-hx, -hy, hz]]),
    ];

    let mut positions = Vec::with_capacity(24);
    let mut normals = Vec::with_capacity(24);
    let mut uvs = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    let quad_uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];

    for (face_idx, (n, verts)) in faces.iter().enumerate() {
        let base = (face_idx * 4) as u16;
        for (vi, v) in verts.iter().enumerate() {
            positions.push(*v);
            normals.push(*n);
            uvs.push(quad_uv[vi]);
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let mut mesh = MeshPrimitiveData {
        positions,
        normals,
        uvs,
        indices,
        min_pos: [-hx, -hy, -hz],
        max_pos: [hx, hy, hz],
    };
    mesh.compute_bounds();
    mesh
}

/// Builds a UV sphere mesh of given `radius` with `rings` latitude and `sectors` longitude bands.
pub fn build_sphere_mesh(radius: f64, rings: usize, sectors: usize) -> MeshPrimitiveData {
    let r = radius as f32;
    let rings = rings.max(4);
    let sectors = sectors.max(6);
    let mut positions = Vec::new();
    let mut normals = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();

    for i in 0..=rings {
        let v = i as f32 / rings as f32;
        let phi = v * std::f32::consts::PI;
        for j in 0..=sectors {
            let u = j as f32 / sectors as f32;
            let theta = u * std::f32::consts::TAU;
            let x = theta.cos() * phi.sin();
            let y = phi.cos();
            let z = theta.sin() * phi.sin();
            positions.push([x * r, y * r, z * r]);
            normals.push([x, y, z]);
            uvs.push([u, v]);
        }
    }

    let stride = (sectors + 1) as u16;
    for i in 0..rings as u16 {
        for j in 0..sectors as u16 {
            let a = i * stride + j;
            let b = (i + 1) * stride + j;
            let c = (i + 1) * stride + (j + 1);
            let d = i * stride + (j + 1);
            if i > 0 {
                indices.extend_from_slice(&[a, d, b]);
            }
            if i + 1 < rings as u16 {
                indices.extend_from_slice(&[d, c, b]);
            }
        }
    }

    let mut mesh = MeshPrimitiveData {
        positions,
        normals,
        uvs,
        indices,
        min_pos: [-r, -r, -r],
        max_pos: [r, r, r],
    };
    mesh.compute_bounds();
    mesh
}

/// Builds a low-profile conical sensor dish mesh oriented along +Z.
pub fn build_dish_mesh(radius: f64, depth: f64, segments: usize) -> MeshPrimitiveData {
    let r = radius as f32;
    let d = depth as f32;
    let segs = segments.max(8);
    let mut positions = Vec::with_capacity(segs + 2);
    let mut normals = Vec::with_capacity(segs + 2);
    let mut uvs = Vec::with_capacity(segs + 2);
    let mut indices = Vec::with_capacity(segs * 6);

    positions.push([0.0, 0.0, -d]);
    normals.push([0.0, 0.0, 1.0]);
    uvs.push([0.5, 0.5]);

    for i in 0..segs {
        let a = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let (s, c) = a.sin_cos();
        positions.push([c * r, s * r, 0.0]);
        normals.push([c * 0.4, s * 0.4, 0.9165]);
        uvs.push([0.5 + 0.5 * c, 0.5 + 0.5 * s]);
    }

    positions.push([0.0, 0.0, 0.15 * d]);
    normals.push([0.0, 0.0, -1.0]);
    uvs.push([0.5, 0.5]);
    let back_center = (segs + 1) as u16;

    for i in 0..segs {
        let cur = (1 + i) as u16;
        let next = (1 + (i + 1) % segs) as u16;
        indices.extend_from_slice(&[0, cur, next]);
        indices.extend_from_slice(&[back_center, next, cur]);
    }

    let mut mesh = MeshPrimitiveData {
        positions,
        normals,
        uvs,
        indices,
        min_pos: [0.0; 3],
        max_pos: [0.0; 3],
    };
    mesh.compute_bounds();
    mesh
}
