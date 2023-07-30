use crate::builder::synthesize_reference_inputs;
use crate::catalog::CampaignCatalog;
use crate::challenge::{ChallengeModifier, MedalRank, apply_challenge_modifier, evaluate_medal_rank};
use crate::scoring::compute_level_score;
use pr_math::{CanonicalHasher, SplitMix64};
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use serde::{Deserialize, Serialize};

/// Deterministic seeded challenge contract built atop an authored campaign stage.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailyChallengeContract {
    pub contract_id: String,
    pub seed_label: String,
    pub seed_u64: u64,
    pub base_level_id: String,
    pub chapter: u8,
    pub modifier: ChallengeModifier,
    pub target_par_shots: u32,
    pub target_par_ticks: u32,
    pub contract_sha256: String,
}

/// Verified execution summary for a challenge contract under modifier rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChallengeExecutionSummary {
    pub contract_id: String,
    pub completed: bool,
    pub medal: MedalRank,
    pub shots_fired: u32,
    pub completion_ticks: u32,
    pub total_score: u64,
    pub state_sha256: String,
}

fn hash_seed_label(seed_label: &str) -> u64 {
    let hex = {
        let mut h = CanonicalHasher::new();
        h.update_str(seed_label);
        h.finish_hex()
    };
    u64::from_str_radix(&hex[..16], 16).unwrap_or(0x51A7_9001)
}

fn modifier_for_index(idx: usize) -> ChallengeModifier {
    match idx % 4 {
        0 => ChallengeModifier::PureOpticsNoAssists,
        1 => ChallengeModifier::GaleForceWind,
        2 => ChallengeModifier::HighGravityDrop,
        _ => ChallengeModifier::StrictCapacitorPar,
    }
}

/// Deterministically generates one seeded challenge contract from `catalog` and `seed_label`.
pub fn generate_seeded_challenge(
    catalog: &CampaignCatalog,
    seed_label: &str,
) -> Option<DailyChallengeContract> {
    if catalog.stages.is_empty() {
        return None;
    }
    let seed_u64 = hash_seed_label(seed_label);
    let mut rng = SplitMix64::new(seed_u64);
    let stage_idx = (rng.next_u64() as usize) % catalog.stages.len();
    let stage = &catalog.stages[stage_idx];
    let modifier = modifier_for_index((rng.next_u64() as usize) % 4);

    let contract_id = format!("chg_{}_{}", seed_label.replace([' ', '/'], "_"), stage.level.id);
    let mut h = CanonicalHasher::new();
    h.update_str(&contract_id);
    h.update_str(&stage.level.id);
    h.update_u32(stage.level.difficulty.par_shots);
    h.update_u32(stage.level.difficulty.par_ticks);

    Some(DailyChallengeContract {
        contract_id,
        seed_label: seed_label.to_string(),
        seed_u64,
        base_level_id: stage.level.id.clone(),
        chapter: stage.level.difficulty.chapter,
        modifier,
        target_par_shots: stage.level.difficulty.par_shots,
        target_par_ticks: stage.level.difficulty.par_ticks,
        contract_sha256: h.finish_hex(),
    })
}

/// Generates a 6-stage weekly gauntlet spanning one authored stage from each chapter (1..=6).
pub fn build_weekly_gauntlet(
    catalog: &CampaignCatalog,
    week_label: &str,
) -> Vec<DailyChallengeContract> {
    let seed_base = hash_seed_label(week_label);
    let mut rng = SplitMix64::new(seed_base);
    let mut contracts = Vec::new();

    for chapter in 1..=6u8 {
        let chapter_stages: Vec<_> = catalog
            .stages
            .iter()
            .filter(|s| s.level.difficulty.chapter == chapter)
            .collect();
        if chapter_stages.is_empty() {
            continue;
        }
        let pick = (rng.next_u64() as usize) % chapter_stages.len();
        let stage = chapter_stages[pick];
        let modifier = modifier_for_index(chapter as usize + pick);
        let contract_id = format!("gauntlet_{}_ch{:02}_{}", week_label, chapter, stage.level.id);

        let mut h = CanonicalHasher::new();
        h.update_str(&contract_id);
        h.update_str(&stage.level.id);
        h.update_u32(chapter as u32);

        contracts.push(DailyChallengeContract {
            contract_id,
            seed_label: format!("{week_label}:ch{chapter:02}"),
            seed_u64: seed_base ^ (chapter as u64 * 997),
            base_level_id: stage.level.id.clone(),
            chapter,
            modifier,
            target_par_shots: stage.level.difficulty.par_shots,
            target_par_ticks: stage.level.difficulty.par_ticks,
            contract_sha256: h.finish_hex(),
        });
    }
    contracts
}

/// Executes and scores `contract` under modified challenge physics & strict optics settings.
pub fn execute_challenge_contract(
    catalog: &CampaignCatalog,
    contract: &DailyChallengeContract,
) -> Result<ChallengeExecutionSummary, String> {
    let stage = catalog
        .find(&contract.base_level_id)
        .ok_or_else(|| format!("unknown base level '{}'", contract.base_level_id))?;

    let (level, cfg, settings) = apply_challenge_modifier(
        &stage.level,
        &PulsePhysicsConfig::default(),
        &ScopeSettings::default(),
        contract.modifier,
    );

    let inputs = synthesize_reference_inputs(&level, &stage.plan, &cfg, &settings);
    let mut world = SimulationWorld::new(level, cfg, settings)
        .map_err(|e| format!("{}: init err: {e}", contract.contract_id))?;
    for f in &inputs {
        world.step_tick(f);
    }

    let state_hash = world.state_hash();
    let score = compute_level_score(&world, 0, state_hash.clone());
    let medal = evaluate_medal_rank(&score, contract.target_par_shots, contract.target_par_ticks);

    Ok(ChallengeExecutionSummary {
        contract_id: contract.contract_id.clone(),
        completed: world.completed,
        medal,
        shots_fired: world.shots_fired,
        completion_ticks: world.completion_tick.unwrap_or(world.tick),
        total_score: score.total_score,
        state_sha256: state_hash,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weekly_gauntlet_contracts_execute_and_verify_cleanly() {
        let catalog = CampaignCatalog::load_default();
        let daily_a = generate_seeded_challenge(&catalog, "2026-12-21").expect("daily a");
        let daily_b = generate_seeded_challenge(&catalog, "2026-12-21").expect("daily b");
        assert_eq!(daily_a.contract_sha256, daily_b.contract_sha256);

        let gauntlet = build_weekly_gauntlet(&catalog, "2026-W52");
        assert_eq!(gauntlet.len(), 6);
        for c in &gauntlet {
            let summary = execute_challenge_contract(&catalog, c).expect("executes challenge");
            assert!(
                summary.completed,
                "challenge contract {} failed completion",
                c.contract_id
            );
            assert_ne!(summary.medal, MedalRank::None);
        }
    }
}
