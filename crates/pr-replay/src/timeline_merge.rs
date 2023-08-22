use crate::bundle::ReplayBundle;
use pr_math::Vec3;
use pr_pulse::{PulsePhysicsConfig, SimulationWorld};
use serde::{Deserialize, Serialize};

/// Synchronized per-tick ghost comparison sample contrasting player pose and hits across two runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GhostFrameComparison {
    pub tick: u32,
    pub pos_a: Vec3,
    pub pos_b: Vec3,
    pub separation_u: f64,
    pub activated_count_a: usize,
    pub activated_count_b: usize,
}

/// Paired ghost comparison summary contrasting reference vs variant/player replay trajectories.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GhostTraceOverlayReport {
    pub level_id: String,
    pub frames_sampled: usize,
    pub max_player_separation_u: f64,
    pub mean_player_separation_u: f64,
    pub final_outcome_match: bool,
    pub frames: Vec<GhostFrameComparison>,
}

/// Steps two `ReplayBundle` traces in lockstep (sampling every `sample_stride` ticks) to produce
/// a lightweight ghost comparison strip showing pose deviation and activation divergence.
pub fn build_ghost_comparison_overlay(
    run_a: &ReplayBundle,
    run_b: &ReplayBundle,
    sample_stride: u32,
) -> Result<GhostTraceOverlayReport, String> {
    let stride = sample_stride.max(1) as usize;
    let mut wa = SimulationWorld::new(
        run_a.level.clone(),
        run_a.physics_config.clone(),
        run_a.settings.clone(),
    )
    .map_err(|e| e.to_string())?;
    let mut wb = SimulationWorld::new(
        run_b.level.clone(),
        run_b.physics_config.clone(),
        run_b.settings.clone(),
    )
    .map_err(|e| e.to_string())?;

    let total = run_a.inputs.len().max(run_b.inputs.len());
    let mut frames = Vec::new();
    let mut max_sep = 0.0_f64;
    let mut sep_sum = 0.0_f64;

    for i in 0..total {
        let fa = run_a.inputs.get(i).cloned().unwrap_or_default();
        let fb = run_b.inputs.get(i).cloned().unwrap_or_default();
        wa.step_tick(&fa);
        wb.step_tick(&fb);

        if i % stride == 0 || i + 1 == total {
            let sep = wa.player.position.distance(wb.player.position);
            max_sep = max_sep.max(sep);
            sep_sum += sep;
            frames.push(GhostFrameComparison {
                tick: wa.tick,
                pos_a: wa.player.position,
                pos_b: wb.player.position,
                separation_u: sep,
                activated_count_a: wa.activated_targets.len(),
                activated_count_b: wb.activated_targets.len(),
            });
        }
    }

    let n = frames.len().max(1) as f64;
    Ok(GhostTraceOverlayReport {
        level_id: run_a.level.id.clone(),
        frames_sampled: frames.len(),
        max_player_separation_u: max_sep,
        mean_player_separation_u: sep_sum / n,
        final_outcome_match: wa.completed == wb.completed
            && wa.noncontact_violated == wb.noncontact_violated,
        frames,
    })
}

/// Estimates theoretical minimum tick duration given spawn-to-exit distance and player sprint speed.
pub fn compute_theoretical_sprint_floor_ticks(bundle: &ReplayBundle, cfg: &PulsePhysicsConfig) -> u32 {
    let dist = bundle.level.spawn.position.distance(bundle.level.exit.center);
    let secs = dist / cfg.player_sprint_speed_u_per_t.max(1.0);
    (secs * 60.0).ceil() as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundle::record_replay_bundle;
    use crate::variant::build_one_tick_mistimed_variant;
    use pr_campaign::{CampaignCatalog, synthesize_reference_inputs};
    use pr_pulse::ScopeSettings;

    #[test]
    fn ghost_overlay_detects_finale_outcome_split_between_exact_and_mistimed() {
        let catalog = CampaignCatalog::load_default();
        let stage = catalog.find("ch06_06").expect("finale exists");
        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
        let exact = record_replay_bundle(stage.level.clone(), cfg.clone(), settings, inputs)
            .expect("records exact");
        let (mistimed, _, _) = build_one_tick_mistimed_variant(&exact, 2, 1).expect("mistimed");

        let report = build_ghost_comparison_overlay(&exact, &mistimed, 5).expect("ghost runs");
        assert!(!report.final_outcome_match);
        assert!(report.frames_sampled >= 10);
        assert!(compute_theoretical_sprint_floor_ticks(&exact, &cfg) > 0);
    }
}
