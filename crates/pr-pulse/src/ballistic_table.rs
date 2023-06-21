use crate::config::{PulsePhysicsConfig, ScopeSettings};
use pr_math::DT_T;
use serde::{Deserialize, Serialize};

/// Precomputed ballistic row at one fixed slant range `range_u` and crosswind `wind_x_u_per_t`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BallisticTableRow {
    pub range_u: f64,
    pub crosswind_u_per_t: f64,
    pub flight_time_t: f64,
    pub flight_ticks: f64,
    pub gravity_drop_u: f64,
    pub wind_deflection_u: f64,
    pub zero_hold_mrad: f64,
    pub windage_hold_mrad: f64,
    pub retained_speed_u_per_t: f64,
}

/// Bilinear lookup result interpolated for a scope HUD reticle or zeroing dial recommendation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InterpolatedHoldSolution {
    pub range_u: f64,
    pub crosswind_u_per_t: f64,
    pub flight_ticks: f64,
    pub gravity_drop_u: f64,
    pub wind_deflection_u: f64,
    pub elevation_hold_mrad: f64,
    pub windage_hold_mrad: f64,
    pub recommended_zero_mrad: f64,
}

/// Precomputed 2D range x crosswind elevation/windage table derived from numerical substeps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BallisticLookupTable {
    pub range_knots_u: Vec<f64>,
    pub wind_knots_u_per_t: Vec<f64>,
    pub rows: Vec<BallisticTableRow>,
    pub pulse_speed_u_per_t: f64,
    pub pulse_gravity_u_per_t2: f64,
}

impl BallisticLookupTable {
    /// Integrates a grid of nominal range & crosswind trajectories under `config`.
    pub fn build(config: &PulsePhysicsConfig, range_knots: Vec<f64>, wind_knots: Vec<f64>) -> Self {
        let mut sorted_r = range_knots;
        sorted_r.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        sorted_r.dedup_by(|a, b| (*a - *b).abs() < 1e-6);

        let mut sorted_w = wind_knots;
        sorted_w.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        sorted_w.dedup_by(|a, b| (*a - *b).abs() < 1e-6);

        let mut rows = Vec::with_capacity(sorted_r.len() * sorted_w.len());
        for &r in &sorted_r {
            for &w in &sorted_w {
                rows.push(integrate_row(config, r, w));
            }
        }

        Self {
            range_knots_u: sorted_r,
            wind_knots_u_per_t: sorted_w,
            rows,
            pulse_speed_u_per_t: config.pulse_speed_u_per_t,
            pulse_gravity_u_per_t2: config.pulse_gravity_u_per_t2,
        }
    }

    /// Standard city range card covering `[15..=180]` U across `[-16..=16]` crosswind.
    pub fn build_standard(config: &PulsePhysicsConfig) -> Self {
        let ranges = vec![15.0, 25.0, 40.0, 60.0, 85.0, 110.0, 140.0, 180.0];
        let winds = vec![-16.0, -10.0, -5.0, 0.0, 5.0, 10.0, 16.0];
        Self::build(config, ranges, winds)
    }

    fn row_at(&self, ri: usize, wi: usize) -> &BallisticTableRow {
        let stride = self.wind_knots_u_per_t.len();
        &self.rows[ri * stride + wi]
    }

    /// Performs clamped bilinear interpolation across `(range_u, crosswind_u_per_t)`.
    pub fn query(
        &self,
        range_u: f64,
        crosswind_u_per_t: f64,
        settings: &ScopeSettings,
    ) -> InterpolatedHoldSolution {
        let (r0, r1, tr) = find_bracket(&self.range_knots_u, range_u);
        let (w0, w1, tw) = find_bracket(&self.wind_knots_u_per_t, crosswind_u_per_t);

        let a = self.row_at(r0, w0);
        let b = self.row_at(r0, w1);
        let c = self.row_at(r1, w0);
        let d = self.row_at(r1, w1);

        let bilerp = |fa: f64, fb: f64, fc: f64, fd: f64| {
            let low = fa + (fb - fa) * tw;
            let high = fc + (fd - fc) * tw;
            low + (high - low) * tr
        };

        let flight_ticks = bilerp(a.flight_ticks, b.flight_ticks, c.flight_ticks, d.flight_ticks);
        let gravity_drop_u = bilerp(a.gravity_drop_u, b.gravity_drop_u, c.gravity_drop_u, d.gravity_drop_u);
        let wind_deflection_u = bilerp(
            a.wind_deflection_u,
            b.wind_deflection_u,
            c.wind_deflection_u,
            d.wind_deflection_u,
        );
        let zero_hold_mrad = bilerp(a.zero_hold_mrad, b.zero_hold_mrad, c.zero_hold_mrad, d.zero_hold_mrad);
        let windage_hold_mrad = bilerp(
            a.windage_hold_mrad,
            b.windage_hold_mrad,
            c.windage_hold_mrad,
            d.windage_hold_mrad,
        );

        InterpolatedHoldSolution {
            range_u,
            crosswind_u_per_t,
            flight_ticks,
            gravity_drop_u,
            wind_deflection_u,
            elevation_hold_mrad: zero_hold_mrad - settings.zero_elevation_mrad,
            windage_hold_mrad,
            recommended_zero_mrad: zero_hold_mrad,
        }
    }

