use crate::optics::evaluate_wind_at;
use pr_math::{Vec3, value_noise_3d};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

/// Spatial sample across a 3D aerodynamic wake and Venturi canyon wind column.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanyonWindSample {
    pub position: Vec3,
    pub total_wind_u_per_t: Vec3,
    pub laminar_component: Vec3,
    pub curl_vortex_component: Vec3,
    pub wake_damping: f64,
    pub venturi_speedup: f64,
}

/// 2D XZ airflow slice used for wind-tunnel visualizations and blind-play tactical readouts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AirflowGridSlice {
    pub elevation_y_u: f64,
    pub x_min: f64,
    pub x_max: f64,
    pub z_min: f64,
    pub z_max: f64,
    pub cols: usize,
    pub rows: usize,
    pub samples: Vec<CanyonWindSample>,
}

/// Computes finite-difference curl of a smooth 3D vector potential so turbulence remains near-incompressible.
pub fn sample_curl_vortex(pos: Vec3, tick_f: f64, scale: f64, seed: u64) -> Vec3 {
    if scale.abs() < 1e-9 {
        return Vec3::ZERO;
    }
    let f = 0.065;
    let t = tick_f * 0.012;
    let eps = 0.35;
    let pot = |p: Vec3| -> Vec3 {
        let px = value_noise_3d(p.x * f, p.y * f, p.z * f + t, seed ^ 0x1111) - 0.5;
        let py = value_noise_3d(p.x * f + 7.3, p.y * f, p.z * f + t, seed ^ 0x2222) - 0.5;
        let pz = value_noise_3d(p.x * f, p.y * f + 11.9, p.z * f + t, seed ^ 0x3333) - 0.5;
        Vec3::new(px, py, pz)
    };

    let d_z_py = (pot(pos + Vec3::new(0.0, 0.0, eps)).y - pot(pos - Vec3::new(0.0, 0.0, eps)).y)
        / (2.0 * eps);
    let d_y_pz = (pot(pos + Vec3::new(0.0, eps, 0.0)).z - pot(pos - Vec3::new(0.0, eps, 0.0)).z)
        / (2.0 * eps);
    let d_x_pz = (pot(pos + Vec3::new(eps, 0.0, 0.0)).z - pot(pos - Vec3::new(eps, 0.0, 0.0)).z)
        / (2.0 * eps);
    let d_z_px = (pot(pos + Vec3::new(0.0, 0.0, eps)).x - pot(pos - Vec3::new(0.0, 0.0, eps)).x)
        / (2.0 * eps);
    let d_y_px = (pot(pos + Vec3::new(0.0, eps, 0.0)).x - pot(pos - Vec3::new(0.0, eps, 0.0)).x)
        / (2.0 * eps);
    let d_x_py = (pot(pos + Vec3::new(eps, 0.0, 0.0)).y - pot(pos - Vec3::new(eps, 0.0, 0.0)).y)
        / (2.0 * eps);

    Vec3::new(d_y_pz - d_z_py, d_z_px - d_x_pz, d_x_py - d_y_px) * (scale * 12.0)
}

/// Evaluates rooftop wake shielding behind nearby obstacle slabs along wind direction `base_dir`.
pub fn evaluate_obstacle_wake_factor(level: &LevelManifest, pos: Vec3, base_dir: Vec3) -> (f64, f64) {
    if base_dir.length_sq() < 1e-8 {
        return (1.0, 1.0);
    }
    let dir = base_dir.normalized();
    let mut wake_damping = 1.0_f64;
    let mut venturi = 1.0_f64;

    for obs in &level.obstacles {
        if obs.decorative_skyline {
            continue;
        }
        let c = obs.bounds.center();
        let rel = pos - c;
        let along = rel.dot(dir);
        let half_x = (obs.bounds.max.x - obs.bounds.min.x) * 0.5;
        let half_y = (obs.bounds.max.y - obs.bounds.min.y) * 0.5;
        let half_z = (obs.bounds.max.z - obs.bounds.min.z) * 0.5;
        let lateral = (rel - dir * along).length();

        // Downwind acoustic/aerodynamic shelter pocket behind solid tower pillars/baffles.
        if along > 0.0 && along < half_x.max(half_z) * 4.0 && pos.y <= obs.bounds.max.y + 0.5 {
            let cross_rad = half_x.max(half_z) + 1.4;
            if lateral < cross_rad {
                let shelter = (1.0 - along / (half_x.max(half_z) * 4.0 + 0.1)).clamp(0.0, 1.0);
                wake_damping = wake_damping.min(1.0 - 0.55 * shelter);
            }
        }

        // Crest Venturi speedup immediately over high gantry lintels/roofs.
        if (pos.y - obs.bounds.max.y).abs() < 2.2
            && rel.x.abs() < half_x + 2.0
            && rel.z.abs() < half_z + 2.0
            && pos.y >= obs.bounds.max.y - 0.2
            && half_y > 1.2
        {
            venturi = venturi.max(1.22);
        }
    }

    (wake_damping, venturi)
}

