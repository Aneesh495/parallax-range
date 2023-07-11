use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Critically-damped spring-damper 1D filter for smooth camera zoom and zeroing transitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CriticallyDampedSpring1D {
    pub value: f64,
    pub velocity: f64,
    pub smooth_time_s: f64,
}

impl CriticallyDampedSpring1D {
    pub fn new(initial: f64, smooth_time_s: f64) -> Self {
        Self {
            value: initial,
            velocity: 0.0,
            smooth_time_s: smooth_time_s.max(0.005),
        }
    }

    pub fn step(&mut self, target: f64, dt_s: f64) -> f64 {
        let omega = 2.0 / self.smooth_time_s;
        let x = omega * dt_s;
        let exp = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
        let delta = self.value - target;
        let temp = (self.velocity + omega * delta) * dt_s;
        self.velocity = (self.velocity - omega * temp) * exp;
        self.value = target + (delta + temp) * exp;
        self.value
    }
}

/// Second-order low-pass biquad filter removing high-frequency jitter from aim deltas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BiquadLowPass {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl BiquadLowPass {
    /// Designs a standard Butterworth second-order low-pass filter for `(sample_hz, cutoff_hz)`.
    pub fn butterworth(sample_hz: f64, cutoff_hz: f64) -> Self {
        let fs = sample_hz.max(1.0);
        let fc = cutoff_hz.clamp(0.1, fs * 0.45);
        let omega = std::f64::consts::TAU * fc / fs;
        let sn = omega.sin();
        let cs = omega.cos();
        let alpha = sn / std::f64::consts::SQRT_2;

        let a0 = 1.0 + alpha;
        let b0 = ((1.0 - cs) * 0.5) / a0;
        let b1 = (1.0 - cs) / a0;
        let b2 = b0;
        let a1 = (-2.0 * cs) / a0;
        let a2 = (1.0 - alpha) / a0;

        Self {
            b0,
            b1,
            b2,
            a1,
            a2,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    pub fn process(&mut self, x0: f64) -> f64 {
        let y0 = self.b0 * x0 + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1
            - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x0;
        self.y2 = self.y1;
        self.y1 = y0;
        y0
    }

    pub fn reset(&mut self, steady_state: f64) {
        self.x1 = steady_state;
        self.x2 = steady_state;
        self.y1 = steady_state;
        self.y2 = steady_state;
    }
}

/// 3D constant-velocity Kalman filter tracking noisy rangefinder target positions and velocities.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KalmanTracker3D {
    pub pos: Vec3,
    pub vel: Vec3,
    p00: f64,
    p01: f64,
    p11: f64,
    process_noise: f64,
    meas_noise: f64,
}

impl KalmanTracker3D {
    pub fn new(initial_pos: Vec3, process_noise: f64, meas_noise: f64) -> Self {
        Self {
            pos: initial_pos,
            vel: Vec3::ZERO,
            p00: 1.0,
            p01: 0.0,
            p11: 2.0,
            process_noise: process_noise.max(1e-5),
            meas_noise: meas_noise.max(1e-5),
        }
    }

    /// Predicts forward by `dt_s` and assimilates noisy measurement `z` uniformly across X/Y/Z.
    pub fn update(&mut self, z: Vec3, dt_s: f64) -> (Vec3, Vec3) {
        // State prediction: x_k|k-1 = x + v * dt
        self.pos += self.vel * dt_s;

        // Covariance prediction.
        let dt = dt_s;
        let p00_pred = self.p00 + 2.0 * dt * self.p01 + dt * dt * self.p11 + self.process_noise * dt * dt;
        let p01_pred = self.p01 + dt * self.p11;
        let p11_pred = self.p11 + self.process_noise;

        // Innovation & Kalman gain.
        let s = (p00_pred + self.meas_noise).max(1e-9);
        let k0 = p00_pred / s;
        let k1 = p01_pred / s;

        let innov = z - self.pos;
        self.pos += innov * k0;
        self.vel += innov * k1;

        self.p00 = (1.0 - k0) * p00_pred;
        self.p01 = (1.0 - k0) * p01_pred;
        self.p11 = p11_pred - k1 * p01_pred;

        (self.pos, self.vel)
    }
}

/// Evaluates 5-point Savitzky-Golay smoothed value and first derivative on uniform `samples`.
pub fn savitzky_golay_5pt(samples: &[f64], dt_s: f64) -> Vec<(f64, f64)> {
    if samples.len() < 5 {
        return samples.iter().map(|&v| (v, 0.0)).collect();
    }
    let dt = dt_s.max(1e-6);
    let mut out = Vec::with_capacity(samples.len());
    for i in 0..samples.len() {
        if i < 2 || i + 2 >= samples.len() {
            let dv = if i + 1 < samples.len() {
                (samples[i + 1] - samples[i]) / dt
            } else {
                (samples[i] - samples[i - 1]) / dt
            };
            out.push((samples[i], dv));
        } else {
            let y_sm = (-3.0 * samples[i - 2]
                + 12.0 * samples[i - 1]
                + 17.0 * samples[i]
                + 12.0 * samples[i + 1]
                - 3.0 * samples[i + 2])
                / 35.0;
            let dy_sm = (-2.0 * samples[i - 2] - samples[i - 1]
                + samples[i + 1]
                + 2.0 * samples[i + 2])
                / (10.0 * dt);
            out.push((y_sm, dy_sm));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_biquad_kalman_and_savgol_converge_cleanly() {
        let mut spring = CriticallyDampedSpring1D::new(0.0, 0.12);
        for _ in 0..60 {
            spring.step(10.0, 1.0 / 60.0);
        }
        assert!((spring.value - 10.0).abs() < 0.05);

        let mut lpf = BiquadLowPass::butterworth(60.0, 4.0);
        for _ in 0..90 {
            lpf.process(1.0);
        }
        assert!((lpf.process(1.0) - 1.0).abs() < 0.02);

        let mut kf = KalmanTracker3D::new(Vec3::ZERO, 0.2, 0.02);
        let true_vel = Vec3::new(6.0, -1.5, 2.0);
        for t in 1..=90 {
            let pos = true_vel * (t as f64 / 60.0);
            kf.update(pos, 1.0 / 60.0);
        }
        assert!((kf.vel - true_vel).length() < 0.35);

        let quad: Vec<f64> = (0..10).map(|i| (i as f64 * 0.1).powi(2)).collect();
        let sg = savitzky_golay_5pt(&quad, 0.1);
        // Derivative of t^2 at t=0.5 is 1.0.
        assert!((sg[5].1 - 1.0).abs() < 1e-9);
    }
}
