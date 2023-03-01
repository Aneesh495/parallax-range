use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Rangefinder and scope zeroing estimate in fictional units `U`, `T`, and `mrad`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ZeroingSolution {
    pub range_u: f64,
    pub flight_time_t: f64,
    pub drop_u: f64,
    pub recommended_zero_mrad: f64,
    pub wind_drift_u: f64,
}

/// Computes analytical first-order scope zeroing (`mrad`) and lateral wind drift (`U`)
/// for a target at `range_u` under `speed_u_per_t`, `gravity_u_per_t2`, and lateral `crosswind_u_per_t2`.
pub fn estimate_scope_zeroing(
    range_u: f64,
    speed_u_per_t: f64,
    gravity_u_per_t2: f64,
    crosswind_u_per_t2: f64,
) -> ZeroingSolution {
    let r = range_u.max(0.1);
    let spd = speed_u_per_t.max(1.0);
    let flight_t = r / spd;
    let drop_u = 0.5 * gravity_u_per_t2 * flight_t * flight_t;
    let zero_rad = (drop_u / r).atan();
    let recommended_zero_mrad = zero_rad * 1000.0;
    let wind_drift_u = 0.5 * crosswind_u_per_t2 * flight_t * flight_t;
    ZeroingSolution {
        range_u: r,
        flight_time_t: flight_t,
        drop_u,
        recommended_zero_mrad,
        wind_drift_u,
    }
}

/// Schlick Fresnel approximation for optical survey reflector angular intensity `[0.0, 1.0]`.
pub fn fresnel_reflectance_schlick(incident_dir: Vec3, surface_normal: Vec3, r0: f64) -> f64 {
    let cos_theta = (-incident_dir.normalized().dot(surface_normal.normalized())).clamp(0.0, 1.0);
    let base = r0.clamp(0.0, 1.0);
    base + (1.0 - base) * (1.0 - cos_theta).powi(5)
}

/// Computes lateral parallax angular offset (`mrad`) between the eye optic axis and an offset muzzle/sensor baseline.
pub fn parallax_offset_mrad(baseline_u: f64, target_range_u: f64) -> f64 {
    (baseline_u / target_range_u.max(0.5)).atan() * 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bvh::{BvhEntry, StaticBvh};
    use crate::frustum::ViewFrustum;
    use crate::geom::{Aabb, Segment, Sphere};
    use crate::integrator::{IntegratorScheme, KinematicState, richardson_position_error};
    use crate::mat::Mat4;

    #[test]
    fn frustum_bvh_rk4_and_optics_math_behave_consistently() {
        let vp = Mat4::perspective_rh(60.0_f64.to_radians(), 1.6, 0.5, 100.0)
            .mul_mat4(Mat4::look_at_rh(Vec3::ZERO, Vec3::new(0.0, 0.0, -10.0), Vec3::UNIT_Y));
        let fr = ViewFrustum::from_view_proj(vp);
        assert!(fr.intersects_sphere(Sphere::new(Vec3::new(0.0, 0.0, -25.0), 1.0)));
        assert!(!fr.intersects_sphere(Sphere::new(Vec3::new(0.0, 0.0, 15.0), 1.0)));

        let bvh = StaticBvh::build(vec![
            BvhEntry {
                id: 1,
                bounds: Aabb::new(Vec3::new(-2.0, -2.0, -20.0), Vec3::new(2.0, 2.0, -19.0)),
            },
            BvhEntry {
                id: 2,
                bounds: Aabb::new(Vec3::new(-2.0, -2.0, -40.0), Vec3::new(2.0, 2.0, -39.0)),
            },
        ]);
        let (id, _) = bvh
            .sweep_earliest(Segment::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -50.0)), 0.1)
            .unwrap();
        assert_eq!(id, 1);

        let err_rk4 = richardson_position_error(
            KinematicState {
                position: Vec3::ZERO,
                velocity: Vec3::new(0.0, 5.0, -110.0),
            },
            0.0,
            0.05,
            IntegratorScheme::RungeKutta4,
            |_, _, _| Vec3::new(3.0, -14.0, 0.0),
        );
        assert!(err_rk4 < 1e-9);

        let sol = estimate_scope_zeroing(55.0, 110.0, 14.0, 6.0);
        assert!(sol.recommended_zero_mrad > 20.0);
        assert!(fresnel_reflectance_schlick(Vec3::new(0.0, 0.0, -1.0), Vec3::UNIT_Z, 0.8) >= 0.8);
    }
}
