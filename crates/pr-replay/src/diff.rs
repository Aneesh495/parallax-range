use crate::bundle::ReplayBundle;
use pr_pulse::SimulationWorld;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayDivergencePoint {
    pub tick: u32,
    pub state_hash_a: String,
    pub state_hash_b: String,
    pub player_delta_u: f64,
    pub activated_diff: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayDiffReport {
    pub level_id_a: String,
    pub level_id_b: String,
    pub ticks_compared: usize,
    pub first_divergence: Option<ReplayDivergencePoint>,
    pub final_completed_a: bool,
    pub final_completed_b: bool,
}

/// Steps two replay bundles in lockstep and identifies the exact first divergence tick.
pub fn diff_replays(a: &ReplayBundle, b: &ReplayBundle) -> Result<ReplayDiffReport, String> {
    let mut wa = SimulationWorld::new(a.level.clone(), a.physics_config.clone(), a.settings.clone())
        .map_err(|e| e.to_string())?;
    let mut wb = SimulationWorld::new(b.level.clone(), b.physics_config.clone(), b.settings.clone())
        .map_err(|e| e.to_string())?;

    let ticks = a.inputs.len().max(b.inputs.len());
    let mut first_div = None;

    for i in 0..ticks {
        let fa = a.inputs.get(i).cloned().unwrap_or_default();
        let fb = b.inputs.get(i).cloned().unwrap_or_default();
        wa.step_tick(&fa);
        wb.step_tick(&fb);

        let ha = wa.state_hash();
        let hb = wb.state_hash();
        if first_div.is_none() && ha != hb {
            let mut diff_targets = Vec::new();
            for t in &wa.activated_targets {
                if !wb.activated_targets.contains(t) {
                    diff_targets.push(format!("-{t}"));
                }
            }
            for t in &wb.activated_targets {
                if !wa.activated_targets.contains(t) {
                    diff_targets.push(format!("+{t}"));
                }
            }
            diff_targets.sort();
            first_div = Some(ReplayDivergencePoint {
                tick: i as u32,
                state_hash_a: ha,
                state_hash_b: hb,
                player_delta_u: wa.player.position.distance(wb.player.position),
                activated_diff: diff_targets,
            });
        }
    }

    Ok(ReplayDiffReport {
        level_id_a: a.level.id.clone(),
        level_id_b: b.level.id.clone(),
        ticks_compared: ticks,
        first_divergence: first_div,
        final_completed_a: wa.completed,
        final_completed_b: wb.completed,
    })
}