/// Samples full 3D aerodynamic field combining laminar weather, wake shielding, Venturi, and curl vortices.
pub fn sample_canyon_wind_3d(level: &LevelManifest, pos: Vec3, tick_f: f64) -> CanyonWindSample {
    let laminar = evaluate_wind_at(level, pos, tick_f);
    let curl = sample_curl_vortex(pos, tick_f, level.weather.spatial_turbulence, 0xCAFE_BEEF);
    let (wake_damping, venturi_speedup) =
        evaluate_obstacle_wake_factor(level, pos, level.weather.base_wind);
    let total = laminar * (wake_damping * venturi_speedup) + curl;

    CanyonWindSample {
        position: pos,
        total_wind_u_per_t: total,
        laminar_component: laminar,
        curl_vortex_component: curl,
        wake_damping,
        venturi_speedup,
    }
}

/// Computes a uniform XZ slice grid of 3D canyon wind vectors for telemetry and HUD streamlines.
pub fn generate_airflow_slice(
    level: &LevelManifest,
    elevation_y_u: f64,
    cols: usize,
    rows: usize,
    tick_f: f64,
) -> AirflowGridSlice {
    let cols = cols.max(2);
    let rows = rows.max(2);
    let x_min = (level.world_bounds.min.x * 0.55).max(-45.0);
    let x_max = (level.world_bounds.max.x * 0.55).min(45.0);
    let z_min = (level.world_bounds.min.z * 0.75).max(-80.0);
    let z_max = (level.world_bounds.max.z * 0.75).min(20.0);

    let mut samples = Vec::with_capacity(cols * rows);
    for r in 0..rows {
        let vz = r as f64 / (rows - 1) as f64;
        let z = z_min + (z_max - z_min) * vz;
        for c in 0..cols {
            let ux = c as f64 / (cols - 1) as f64;
            let x = x_min + (x_max - x_min) * ux;
            samples.push(sample_canyon_wind_3d(level, Vec3::new(x, elevation_y_u, z), tick_f));
        }
    }

    AirflowGridSlice {
        elevation_y_u,
        x_min,
        x_max,
        z_min,
        z_max,
        cols,
        rows,
        samples,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Aabb;
    use pr_world::*;

    #[test]
    fn canyon_wind_models_obstacle_wake_shielding_and_venturi() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "wind_wake_probe".into(),
            title: "Wind Wake".into(),
            subtitle: "Wind Wake".into(),
            is_campaign: false,
            theme: SkylineTheme::MistGantry,
            difficulty: DifficultyDrivers {
                chapter: 2,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 8.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::WindDriftCompensation],
            weather: WeatherProfile {
                base_wind: Vec3::new(8.0, 0.0, 0.0),
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 150,
                spatial_turbulence: 0.5,
                mist_density: 0.01,
                fog_color_rgb: [0.6, 0.7, 0.75],
                sky_top_rgb: [0.2, 0.3, 0.4],
                sky_horizon_rgb: [0.7, 0.75, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -5.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-60.0), Vec3::splat(60.0)),
            platforms: vec![],
            obstacles: vec![ObstacleBlock {
                id: "wake_pillar".into(),
                kind: ObstacleKind::TowerPillar,
                bounds: Aabb::new(Vec3::new(-2.0, -2.0, -14.0), Vec3::new(2.0, 8.0, -10.0)),
                color_rgb: [0.3, 0.3, 0.35],
                decorative_skyline: false,
            }],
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
            camera_timeline: pr_math::CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let sheltered = sample_canyon_wind_3d(&level, Vec3::new(3.5, 3.0, -12.0), 10.0);
        let crest = sample_canyon_wind_3d(&level, Vec3::new(0.0, 8.8, -12.0), 10.0);
        assert!(sheltered.wake_damping < 0.8);
        assert!(crest.venturi_speedup > 1.15);

        let slice = generate_airflow_slice(&level, 3.0, 6, 6, 10.0);
        assert_eq!(slice.samples.len(), 36);
    }
}
