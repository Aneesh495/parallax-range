use crate::geom::{Aabb, Plane, Sphere};
use crate::mat::Mat4;
use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Six-plane view frustum extracted from a column-major view-projection matrix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ViewFrustum {
    pub planes: [Plane; 6],
}

impl ViewFrustum {
    /// Extracts normalized inward-facing frustum planes `[Left, Right, Bottom, Top, Near, Far]`
    /// using the Gribb-Hartmann method on a column-major `Mat4`.
    pub fn from_view_proj(vp: Mat4) -> Self {
        let row = |r: usize| -> [f64; 4] {
            [vp.cols[0][r], vp.cols[1][r], vp.cols[2][r], vp.cols[3][r]]
        };
        let r0 = row(0);
        let r1 = row(1);
        let r2 = row(2);
        let r3 = row(3);

        let make_plane = |c: [f64; 4]| -> Plane {
            let n = Vec3::new(c[0], c[1], c[2]);
            let len = n.length().max(1e-12);
            Plane {
                normal: n / len,
                d: c[3] / len,
            }
        };

        Self {
            planes: [
                make_plane([r3[0] + r0[0], r3[1] + r0[1], r3[2] + r0[2], r3[3] + r0[3]]),
                make_plane([r3[0] - r0[0], r3[1] - r0[1], r3[2] - r0[2], r3[3] - r0[3]]),
                make_plane([r3[0] + r1[0], r3[1] + r1[1], r3[2] + r1[2], r3[3] + r1[3]]),
                make_plane([r3[0] - r1[0], r3[1] - r1[1], r3[2] - r1[2], r3[3] - r1[3]]),
                make_plane([r3[0] + r2[0], r3[1] + r2[1], r3[2] + r2[2], r3[3] + r2[3]]),
                make_plane([r3[0] - r2[0], r3[1] - r2[1], r3[2] - r2[2], r3[3] - r2[3]]),
            ],
        }
    }

    pub fn intersects_sphere(&self, sphere: Sphere) -> bool {
        for p in &self.planes {
            if p.signed_distance(sphere.center) < -sphere.radius {
                return false;
            }
        }
        true
    }

    pub fn intersects_aabb(&self, aabb: Aabb) -> bool {
        let c = aabb.center();
        let he = aabb.half_extents();
        for p in &self.planes {
            let r = he.x * p.normal.x.abs() + he.y * p.normal.y.abs() + he.z * p.normal.z.abs();
            if p.signed_distance(c) < -r {
                return false;
            }
        }
        true
    }
}

/// Projects an AABB's 8 corners into normalized device coordinates `[min_ndc, max_ndc]`.
pub fn project_aabb_ndc_bounds(vp: Mat4, aabb: Aabb) -> Option<([f64; 2], [f64; 2])> {
    let corners = [
        Vec3::new(aabb.min.x, aabb.min.y, aabb.min.z),
        Vec3::new(aabb.max.x, aabb.min.y, aabb.min.z),
        Vec3::new(aabb.min.x, aabb.max.y, aabb.min.z),
        Vec3::new(aabb.max.x, aabb.max.y, aabb.min.z),
        Vec3::new(aabb.min.x, aabb.min.y, aabb.max.z),
        Vec3::new(aabb.max.x, aabb.min.y, aabb.max.z),
        Vec3::new(aabb.min.x, aabb.max.y, aabb.max.z),
        Vec3::new(aabb.max.x, aabb.max.y, aabb.max.z),
    ];
    let mut mn = [f64::INFINITY; 2];
    let mut mx = [f64::NEG_INFINITY; 2];
    let mut any_in_front = false;
    for corner in corners {
        let clip = vp.mul_vec4(crate::vec::Vec4::from_vec3(corner, 1.0));
        if clip.w > 0.05 {
            any_in_front = true;
            let nx = clip.x / clip.w;
            let ny = clip.y / clip.w;
            mn[0] = mn[0].min(nx);
            mn[1] = mn[1].min(ny);
            mx[0] = mx[0].max(nx);
            mx[1] = mx[1].max(ny);
        }
    }
    if any_in_front {
        Some((mn, mx))
    } else {
        None
    }
}
