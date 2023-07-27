use crate::level::{LevelManifest, SkylineTheme};
use pr_math::Vec3;
use serde::{Deserialize, Serialize};

/// Optical & aerodynamic micro-climate parameters characterizing a chapter skyline district.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AtmosphericColumn {
    pub theme: SkylineTheme,
    pub sea_level_density_ratio: f64,
    pub beta_extinction_per_u: f64,
    pub koschmieder_visibility_u: f64,
    pub mirage_shimmer_mrad: f64,
    pub acoustic_attenuation_db_per_100u: f64,
    pub wind_shear_exponent: f64,
}

/// Stratified horizontal wind and mist transmittance profile sampled at a target height `y_u`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AltitudeWeatherSlice {
    pub elevation_y_u: f64,
    pub wind_vector: Vec3,
    pub mist_transmittance: f64,
    pub optical_contrast_factor: f64,
    pub apparent_shimmer_mrad: f64,
}

/// Complete atmospheric visibility & wind-shear assessment for one `LevelManifest`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelAtmosphereReport {
    pub level_id: String,
    pub theme: SkylineTheme,
    pub nominal_range_u: f64,
    pub column: AtmosphericColumn,
    pub spawn_elevation_slice: AltitudeWeatherSlice,
    pub target_band_slices: Vec<AltitudeWeatherSlice>,
    pub transmittance_at_nominal_range: f64,
    pub effective_sightline_clarity: f64,
    pub wind_gust_peak_u_per_t: f64,
}

/// Returns physical extinction, shimmer, and wind-shear coefficients for a `SkylineTheme`.
pub fn theme_atmospheric_column(theme: SkylineTheme, mist_density: f64) -> AtmosphericColumn {
    let base_beta = mist_density.max(0.0015) * 1.45;
    let vis = (3.912 / base_beta).clamp(45.0, 2400.0);
    match theme {
        SkylineTheme::DawnViaduct => AtmosphericColumn {
            theme,
            sea_level_density_ratio: 0.98,
            beta_extinction_per_u: base_beta * 0.9,
            koschmieder_visibility_u: vis * 1.1,
            mirage_shimmer_mrad: 0.04,
            acoustic_attenuation_db_per_100u: 1.8,
            wind_shear_exponent: 0.14,
        },
        SkylineTheme::MistGantry => AtmosphericColumn {
            theme,
            sea_level_density_ratio: 1.03,
            beta_extinction_per_u: base_beta * 1.25,
            koschmieder_visibility_u: vis * 0.8,
            mirage_shimmer_mrad: 0.06,
            acoustic_attenuation_db_per_100u: 2.9,
            wind_shear_exponent: 0.22,
        },
        SkylineTheme::AmberFoundry => AtmosphericColumn {
            theme,
            sea_level_density_ratio: 0.93,
            beta_extinction_per_u: base_beta * 1.12,
            koschmieder_visibility_u: vis * 0.9,
            mirage_shimmer_mrad: 0.21,
            acoustic_attenuation_db_per_100u: 2.3,
            wind_shear_exponent: 0.18,
        },
        SkylineTheme::GlassRefractor => AtmosphericColumn {
            theme,
            sea_level_density_ratio: 0.96,
            beta_extinction_per_u: base_beta * 0.85,
            koschmieder_visibility_u: vis * 1.18,
            mirage_shimmer_mrad: 0.09,
            acoustic_attenuation_db_per_100u: 2.0,
            wind_shear_exponent: 0.16,
        },
        SkylineTheme::SodiumOverpass => AtmosphericColumn {
            theme,
            sea_level_density_ratio: 0.99,
            beta_extinction_per_u: base_beta * 1.18,
            koschmieder_visibility_u: vis * 0.85,
            mirage_shimmer_mrad: 0.15,
            acoustic_attenuation_db_per_100u: 2.7,
            wind_shear_exponent: 0.25,
        },
        SkylineTheme::ZenithDusk => AtmosphericColumn {
            theme,
            sea_level_density_ratio: 0.89,
            beta_extinction_per_u: base_beta * 1.04,
            koschmieder_visibility_u: vis * 0.96,
            mirage_shimmer_mrad: 0.11,
            acoustic_attenuation_db_per_100u: 2.1,
            wind_shear_exponent: 0.28,
        },
    }
}

/// Evaluates Beer-Lambert atmospheric transmittance `exp(-beta * slant_u)` in `[0.0..=1.0]`.
#[inline]
pub fn beer_lambert_transmittance(beta_per_u: f64, slant_u: f64) -> f64 {
    (-beta_per_u.max(0.0) * slant_u.max(0.0)).exp().clamp(0.0, 1.0)
}

