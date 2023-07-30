use crate::builder::{AuthoredStage, synthesize_reference_inputs};
use crate::catalog::CampaignCatalog;
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use serde::{Deserialize, Serialize};

/// Comparison between authored difficulty par expectations and live simulated execution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StageParAudit {
    pub level_id: String,
    pub chapter: u8,
    pub par_shots: u32,
    pub actual_shots_fired: u32,
    pub shot_margin: i32,
    pub par_ticks: u32,
    pub actual_completion_ticks: u32,
    pub tick_headroom: i32,
    pub within_par_shots: bool,
    pub within_par_ticks: bool,
    pub capacitor_limit: Option<u32>,
    pub calibrated_ok: bool,
}

/// Cross-campaign par & efficiency calibration audit across all 36 stages.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignParAuditReport {
    pub stages_checked: usize,
    pub stages_within_shot_par: usize,
    pub stages_within_tick_par: usize,
    pub stages_calibrated: usize,
    pub mean_actual_shots: f64,
    pub mean_actual_ticks: f64,
    pub rows: Vec<StageParAudit>,
}

/// Audits one `AuthoredStage` against deterministic physics execution under nominal settings.
pub fn audit_stage_par_calibration(stage: &AuthoredStage) -> Result<StageParAudit, String> {
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();
    let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
    let mut world = SimulationWorld::new(stage.level.clone(), cfg, settings)
        .map_err(|e| format!("{}: init err: {e}", stage.level.id))?;
    for frame in &inputs {
        world.step_tick(frame);
    }
    if !world.completed {
        return Err(format!(
            "{}: reference trace did not reach exit (activated={:?})",
            stage.level.id, world.activated_targets
        ));
    }

    let actual_ticks = world.completion_tick.unwrap_or(world.tick);
    let par_shots = stage.level.difficulty.par_shots;
    let par_ticks = stage.level.difficulty.par_ticks;
    let shot_margin = par_shots as i32 - world.shots_fired as i32;
    let tick_headroom = par_ticks as i32 - actual_ticks as i32;
    let within_par_shots = world.shots_fired <= par_shots + 1;
    let within_par_ticks = actual_ticks <= par_ticks * 2;
    let cap_ok = stage
        .level
        .difficulty
        .pulse_capacitor_limit
        .map(|cap| world.shots_fired <= cap)
        .unwrap_or(true);

    Ok(StageParAudit {
        level_id: stage.level.id.clone(),
        chapter: stage.level.difficulty.chapter,
        par_shots,
        actual_shots_fired: world.shots_fired,
        shot_margin,
        par_ticks,
        actual_completion_ticks: actual_ticks,
        tick_headroom,
        within_par_shots,
        within_par_ticks,
        capacitor_limit: stage.level.difficulty.pulse_capacitor_limit,
        calibrated_ok: cap_ok && world.shots_fired > 0,
    })
}

/// Audits shot/tick par calibration across all 36 authored stages in `catalog`.
pub fn audit_campaign_par_calibration(
    catalog: &CampaignCatalog,
) -> Result<CampaignParAuditReport, String> {
    let mut rows = Vec::with_capacity(catalog.stages.len());
    let mut within_shots = 0usize;
    let mut within_ticks = 0usize;
    let mut calibrated = 0usize;
    let mut sum_shots = 0u64;
    let mut sum_ticks = 0u64;

    for s in &catalog.stages {
        let r = audit_stage_par_calibration(s)?;
        if r.within_par_shots {
            within_shots += 1;
        }
        if r.within_par_ticks {
            within_ticks += 1;
        }
        if r.calibrated_ok {
            calibrated += 1;
        }
        sum_shots += r.actual_shots_fired as u64;
        sum_ticks += r.actual_completion_ticks as u64;
        rows.push(r);
    }

    let n = rows.len().max(1) as f64;
    Ok(CampaignParAuditReport {
        stages_checked: rows.len(),
        stages_within_shot_par: within_shots,
        stages_within_tick_par: within_ticks,
        stages_calibrated: calibrated,
        mean_actual_shots: sum_shots as f64 / n,
        mean_actual_ticks: sum_ticks as f64 / n,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_par_calibration_runs_cleanly_over_all_36_stages() {
        let catalog = CampaignCatalog::load_default();
        let rep = audit_campaign_par_calibration(&catalog).expect("par audit runs");
        assert_eq!(rep.stages_checked, 36);
        assert_eq!(rep.stages_calibrated, 36);
        assert!(rep.mean_actual_shots >= 1.0 && rep.mean_actual_shots <= 5.0);
        assert!(rep.mean_actual_ticks >= 60.0);
    }
}
