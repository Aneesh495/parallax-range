use pr_campaign::{CampaignCatalog, synthesize_reference_inputs};
use pr_math::hash::TieBreakReason;
use pr_math::{ScoreTieKey, compare_score_tie_keys};
use pr_pulse::{PulsePhysicsConfig, ScopeSettings};
use pr_replay::{
    ReplayBundle, ReplayPlayer, audit_replay_forensics, compress_inputs, decompress_inputs,
    diff_replays, hash_inputs, record_replay_bundle, verify_replay_bundle,
};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Per-stage multi-invariant verification row covering JSON round-trip, RLE compaction,
/// rewind seeking determinism, and physical trace plausibility.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayInvarianceRow {
    pub level_id: String,
    pub total_ticks: u32,
    pub compaction_runs: usize,
    pub compression_ratio: f64,
    pub input_hash_preserved: bool,
    pub json_roundtrip_verified: bool,
    pub rewind_seek_hash_match: bool,
    pub forensics_clean: bool,
    pub diff_self_clean: bool,
}

/// Aggregated cross-campaign verification report across replay compaction, seeking, and forensics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayMatrixAuditReport {
    pub levels_checked: usize,
    pub all_invariants_passed: bool,
    pub mean_compression_ratio: f64,
    pub tie_break_ordering_valid: bool,
    pub rows: Vec<ReplayInvarianceRow>,
}

/// Verifies deterministic replay JSON roundtrip, RLE input compaction/decompression,
/// mid-trajectory rewind seek equality, self-diff zero divergence, and physical trace plausibility
/// across selected or all 36 campaign levels.
pub fn run_replay_invariance_matrix(
    catalog: &CampaignCatalog,
    limit: Option<usize>,
) -> Result<ReplayMatrixAuditReport, String> {
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();
    let stages = match limit {
        Some(n) => &catalog.stages[..n.min(catalog.stages.len())],
        None => &catalog.stages[..],
    };

    let mut rows = Vec::with_capacity(stages.len());
    let mut all_ok = true;
    let mut ratio_sum = 0.0_f64;

    for stage in stages {
        let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
        let bundle = record_replay_bundle(
            stage.level.clone(),
            cfg.clone(),
            settings.clone(),
            inputs.clone(),
        )
        .map_err(|e| format!("{}: record error: {e}", stage.level.id))?;

        // 1. Run-length compaction roundtrip preserves exact hashed input sequence.
        let compact = compress_inputs(&inputs);
        let restored = decompress_inputs(&compact)?;
        let input_hash_preserved = hash_inputs(&restored) == compact.original_inputs_sha256;
        let compression_ratio = if !compact.runs.is_empty() {
            inputs.len() as f64 / compact.runs.len() as f64
        } else {
            1.0
        };
        ratio_sum += compression_ratio;

        // 2. JSON roundtrip verification.
        let json = serde_json::to_vec(&bundle).map_err(|e| e.to_string())?;
        let parsed: ReplayBundle = serde_json::from_slice(&json).map_err(|e| e.to_string())?;
        let rep = verify_replay_bundle(&parsed)
            .map_err(|e| format!("{}: verify failed after json roundtrip: {e}", stage.level.id))?;
        let json_roundtrip_verified = rep.verified && rep.completed;

        // 3. Rewind forward -> end -> backward seek determinism check.
        let mut player = ReplayPlayer::new(parsed.clone(), 16).map_err(|e| e.to_string())?;
        let total = player.total_ticks();
        let mid = total / 2;
        player.seek_to_tick(mid);
        let h_mid_1 = player.current.state_hash();
        player.seek_to_tick(total);
        player.seek_to_tick(mid);
        let h_mid_2 = player.current.state_hash();
        let rewind_seek_hash_match = h_mid_1 == h_mid_2;

        // 4. Physical trace plausibility & zero self-diff.
        let forensics = audit_replay_forensics(&parsed);
        let forensics_clean = forensics.total_pulses > 0 && forensics.all_physically_plausible;
        let self_diff = diff_replays(&bundle, &parsed)?;
        let diff_self_clean =
            self_diff.final_completed_a == self_diff.final_completed_b
                && self_diff.first_divergence.is_none();

        if !input_hash_preserved
            || !json_roundtrip_verified
            || !rewind_seek_hash_match
            || !forensics_clean
            || !diff_self_clean
        {
            all_ok = false;
        }

        rows.push(ReplayInvarianceRow {
            level_id: stage.level.id.clone(),
            total_ticks: total,
            compaction_runs: compact.runs.len(),
            compression_ratio,
            input_hash_preserved,
            json_roundtrip_verified,
            rewind_seek_hash_match,
            forensics_clean,
            diff_self_clean,
        });
    }

    // Verify canonical ScoreTieKey precedence rules (total_score -> collectibles -> shots -> accuracy -> ticks -> restarts -> hash).
    let key_a = ScoreTieKey {
        total_score: 9800,
        optional_collectibles: 1,
        shots_fired: 2,
        accuracy_millipct: 100_000,
        elapsed_ticks: 210,
        restarts: 0,
        trace_sha256: "0001".into(),
    };
    let key_b = ScoreTieKey {
        total_score: 9800,
        optional_collectibles: 1,
        shots_fired: 3,
        accuracy_millipct: 100_000,
        elapsed_ticks: 190,
        restarts: 0,
        trace_sha256: "0002".into(),
    };
    let key_c = ScoreTieKey {
        total_score: 9800,
        optional_collectibles: 0,
        shots_fired: 2,
        accuracy_millipct: 100_000,
        elapsed_ticks: 210,
        restarts: 0,
        trace_sha256: "0003".into(),
    };
    let d1 = compare_score_tie_keys(&key_a, &key_b);
    let d2 = compare_score_tie_keys(&key_a, &key_c);
    let tie_break_ordering_valid = d1 == (Ordering::Greater, TieBreakReason::FewerShotsFired)
        && d2 == (Ordering::Greater, TieBreakReason::MoreCollectibles);

    if !tie_break_ordering_valid {
        all_ok = false;
    }

    Ok(ReplayMatrixAuditReport {
        levels_checked: rows.len(),
        all_invariants_passed: all_ok,
        mean_compression_ratio: if rows.is_empty() {
            1.0
        } else {
            ratio_sum / rows.len() as f64
        },
        tie_break_ordering_valid,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_invariance_matrix_passes_across_sampled_chapters() {
        let catalog = CampaignCatalog::load_default();
        let report = run_replay_invariance_matrix(&catalog, Some(8)).expect("matrix runs");
        assert_eq!(report.levels_checked, 8);
        assert!(report.all_invariants_passed);
        assert!(report.mean_compression_ratio >= 1.5);
        assert!(report.tie_break_ordering_valid);
    }
}
