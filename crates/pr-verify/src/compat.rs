use pr_campaign::{
    CampaignCatalog, CampaignSaveState, CampaignSaveStateV1, compute_level_score,
    load_or_recover_save, migrate_save_v1_to_v2, save_state_atomic,
};
use pr_math::CanonicalHasher;
use pr_pulse::{PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use pr_replay::{
    ReplayBundle, ReplayPlayer, hash_inputs, hash_level, record_replay_bundle, verify_replay_bundle,
};
use pr_world::{LevelManifestV1, migrate_v1_to_v2, validate_level};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlOutcome {
    pub control_id: String,
    pub description: String,
    pub hashes_recomputed: bool,
    pub rejected_as_expected: bool,
    pub rejection_reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegativeControlSuiteReport {
    pub total_controls: usize,
    pub all_rejected: bool,
    pub controls: Vec<NegativeControlOutcome>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompatSuiteReport {
    pub save_interruption_recovered: bool,
    pub failed_mission_isolated: bool,
    pub replay_rewind_deterministic: bool,
    pub curriculum_level_migrated: bool,
    pub curriculum_save_migrated: bool,
    pub all_passed: bool,
}

fn recompute_bundle_seal_for_neg_control(bundle: &mut ReplayBundle) {
    bundle.level_sha256 = hash_level(&bundle.level);
    bundle.inputs_sha256 = hash_inputs(&bundle.inputs);
    let mut h = CanonicalHasher::new();
    h.update_u32(bundle.schema_version);
    h.update_str(&bundle.level_sha256);
    h.update_str(&bundle.inputs_sha256);
    h.update_str(&bundle.final_state_sha256);
    h.update_bool(bundle.claimed_completed);
    h.update_u64(bundle.claimed_score.total_score);
    bundle.bundle_sha256 = h.finish_hex();
}

/// Runs 5 semantic negative controls that mutate meaningful evidence AND recompute ordinary hashes,
/// verifying that `verify_replay_bundle` / `verify_integrity` rejects every one (G05).
pub fn run_negative_controls(reference_bundle: &ReplayBundle) -> NegativeControlSuiteReport {
    let mut controls = Vec::new();

    // NC-01: Clipped level geometry with recomputed hashes.
    let mut nc1 = reference_bundle.clone();
    if let Some(obs) = nc1.level.obstacles.first() {
        let obs_center = obs.bounds.center();
        if let Some(tgt) = nc1.level.targets.first_mut() {
            tgt.base_position = obs_center;
        }
    }
    recompute_bundle_seal_for_neg_control(&mut nc1);
    let r1 = verify_replay_bundle(&nc1);
    controls.push(NegativeControlOutcome {
        control_id: "NC-01_clipped_level".into(),
        description: "Embed target inside solid obstacle and recompute level + bundle hashes".into(),
        hashes_recomputed: true,
        rejected_as_expected: r1.is_err(),
        rejection_reason: r1.err().map(|e| e.to_string()).unwrap_or_else(|| "UNEXPECTED PASS".into()),
    });

    // NC-02: Invalid / forged target activation claim with recomputed seal.
    let mut nc2 = reference_bundle.clone();
    nc2.claimed_activated_targets.push("forged_phantom_target".into());
    recompute_bundle_seal_for_neg_control(&mut nc2);
    let r2 = verify_replay_bundle(&nc2);
    controls.push(NegativeControlOutcome {
        control_id: "NC-02_invalid_target_event".into(),
        description: "Inject phantom target activation into claimed targets and recompute seal".into(),
        hashes_recomputed: true,
        rejected_as_expected: r2.is_err(),
        rejection_reason: r2.err().map(|e| e.to_string()).unwrap_or_else(|| "UNEXPECTED PASS".into()),
    });

    // NC-03: Spliced replay input stream with recomputed input hash & bundle seal.
    let mut nc3 = reference_bundle.clone();
    if let Some(first_fire) = nc3.inputs.iter_mut().find(|f| f.fire_pulse) {
        first_fire.absolute_yaw = first_fire.absolute_yaw.map(|y| y + 0.42);
    }
    recompute_bundle_seal_for_neg_control(&mut nc3);
    let r3 = verify_replay_bundle(&nc3);
    controls.push(NegativeControlOutcome {
        control_id: "NC-03_spliced_replay".into(),
        description: "Splice shot aim yaw in replay inputs and recompute input + bundle hashes".into(),
        hashes_recomputed: true,
        rejected_as_expected: r3.is_err(),
        rejection_reason: r3.err().map(|e| e.to_string()).unwrap_or_else(|| "UNEXPECTED PASS".into()),
    });

    // NC-04: Inflated score claim with recomputed bundle seal.
    let mut nc4 = reference_bundle.clone();
    nc4.claimed_score.total_score += 9_999;
    recompute_bundle_seal_for_neg_control(&mut nc4);
    let r4 = verify_replay_bundle(&nc4);
    controls.push(NegativeControlOutcome {
        control_id: "NC-04_tampered_score".into(),
        description: "Inflate total_score claim and recompute bundle seal".into(),
        hashes_recomputed: true,
        rejected_as_expected: r4.is_err(),
        rejection_reason: r4.err().map(|e| e.to_string()).unwrap_or_else(|| "UNEXPECTED PASS".into()),
    });

    // NC-05: Tampered save progression attempting shortcut unlock without integrity match.
    let catalog = CampaignCatalog::load_default();
    let mut save = CampaignSaveState::new_clean_start("nc_pilot", &catalog.ordered_ids());
    if let Some(rec) = save.progress.get_mut("ch06_06") {
        rec.unlocked = true;
        rec.completed = true;
    }
    let r5 = save.verify_integrity();
    controls.push(NegativeControlOutcome {
        control_id: "NC-05_shortcut_unlock_save".into(),
        description: "Forge ch06_06 unlock without matching state integrity checksum".into(),
        hashes_recomputed: false,
        rejected_as_expected: r5.is_err(),
        rejection_reason: r5.err().map(|e| e.to_string()).unwrap_or_else(|| "UNEXPECTED PASS".into()),
    });

    let all_rejected = controls.iter().all(|c| c.rejected_as_expected);
    NegativeControlSuiteReport {
        total_controls: controls.len(),
        all_rejected,
        controls,
    }
}

/// Verifies save interruption recovery, failed mission isolation, replay rewind consistency,
/// and v1 -> v2 curriculum migrations (G05).
pub fn run_compatibility_suite(catalog: &CampaignCatalog) -> CompatSuiteReport {
    let ids = catalog.ordered_ids();
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();

    // 1. Save interruption recovery.
    let tmp = std::env::temp_dir().join("pr_verify_compat_tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    let _ = std::fs::create_dir_all(&tmp);
    let save_path = tmp.join("save.json");
    let mut save = CampaignSaveState::new_clean_start("compat_pilot", &ids);
    save_state_atomic(&save_path, &mut save).unwrap();
    save_state_atomic(&save_path, &mut save).unwrap();
    let _ = std::fs::write(&save_path, b"{\"schema_version\":2,\"broken");
    let save_interruption_recovered = matches!(load_or_recover_save(&save_path), Ok((_, true)));

    // 2. Failed mission isolation: running an unsuccessful attempt must not unlock ch01_02.
    let mut fail_world =
        SimulationWorld::new(catalog.stages[0].level.clone(), cfg.clone(), settings.clone()).unwrap();
    for t in 0..30 {
        fail_world.step_tick(&PlayerInputFrame {
            tick: t,
            move_forward: -1.0,
            ..Default::default()
        });
    }
    let fail_score = compute_level_score(&fail_world, 0, fail_world.state_hash());
    save.record_level_result(&ids, "ch01_01", fail_world.completed, fail_score.tie_key);
    let failed_mission_isolated = !fail_world.completed && !save.progress["ch01_02"].unlocked;

    // 3. Replay rewind consistency.
    let inputs = catalog
        .synthesize_reference_trace("ch01_04", &cfg, &settings)
        .unwrap();
    let bundle = record_replay_bundle(
        catalog.find("ch01_04").unwrap().level.clone(),
        cfg.clone(),
        settings.clone(),
        inputs,
    )
    .unwrap();
    let mut player = ReplayPlayer::new(bundle, 15).unwrap();
    let total = player.total_ticks();
    player.seek_to_tick(total);
    let h_end = player.current.state_hash();
    player.seek_to_tick(total / 3);
    let h_mid = player.current.state_hash();
    player.seek_to_tick(total);
    let h_end2 = player.current.state_hash();
    player.seek_to_tick(total / 3);
    let replay_rewind_deterministic = h_end == h_end2 && player.current.state_hash() == h_mid;

    // 4. Curriculum level v1 -> v2 migration.
    let base = &catalog.stages[0].level;
    let v1_lvl = LevelManifestV1 {
        schema_version: 1,
        id: "legacy_ch01_01".into(),
        title: base.title.clone(),
        is_campaign: true,
        theme: base.theme,
        difficulty: base.difficulty.clone(),
        weather: base.weather.clone(),
        spawn: base.spawn.clone(),
        exit: base.exit.clone(),
        world_bounds: base.world_bounds,
        platforms: base.platforms.clone(),
        obstacles: base.obstacles.clone(),
        screens: base.screens.clone(),
        refracting_fields: base.refracting_fields.clone(),
        targets: base.targets.clone(),
        scripted_routes: base.scripted_routes.clone(),
        objective_dag: base.objective_dag.clone(),
        legacy_curriculum_tag: "v1-foundation".into(),
    };
    let migrated_lvl = migrate_v1_to_v2(v1_lvl).unwrap();
    let curriculum_level_migrated = validate_level(&migrated_lvl).is_ok();

    // 5. Curriculum save v1 -> v2 migration.
    let mut best_scores = BTreeMap::new();
    best_scores.insert("ch01_01".into(), 1850);
    let v1_save = CampaignSaveStateV1 {
        schema_version: 1,
        profile_id: "legacy_pilot".into(),
        completed_ids: vec!["ch01_01".into()],
        best_scores,
    };
    let migrated_save = migrate_save_v1_to_v2(v1_save, &ids).unwrap();
    let curriculum_save_migrated = migrated_save.verify_integrity().is_ok()
        && migrated_save.progress["ch01_01"].completed
        && migrated_save.progress["ch01_02"].unlocked;

    let _ = std::fs::remove_dir_all(&tmp);

    let all_passed = save_interruption_recovered
        && failed_mission_isolated
        && replay_rewind_deterministic
        && curriculum_level_migrated
        && curriculum_save_migrated;

    CompatSuiteReport {
        save_interruption_recovered,
        failed_mission_isolated,
        replay_rewind_deterministic,
        curriculum_level_migrated,
        curriculum_save_migrated,
        all_passed,
    }
}
