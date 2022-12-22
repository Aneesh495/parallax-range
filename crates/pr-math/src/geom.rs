use crate::mat::Quat;
use crate::vec::Vec3;
use crate::EPS;
use serde::{Deserialize, Serialize};

/// Axis-aligned bounding box in world units `U`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Self {
        Self {
            min: min.min(max),
            max: min.max(max),
        }
    }

    pub fn from_center_half(center: Vec3, half_extents: Vec3) -> Self {
        let he = half_extents.abs();
        Self {
            min: center - he,
            max: center + he,
        }
    }

    pub fn center(self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn half_extents(self) -> Vec3 {
        (self.max - self.min) * 0.5
    }

    pub fn expand(self, margin: f64) -> Self {
        let m = Vec3::splat(margin);
        Self {
            min: self.min - m,
            max: self.max + m,
        }
    }

    pub fn contains_point(self, p: Vec3) -> bool {
        p.x >= self.min.x - EPS
            && p.x <= self.max.x + EPS
            && p.y >= self.min.y - EPS
            && p.y <= self.max.y + EPS
            && p.z >= self.min.z - EPS
            && p.z <= self.max.z + EPS
    }

    pub fn intersects_aabb(self, rhs: Self) -> bool {
        self.min.x <= rhs.max.x
            && self.max.x >= rhs.min.x
            && self.min.y <= rhs.max.y
            && self.max.y >= rhs.min.y
            && self.min.z <= rhs.max.z
            && self.max.z >= rhs.min.z
    }

    pub fn closest_point(self, p: Vec3) -> Vec3 {
        p.clamp(self.min, self.max)
    }

    /// Computes outward face normal on the AABB at point `p`.
    pub fn surface_normal_at(self, p: Vec3) -> Vec3 {
        let c = self.center();
        let he = self.half_extents();
        let d = p - c;
        let dx = (d.x / he.x.max(EPS)).abs();
        let dy = (d.y / he.y.max(EPS)).abs();
        let dz = (d.z / he.z.max(EPS)).abs();
        if dx >= dy && dx >= dz {
            Vec3::new(d.x.signum(), 0.0, 0.0)
        } else if dy >= dx && dy >= dz {
            Vec3::new(0.0, d.y.signum(), 0.0)
        } else {
            Vec3::new(0.0, 0.0, d.z.signum())
        }
    }
}

/// Oriented bounding box used for angled survey reflectors, sloped roofs, and mechanical plates.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Obb {
    pub center: Vec3,
    pub half_extents: Vec3,
    pub orientation: Quat,
}

impl Obb {
    pub fn new(center: Vec3, half_extents: Vec3, orientation: Quat) -> Self {
        Self {
            center,
            half_extents: half_extents.abs(),
            orientation: orientation.normalized(),
        }
    }

    pub fn world_to_local_point(self, p: Vec3) -> Vec3 {
        self.orientation.conjugate().rotate_vec3(p - self.center)
    }

    pub fn local_to_world_point(self, p: Vec3) -> Vec3 {
        self.center + self.orientation.rotate_vec3(p)
    }

    pub fn local_to_world_dir(self, d: Vec3) -> Vec3 {
        self.orientation.rotate_vec3(d).normalized()
    }

    pub fn world_to_local_dir(self, d: Vec3) -> Vec3 {
        self.orientation.conjugate().rotate_vec3(d)
    }

    pub fn bounding_aabb(self) -> Aabb {
        let m = self.orientation.to_mat3();
        let hx = m.cols[0].abs() * self.half_extents.x;
        let hy = m.cols[1].abs() * self.half_extents.y;
        let hz = m.cols[2].abs() * self.half_extents.z;
        let r = hx + hy + hz;
        Aabb::from_center_half(self.center, r)
    }
}

/// Sphere primitive for aerial drones, sensor cores, and calibration prisms.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sphere {
    pub center: Vec3,
    pub radius: f64,
}

impl Sphere {
    pub fn new(center: Vec3, radius: f64) -> Self {
        Self {
            center,
            radius: radius.max(0.0),
        }
    }
}

/// Vertical or arbitrary capsule primitive used for player body sweep and tower struts.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Capsule {
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f64,
}

impl Capsule {
    pub fn new(a: Vec3, b: Vec3, radius: f64) -> Self {
        Self {
            a,
            b,
            radius: radius.max(0.0),
        }
    }

    pub fn closest_point_to_point(self, p: Vec3) -> Vec3 {
        let ab = self.b - self.a;
        let len_sq = ab.length_sq();
        if len_sq <= EPS {
            return self.a;
        }
        let t = ((p - self.a).dot(ab) / len_sq).clamp(0.0, 1.0);
        self.a + ab * t
    }
}