/// Evaluates power-law rooftop boundary wind shear profile relative to nominal deck height (`10 U`).
pub fn sample_shear_profile_wind(
    base_wind: Vec3,
    elevation_y_u: f64,
    shear_exp: f64,
) -> Vec3 {
    let h_ref = 10.0_f64;
    let h = (elevation_y_u + 12.0).max(2.0);
    let scale = (h / h_ref).powf(shear_exp.clamp(0.05, 0.45));
    Vec3::new(base_wind.x * scale, base_wind.y, base_wind.z * scale)
}

/// Evaluates altitude weather slice at `elevation_y_u` and optical range `range_u`.
pub fn sample_altitude_slice(
    level: &LevelManifest,
    col: &AtmosphericColumn,
    elevation_y_u: f64,
    range_u: f64,
) -> AltitudeWeatherSlice {
    let wind_vector = sample_shear_profile_wind(
        level.weather.base_wind,
        elevation_y_u,
        col.wind_shear_exponent,
    );
    let local_beta = col.beta_extinction_per_u * (1.0 - (elevation_y_u.clamp(-10.0, 40.0) * 0.008));
    let trans = beer_lambert_transmittance(local_beta.max(0.0005), range_u);
    let contrast = (trans / (trans + (1.0 - trans) * 0.65)).clamp(0.05, 1.0);
    let shimmer = col.mirage_shimmer_mrad * (range_u / 40.0).sqrt();

    AltitudeWeatherSlice {
        elevation_y_u,
        wind_vector,
        mist_transmittance: trans,
        optical_contrast_factor: contrast,
        apparent_shimmer_mrad: shimmer,
    }
}

/// Builds a complete optical visibility and aerodynamic shear assessment for `level`.
pub fn analyze_level_atmosphere(level: &LevelManifest) -> LevelAtmosphereReport {
    let col = theme_atmospheric_column(level.theme, level.weather.mist_density);
    let nom = level.difficulty.nominal_range_u.max(10.0);
    let spawn_slice = sample_altitude_slice(level, &col, level.spawn.position.y + 1.65, nom);

    let target_band_slices = [-2.0, 2.0, 8.0, 16.0]
        .into_iter()
        .map(|y| sample_altitude_slice(level, &col, y, nom))
        .collect();

    let trans_nom = beer_lambert_transmittance(col.beta_extinction_per_u, nom);
    let shimmer_penalty = (1.0 - (col.mirage_shimmer_mrad * (nom / 80.0)) * 0.35).clamp(0.55, 1.0);
    let gust_peak = (level.weather.base_wind + level.weather.gust_amplitude).length();

    LevelAtmosphereReport {
        level_id: level.id.clone(),
        theme: level.theme,
        nominal_range_u: nom,
        column: col,
        spawn_elevation_slice: spawn_slice,
        target_band_slices,
        transmittance_at_nominal_range: trans_nom,
        effective_sightline_clarity: (trans_nom * shimmer_penalty).clamp(0.0, 1.0),
        wind_gust_peak_u_per_t: gust_peak,
    }
}

/// Summarizes atmospheric transmittance and gust peak range across a level suite.
pub fn audit_campaign_microclimates(levels: &[&LevelManifest]) -> Vec<LevelAtmosphereReport> {
    levels.iter().map(|lvl| analyze_level_atmosphere(lvl)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::{ObjectiveDag, ObjectiveNode};
    use crate::level::*;
    use pr_math::{Aabb, CameraTimeline};

    #[test]
    fn beer_lambert_transmittance_and_wind_shear_behave_physically() {
        assert!((beer_lambert_transmittance(0.01, 0.0) - 1.0).abs() < 1e-9);
        assert!(beer_lambert_transmittance(0.01, 60.0) < beer_lambert_transmittance(0.01, 20.0));

        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "atmo_test".into(),
            title: "Atmo".into(),
            subtitle: "Atmo".into(),
            is_campaign: false,
            theme: SkylineTheme::AmberFoundry,
            difficulty: DifficultyDrivers {
                chapter: 3,
                index_in_chapter: 1,
                nominal_range_u: 65.0,
                crosswind_magnitude: 4.5,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 2,
                par_ticks: 240,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![],
            weather: WeatherProfile {
                base_wind: Vec3::new(-4.5, 0.0, 0.0),
                gust_amplitude: Vec3::new(-1.5, 0.0, 0.5),
                gust_period_ticks: 140,
                spatial_turbulence: 0.6,
                mist_density: 0.009,
                fog_color_rgb: [0.7, 0.5, 0.4],
                sky_top_rgb: [0.2, 0.15, 0.25],
                sky_horizon_rgb: [0.85, 0.55, 0.3],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-60.0), Vec3::splat(60.0)),
            platforms: vec![],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o".into(),
                    label: "o".into(),
                    required_target_ids: vec![],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let rep = analyze_level_atmosphere(&level);
        assert!(rep.column.koschmieder_visibility_u > 100.0);
        assert!(rep.target_band_slices[3].wind_vector.length() > rep.target_band_slices[0].wind_vector.length());
        assert!(rep.effective_sightline_clarity > 0.3);
    }
}
