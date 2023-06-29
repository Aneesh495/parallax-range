use pr_math::SplitMix64;
use serde::{Deserialize, Serialize};

/// Non-parametric & parametric summary statistics over a floating-point sample.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DescriptiveStats {
    pub count: usize,
    pub mean: f64,
    pub std_dev: f64,
    pub min: f64,
    pub q25: f64,
    pub median: f64,
    pub q75: f64,
    pub p95: f64,
    pub max: f64,
}

/// Welch unequal-variance two-sample t-test and Hedges' g effect size.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WelchTTestResult {
    pub mean_a: f64,
    pub mean_b: f64,
    pub mean_diff: f64,
    pub t_stat: f64,
    pub degrees_of_freedom: f64,
    pub p_value_approx: f64,
    pub hedges_g: f64,
}

/// Two-sample Mann-Whitney U rank-sum test with normal approximation p-value.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MannWhitneyResult {
    pub n_a: usize,
    pub n_b: usize,
    pub u_stat_a: f64,
    pub z_score: f64,
    pub p_value_approx: f64,
    pub rank_biserial_r: f64,
}

/// Seeded percentile bootstrap confidence interval for `mean(a) - mean(b)`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BootstrapDifferenceCi {
    pub mean_diff: f64,
    pub ci95_low: f64,
    pub ci95_high: f64,
    pub iterations: usize,
    pub seed: u64,
}

fn sorted_copy(samples: &[f64]) -> Vec<f64> {
    let mut s: Vec<f64> = samples.iter().copied().filter(|x| x.is_finite()).collect();
    s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    s
}

fn quantile_sorted(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }
    let pos = q.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    let frac = pos - lo as f64;
    sorted[lo] * (1.0 - frac) + sorted[hi] * frac
}

/// Computes robust summary statistics over `samples`.
pub fn summarize_sample(samples: &[f64]) -> Option<DescriptiveStats> {
    let sorted = sorted_copy(samples);
    let n = sorted.len();
    if n == 0 {
        return None;
    }
    let sum: f64 = sorted.iter().sum();
    let mean = sum / n as f64;
    let var = if n > 1 {
        sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / (n - 1) as f64
    } else {
        0.0
    };
    Some(DescriptiveStats {
        count: n,
        mean,
        std_dev: var.sqrt(),
        min: sorted[0],
        q25: quantile_sorted(&sorted, 0.25),
        median: quantile_sorted(&sorted, 0.50),
        q75: quantile_sorted(&sorted, 0.75),
        p95: quantile_sorted(&sorted, 0.95),
        max: sorted[n - 1],
    })
}

/// Standard normal complementary CDF tail `P(|Z| >= |z|)` via Abramowitz-Stegun 7.1.26.
fn two_sided_normal_p(z_abs: f64) -> f64 {
    let x = z_abs / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.3275911 * x);
    let poly = t
        * (0.254829592
            + t * (-0.284496736 + t * (1.421413741 + t * (-1.453152027 + t * 1.061405429))));
    let erfc_x = poly * (-x * x).exp();
    erfc_x.clamp(0.0, 1.0)
}

/// Runs Welch's two-sample unequal-variance t-test with Hedges' g small-sample correction.
pub fn welch_t_test(a: &[f64], b: &[f64]) -> Option<WelchTTestResult> {
    let sa = summarize_sample(a)?;
    let sb = summarize_sample(b)?;
    if sa.count < 2 || sb.count < 2 {
        return None;
    }
    let va = sa.std_dev * sa.std_dev;
    let vb = sb.std_dev * sb.std_dev;
    let na = sa.count as f64;
    let nb = sb.count as f64;

    let se2 = va / na + vb / nb;
    if se2 <= 1e-18 {
        return Some(WelchTTestResult {
            mean_a: sa.mean,
            mean_b: sb.mean,
            mean_diff: sa.mean - sb.mean,
            t_stat: 0.0,
            degrees_of_freedom: (sa.count + sb.count - 2) as f64,
            p_value_approx: 1.0,
            hedges_g: 0.0,
        });
    }

    let t_stat = (sa.mean - sb.mean) / se2.sqrt();
    let num = se2 * se2;
    let den = (va / na).powi(2) / (na - 1.0) + (vb / nb).powi(2) / (nb - 1.0);
    let df = (num / den.max(1e-18)).max(1.0);

    // Cornfield/Fisher z-equivalent for Student-t into normal tail.
    let t2 = t_stat * t_stat;
    let z_eq = t_stat.abs() * (1.0 - 1.0 / (4.0 * df)) / (1.0 + t2 / (2.0 * df)).sqrt();
    let p_value_approx = two_sided_normal_p(z_eq);

    let pooled_sd = (((na - 1.0) * va + (nb - 1.0) * vb) / (na + nb - 2.0)).sqrt();
    let d = if pooled_sd > 1e-12 {
        (sa.mean - sb.mean) / pooled_sd
    } else {
        0.0
    };
    let j = 1.0 - 3.0 / (4.0 * (na + nb) - 9.0);

    Some(WelchTTestResult {
        mean_a: sa.mean,
        mean_b: sb.mean,
        mean_diff: sa.mean - sb.mean,
        t_stat,
        degrees_of_freedom: df,
        p_value_approx,
        hedges_g: d * j,
    })
}

