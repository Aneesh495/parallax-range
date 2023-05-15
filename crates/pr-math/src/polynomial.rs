use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Solves `a*t^2 + b*t + c = 0` returning sorted real roots.
pub fn solve_quadratic_real(a: f64, b: f64, c: f64) -> Vec<f64> {
    if a.abs() < 1e-12 {
        if b.abs() < 1e-12 {
            return Vec::new();
        }
        return vec![-c / b];
    }
    let disc = b * b - 4.0 * a * c;
    if disc < -1e-12 {
        return Vec::new();
    }
    if disc <= 1e-12 {
        return vec![-b / (2.0 * a)];
    }
    let sd = disc.sqrt();
    let mut roots = vec![(-b - sd) / (2.0 * a), (-b + sd) / (2.0 * a)];
    roots.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    roots
}

/// Solves `a*t^3 + b*t^2 + c*t + d = 0` via depressed cubic (Cardano + trigonometric) returning sorted real roots.
pub fn solve_cubic_real(a: f64, b: f64, c: f64, d: f64) -> Vec<f64> {
    if a.abs() < 1e-12 {
        return solve_quadratic_real(b, c, d);
    }
    let p_a = b / a;
    let p_b = c / a;
    let p_c = d / a;

    let p_a2 = p_a * p_a;
    let q = (3.0 * p_b - p_a2) / 9.0;
    let r = (9.0 * p_a * p_b - 27.0 * p_c - 2.0 * p_a * p_a2) / 54.0;
    let disc = q * q * q + r * r;
    let shift = p_a / 3.0;

    let mut roots = if disc > 1e-12 {
        let sd = disc.sqrt();
        let s = (r + sd).cbrt();
        let t = (r - sd).cbrt();
        vec![s + t - shift]
    } else if disc >= -1e-12 {
        let s = r.cbrt();
        if s.abs() < 1e-12 {
            vec![-shift]
        } else {
            vec![2.0 * s - shift, -s - shift]
        }
    } else {
        let rho = (-q).sqrt();
        let theta = (r / (rho * rho * rho)).clamp(-1.0, 1.0).acos();
        vec![
            2.0 * rho * (theta / 3.0).cos() - shift,
            2.0 * rho * ((theta + std::f64::consts::TAU) / 3.0).cos() - shift,
            2.0 * rho * ((theta + 2.0 * std::f64::consts::TAU) / 3.0).cos() - shift,
        ]
    };
    roots.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    roots
}

/// Numerical Brent-style bisection + Newton root finder for `f(t) = 0` on `[lo, hi]`.
pub fn find_root_bracketed<F>(mut f: F, mut lo: f64, mut hi: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: FnMut(f64) -> f64,
{
    let mut flo = f(lo);
    let mut fhi = f(hi);
    if flo.abs() <= tol {
        return Some(lo);
    }
    if fhi.abs() <= tol {
        return Some(hi);
    }
    if flo * fhi > 0.0 {
        return None;
    }
    for _ in 0..max_iter {
        let mid = 0.5 * (lo + hi);
        let fmid = f(mid);
        if fmid.abs() <= tol || (hi - lo) <= tol {
            return Some(mid);
        }
        if flo * fmid <= 0.0 {
            hi = mid;
            fhi = fmid;
        } else {
            lo = mid;
            flo = fmid;
        }
        let _ = fhi;
    }
    Some(0.5 * (lo + hi))
}

/// Analytical constant-acceleration ballistic firing solution from `origin` to `target`
/// with speed `speed_u` and constant acceleration `accel` (gravity + steady crosswind).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BallisticArcSolution {
    pub launch_velocity: Vec3,
    pub flight_time_t: f64,
    pub apex_height_u: f64,
}

pub fn solve_ballistic_launch(
    origin: Vec3,
    target: Vec3,
    speed_u: f64,
    accel: Vec3,
) -> Option<BallisticArcSolution> {
    let delta = target - origin;
    // Quartic in t: |delta - 0.5*a*t^2|^2 = (speed * t)^2 -> quadratic in u = t^2 when a has no cross-term?
    // Wait: |delta|^2 - (delta.dot(a) + speed^2)*t^2 + 0.25*|a|^2*t^4 = 0 is quadratic in s = t^2!
    let c2 = delta.length_sq();
    let c1 = -(delta.dot(accel) + speed_u * speed_u);
    let c0 = 0.25 * accel.length_sq();

    let mut candidate_t: Vec<f64> = Vec::new();
    for s in solve_quadratic_real(c0, c1, c2) {
        if s > 1e-8 {
            candidate_t.push(s.sqrt());
        }
    }
    candidate_t.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let t = *candidate_t.first()?;
    let launch_vel = (delta - accel * (0.5 * t * t)) / t;
    let apex_t = if accel.y < -1e-6 {
        (-launch_vel.y / accel.y).clamp(0.0, t)
    } else {
        0.0
    };
    let apex_y = origin.y + launch_vel.y * apex_t + 0.5 * accel.y * apex_t * apex_t;
    Some(BallisticArcSolution {
        launch_velocity: launch_vel,
        flight_time_t: t,
        apex_height_u: apex_y,
    })
}
