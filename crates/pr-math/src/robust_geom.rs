use crate::vec::{Vec2, Vec3};
use serde::{Deserialize, Serialize};

/// Hit record returned by exact Moller-Trumbore ray-triangle intersection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TriangleRayHit {
    pub t: f64,
    pub u: f64,
    pub v: f64,
    pub w: f64,
    pub point: Vec3,
    pub geometric_normal: Vec3,
    pub front_face: bool,
}

/// Closest-approach pair between two 3D line segments `A=[a0, a1]` and `B=[b0, b1]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SegmentClosestPair {
    pub s: f64,
    pub t: f64,
    pub point_a: Vec3,
    pub point_b: Vec3,
    pub distance: f64,
}

/// Rigid closed triangle mesh moments derived via divergence theorem integration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeshMassProperties {
    pub surface_area: f64,
    pub signed_volume: f64,
    pub centroid: Vec3,
    pub bounding_radius: f64,
}

/// Moller-Trumbore ray-triangle intersection with barycentric `(w, u, v)` weights.
pub fn ray_triangle_intersect(
    ray_origin: Vec3,
    ray_dir: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
    t_min: f64,
    t_max: f64,
) -> Option<TriangleRayHit> {
    let e1 = v1 - v0;
    let e2 = v2 - v0;
    let h = ray_dir.cross(e2);
    let det = e1.dot(h);
    if det.abs() < 1e-11 {
        return None;
    }
    let inv_det = 1.0 / det;
    let s = ray_origin - v0;
    let u = inv_det * s.dot(h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = inv_det * ray_dir.dot(q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = inv_det * e2.dot(q);
    if t < t_min || t > t_max || !t.is_finite() {
        return None;
    }
    let geom_n = e1.cross(e2).normalized();
    let front_face = ray_dir.dot(geom_n) < 0.0;
    Some(TriangleRayHit {
        t,
        u,
        v,
        w: 1.0 - u - v,
        point: ray_origin + ray_dir * t,
        geometric_normal: if front_face { geom_n } else { -geom_n },
        front_face,
    })
}

/// Computes closest points and distance between finite segments `a0..a1` and `b0..b1`.
pub fn closest_points_segments(
    a0: Vec3,
    a1: Vec3,
    b0: Vec3,
    b1: Vec3,
) -> SegmentClosestPair {
    let d1 = a1 - a0;
    let d2 = b1 - b0;
    let r = a0 - b0;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);

    let (mut s, mut t);
    if a <= 1e-12 && e <= 1e-12 {
        return SegmentClosestPair {
            s: 0.0,
            t: 0.0,
            point_a: a0,
            point_b: b0,
            distance: a0.distance(b0),
        };
    }
    if a <= 1e-12 {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);
        if e <= 1e-12 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            s = if denom.abs() > 1e-12 {
                ((b * f - c * e) / denom).clamp(0.0, 1.0)
            } else {
                0.0
            };
            t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
        }
    }

    let pa = a0 + d1 * s;
    let pb = b0 + d2 * t;
    SegmentClosestPair {
        s,
        t,
        point_a: pa,
        point_b: pb,
        distance: pa.distance(pb),
    }
}

/// Checks continuous capsule-capsule clearance (`dist <= r_a + r_b`) and returns contact normal.
pub fn capsule_capsule_penetration(
    a0: Vec3,
    a1: Vec3,
    radius_a: f64,
    b0: Vec3,
    b1: Vec3,
    radius_b: f64,
) -> Option<(f64, Vec3, Vec3)> {
    let pair = closest_points_segments(a0, a1, b0, b1);
    let sum_r = radius_a + radius_b;
    if pair.distance > sum_r {
        return None;
    }
    let delta = pair.point_a - pair.point_b;
    let normal = if delta.length_sq() > 1e-12 {
        delta.normalized()
    } else {
        Vec3::UNIT_Y
    };
    let depth = sum_r - pair.distance;
    let midpoint = (pair.point_a + pair.point_b) * 0.5;
    Some((depth, normal, midpoint))
}

/// Sutherland-Hodgman polygon clip retaining points where `n.dot(p) + d >= 0`.
pub fn clip_polygon_halfspace(vertices: &[Vec3], plane_normal: Vec3, plane_d: f64) -> Vec<Vec3> {
    if vertices.is_empty() {
        return Vec::new();
    }
    let n = plane_normal.normalized();
    let eval = |p: Vec3| n.dot(p) + plane_d;

    let mut out = Vec::with_capacity(vertices.len() + 2);
    let count = vertices.len();
    for i in 0..count {
        let cur = vertices[i];
        let prev = vertices[(i + count - 1) % count];
        let dc = eval(cur);
        let dp = eval(prev);
        let cur_in = dc >= -1e-9;
        let prev_in = dp >= -1e-9;

        if cur_in {
            if !prev_in {
                let denom = dp - dc;
                let t = if denom.abs() > 1e-12 { (dp / denom).clamp(0.0, 1.0) } else { 0.0 };
                out.push(prev.lerp(cur, t));
            }
            out.push(cur);
        } else if prev_in {
            let denom = dp - dc;
            let t = if denom.abs() > 1e-12 { (dp / denom).clamp(0.0, 1.0) } else { 0.0 };
            out.push(prev.lerp(cur, t));
        }
    }
    out
}