/// Infinite plane `dot(normal, p) + d = 0`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Plane {
    pub normal: Vec3,
    pub d: f64,
}

impl Plane {
    pub fn from_point_normal(point: Vec3, normal: Vec3) -> Self {
        let n = normal.normalized();
        Self {
            normal: n,
            d: -n.dot(point),
        }
    }

    pub fn signed_distance(self, point: Vec3) -> f64 {
        self.normal.dot(point) + self.d
    }
}

/// Half-line ray for sightline queries.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ray {
    pub origin: Vec3,
    pub dir: Vec3,
}

impl Ray {
    pub fn new(origin: Vec3, dir: Vec3) -> Self {
        Self {
            origin,
            dir: dir.normalized(),
        }
    }

    pub fn at(self, t: f64) -> Vec3 {
        self.origin + self.dir * t
    }
}

/// Directed finite line segment `[start, end]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub start: Vec3,
    pub end: Vec3,
}

impl Segment {
    pub fn new(start: Vec3, end: Vec3) -> Self {
        Self { start, end }
    }

    pub fn delta(self) -> Vec3 {
        self.end - self.start
    }

    pub fn length(self) -> f64 {
        self.delta().length()
    }

    pub fn at(self, t: f64) -> Vec3 {
        self.start + (self.end - self.start) * t
    }
}

/// Result of a continuous collision sweep along `t in [0, 1]`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SweepHit {
    /// Normalized parameter along segment `[0.0, 1.0]`.
    pub t: f64,
    /// Contact point in world coordinates `U`.
    pub point: Vec3,
    /// Outward surface normal at contact.
    pub normal: Vec3,
}

/// Exact segment-vs-AABB slab intersection returning normalized `t in [0, 1]`.
pub fn intersect_segment_aabb(seg: Segment, aabb: Aabb) -> Option<SweepHit> {
    let dir = seg.delta();
    let mut t_min = 0.0_f64;
    let mut t_max = 1.0_f64;
    let mut hit_normal = Vec3::ZERO;

    let axes = [
        (seg.start.x, dir.x, aabb.min.x, aabb.max.x, Vec3::UNIT_X),
        (seg.start.y, dir.y, aabb.min.y, aabb.max.y, Vec3::UNIT_Y),
        (seg.start.z, dir.z, aabb.min.z, aabb.max.z, Vec3::UNIT_Z),
    ];

    for (orig, d, b_min, b_max, axis_n) in axes {
        if d.abs() < 1e-12 {
            if orig < b_min - EPS || orig > b_max + EPS {
                return None;
            }
        } else {
            let inv_d = 1.0 / d;
            let mut t1 = (b_min - orig) * inv_d;
            let mut t2 = (b_max - orig) * inv_d;
            let mut n = -axis_n;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                n = axis_n;
            }
            if t1 > t_min {
                t_min = t1;
                hit_normal = n;
            }
            t_max = t_max.min(t2);
            if t_min > t_max + EPS {
                return None;
            }
        }
    }

    if t_min < 0.0 || t_min > 1.0 {
        return None;
    }

    let point = seg.at(t_min);
    let normal = if hit_normal.length_sq() > 0.5 {
        hit_normal
    } else {
        aabb.surface_normal_at(point)
    };
    Some(SweepHit {
        t: t_min,
        point,
        normal,
    })
}

/// Exact segment-vs-OBB intersection via transform into the OBB local frame.
pub fn intersect_segment_obb(seg: Segment, obb: Obb) -> Option<SweepHit> {
    let local_seg = Segment::new(
        obb.world_to_local_point(seg.start),
        obb.world_to_local_point(seg.end),
    );
    let local_aabb = Aabb::from_center_half(Vec3::ZERO, obb.half_extents);
    let hit = intersect_segment_aabb(local_seg, local_aabb)?;
    Some(SweepHit {
        t: hit.t,
        point: obb.local_to_world_point(hit.point),
        normal: obb.local_to_world_dir(hit.normal),
    })
}

