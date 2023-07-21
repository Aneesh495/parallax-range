use pr_math::{
    Aabb, IntegratorScheme, KinematicState, Segment, StaticBvh, BvhEntry, Vec3,
    richardson_position_error, step_kinematic, swept_sphere_aabb,
};
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Convergence measurements comparing Euler, Velocity Verlet, and RK4 under continuous wind+lens forces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntegratorConvergenceRow {
    pub scheme: IntegratorScheme,
    pub coarse_error_u: f64,
    pub medium_error_u: f64,
    pub fine_error_u: f64,
    pub observed_order_p: f64,
}

/// BVH vs brute-force swept collision query scaling summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BvhThroughputBenchmark {
    pub box_count: usize,
    pub ray_queries: usize,
    pub bvh_us_total: f64,
    pub linear_us_total: f64,
    pub speedup_factor: f64,
    pub hit_parity_exact: bool,
}

/// Combined numerical integrator convergence & spatial index micro-benchmark report.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhysicsBenchmarkReport {
    pub convergence: Vec<IntegratorConvergenceRow>,
    pub bvh_scaling: BvhThroughputBenchmark,
    pub rk4_beats_euler_by_ratio: f64,
}

fn force_field_accel(pos: Vec3, vel: Vec3, t: f64) -> Vec3 {
    // Combined downward gravity, sinusoidal crosswind shear, and height-dependent lens curl.
    let wind_x = 6.0 * (2.5 * t).cos() + 0.08 * pos.y;
    let lens_z = -0.04 * vel.x;
    Vec3::new(wind_x, -14.0, lens_z)
}

fn integrate_path(scheme: IntegratorScheme, steps: usize, duration_t: f64) -> KinematicState {
    let dt = duration_t / steps as f64;
    let mut st = KinematicState {
        position: Vec3::new(0.0, 2.0, 5.0),
        velocity: Vec3::new(4.0, 6.5, -110.0),
    };
    for i in 0..steps {
        let t0 = i as f64 * dt;
        st = step_kinematic(st, t0, dt, scheme, force_field_accel);
    }
    st
}

/// Measures Richardson empirical convergence rate `(e_h, e_{h/2}, e_{h/4})` against 4096-step reference RK4.
pub fn benchmark_integrator_convergence() -> (Vec<IntegratorConvergenceRow>, f64) {
    let duration = 1.2_f64;
    let ref_state = integrate_path(IntegratorScheme::RungeKutta4, 4096, duration);
    let mut out = Vec::new();
    let mut euler_coarse = 1.0_f64;
    let mut rk4_coarse = 1.0_f64;

    for scheme in [
        IntegratorScheme::SymplecticEuler,
        IntegratorScheme::VelocityVerlet,
        IntegratorScheme::RungeKutta4,
    ] {
        let s1 = integrate_path(scheme, 48, duration);
        let s2 = integrate_path(scheme, 96, duration);
        let s3 = integrate_path(scheme, 192, duration);

        let e1 = s1.position.distance(ref_state.position);
        let e2 = s2.position.distance(ref_state.position);
        let e3 = s3.position.distance(ref_state.position);
        let _rich = richardson_position_error(
            KinematicState {
                position: Vec3::new(0.0, 2.0, 5.0),
                velocity: Vec3::new(4.0, 6.5, -110.0),
            },
            0.0,
            duration / 48.0,
            scheme,
            force_field_accel,
        );

        let ratio = (e1 - e2).abs() / (e2 - e3).abs().max(1e-16);
        let observed_order_p = ratio.max(1e-9).log2().clamp(0.0, 6.0);

        if scheme == IntegratorScheme::SymplecticEuler {
            euler_coarse = e1;
        } else if scheme == IntegratorScheme::RungeKutta4 {
            rk4_coarse = e1.max(1e-15);
        }

        out.push(IntegratorConvergenceRow {
            scheme,
            coarse_error_u: e1,
            medium_error_u: e2,
            fine_error_u: e3,
            observed_order_p,
        });
    }

    (out, euler_coarse / rk4_coarse.max(1e-15))
}

/// Compares `StaticBvh` accelerated AABB culling against linear box scan over city-scale geometry.
pub fn benchmark_bvh_vs_linear(box_count: usize, ray_queries: usize) -> BvhThroughputBenchmark {
    let n = box_count.max(32);
    let q = ray_queries.max(32);
    let mut entries = Vec::with_capacity(n);

    for i in 0..n {
        let row = (i / 16) as f64;
        let col = (i % 16) as f64;
        let cx = (col - 7.5) * 9.0;
        let cz = -row * 11.0 - 12.0;
        let bounds = Aabb::new(
            Vec3::new(cx - 2.0, -4.0, cz - 2.0),
            Vec3::new(cx + 2.0, 12.0 + (i % 5) as f64 * 3.0, cz + 2.0),
        );
        entries.push(BvhEntry { id: i, bounds });
    }
    let bvh = StaticBvh::build(entries.clone());

    let mut segments = Vec::with_capacity(q);
    for i in 0..q {
        let lat = ((i % 21) as f64 - 10.0) * 5.0;
        segments.push(Segment::new(
            Vec3::new(lat * 0.4, 2.0, 8.0),
            Vec3::new(lat, 3.0, -180.0),
        ));
    }

    let t0 = Instant::now();
    let mut bvh_hits = 0usize;
    for &seg in &segments {
        let query_box = Aabb::new(
            seg.start.min(seg.end) - Vec3::splat(0.2),
            seg.start.max(seg.end) + Vec3::splat(0.2),
        );
        let mut best_t = 1.0_f64;
        for id in bvh.query_aabb(query_box) {
            if let Some(hit) = swept_sphere_aabb(seg, 0.14, entries[id].bounds) {
                if hit.t < best_t {
                    best_t = hit.t;
                }
            }
        }
        if best_t < 1.0 {
            bvh_hits += 1;
        }
    }
    let bvh_us = t0.elapsed().as_secs_f64() * 1e6;

    let t1 = Instant::now();
    let mut lin_hits = 0usize;
    for &seg in &segments {
        let mut best_t = 1.0_f64;
        for entry in &entries {
            if let Some(hit) = swept_sphere_aabb(seg, 0.14, entry.bounds) {
                if hit.t < best_t {
                    best_t = hit.t;
                }
            }
        }
        if best_t < 1.0 {
            lin_hits += 1;
        }
    }
    let lin_us = t1.elapsed().as_secs_f64() * 1e6;

    BvhThroughputBenchmark {
        box_count: n,
        ray_queries: q,
        bvh_us_total: bvh_us,
        linear_us_total: lin_us,
        speedup_factor: lin_us / bvh_us.max(1.0),
        hit_parity_exact: bvh_hits == lin_hits,
    }
}

/// Runs full physics convergence + spatial acceleration suite.
pub fn run_physics_benchmark_suite() -> PhysicsBenchmarkReport {
    let (convergence, rk4_beats_euler_by_ratio) = benchmark_integrator_convergence();
    let bvh_scaling = benchmark_bvh_vs_linear(320, 400);
    PhysicsBenchmarkReport {
        convergence,
        bvh_scaling,
        rk4_beats_euler_by_ratio,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rk4_converges_faster_than_euler_and_bvh_matches_linear_hits() {
        let report = run_physics_benchmark_suite();
        assert_eq!(report.convergence.len(), 3);
        assert!(report.rk4_beats_euler_by_ratio > 100.0);
        assert!(report.bvh_scaling.hit_parity_exact);
    }
}
