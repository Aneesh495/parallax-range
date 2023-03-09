use pr_math::{Aabb, Vec3};
use serde::{Deserialize, Serialize};

/// Category of localized atmospheric disturbance inside an elevated city corridor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeatherCellKind {
    CrosswindCorridor,
    ThermalUpdraft,
    DownDraftShear,
    MistBank,
}

/// Spatial atmospheric cell modulating pulse drag, wind shear, or visibility inside `bounds`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeatherCell {
    pub id: String,
    pub kind: WeatherCellKind,
    pub bounds: Aabb,
    pub accel_u_per_t2: Vec3,
    pub gust_frequency_hz: f64,
    pub extra_mist_density: f64,
}

/// Evaluates cumulative wind acceleration and mist contribution across active `WeatherCell`s.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LayeredWeatherField {
    pub cells: Vec<WeatherCell>,
}

impl LayeredWeatherField {
    pub fn sample_accel(&self, pos: Vec3, time_t: f64) -> Vec3 {
        let mut total = Vec3::ZERO;
        for cell in &self.cells {
            if cell.bounds.contains_point(pos) {
                let harmonic = if cell.gust_frequency_hz > 0.0 {
                    1.0 + 0.35 * (std::f64::consts::TAU * cell.gust_frequency_hz * time_t).sin()
                } else {
                    1.0
                };
                total += cell.accel_u_per_t2 * harmonic;
            }
        }
        total
    }

    pub fn sample_mist(&self, pos: Vec3) -> f64 {
        let mut mist = 0.0;
        for cell in &self.cells {
            if cell.bounds.contains_point(pos) {
                mist += cell.extra_mist_density;
            }
        }
        mist.clamp(0.0, 0.25)
    }

    pub fn active_cell_ids_at(&self, pos: Vec3) -> Vec<&str> {
        self.cells
            .iter()
            .filter(|c| c.bounds.contains_point(pos))
            .map(|c| c.id.as_str())
            .collect()
    }
}