/// Clips `vertices` against a convex slab box `min..=max` across all 6 half-spaces.
pub fn clip_polygon_aabb(vertices: &[Vec3], min: Vec3, max: Vec3) -> Vec<Vec3> {
    let planes = [
        (Vec3::new(1.0, 0.0, 0.0), -min.x),
        (Vec3::new(-1.0, 0.0, 0.0), max.x),
        (Vec3::new(0.0, 1.0, 0.0), -min.y),
        (Vec3::new(0.0, -1.0, 0.0), max.y),
        (Vec3::new(0.0, 0.0, 1.0), -min.z),
        (Vec3::new(0.0, 0.0, -1.0), max.z),
    ];
    let mut poly = vertices.to_vec();
    for (n, d) in planes {
        poly = clip_polygon_halfspace(&poly, n, d);
        if poly.is_empty() {
            break;
        }
    }
    poly
}

/// Computes surface area, signed tetrahedral volume, and volume centroid of a closed triangle mesh.
pub fn compute_mesh_mass_properties(vertices: &[Vec3], indices: &[u32]) -> MeshMassProperties {
    let mut area_sum = 0.0_f64;
    let mut signed_vol6 = 0.0_f64;
    let mut centroid_accum = Vec3::ZERO;

    for tri in indices.chunks_exact(3) {
        let a = vertices[tri[0] as usize];
        let b = vertices[tri[1] as usize];
        let c = vertices[tri[2] as usize];
        let face_area = 0.5 * (b - a).cross(c - a).length();
        area_sum += face_area;

        let tet_vol6 = a.dot(b.cross(c));
        signed_vol6 += tet_vol6;
        centroid_accum += (a + b + c) * tet_vol6;
    }

    let signed_volume = signed_vol6 / 6.0;
    let centroid = if signed_vol6.abs() > 1e-12 {
        centroid_accum / (4.0 * signed_vol6)
    } else if !vertices.is_empty() {
        vertices.iter().copied().fold(Vec3::ZERO, |acc, v| acc + v) / (vertices.len() as f64)
    } else {
        Vec3::ZERO
    };

    let bounding_radius = vertices
        .iter()
        .map(|v| v.distance(centroid))
        .fold(0.0_f64, f64::max);

    MeshMassProperties {
        surface_area: area_sum,
        signed_volume,
        centroid,
        bounding_radius,
    }
}

/// Interpolates UV attributes using barycentric triangle weights `(w, u, v)`.
pub fn interpolate_uv_barycentric(
    uv0: Vec2,
    uv1: Vec2,
    uv2: Vec2,
    hit: &TriangleRayHit,
) -> Vec2 {
    Vec2::new(
        uv0.x * hit.w + uv1.x * hit.u + uv2.x * hit.v,
        uv0.y * hit.w + uv1.y * hit.u + uv2.y * hit.v,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_triangle_and_segment_closest_are_exact() {
        let hit = ray_triangle_intersect(
            Vec3::new(0.25, 0.25, 5.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            0.0,
            20.0,
        )
        .expect("hits triangle");
        assert!((hit.t - 5.0).abs() < 1e-9);
        assert!(hit.front_face);

        let pair = closest_points_segments(
            Vec3::new(-1.0, 2.0, 0.0),
            Vec3::new(1.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        assert!((pair.distance - 2.0).abs() < 1e-9);
    }

    #[test]
    fn closed_box_mesh_volume_and_polygon_clip_match_exact_bounds() {
        let verts = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(2.0, 2.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(2.0, 0.0, 2.0),
            Vec3::new(2.0, 2.0, 2.0),
            Vec3::new(0.0, 2.0, 2.0),
        ];
        let idx = vec![
            4, 5, 6, 4, 6, 7, // +Z
            1, 0, 3, 1, 3, 2, // -Z
            1, 2, 6, 1, 6, 5, // +X
            0, 4, 7, 0, 7, 3, // -X
            3, 7, 6, 3, 6, 2, // +Y
            0, 1, 5, 0, 5, 4, // -Y
        ];
        let props = compute_mesh_mass_properties(&verts, &idx);
        assert!((props.signed_volume - 8.0).abs() < 1e-6);
        assert!((props.surface_area - 24.0).abs() < 1e-6);
        assert!(props.centroid.distance(Vec3::new(1.0, 1.0, 1.0)) < 1e-6);

        let quad = vec![
            Vec3::new(-5.0, -5.0, 0.0),
            Vec3::new(5.0, -5.0, 0.0),
            Vec3::new(5.0, 5.0, 0.0),
            Vec3::new(-5.0, 5.0, 0.0),
        ];
        let clipped = clip_polygon_aabb(&quad, Vec3::new(-1.0, -2.0, -1.0), Vec3::new(1.0, 2.0, 1.0));
        assert_eq!(clipped.len(), 4);
    }
}