/// Runs a two-sided Mann-Whitney U rank-sum test with tie adjustment.
pub fn mann_whitney_u_test(a: &[f64], b: &[f64]) -> Option<MannWhitneyResult> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let mut combined: Vec<(f64, u8)> = Vec::with_capacity(a.len() + b.len());
    for &x in a {
        if x.is_finite() {
            combined.push((x, 0));
        }
    }
    for &x in b {
        if x.is_finite() {
            combined.push((x, 1));
        }
    }
    combined.sort_by(|x, y| x.0.partial_cmp(&y.0).unwrap_or(std::cmp::Ordering::Equal));

    let na = combined.iter().filter(|x| x.1 == 0).count();
    let nb = combined.iter().filter(|x| x.1 == 1).count();
    if na == 0 || nb == 0 {
        return None;
    }

    let n = combined.len();
    let mut rank_sum_a = 0.0_f64;
    let mut tie_term = 0.0_f64;
    let mut i = 0usize;
    while i < n {
        let mut j = i + 1;
        while j < n && (combined[j].0 - combined[i].0).abs() <= 1e-12 {
            j += 1;
        }
        let tie_len = (j - i) as f64;
        if tie_len > 1.0 {
            tie_term += tie_len * (tie_len * tie_len - 1.0);
        }
        let avg_rank = 0.5 * ((i + 1) as f64 + j as f64);
        for item in &combined[i..j] {
            if item.1 == 0 {
                rank_sum_a += avg_rank;
            }
        }
        i = j;
    }

    let naf = na as f64;
    let nbf = nb as f64;
    let u_a = rank_sum_a - naf * (naf + 1.0) * 0.5;
    let mu_u = naf * nbf * 0.5;
    let nf = n as f64;
    let sigma_u = ((naf * nbf / 12.0) * ((nf + 1.0) - tie_term / (nf * (nf - 1.0).max(1.0)))).sqrt();
    let z = if sigma_u > 1e-12 {
        (u_a - mu_u) / sigma_u
    } else {
        0.0
    };
    let rank_biserial_r = (2.0 * u_a) / (naf * nbf) - 1.0;

    Some(MannWhitneyResult {
        n_a: na,
        n_b: nb,
        u_stat_a: u_a,
        z_score: z,
        p_value_approx: two_sided_normal_p(z.abs()),
        rank_biserial_r,
    })
}

/// Computes a deterministic percentile bootstrap 95% confidence interval for `mean(a) - mean(b)`.
pub fn bootstrap_mean_difference_ci(
    a: &[f64],
    b: &[f64],
    iterations: usize,
    seed: u64,
) -> Option<BootstrapDifferenceCi> {
    let sa = summarize_sample(a)?;
    let sb = summarize_sample(b)?;
    let iters = iterations.max(200);
    let mut rng = SplitMix64::new(seed);
    let mut diffs = Vec::with_capacity(iters);

    for _ in 0..iters {
        let mut sum_a = 0.0;
        for _ in 0..a.len() {
            let idx = (rng.next_u64() as usize) % a.len();
            sum_a += a[idx];
        }
        let mut sum_b = 0.0;
        for _ in 0..b.len() {
            let idx = (rng.next_u64() as usize) % b.len();
            sum_b += b[idx];
        }
        diffs.push(sum_a / a.len() as f64 - sum_b / b.len() as f64);
    }

    diffs.sort_by(|x, y| x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal));
    Some(BootstrapDifferenceCi {
        mean_diff: sa.mean - sb.mean,
        ci95_low: quantile_sorted(&diffs, 0.025),
        ci95_high: quantile_sorted(&diffs, 0.975),
        iterations: iters,
        seed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stat_tests_separate_shifted_render_distributions() {
        let fast = [3.1, 3.3, 3.0, 3.4, 3.2, 3.15, 3.25, 3.35];
        let dense = [9.2, 9.6, 9.1, 9.5, 9.8, 9.4, 9.3, 9.7];

        let t = welch_t_test(&dense, &fast).expect("welch runs");
        assert!(t.mean_diff > 5.5);
        assert!(t.p_value_approx < 0.001);
        assert!(t.hedges_g > 3.0);

        let mw = mann_whitney_u_test(&dense, &fast).expect("mw runs");
        assert!(mw.rank_biserial_r > 0.95);
        assert!(mw.p_value_approx < 0.01);

        let ci = bootstrap_mean_difference_ci(&dense, &fast, 400, 99).expect("bootstrap");
        assert!(ci.ci95_low > 5.0 && ci.ci95_high < 7.0);
    }
}
