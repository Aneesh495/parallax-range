use crate::compat::{
    CompatSuiteReport, NegativeControlSuiteReport, run_compatibility_suite, run_negative_controls,
};
use crate::oracle::{OraclePropertyReport, run_oracle_property_suite};
use pr_blindplay::{
    AccessibilityAssistReport, BlindPlaySuiteReport, run_accessibility_validation,
    run_blind_play_suite,
};
use pr_campaign::{
    CampaignCatalog, CampaignSaveState, PracticeKind, generate_practice_lane,
    synthesize_reference_inputs,
};
use pr_editor::{
    CampaignCoverageReport, LayoutAuditReport, audit_campaign_coverage, audit_layout_uniqueness,
};
use pr_gltf::{GltfExportStats, export_level_glb, validate_glb_bytes};
use pr_math::CanonicalHasher;
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use pr_render::{RenderBenchmarkReport, render_world_frame, run_skyline_render_benchmark};
use pr_replay::{
    MistimedComparison, ReplayBundle, build_one_tick_mistimed_variant, compare_exact_and_mistimed,
    record_replay_bundle, verify_replay_bundle,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateStatus {
    pub gate_id: String,
    pub passed: bool,
    pub summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptanceSummary {
    pub schema_version: u32,
    pub campaign_levels_verified: usize,
    pub practice_lanes_verified: usize,
    pub clean_start_credits_unlocked: bool,
    pub gltf_exports_validated: usize,
    pub captures_rendered: usize,
    pub layout_audit: LayoutAuditReport,
    pub coverage_audit: CampaignCoverageReport,
    pub oracle_report: OraclePropertyReport,
    pub blind_play_report: BlindPlaySuiteReport,
    pub accessibility_reports: Vec<AccessibilityAssistReport>,
    pub compat_report: CompatSuiteReport,
    pub negative_controls: NegativeControlSuiteReport,
    pub render_benchmark: RenderBenchmarkReport,
    pub finale_demonstration: MistimedComparison,
    pub gates: Vec<GateStatus>,
    pub file_sha256_manifest: BTreeMap<String, String>,
    pub all_gates_passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationSummary {
    pub bundle_dir: String,
    pub manifest_hashes_ok: bool,
    pub replays_reverified: usize,
    pub finale_exact_and_mistimed_ok: bool,
    pub negative_controls_ok: bool,
    pub all_verified: bool,
    pub errors: Vec<String>,
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut h = CanonicalHasher::new();
    h.update_bytes(&bytes);
    Ok(h.finish_hex())
}

/// Runs the complete G01-G06 acceptance campaign and writes evidence artifacts to `out_dir`.
pub fn run_acceptance_campaign(out_dir: &Path) -> Result<AcceptanceSummary, String> {
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let replays_dir = out_dir.join("replays");
    let gltf_dir = out_dir.join("gltf");
    let captures_dir = out_dir.join("captures");
    fs::create_dir_all(&replays_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&gltf_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&captures_dir).map_err(|e| e.to_string())?;

    let catalog = CampaignCatalog::load_default();
    let ordered_ids = catalog.ordered_ids();
    let layout_audit = audit_layout_uniqueness(&catalog);
    let coverage_audit = audit_campaign_coverage(&catalog);

    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();
    let mut clean_save = CampaignSaveState::new_clean_start("acceptance_clean_start", &ordered_ids);
    let mut journal = catalog.build_initial_journal();

    let mut gltf_count = 0usize;
    let mut capture_count = 0usize;
    let mut gltf_stats_list: Vec<GltfExportStats> = Vec::new();
    let mut finale_exact_bundle: Option<ReplayBundle> = None;
    let mut first_bundle: Option<ReplayBundle> = None;

    for (idx, stage) in catalog.stages.iter().enumerate() {
        // Require sequential unlock in clean-start simulation (G02).
        let is_unlocked = clean_save
            .progress
            .get(&stage.level.id)
            .map(|p| p.unlocked)
            .unwrap_or(false);
        if !is_unlocked {
            return Err(format!(
                "clean-start sequence violation: '{}' not unlocked at index {}",
                stage.level.id, idx
            ));
        }

        let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
        let bundle = record_replay_bundle(
            stage.level.clone(),
            cfg.clone(),
            settings.clone(),
            inputs,
        )
        .map_err(|e| format!("replay record {} failed: {e}", stage.level.id))?;
        let rep = verify_replay_bundle(&bundle)
            .map_err(|e| format!("replay verify {} failed: {e}", stage.level.id))?;
        if !rep.completed {
            return Err(format!("level '{}' did not complete in clean-start run", stage.level.id));
        }

        clean_save.record_level_result(
            &ordered_ids,
            &stage.level.id,
            true,
            bundle.claimed_score.tie_key.clone(),
        );
        if let Some(j) = journal.entries.iter_mut().find(|e| e.level_id == stage.level.id) {
            j.best_score = Some(bundle.claimed_score.clone());
        }

        let replay_path = replays_dir.join(format!("{}.replay.json", stage.level.id));
        fs::write(
            &replay_path,
            serde_json::to_vec_pretty(&bundle).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;

        // Export & validate Khronos glTF 2.0 binary (.glb) for every authored level.
        let (glb, stats) = export_level_glb(&stage.level);
        validate_glb_bytes(&glb).map_err(|e| format!("glb validate {}: {e}", stage.level.id))?;
        fs::write(gltf_dir.join(format!("{}.glb", stage.level.id)), &glb)
            .map_err(|e| e.to_string())?;
        gltf_stats_list.push(stats);
        gltf_count += 1;

        // Render chapter hero captures (and all ch06 finale levels) natively.
        if stage.level.difficulty.index_in_chapter == 1 || stage.level.id == "ch06_06" {
            let mut world =
                SimulationWorld::new(stage.level.clone(), cfg.clone(), settings.clone())
                    .map_err(|e| e.to_string())?;
            for f in &bundle.inputs {
                world.step_tick(f);
            }
            let (fb, _) = render_world_frame(&world, 640, 360).map_err(|e| e.to_string())?;
            fb.write_png(&captures_dir.join(format!("{}.png", stage.level.id)))
                .map_err(|e| e.to_string())?;
            capture_count += 1;
        }

        if idx == 0 {
            first_bundle = Some(bundle.clone());
        }
        if stage.level.id == "ch06_06" {
            finale_exact_bundle = Some(bundle);
        }
    }

    // Verify procedural practice lanes (excluded from campaign count).
    let mut practice_verified = 0usize;
    for kind in [
        PracticeKind::WindDriftLane,
        PracticeKind::MovingDroneLane,
        PracticeKind::ReflectorBounceLane,
        PracticeKind::DelayedResonatorLane,
    ] {
        let pstage = generate_practice_lane(20261221, kind);
        let inputs = synthesize_reference_inputs(&pstage.level, &pstage.plan, &cfg, &settings);
        let pbundle = record_replay_bundle(pstage.level, cfg.clone(), settings.clone(), inputs)
            .map_err(|e| e.to_string())?;
        let prep = verify_replay_bundle(&pbundle).map_err(|e| e.to_string())?;
        if prep.completed {
            practice_verified += 1;
        }
    }

    // Finale portfolio demonstration: exact vs 1-tick mistimed variant.
    let finale_exact = finale_exact_bundle.ok_or("missing ch06_06 bundle")?;
    let (finale_mistimed, exact_tick, mistimed_tick) =
        build_one_tick_mistimed_variant(&finale_exact, 2, 1).map_err(|e| e.to_string())?;
    verify_replay_bundle(&finale_mistimed).map_err(|e| e.to_string())?;
    let finale_demonstration =
        compare_exact_and_mistimed(&finale_exact, &finale_mistimed, 2, exact_tick, mistimed_tick);
    fs::write(
        replays_dir.join("ch06_06_mistimed_1tick.replay.json"),
        serde_json::to_vec_pretty(&finale_mistimed).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // G03: Independent RK4 segment oracle.
    let oracle_report = run_oracle_property_suite(&catalog);

    // G04: Blind-play variants & accessibility assists.
    let blind_play_report = run_blind_play_suite(&catalog, 3, Some(12));
    let accessibility_reports = run_accessibility_validation(&catalog);

    // G05: Compatibility & semantic negative controls.
    let compat_report = run_compatibility_suite(&catalog);
    let nc_base = first_bundle.ok_or("missing ch01_01 bundle")?;
    let negative_controls = run_negative_controls(&nc_base);

    // G06: Dense skyline hardware-preset render benchmark.
    let render_benchmark = run_skyline_render_benchmark(&finale_exact.level, 4)
        .map_err(|e| e.to_string())?;

    // Persist play journal & clean-start save.
    fs::write(out_dir.join("play_journal.md"), journal.to_markdown()).map_err(|e| e.to_string())?;
    fs::write(
        out_dir.join("clean_start_save.json"),
        serde_json::to_vec_pretty(&clean_save).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    let gates = vec![
        GateStatus {
            gate_id: "G01".into(),
            passed: catalog.stages.len() == 36
                && layout_audit.all_unique
                && gltf_count == 36
                && capture_count >= 6,
            summary: format!(
                "36 authored levels, {} GLBs validated, {} native PNG captures",
                gltf_count, capture_count
            ),
        },
        GateStatus {
            gate_id: "G02".into(),
            passed: clean_save.credits_unlocked && clean_save.verify_integrity().is_ok(),
            summary: "clean-start to credits completed sequentially with zero shortcut unlocks".into(),
        },
        GateStatus {
            gate_id: "G03".into(),
            passed: oracle_report.all_passed,
            summary: format!(
                "{} oracle cases passed (max endpoint diff {:.4} U)",
                oracle_report.cases_checked, oracle_report.max_endpoint_error_u
            ),
        },
        GateStatus {
            gate_id: "G04".into(),
            passed: blind_play_report.total_completions > 0
                && accessibility_reports
                    .iter()
                    .all(|a| a.aim_assist_penalty_recorded && a.extended_window_assist_recorded),
            summary: format!(
                "{}/{} blind-play completions; {} accessibility assist audits passed",
                blind_play_report.total_completions,
                blind_play_report.total_trials,
                accessibility_reports.len()
            ),
        },
        GateStatus {
            gate_id: "G05".into(),
            passed: compat_report.all_passed && negative_controls.all_rejected,
            summary: format!(
                "compat={}, negative controls rejected {}/{}",
                compat_report.all_passed,
                negative_controls.controls.iter().filter(|c| c.rejected_as_expected).count(),
                negative_controls.total_controls
            ),
        },
        GateStatus {
            gate_id: "G06".into(),
            passed: render_benchmark.presets.len() == 4 && finale_demonstration.valid_distinct_outcomes,
            summary: format!(
                "{} render presets measured; Finale exact vs +1T mistimed distinct={}",
                render_benchmark.presets.len(),
                finale_demonstration.valid_distinct_outcomes
            ),
        },
    ];
    let all_gates_passed = gates.iter().all(|g| g.passed);

    // Build SHA-256 manifest of all generated replay, GLB, and capture files.
    let mut file_sha256_manifest = BTreeMap::new();
    for dir_name in ["replays", "gltf", "captures"] {
        let dir = out_dir.join(dir_name);
        if let Ok(entries) = fs::read_dir(&dir) {
            for ent in entries.flatten() {
                let p = ent.path();
                if p.is_file() {
                    let rel = format!(
                        "{dir_name}/{}",
                        p.file_name().unwrap().to_string_lossy()
                    );
                    file_sha256_manifest.insert(rel, sha256_file(&p)?);
                }
            }
        }
    }

    let summary = AcceptanceSummary {
        schema_version: 1,
        campaign_levels_verified: catalog.stages.len(),
        practice_lanes_verified: practice_verified,
        clean_start_credits_unlocked: clean_save.credits_unlocked,
        gltf_exports_validated: gltf_count,
        captures_rendered: capture_count,
        layout_audit,
        coverage_audit,
        oracle_report,
        blind_play_report,
        accessibility_reports,
        compat_report,
        negative_controls,
        render_benchmark,
        finale_demonstration,
        gates,
        file_sha256_manifest,
        all_gates_passed,
    };

    fs::write(
        out_dir.join("acceptance_manifest.json"),
        serde_json::to_vec_pretty(&summary).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    Ok(summary)
}

/// Independently consumes captured evidence in `bundle_dir`, verifies SHA-256 file hashes,
/// re-executes all 36 campaign replays + Finale 1-tick mistimed pair, and runs negative controls.
pub fn verify_acceptance_bundle(
    bundle_dir: &Path,
    run_neg_controls: bool,
) -> Result<VerificationSummary, String> {
    let manifest_path = bundle_dir.join("acceptance_manifest.json");
    let raw = fs::read(&manifest_path)
        .map_err(|e| format!("missing acceptance manifest {}: {e}", manifest_path.display()))?;
    let summary: AcceptanceSummary =
        serde_json::from_slice(&raw).map_err(|e| format!("invalid manifest JSON: {e}"))?;

    let mut errors = Vec::new();
    let mut manifest_hashes_ok = true;
    for (rel, expected_hash) in &summary.file_sha256_manifest {
        let p = bundle_dir.join(rel);
        match sha256_file(&p) {
            Ok(actual) if &actual == expected_hash => {}
            Ok(actual) => {
                manifest_hashes_ok = false;
                errors.push(format!("hash mismatch on {rel}: expected {expected_hash}, got {actual}"));
            }
            Err(e) => {
                manifest_hashes_ok = false;
                errors.push(e);
            }
        }
    }

    let catalog = CampaignCatalog::load_default();
    let mut replays_reverified = 0usize;
    let mut first_bundle: Option<ReplayBundle> = None;

    for stage in &catalog.stages {
        let rp = bundle_dir
            .join("replays")
            .join(format!("{}.replay.json", stage.level.id));
        match fs::read(&rp) {
            Ok(bytes) => match serde_json::from_slice::<ReplayBundle>(&bytes) {
                Ok(bundle) => match verify_replay_bundle(&bundle) {
                    Ok(rep) if rep.completed => {
                        replays_reverified += 1;
                        if first_bundle.is_none() {
                            first_bundle = Some(bundle);
                        }
                    }
                    Ok(_) => errors.push(format!("replay {} did not complete", stage.level.id)),
                    Err(e) => errors.push(format!("replay {} failed verify: {e}", stage.level.id)),
                },
                Err(e) => errors.push(format!("parse replay {}: {e}", stage.level.id)),
            },
            Err(e) => errors.push(format!("missing replay {}: {e}", stage.level.id)),
        }
    }

    // Re-verify Finale exact vs 1-tick mistimed bundle independently.
    let mut finale_exact_and_mistimed_ok = false;
    let finale_exact_p = bundle_dir.join("replays/ch06_06.replay.json");
    let finale_mis_p = bundle_dir.join("replays/ch06_06_mistimed_1tick.replay.json");
    if let (Ok(eb), Ok(mb)) = (fs::read(&finale_exact_p), fs::read(&finale_mis_p)) {
        if let (Ok(exact), Ok(mis)) = (
            serde_json::from_slice::<ReplayBundle>(&eb),
            serde_json::from_slice::<ReplayBundle>(&mb),
        ) {
            if verify_replay_bundle(&exact).is_ok() && verify_replay_bundle(&mis).is_ok() {
                let cmp = compare_exact_and_mistimed(&exact, &mis, 2, 0, 1);
                finale_exact_and_mistimed_ok = cmp.valid_distinct_outcomes;
            }
        }
    }
    if !finale_exact_and_mistimed_ok {
        errors.push("Finale exact vs +1 tick mistimed verification failed".into());
    }

    let negative_controls_ok = if run_neg_controls {
        if let Some(base) = &first_bundle {
            let nc = run_negative_controls(base);
            if !nc.all_rejected {
                errors.push("one or more semantic negative controls were not rejected".into());
            }
            nc.all_rejected
        } else {
            false
        }
    } else {
        true
    };

    let all_verified = manifest_hashes_ok
        && replays_reverified == 36
        && finale_exact_and_mistimed_ok
        && negative_controls_ok
        && summary.all_gates_passed
        && errors.is_empty();

    Ok(VerificationSummary {
        bundle_dir: bundle_dir.display().to_string(),
        manifest_hashes_ok,
        replays_reverified,
        finale_exact_and_mistimed_ok,
        negative_controls_ok,
        all_verified,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceptance_and_independent_verifier_pass_all_gates() {
        let out = std::env::temp_dir().join("pr_acceptance_unit_test");
        let _ = fs::remove_dir_all(&out);
        let summary = run_acceptance_campaign(&out).expect("acceptance succeeds");
        assert!(summary.all_gates_passed, "gates: {:?}", summary.gates);
        assert_eq!(summary.campaign_levels_verified, 36);
        assert!(summary.finale_demonstration.valid_distinct_outcomes);

        let verify = verify_acceptance_bundle(&out, true).expect("verify succeeds");
        assert!(verify.all_verified, "errors: {:?}", verify.errors);

        let md = crate::evidence_report::format_acceptance_markdown(&summary);
        assert!(md.contains("G01") && md.contains("G06"));
        let fuzz = crate::fuzz_invariants::run_deterministic_fuzz_invariants(
            &CampaignCatalog::load_default().stages[0].level,
            200,
            2026,
        );
        assert!(fuzz.all_passed);
        let _ = fs::remove_dir_all(&out);
    }
}
