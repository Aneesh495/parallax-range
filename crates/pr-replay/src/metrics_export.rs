use crate::bundle::ReplayBundle;
use serde::{Deserialize, Serialize};

/// Sampled physical kinematics point along one pulse trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseKinematicsSample {
    pub pulse_id: u32,
    pub sample_index: usize,
    pub tick_f: f64,
    pub speed_u_per_t: f64,
    pub accel_mag_u_per_t2: f64,
    pub kinetic_energy_norm: f64,
    pub inside_refracting_field: Option<String>,
}

/// Aggregated physical kinematics report for all pulses recorded in a replay bundle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayKinematicsSummary {
    pub level_id: String,
    pub pulse_count: usize,
    pub total_samples: usize,
    pub peak_speed_u_per_t: f64,
    pub min_speed_u_per_t: f64,
    pub total_refracted_samples: usize,
    pub samples: Vec<PulseKinematicsSample>,
}

/// Extracts per-substep speed, estimated acceleration magnitude, and normalized kinetic energy.
pub fn extract_replay_kinematics(bundle: &ReplayBundle) -> ReplayKinematicsSummary {
    let mut samples = Vec::new();
    let mut peak_speed = 0.0_f64;
    let mut min_speed = f64::INFINITY;
    let mut refracted = 0usize;

    for tr in &bundle.pulse_traces {
        let mut prev_v = tr.initial_velocity;
        let mut prev_t = tr.fired_tick as f64;
        for (idx, pt) in tr.points.iter().enumerate() {
            let speed = pt.velocity.length();
            let dt = (pt.tick_f - prev_t).max(1e-4) / 60.0;
            let accel_mag = if idx == 0 {
                0.0
            } else {
                (pt.velocity - prev_v).length() / dt
            };
            let v0 = tr.initial_velocity.length().max(1.0);
            let ke_norm = (speed * speed) / (v0 * v0);

            if speed > peak_speed {
                peak_speed = speed;
            }
            if speed < min_speed {
                min_speed = speed;
            }
            if pt.inside_refracting_field.is_some() {
                refracted += 1;
            }

            samples.push(PulseKinematicsSample {
                pulse_id: tr.pulse_id,
                sample_index: idx,
                tick_f: pt.tick_f,
                speed_u_per_t: speed,
                accel_mag_u_per_t2: accel_mag,
                kinetic_energy_norm: ke_norm,
                inside_refracting_field: pt.inside_refracting_field.clone(),
            });
            prev_v = pt.velocity;
            prev_t = pt.tick_f;
        }
    }

    if samples.is_empty() {
        min_speed = 0.0;
    }

    ReplayKinematicsSummary {
        level_id: bundle.level.id.clone(),
        pulse_count: bundle.pulse_traces.len(),
        total_samples: samples.len(),
        peak_speed_u_per_t: peak_speed,
        min_speed_u_per_t: min_speed,
        total_refracted_samples: refracted,
        samples,
    }
}

/// Serializes full kinematics time-series as CSV for external plotting or archival.
pub fn export_replay_kinematics_csv(summary: &ReplayKinematicsSummary) -> String {
    let mut csv = String::from(
        "pulse_id,sample_index,tick_f,speed_u_per_t,accel_mag_u_per_t2,ke_norm,refracting_field\n",
    );
    for s in &summary.samples {
        csv.push_str(&format!(
            "{},{},{:.4},{:.4},{:.4},{:.6},{}\n",
            s.pulse_id,
            s.sample_index,
            s.tick_f,
            s.speed_u_per_t,
            s.accel_mag_u_per_t2,
            s.kinetic_energy_norm,
            s.inside_refracting_field.as_deref().unwrap_or("none")
        ));
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::record_replay_bundle;
    use pr_campaign::{CampaignCatalog, synthesize_reference_inputs};
    use pr_pulse::{PulsePhysicsConfig, ScopeSettings};

    #[test]
    fn kinematics_extractor_captures_refracted_pulses_and_exports_csv() {
        let catalog = CampaignCatalog::load_default();
        let stage = catalog.find("ch06_06").expect("finale exists");
        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
        let bundle = record_replay_bundle(stage.level.clone(), cfg, settings, inputs)
            .expect("records finale");
        let kin = extract_replay_kinematics(&bundle);
        assert!(kin.total_samples >= 20);
        assert!(kin.peak_speed_u_per_t > 60.0);
        let csv = export_replay_kinematics_csv(&kin);
        assert!(csv.contains("speed_u_per_t"));
    }
}
