//! Deterministic replay recording, independent trace verification, rewind snapshots,
//! per-pulse trajectory overlays, and one-tick mistimed variant comparison.

pub mod bundle;
pub mod compact;
pub mod diff;
pub mod forensics;
pub mod metrics_export;
pub mod overlay;
pub mod rewind;
pub mod timeline_merge;
pub mod variant;

pub use bundle::{
    REPLAY_SCHEMA_VERSION, ReplayBundle, ReplayVerificationReport, ReplayVerifyError,
    hash_inputs, hash_level, record_replay_bundle, verify_replay_bundle,
};
pub use compact::{CompactInputRun, CompactInputStream, compress_inputs, decompress_inputs};
pub use diff::{ReplayDiffReport, ReplayDivergencePoint, diff_replays};
pub use forensics::{
    PulseForensicRecord, ReplayForensicReport, audit_replay_forensics, render_trajectory_svg,
};
pub use metrics_export::{
    PulseKinematicsSample, ReplayKinematicsSummary, export_replay_kinematics_csv,
    extract_replay_kinematics,
};
pub use overlay::{PulseOverlayFrame, extract_pulse_overlays};
pub use rewind::{ReplayPlayer, ReplaySnapshot};
pub use timeline_merge::{
    GhostFrameComparison, GhostTraceOverlayReport, build_ghost_comparison_overlay,
    compute_theoretical_sprint_floor_ticks,
};
pub use variant::{MistimedComparison, build_one_tick_mistimed_variant, compare_exact_and_mistimed};

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;
    use pr_pulse::{PulsePhysicsConfig, ScopeSettings};

    #[test]
    fn replay_verifies_rewind_and_finale_one_tick_mistimed_variant() {
        let catalog = CampaignCatalog::load_default();
        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        let stage = catalog.find("ch06_06").unwrap();
        let inputs = catalog
            .synthesize_reference_trace("ch06_06", &cfg, &settings)
            .unwrap();
        let exact = record_replay_bundle(stage.level.clone(), cfg.clone(), settings.clone(), inputs).unwrap();
        let report = verify_replay_bundle(&exact).unwrap();
        assert!(report.verified && report.completed);

        // Rewind verification.
        let mut player = ReplayPlayer::new(exact.clone(), 20).unwrap();
        let total = player.total_ticks();
        player.seek_to_tick(total);
        let hash_end = player.current.state_hash();
        player.seek_to_tick(total / 2);
        let hash_mid_a = player.current.state_hash();
        player.seek_to_tick(total);
        assert_eq!(player.current.state_hash(), hash_end);
        player.seek_to_tick(total / 2);
        assert_eq!(player.current.state_hash(), hash_mid_a);

        // Shot #2 (0-based index 2) is `ch06_06_gate`! Shift by +1 tick to test 1-tick edge sensitivity.
        let (mistimed, exact_tick, mistimed_tick) =
            build_one_tick_mistimed_variant(&exact, 2, 1).unwrap();
        let cmp = compare_exact_and_mistimed(&exact, &mistimed, 2, exact_tick, mistimed_tick);
        assert!(
            cmp.valid_distinct_outcomes,
            "expected 1-tick shift on ch06_06 gate to fail cleanly: {:?}",
            cmp
        );
        verify_replay_bundle(&mistimed).unwrap();

        let diff = diff_replays(&exact, &mistimed).unwrap();
        assert!(diff.first_divergence.is_some());
        let compacted = compress_inputs(&exact.inputs);
        assert!(compacted.runs.len() < exact.inputs.len());
        let restored = decompress_inputs(&compacted).unwrap();
        assert_eq!(restored.len(), exact.inputs.len());

        let forensic = audit_replay_forensics(&exact);
        assert!(forensic.all_physically_plausible);
        let svg = render_trajectory_svg(&exact, 640, 480);
        assert!(svg.contains("<polyline"));
    }
}
