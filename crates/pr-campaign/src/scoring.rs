use pr_math::{ScoreTieKey, TieBreakDecision, compare_score_tie_keys};
use pr_pulse::SimulationWorld;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Detailed score breakdown for a completed (or attempted) level run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelScoreBreakdown {
    pub level_id: String,
    pub completed: bool,
    pub base_completion_pts: u64,
    pub accuracy_pts: u64,
    pub elegance_par_pts: u64,
    pub speed_par_pts: u64,
    pub collectible_pts: u64,
    pub assist_penalty_pts: u64,
    pub total_score: u64,
    pub accuracy_millipct: u32,
    pub shots_fired: u32,
    pub elapsed_ticks: u32,
    pub optional_collectibles: u32,
    pub tie_key: ScoreTieKey,
}

/// Computes deterministic score and canonical tie-break key from a simulation world state.
pub fn compute_level_score(
    world: &SimulationWorld,
    restarts: u32,
    trace_sha256: String,
) -> LevelScoreBreakdown {
    let accuracy_millipct = if world.shots_fired == 0 {
        0
    } else {
        ((world.shots_hit as u64 * 100_000) / world.shots_fired as u64).min(100_000) as u32
    };
    let elapsed_ticks = world.completion_tick.unwrap_or(world.tick);
    let optional_collectibles = world.optional_collectibles_hit.len() as u32;

    if !world.completed {
        let tie_key = ScoreTieKey {
            total_score: 0,
            optional_collectibles,
            shots_fired: world.shots_fired,
            accuracy_millipct,
            elapsed_ticks,
            restarts,
            trace_sha256,
        };
        return LevelScoreBreakdown {
            level_id: world.level.id.clone(),
            completed: false,
            base_completion_pts: 0,
            accuracy_pts: 0,
            elegance_par_pts: 0,
            speed_par_pts: 0,
            collectible_pts: 0,
            assist_penalty_pts: 0,
            total_score: 0,
            accuracy_millipct,
            shots_fired: world.shots_fired,
            elapsed_ticks,
            optional_collectibles,
            tie_key,
        };
    }

    let base_completion_pts = 1_000 + (world.level.difficulty.chapter as u64) * 250;
    let accuracy_pts = (accuracy_millipct as u64) / 200; // up to 500 pts
    let par_shots = world.level.difficulty.par_shots.max(1);
    let elegance_par_pts = if world.shots_fired <= par_shots {
        600
    } else {
        let excess = world.shots_fired - par_shots;
        600u64.saturating_sub(excess as u64 * 150)
    };
    let par_ticks = world.level.difficulty.par_ticks.max(60);
    let speed_par_pts = if elapsed_ticks <= par_ticks {
        500
    } else {
        let over = elapsed_ticks - par_ticks;
        500u64.saturating_sub((over as u64) * 2)
    };
    let collectible_pts = optional_collectibles as u64 * 450;

    let mut assist_penalty_pts = restarts as u64 * 75;
    if world.settings.aim_assist_snap {
        assist_penalty_pts += 250;
    }
    if world.settings.extended_window_assist {
        assist_penalty_pts += 250;
    }

    let raw_total = base_completion_pts
        + accuracy_pts
        + elegance_par_pts
        + speed_par_pts
        + collectible_pts;
    let total_score = raw_total.saturating_sub(assist_penalty_pts);

    let tie_key = ScoreTieKey {
        total_score,
        optional_collectibles,
        shots_fired: world.shots_fired,
        accuracy_millipct,
        elapsed_ticks,
        restarts,
        trace_sha256,
    };

    LevelScoreBreakdown {
        level_id: world.level.id.clone(),
        completed: true,
        base_completion_pts,
        accuracy_pts,
        elegance_par_pts,
        speed_par_pts,
        collectible_pts,
        assist_penalty_pts,
        total_score,
        accuracy_millipct,
        shots_fired: world.shots_fired,
        elapsed_ticks,
        optional_collectibles,
        tie_key,
    }
}

/// Evaluates canonical tie-break decision between two score breakdowns.
pub fn explain_tie_break(a: &LevelScoreBreakdown, b: &LevelScoreBreakdown) -> TieBreakDecision {
    let (ord, reason) = compare_score_tie_keys(&a.tie_key, &b.tie_key);
    let ordering = match ord {
        Ordering::Greater => 1,
        Ordering::Less => -1,
        Ordering::Equal => 0,
    };
    TieBreakDecision { ordering, reason }
}