    /// Formats a clean monospace range card summary in `U` / `mrad` / `T`.
    pub fn format_range_card(&self, fixed_wind_u_per_t: f64) -> String {
        let mut out = String::from("Range(U) | Ticks(T) | Drop(U) | Zero(mrad) | Windage(mrad)\n");
        let settings = ScopeSettings::default();
        for &r in &self.range_knots_u {
            let sol = self.query(r, fixed_wind_u_per_t, &settings);
            out.push_str(&format!(
                "{:>8.1} | {:>8.1} | {:>7.3} | {:>10.2} | {:>13.2}\n",
                r,
                sol.flight_ticks,
                sol.gravity_drop_u,
                sol.recommended_zero_mrad,
                sol.windage_hold_mrad
            ));
        }
        out
    }
}

fn find_bracket(knots: &[f64], value: f64) -> (usize, usize, f64) {
    if knots.is_empty() {
        return (0, 0, 0.0);
    }
    if value <= knots[0] || knots.len() == 1 {
        return (0, 0, 0.0);
    }
    let last = knots.len() - 1;
    if value >= knots[last] {
        return (last, last, 0.0);
    }
    for i in 0..last {
        let lo = knots[i];
        let hi = knots[i + 1];
        if value >= lo && value <= hi {
            let span = (hi - lo).max(1e-9);
            return (i, i + 1, (value - lo) / span);
        }
    }
    (last, last, 0.0)
}

fn integrate_row(config: &PulsePhysicsConfig, range_u: f64, crosswind_x: f64) -> BallisticTableRow {
    let sub_dt = DT_T / config.substeps_per_tick.max(1) as f64;
    let mut z = 0.0_f64;
    let mut y = 0.0_f64;
    let mut x = 0.0_f64;
    let mut vz = -config.pulse_speed_u_per_t;
    let mut vy = 0.0_f64;
    let mut vx = 0.0_f64;
    let mut elapsed_t = 0.0_f64;

    let max_substeps = config.max_pulse_ticks * config.substeps_per_tick.max(1);
    for _ in 0..max_substeps {
        let prev_z = z;
        // Symplectic integration matching pulse acceleration model.
        vx += crosswind_x * 0.65 * sub_dt;
        vy -= config.pulse_gravity_u_per_t2 * sub_dt;
        vz += 0.0 * sub_dt;

        x += vx * sub_dt;
        y += vy * sub_dt;
        z += vz * sub_dt;
        elapsed_t += sub_dt;

        if (-z) >= range_u {
            let frac = if (prev_z - z).abs() > 1e-9 {
                ((range_u - (-prev_z)) / (-z - (-prev_z))).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let t_exact = elapsed_t - sub_dt * (1.0 - frac);
            let y_exact = y - vy * sub_dt * (1.0 - frac);
            let x_exact = x - vx * sub_dt * (1.0 - frac);
            let drop = (-y_exact).max(0.0);
            let safe_r = range_u.max(1.0);
            return BallisticTableRow {
                range_u,
                crosswind_u_per_t: crosswind_x,
                flight_time_t: t_exact,
                flight_ticks: t_exact * 60.0,
                gravity_drop_u: drop,
                wind_deflection_u: x_exact,
                zero_hold_mrad: (drop / safe_r).atan() * 1000.0,
                windage_hold_mrad: (-x_exact / safe_r).atan() * 1000.0,
                retained_speed_u_per_t: (vx * vx + vy * vy + vz * vz).sqrt(),
            };
        }
    }

    let safe_r = range_u.max(1.0);
    BallisticTableRow {
        range_u,
        crosswind_u_per_t: crosswind_x,
        flight_time_t: elapsed_t,
        flight_ticks: elapsed_t * 60.0,
        gravity_drop_u: (-y).max(0.0),
        wind_deflection_u: x,
        zero_hold_mrad: ((-y).max(0.0) / safe_r).atan() * 1000.0,
        windage_hold_mrad: (-x / safe_r).atan() * 1000.0,
        retained_speed_u_per_t: (vx * vx + vy * vy + vz * vz).sqrt(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ballistic_lookup_table_is_monotonic_in_range_and_zero_at_origin() {
        let cfg = PulsePhysicsConfig::default();
        let table = BallisticLookupTable::build_standard(&cfg);
        let settings = ScopeSettings::default();

        let near = table.query(20.0, 0.0, &settings);
        let far = table.query(120.0, 0.0, &settings);
        assert!(far.gravity_drop_u > near.gravity_drop_u);
        assert!(far.recommended_zero_mrad > near.recommended_zero_mrad);
        assert!(near.wind_deflection_u.abs() < 1e-9);

        let windy = table.query(80.0, 8.0, &settings);
        assert!(windy.wind_deflection_u > 0.0);
        assert!(windy.windage_hold_mrad < 0.0);
        let card = table.format_range_card(4.0);
        assert!(card.contains("Zero(mrad)"));
    }
}
