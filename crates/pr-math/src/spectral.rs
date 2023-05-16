use serde::{Deserialize, Serialize};

/// Discrete Fourier bin describing amplitude and phase of a sampled harmonic sway or wind signal.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpectralBin {
    pub bin_index: usize,
    pub frequency_hz: f64,
    pub amplitude: f64,
    pub phase_rad: f64,
}

/// Summary statistics for a time-series signal (sway oscillation, wind gust, or frame latency).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalStats {
    pub sample_count: usize,
    pub mean: f64,
    pub rms: f64,
    pub peak_abs: f64,
    pub dominant_bin: Option<SpectralBin>,
}

/// Computes an exact DFT over real samples at `sample_rate_hz` and returns sorted non-DC bins.
pub fn compute_dft_spectrum(samples: &[f64], sample_rate_hz: f64) -> Vec<SpectralBin> {
    let n = samples.len();
    if n < 2 {
        return Vec::new();
    }
    let max_k = n / 2;
    let mut bins = Vec::with_capacity(max_k);
    for k in 1..=max_k {
        let mut re = 0.0_f64;
        let mut im = 0.0_f64;
        for (i, &x) in samples.iter().enumerate() {
            let angle = std::f64::consts::TAU * (k as f64) * (i as f64) / (n as f64);
            re += x * angle.cos();
            im -= x * angle.sin();
        }
        let scale = if k * 2 == n { 1.0 / n as f64 } else { 2.0 / n as f64 };
        let amplitude = (re * re + im * im).sqrt() * scale;
        let phase_rad = im.atan2(re);
        bins.push(SpectralBin {
            bin_index: k,
            frequency_hz: k as f64 * sample_rate_hz / n as f64,
            amplitude,
            phase_rad,
        });
    }
    bins
}

/// Computes mean, RMS, peak magnitude, and dominant spectral harmonic for `samples`.
pub fn summarize_signal_spectrum(samples: &[f64], sample_rate_hz: f64) -> SignalStats {
    if samples.is_empty() {
        return SignalStats {
            sample_count: 0,
            mean: 0.0,
            rms: 0.0,
            peak_abs: 0.0,
            dominant_bin: None,
        };
    }
    let n = samples.len() as f64;
    let mean = samples.iter().sum::<f64>() / n;
    let rms = (samples.iter().map(|x| x * x).sum::<f64>() / n).sqrt();
    let peak_abs = samples.iter().map(|x| x.abs()).fold(0.0_f64, f64::max);
    let bins = compute_dft_spectrum(samples, sample_rate_hz);
    let dominant_bin = bins
        .into_iter()
        .max_by(|a, b| a.amplitude.partial_cmp(&b.amplitude).unwrap_or(std::cmp::Ordering::Equal));

    SignalStats {
        sample_count: samples.len(),
        mean,
        rms,
        peak_abs,
        dominant_bin,
    }
}

/// Exponential moving average filter for jitter-free HUD indicator smoothing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ExponentialSmoother {
    pub alpha: f64,
    pub value: Option<f64>,
}

impl ExponentialSmoother {
    pub fn new(alpha: f64) -> Self {
        Self {
            alpha: alpha.clamp(0.01, 1.0),
            value: None,
        }
    }

    pub fn update(&mut self, sample: f64) -> f64 {
        let next = match self.value {
            None => sample,
            Some(prev) => prev + self.alpha * (sample - prev),
        };
        self.value = Some(next);
        next
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::polynomial::{find_root_bracketed, solve_ballistic_launch, solve_cubic_real};
    use crate::vec::Vec3;

    #[test]
    fn polynomial_ballistic_and_spectral_dft_work() {
        let roots = solve_cubic_real(1.0, -6.0, 11.0, -6.0);
        assert_eq!(roots.len(), 3);
        assert!((roots[0] - 1.0).abs() < 1e-6);
        assert!((roots[2] - 3.0).abs() < 1e-6);

        let r = find_root_bracketed(|x| x * x - 2.0, 0.0, 2.0, 1e-9, 64).unwrap();
        assert!((r - std::f64::consts::SQRT_2).abs() < 1e-7);

        let sol = solve_ballistic_launch(
            Vec3::ZERO,
            Vec3::new(4.0, 2.0, -40.0),
            110.0,
            Vec3::new(3.0, -14.0, 0.0),
        )
        .unwrap();
        let end = sol.launch_velocity * sol.flight_time_t
            + Vec3::new(3.0, -14.0, 0.0) * (0.5 * sol.flight_time_t * sol.flight_time_t);
        assert!(end.distance(Vec3::new(4.0, 2.0, -40.0)) < 1e-6);

        // 60 Hz signal with 3 Hz sine wave.
        let samples: Vec<f64> = (0..60)
            .map(|i| (std::f64::consts::TAU * 3.0 * (i as f64 / 60.0)).sin())
            .collect();
        let stats = summarize_signal_spectrum(&samples, 60.0);
        let dom = stats.dominant_bin.unwrap();
        assert!((dom.frequency_hz - 3.0).abs() < 0.1);
        assert!((dom.amplitude - 1.0).abs() < 0.05);
    }
}