/// Swept sphere of radius `r` along `seg` against an expanding sphere (`r_total = sphere.radius + radius`).
pub fn swept_sphere_sphere(seg: Segment, radius: f64, sphere: Sphere) -> Option<SweepHit> {
    let d = seg.delta();
    let m = seg.start - sphere.center;
    let r_sum = sphere.radius + radius;
    let c = m.dot(m) - r_sum * r_sum;

    if c <= 0.0 {
        let normal = if m.length_sq() > EPS {
            m.normalized()
        } else {
            (-d).normalized()
        };
        return Some(SweepHit {
            t: 0.0,
            point: seg.start,
            normal,
        });
    }

    let a = d.dot(d);
    if a <= 1e-14 {
        return None;
    }
    let b = m.dot(d);
    if b > 0.0 {
        return None;
    }
    let disc = b * b - a * c;
    if disc < 0.0 {
        return None;
    }
    let t = (-b - disc.sqrt()) / a;
    if !(0.0..=1.0).contains(&t) {
        return None;
    }
    let center_at_t = seg.at(t);
    let normal = (center_at_t - sphere.center).normalized();
    let contact = sphere.center + normal * sphere.radius;
    Some(SweepHit {
        t,
        point: contact,
        normal,
    })
}

/// Swept sphere of radius `r` along `seg` against a static AABB (Minkowski sum approximation with exact
/// corner/edge refinement when `radius > 0`).
pub fn swept_sphere_aabb(seg: Segment, radius: f64, aabb: Aabb) -> Option<SweepHit> {
    if radius <= EPS {
        return intersect_segment_aabb(seg, aabb);
    }
    let expanded = aabb.expand(radius);
    let coarse = intersect_segment_aabb(seg, expanded)?;
    let center_at_t = seg.at(coarse.t);
    let clamped = aabb.closest_point(center_at_t);
    let diff = center_at_t - clamped;
    let dist_sq = diff.length_sq();
    // If the Minkowski box face hit is within spherical corner distance, refine exact sphere vs closest feature.
    if dist_sq <= radius * radius + 1e-4 {
        let normal = if dist_sq > EPS {
            diff.normalized()
        } else {
            coarse.normal
        };
        return Some(SweepHit {
            t: coarse.t,
            point: clamped,
            normal,
        });
    }
    // Check edge/corner rounded zone along remaining segment via golden-section / binary distance search.
    let mut lo = coarse.t;
    let mut hi = 1.0_f64;
    let mut best_t = None;
    for step in 0..=16 {
        let probe = lo + (hi - lo) * (step as f64 / 16.0);
        let p = seg.at(probe);
        let q = aabb.closest_point(p);
        if (p - q).length_sq() <= radius * radius + EPS {
            hi = probe;
            best_t = Some(probe);
            break;
        }
    }
    let mut t_hi = best_t?;
    let mut t_lo = lo;
    for _ in 0..24 {
        let mid = 0.5 * (t_lo + t_hi);
        let p = seg.at(mid);
        let q = aabb.closest_point(p);
        if (p - q).length_sq() <= radius * radius {
            t_hi = mid;
        } else {
            t_lo = mid;
        }
    }
    let p = seg.at(t_hi);
    let q = aabb.closest_point(p);
    let diff = p - q;
    let normal = if diff.length_sq() > EPS {
        diff.normalized()
    } else {
        aabb.surface_normal_at(q)
    };
    Some(SweepHit {
        t: t_hi,
        point: q,
        normal,
    })
}

/// Swept sphere of radius `r` along `seg` against an oriented box (reflector / mechanical plate).
pub fn swept_sphere_obb(seg: Segment, radius: f64, obb: Obb) -> Option<SweepHit> {
    let local_seg = Segment::new(
        obb.world_to_local_point(seg.start),
        obb.world_to_local_point(seg.end),
    );
    let local_aabb = Aabb::from_center_half(Vec3::ZERO, obb.half_extents);
    let hit = swept_sphere_aabb(local_seg, radius, local_aabb)?;
    Some(SweepHit {
        t: hit.t,
        point: obb.local_to_world_point(hit.point),
        normal: obb.local_to_world_dir(hit.normal),
    })
}

/// Swept point/sphere against a moving sphere whose center moves linearly from `c0` to `c1` over `t in [0, 1]`.
pub fn swept_sphere_moving_sphere(
    seg: Segment,
    radius: f64,
    c0: Vec3,
    c1: Vec3,
    target_radius: f64,
) -> Option<SweepHit> {
    let rel_seg = Segment::new(seg.start, seg.end - (c1 - c0));
    let hit = swept_sphere_sphere(rel_seg, radius, Sphere::new(c0, target_radius))?;
    let target_center_at_t = c0.lerp(c1, hit.t);
    let pulse_center_at_t = seg.at(hit.t);
    let normal = (pulse_center_at_t - target_center_at_t).normalized();
    Some(SweepHit {
        t: hit.t,
        point: target_center_at_t + normal * target_radius,
        normal,
    })
}
