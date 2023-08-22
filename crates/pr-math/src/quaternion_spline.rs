use crate::mat::Quat;
use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Keyframe tying a unit quaternion orientation to a canonical simulation tick.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct QuatKeyframe {
    pub tick: u32,
    pub orientation: Quat,
}

/// Spherical quadrangle cubic quaternion spline (C1 continuous rotation interpolation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuatSquadSpline {
    pub keyframes: Vec<QuatKeyframe>,
}

/// Quaternion natural logarithm mapping unit `q = [v * sin(theta), cos(theta)]` to pure vector.
pub fn quat_log(q: Quat) -> Quat {
    let nq = q.normalized();
    let v_len = (nq.x * nq.x + nq.y * nq.y + nq.z * nq.z).sqrt();
    if v_len < 1e-10 {
        return Quat::new(0.0, 0.0, 0.0, 0.0);
    }
    let half_angle = v_len.atan2(nq.w.clamp(-1.0, 1.0));
    let scale = half_angle / v_len;
    Quat::new(nq.x * scale, nq.y * scale, nq.z * scale, 0.0)
}

/// Quaternion exponential mapping pure imaginary `q = [v, 0]` onto unit quaternion sphere `S^3`.
pub fn quat_exp(q: Quat) -> Quat {
    let theta = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
    if theta < 1e-10 {
        return Quat::IDENTITY;
    }
    let s = theta.sin() / theta;
    Quat::new(q.x * s, q.y * s, q.z * s, theta.cos()).normalized()
}

/// Ensures `q` lies in the same hemisphere as `ref_q` to prevent long-arc flip discontinuities.
#[inline]
pub fn quat_align_hemisphere(q: Quat, ref_q: Quat) -> Quat {
    let dot = q.x * ref_q.x + q.y * ref_q.y + q.z * ref_q.z + q.w * ref_q.w;
    if dot < 0.0 {
        Quat::new(-q.x, -q.y, -q.z, -q.w)
    } else {
        q
    }
}

/// Computes interior SQUAD tangent handle `s_i` between `q_prev`, `q_curr`, and `q_next`.
pub fn compute_squad_tangent(q_prev: Quat, q_curr: Quat, q_next: Quat) -> Quat {
    let q1 = q_curr.normalized();
    let qp = quat_align_hemisphere(q_prev.normalized(), q1);
    let qn = quat_align_hemisphere(q_next.normalized(), q1);

    let inv_q1 = Quat::new(-q1.x, -q1.y, -q1.z, q1.w);
    let log_n = quat_log(inv_q1.mul(qn));
    let log_p = quat_log(inv_q1.mul(qp));

    let avg = Quat::new(
        -0.25 * (log_n.x + log_p.x),
        -0.25 * (log_n.y + log_p.y),
        -0.25 * (log_n.z + log_p.z),
        0.0,
    );
    q1.mul(quat_exp(avg)).normalized()
}

/// Evaluates cubic spherical quadrangle interpolation between `q0` and `q1` with tangents `(s0, s1)`.
pub fn quat_squad(q0: Quat, q1: Quat, s0: Quat, s1: Quat, t: f64) -> Quat {
    let u = t.clamp(0.0, 1.0);
    let q1_aligned = quat_align_hemisphere(q1, q0);
    let slerp_q = q0.slerp(q1_aligned, u);
    let slerp_s = s0.slerp(quat_align_hemisphere(s1, s0), u);
    slerp_q.slerp(quat_align_hemisphere(slerp_s, slerp_q), 2.0 * u * (1.0 - u)).normalized()
}

impl QuatSquadSpline {
    pub fn new(mut keyframes: Vec<QuatKeyframe>) -> Self {
        keyframes.sort_by_key(|k| k.tick);
        Self { keyframes }
    }

    /// Evaluates smooth C1 orientation at fractional tick `tick_f`.
    pub fn evaluate(&self, tick_f: f64) -> Quat {
        if self.keyframes.is_empty() {
            return Quat::IDENTITY;
        }
        if self.keyframes.len() == 1 || tick_f <= self.keyframes[0].tick as f64 {
            return self.keyframes[0].orientation.normalized();
        }
        let last = self.keyframes.len() - 1;
        if tick_f >= self.keyframes[last].tick as f64 {
            return self.keyframes[last].orientation.normalized();
        }

        let mut i = 0;
        while i + 1 < last && (self.keyframes[i + 1].tick as f64) < tick_f {
            i += 1;
        }
        let k0 = &self.keyframes[i];
        let k1 = &self.keyframes[i + 1];
        let q_prev = if i > 0 {
            self.keyframes[i - 1].orientation
        } else {
            k0.orientation
        };
        let q_next = if i + 2 <= last {
            self.keyframes[i + 2].orientation
        } else {
            k1.orientation
        };

        let s0 = compute_squad_tangent(q_prev, k0.orientation, k1.orientation);
        let s1 = compute_squad_tangent(k0.orientation, k1.orientation, q_next);
        let span = ((k1.tick - k0.tick).max(1)) as f64;
        let u = (tick_f - k0.tick as f64) / span;
        quat_squad(k0.orientation, k1.orientation, s0, s1, u)
    }

    /// Computes angular sweep smoothness metric (max discrete frame step in radians).
    pub fn sample_peak_angular_velocity_rad_per_tick(&self, samples: u32) -> f64 {
        if self.keyframes.len() < 2 {
            return 0.0;
        }
        let start = self.keyframes.first().unwrap().tick as f64;
        let end = self.keyframes.last().unwrap().tick as f64;
        let n = samples.max(8);
        let dt = (end - start) / n as f64;
        if dt <= 1e-6 {
            return 0.0;
        }
        let mut max_rate = 0.0_f64;
        let mut prev = self.evaluate(start).rotate_vec3(Vec3::UNIT_Z);
        for s in 1..=n {
            let cur = self.evaluate(start + s as f64 * dt).rotate_vec3(Vec3::UNIT_Z);
            let angle = prev.dot(cur).clamp(-1.0, 1.0).acos();
            max_rate = max_rate.max(angle / dt);
            prev = cur;
        }
        max_rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quat_exp_log_and_squad_spline_interpolate_smoothly() {
        let q = Quat::from_axis_angle(Vec3::UNIT_Y, 0.72);
        let back = quat_exp(quat_log(q));
        assert!(q.rotate_vec3(Vec3::UNIT_Z).distance(back.rotate_vec3(Vec3::UNIT_Z)) < 1e-9);

        let spline = QuatSquadSpline::new(vec![
            QuatKeyframe {
                tick: 0,
                orientation: Quat::IDENTITY,
            },
            QuatKeyframe {
                tick: 30,
                orientation: Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_4),
            },
            QuatKeyframe {
                tick: 60,
                orientation: Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_2),
            },
        ]);
        let mid = spline.evaluate(30.0);
        let forward = mid.rotate_vec3(Vec3::UNIT_Z);
        assert!((forward.x - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-4);
        assert!(spline.sample_peak_angular_velocity_rad_per_tick(60) < 0.06);
    }
}
