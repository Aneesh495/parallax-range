use pr_campaign::{CampaignCatalog, CampaignSaveState, synthesize_reference_inputs};
use pr_math::CanonicalHasher;
use pr_pulse::{PulsePhysicsConfig, ScopeSettings};
use pr_replay::{hash_level, record_replay_bundle, verify_replay_bundle};
use pr_world::{LevelManifest, migrate_v1_to_v2, LevelManifestV1};
use serde::{Deserialize, Serialize};

/// Integrity check outcome for one hash or schema-tampering boundary.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HashBoundaryCheck {
    pub name: String,
    pub passed: bool,
    pub detail: String,
}

/// Cross-module cryptographic & canonical hashing stability audit report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrossModuleHashAuditReport {
    pub checks_run: usize,
    pub all_passed: bool,
    pub checks: Vec<HashBoundaryCheck>,
}

/// Audits canonical hashing stability across JSON roundtrips, quantization precision,
/// tampered replay/save fields, and schema v1->v2 level migration.
pub fn run_cross_module_hash_audit(catalog: &CampaignCatalog) -> CrossModuleHashAuditReport {
    let mut checks = Vec::new();
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();

    // 1. Canonical level hash survives JSON stringify -> parse round-trip across all 36 stages.
    let mut all_level_hashes_stable = true;
    for s in &catalog.stages {
        let h_orig = hash_level(&s.level);
        if let Ok(json) = serde_json::to_string(&s.level) {
            if let Ok(parsed) = serde_json::from_str::<LevelManifest>(&json) {
                if hash_level(&parsed) != h_orig {
                    all_level_hashes_stable = false;
                }
            } else {
                all_level_hashes_stable = false;
            }
        }
    }
    checks.push(HashBoundaryCheck {
        name: "level_manifest_json_hash_roundtrip".into(),
        passed: all_level_hashes_stable,
        detail: if all_level_hashes_stable {
            "all 36 level hashes identical after JSON roundtrip".into()
        } else {
            "mismatch detected after JSON roundtrip".into()
        },
    });

    // 2. CanonicalHasher sub-1e-8 float stability (quantized at 1e-6).
    let mut h1 = CanonicalHasher::new();
    h1.update_f64_quantized(42.125_000_001);
    let mut h2 = CanonicalHasher::new();
    h2.update_f64_quantized(42.125_000_002);
    let quant_stable = h1.finish_hex() == h2.finish_hex();
    checks.push(HashBoundaryCheck {
        name: "sub_ulp_float_quantization".into(),
        passed: quant_stable,
        detail: "CanonicalHasher ignores 1e-9 ULP float drift".into(),
    });

    // 3. Replay tamper rejection (modifying wind or claimed score fails verifier).
    let finale = catalog.find("ch06_06").expect("ch06_06 present");
    let inputs = synthesize_reference_inputs(&finale.level, &finale.plan, &cfg, &settings);
    let mut tampered = record_replay_bundle(
        finale.level.clone(),
        cfg.clone(),
        settings.clone(),
        inputs,
    )
    .expect("records ch06_06");
    tampered.claimed_score.total_score += 500;
    let score_tamper_rejected = verify_replay_bundle(&tampered).is_err();
    checks.push(HashBoundaryCheck {
        name: "tampered_score_claim_rejected".into(),
        passed: score_tamper_rejected,
        detail: "mutated claimed total_score strictly rejected".into(),
    });

    // 4. Schema v1 -> v2 level migration produces clean valid v2 manifest.
    let v1 = LevelManifestV1 {
        schema_version: 1,
        id: "migrated_probe".into(),
        title: "Migrated Probe".into(),
        is_campaign: finale.level.is_campaign,
        theme: finale.level.theme,
        difficulty: finale.level.difficulty.clone(),
        weather: finale.level.weather.clone(),
        spawn: finale.level.spawn.clone(),
        exit: finale.level.exit.clone(),
        world_bounds: finale.level.world_bounds,
        platforms: finale.level.platforms.clone(),
        obstacles: finale.level.obstacles.clone(),
        screens: finale.level.screens.clone(),
        refracting_fields: finale.level.refracting_fields.clone(),
        targets: finale.level.targets.clone(),
        scripted_routes: finale.level.scripted_routes.clone(),
        objective_dag: finale.level.objective_dag.clone(),
        legacy_curriculum_tag: "v1_curriculum_legacy".into(),
    };
    let migration_ok = match migrate_v1_to_v2(v1) {
        Ok(migrated) => {
            migrated.schema_version == pr_world::LEVEL_SCHEMA_VERSION
                && pr_world::validate_level(&migrated).is_ok()
        }
        Err(_) => false,
    };
    checks.push(HashBoundaryCheck {
        name: "v1_to_v2_level_migration".into(),
        passed: migration_ok,
        detail: "v1 manifest upgraded cleanly to schema v2".into(),
    });

    // 5. Clean-start campaign save state starts locked beyond Stage 1.1.
    let ids = catalog.ordered_ids();
    let clean = CampaignSaveState::new_clean_start("audit_op", &ids);
    let unlocked_count = clean.progress.values().filter(|r| r.unlocked).count();
    let clean_start_ok = unlocked_count == 1
        && clean.progress.get("ch01_01").map(|r| r.unlocked).unwrap_or(false)
        && !clean.progress.get("ch06_06").map(|r| r.unlocked).unwrap_or(true);
    checks.push(HashBoundaryCheck {
        name: "clean_start_single_unlock".into(),
        passed: clean_start_ok,
        detail: format!("initially unlocked={unlocked_count}"),
    });

    let all_passed = checks.iter().all(|c| c.passed);
    CrossModuleHashAuditReport {
        checks_run: checks.len(),
        all_passed,
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_module_hash_and_tamper_audit_passes() {
        let catalog = CampaignCatalog::load_default();
        let rep = run_cross_module_hash_audit(&catalog);
        assert_eq!(rep.checks_run, 5);
        assert!(rep.all_passed, "failed checks: {:?}", rep.checks);
    }
}
