use crate::config::PulsePhysicsConfig;
use crate::optics::evaluate_wind_at;
use pr_math::{DT_T, Vec3};
use pr_world::{LevelManifest, RefractingField};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Outcome of an analytical Snell interface crossing between two optical indices `n1 -> n2`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnellInterfaceResult {
    pub incident_angle_rad: f64,
    pub refracted_angle_rad: f64,
    pub critical_angle_rad: Option<f64>,
    pub total_internal_reflection: bool,
    pub transmitted_dir: Vec3,
    pub reflected_dir: Vec3,
    pub fresnel_reflectance: f64,
}

/// Evaluates planar interface refraction and Schlick Fresnel reflectance between `n1` and `n2`.
pub fn evaluate_snell_interface(
    incident_dir: Vec3,
    surface_normal: Vec3,
    n1: f64,
    n2: f64,
) -> SnellInterfaceResult {
    let dir = incident_dir.normalized();
    let mut n = surface_normal.normalized();
    let mut cos_i = -dir.dot(n);
    if cos_i < 0.0 {
        n = -n;
        cos_i = -dir.dot(n);
    }
    cos_i = cos_i.clamp(0.0, 1.0);

    let ratio = (n1.max(0.2)) / (n2.max(0.2));
    let sin2_t = ratio * ratio * (1.0 - cos_i * cos_i);
    let reflected_dir = (dir - n * (2.0 * dir.dot(n))).normalized();
    let incident_angle_rad = cos_i.acos();

    let critical_angle_rad = if n1 > n2 {
        Some((n2.max(0.2) / n1.max(0.2)).clamp(0.0, 1.0).asin())
    } else {
        None
    };

    if sin2_t > 1.0 {
        return SnellInterfaceResult {
            incident_angle_rad,
            refracted_angle_rad: std::f64::consts::FRAC_PI_2,
            critical_angle_rad,
            total_internal_reflection: true,
            transmitted_dir: reflected_dir,
            reflected_dir,
            fresnel_reflectance: 1.0,
        };
    }

    let cos_t = (1.0 - sin2_t).sqrt();
    let transmitted_dir = (dir * ratio + n * (ratio * cos_i - cos_t)).normalized();
    let refracted_angle_rad = cos_t.acos();

    let r0 = ((n1 - n2) / (n1 + n2)).powi(2);
    let cos_x = if n1 <= n2 { cos_i } else { cos_t };
    let fresnel_reflectance = (r0 + (1.0 - r0) * (1.0 - cos_x).powi(5)).clamp(0.0, 1.0);

    SnellInterfaceResult {
        incident_angle_rad,
        refracted_angle_rad,
        critical_angle_rad,
        total_internal_reflection: false,
        transmitted_dir,
        reflected_dir,
        fresnel_reflectance,
    }
}

/// Integrated summary for a pulse ray traversing volumetric `RefractingField` regions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VolumetricBendingReport {
    pub initial_dir: Vec3,
    pub exit_dir: Vec3,
    pub end_point: Vec3,
    pub total_angular_bend_mrad: f64,
    pub lateral_offset_u: f64,
    pub path_delay_ticks: f64,
    pub fields_traversed: Vec<String>,
    pub peak_refractive_index_i: f64,
}

