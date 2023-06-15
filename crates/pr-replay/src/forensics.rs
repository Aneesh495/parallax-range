use crate::bundle::ReplayBundle;
use pr_pulse::summarize_pulse_trace;
use serde::{Deserialize, Serialize};

/// Forensic per-pulse audit report checking bounce-angle symmetry, segment continuity, and arc bounds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PulseForensicRecord {
    pub pulse_id: u32,
    pub fired_tick: u32,
    pub arc_length_u: f64,
    pub peak_altitude_u: f64,
    pub max_step_jump_u: f64,
    pub bounce_angle_errors_deg: Vec<f64>,
    pub outcome: String,
    pub physically_plausible: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayForensicReport {
    pub level_id: String,
    pub total_pulses: usize,
    pub all_physically_plausible: bool,
    pub records: Vec<PulseForensicRecord>,
}

/// Audits physical continuity and specular bounce law across every pulse trace in `bundle`.
pub fn audit_replay_forensics(bundle: &ReplayBundle) -> ReplayForensicReport {
    let mut records = Vec::with_capacity(bundle.pulse_traces.len());
    for tr in &bundle.pulse_traces {
        let summary = summarize_pulse_trace(tr);
        let mut max_step = 0.0_f64;
        for w in tr.points.windows(2) {
            max_step = max_step.max(w[0].position.distance(w[1].position));
        }

        let mut bounce_angle_errors_deg = Vec::new();
        for b in &tr.bounces {
            let expected_out = b.incoming_dir.reflect(b.normal).normalized();
            let cos_err = expected_out.dot(b.outgoing_dir.normalized()).clamp(-1.0, 1.0);
            bounce_angle_errors_deg.push(cos_err.acos().to_degrees());
        }

        let bounces_ok = bounce_angle_errors_deg.iter().all(|e| *e < 0.5);
        let plausible = bounces_ok && max_step < 3.5 && summary.arc_length_u.is_finite();

        records.push(PulseForensicRecord {
            pulse_id: tr.pulse_id,
            fired_tick: tr.fired_tick,
            arc_length_u: summary.arc_length_u,
            peak_altitude_u: summary.peak_altitude_u,
            max_step_jump_u: max_step,
            bounce_angle_errors_deg,
            outcome: summary.outcome,
            physically_plausible: plausible,
        });
    }
    let all_physically_plausible = records.iter().all(|r| r.physically_plausible);
    ReplayForensicReport {
        level_id: bundle.level.id.clone(),
        total_pulses: records.len(),
        all_physically_plausible,
        records,
    }
}

/// Renders a top-down `(X, Z)` SVG plot of all pulse arcs, bounces, and target locations.
pub fn render_trajectory_svg(bundle: &ReplayBundle, width: u32, height: u32) -> String {
    let w = width.max(200) as f64;
    let h = height.max(150) as f64;
    let b = bundle.level.world_bounds;
    let dx = (b.max.x - b.min.x).max(1.0);
    let dz = (b.max.z - b.min.z).max(1.0);
    let map_x = |x: f64| ((x - b.min.x) / dx) * (w - 40.0) + 20.0;
    let map_y = |z: f64| ((z - b.min.z) / dz) * (h - 40.0) + 20.0;

    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        width, height, width, height
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#0b1019\"/>\n");

    for obs in &bundle.level.obstacles {
        if obs.decorative_skyline {
            continue;
        }
        let x = map_x(obs.bounds.min.x);
        let y = map_y(obs.bounds.min.z);
        let rw = ((obs.bounds.max.x - obs.bounds.min.x) / dx) * (w - 40.0);
        let rh = ((obs.bounds.max.z - obs.bounds.min.z) / dz) * (h - 40.0);
        svg.push_str(&format!(
            "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{rw:.1}\" height=\"{rh:.1}\" fill=\"#4b5563\"/>\n"
        ));
    }

    for tr in &bundle.pulse_traces {
        let pts: Vec<String> = tr
            .points
            .iter()
            .map(|p| format!("{:.1},{:.1}", map_x(p.position.x), map_y(p.position.z)))
            .collect();
        let col = if tr.is_delayed_emission { "#df75ff" } else { "#3be0d0" };
        svg.push_str(&format!(
            "<polyline fill=\"none\" stroke=\"{col}\" stroke-width=\"2\" points=\"{}\"/>\n",
            pts.join(" ")
        ));
        for bp in &tr.bounces {
            svg.push_str(&format!(
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"#ffd94a\"/>\n",
                map_x(bp.point.x),
                map_y(bp.point.z)
            ));
        }
    }

    for t in &bundle.level.targets {
        svg.push_str(&format!(
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"#f97316\"/>\n",
            map_x(t.base_position.x),
            map_y(t.base_position.z)
        ));
    }
    svg.push_str("</svg>\n");
    svg
}