/// Traces volumetric eikonal refraction through active `RefractingField` volumes in `level`.
pub fn trace_volumetric_refraction(
    level: &LevelManifest,
    cfg: &PulsePhysicsConfig,
    field_states: &HashMap<String, bool>,
    origin: Vec3,
    launch_dir: Vec3,
    max_ticks: u32,
) -> VolumetricBendingReport {
    let init_dir = launch_dir.normalized();
    let mut pos = origin;
    let mut vel = init_dir * cfg.pulse_speed_u_per_t;
    let mut pos_vac = origin;
    let mut vel_vac = init_dir * cfg.pulse_speed_u_per_t;

    let substeps = cfg.substeps_per_tick.max(1);
    let sub_dt = DT_T / substeps as f64;
    let mut fields_traversed: Vec<String> = Vec::new();
    let mut peak_i = 1.0_f64;
    let mut ticks_elapsed = 0.0_f64;
    let mut delay_ticks = 0.0_f64;

    'outer: for tick in 0..max_ticks {
        for s in 0..substeps {
            let tick_f = tick as f64 + (s as f64 / substeps as f64);
            let wind = evaluate_wind_at(level, pos, tick_f);
            let base_acc = Vec3::new(0.0, -cfg.pulse_gravity_u_per_t2, 0.0) + wind;

            let mut acc = base_acc;
            let mut drag = 1.0_f64;
            for f in &level.refracting_fields {
                let active = field_states.get(&f.id).copied().unwrap_or(f.initially_active);
                if active && f.bounds.contains_point(pos) {
                    acc += f.deflection_accel * f.refractive_index_i;
                    drag = 1.0 / f.refractive_index_i.max(0.5);
                    peak_i = peak_i.max(f.refractive_index_i);
                    if !fields_traversed.contains(&f.id) {
                        fields_traversed.push(f.id.clone());
                    }
                    delay_ticks += (1.0 - drag).max(0.0) / substeps as f64;
                }
            }

            let next_v = vel + acc * sub_dt;
            let step_v = (vel + next_v) * 0.5 * drag;
            pos += step_v * sub_dt;
            vel = next_v;

            let next_vac_v = vel_vac + base_acc * sub_dt;
            pos_vac += (vel_vac + next_vac_v) * 0.5 * sub_dt;
            vel_vac = next_vac_v;

            ticks_elapsed += 1.0 / substeps as f64;
            if !level.world_bounds.contains_point(pos) {
                break 'outer;
            }
        }
    }

    let exit_dir = vel.normalized();
    let cos_bend = init_dir.dot(exit_dir).clamp(-1.0, 1.0);
    let _ = ticks_elapsed;

    VolumetricBendingReport {
        initial_dir: init_dir,
        exit_dir,
        end_point: pos,
        total_angular_bend_mrad: cos_bend.acos() * 1000.0,
        lateral_offset_u: (pos - pos_vac).length(),
        path_delay_ticks: delay_ticks,
        fields_traversed,
        peak_refractive_index_i: peak_i,
    }
}

/// Estimates spectral chromatic dispersion spread in milliradians across one `RefractingField`.
pub fn estimate_field_dispersion_mrad(field: &RefractingField, chord_u: f64) -> f64 {
    let i_excess = (field.refractive_index_i - 1.0).abs();
    let accel_mag = field.deflection_accel.length();
    (i_excess * accel_mag * chord_u * 0.14).clamp(0.0, 45.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Aabb;
    use pr_world::*;

    #[test]
    fn snell_detects_total_internal_reflection_past_critical_angle() {
        let steep = Vec3::new(0.92, -0.39, 0.0).normalized();
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let tir = evaluate_snell_interface(steep, normal, 1.6, 1.0);
        assert!(tir.total_internal_reflection);
        assert!((tir.fresnel_reflectance - 1.0).abs() < 1e-12);
        assert!(tir.critical_angle_rad.is_some());

        let shallow = Vec3::new(0.15, -0.98, 0.0).normalized();
        let refr = evaluate_snell_interface(shallow, normal, 1.0, 1.5);
        assert!(!refr.total_internal_reflection);
        assert!(refr.refracted_angle_rad < refr.incident_angle_rad);
    }

    #[test]
    fn volumetric_bending_scales_with_active_refracting_field() {
        let mut level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "refract_probe".into(),
            title: "Probe".into(),
            subtitle: "Probe".into(),
            is_campaign: false,
            theme: SkylineTheme::GlassRefractor,
            difficulty: DifficultyDrivers {
                chapter: 4,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::RefractingFieldBend],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.004,
                fog_color_rgb: [0.5, 0.6, 0.7],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.6, 0.7, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 5.0),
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
            refracting_fields: vec![RefractingField {
                id: "prism_atrium".into(),
                bounds: Aabb::new(Vec3::new(-10.0, -4.0, -28.0), Vec3::new(10.0, 10.0, -6.0)),
                initially_active: true,
                refractive_index_i: 1.45,
                deflection_accel: Vec3::new(9.5, 0.0, 0.0),
                color_rgb: [0.3, 0.8, 0.95],
            }],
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
        let cfg = PulsePhysicsConfig::default();
        let active_report = trace_volumetric_refraction(
            &level,
            &cfg,
            &HashMap::new(),
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            24,
        );
        assert!(active_report.lateral_offset_u > 0.15);
        assert_eq!(active_report.fields_traversed, vec!["prism_atrium".to_string()]);
        assert!(estimate_field_dispersion_mrad(&level.refracting_fields[0], 22.0) > 0.5);

        level.refracting_fields[0].initially_active = false;
        let off_report = trace_volumetric_refraction(
            &level,
            &cfg,
            &HashMap::new(),
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            24,
        );
        assert!(off_report.lateral_offset_u < 1e-6);
    }
}
