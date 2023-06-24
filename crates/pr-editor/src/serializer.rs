use pr_campaign::ReferenceSolutionPlan;
use pr_math::CanonicalHasher;
use pr_world::{LevelManifest, TargetClass, validate_level};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashSet};
use thiserror::Error;

/// Error raised when serializing, loading, or linting authored editor bundles.
#[derive(Debug, Error)]
pub enum EditorSerializeError {
    #[error("json serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("level schema version {0} is unsupported")]
    UnsupportedSchemaVersion(u32),
    #[error("level failed geometric validation: {0}")]
    InvalidGeometry(String),
}

/// Complete portable bundle pairing a `LevelManifest` with its `ReferenceSolutionPlan`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AuthoredStageBundle {
    pub schema_version: u32,
    pub canonical_hash_hex: String,
    pub level: LevelManifest,
    pub plan: ReferenceSolutionPlan,
}

/// Severity classification emitted by the static editor linter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LintSeverity {
    Error,
    Warning,
    Info,
}

/// Static lint diagnostic for level authors before play-in-place execution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorLintFinding {
    pub severity: LintSeverity,
    pub code: String,
    pub message: String,
    pub entity_id: Option<String>,
}

/// Field-level difference record produced when comparing two `LevelManifest` revisions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelRevisionDiff {
    pub level_id: String,
    pub hash_changed: bool,
    pub title_changed: bool,
    pub platforms_delta: isize,
    pub obstacles_delta: isize,
    pub targets_delta: isize,
    pub screens_delta: isize,
    pub fields_delta: isize,
    pub coverage_added: Vec<String>,
    pub coverage_removed: Vec<String>,
}

/// Computes a stable deterministic hash over canonical quantized fields of `level` and `plan`.
pub fn hash_authored_stage(level: &LevelManifest, plan: &ReferenceSolutionPlan) -> String {
    let mut h = CanonicalHasher::new();
    h.update_u32(level.schema_version);
    h.update_str(&level.id);
    h.update_str(&level.title);
    h.update_vec3(level.spawn.position);
    h.update_vec3(level.exit.center);
    h.update_vec3(level.weather.base_wind);
    h.update_u32(level.platforms.len() as u32);
    for p in &level.platforms {
        h.update_str(&p.id);
        h.update_vec3(p.bounds.min);
        h.update_vec3(p.bounds.max);
    }
    h.update_u32(level.obstacles.len() as u32);
    for o in &level.obstacles {
        h.update_str(&o.id);
        h.update_vec3(o.bounds.min);
        h.update_vec3(o.bounds.max);
    }
    h.update_u32(level.targets.len() as u32);
    for t in &level.targets {
        h.update_str(&t.id);
        h.update_vec3(t.base_position);
    }
    h.update_u32(plan.actions.len() as u32);
    h.update_str(&plan.field_note);
    h.finish_hex()
}

impl AuthoredStageBundle {
    pub fn seal(level: LevelManifest, plan: ReferenceSolutionPlan) -> Result<Self, EditorSerializeError> {
        validate_level(&level).map_err(|e| EditorSerializeError::InvalidGeometry(e.to_string()))?;
        let canonical_hash_hex = hash_authored_stage(&level, &plan);
        Ok(Self {
            schema_version: level.schema_version,
            canonical_hash_hex,
            level,
            plan,
        })
    }

    pub fn to_pretty_json(&self) -> Result<String, EditorSerializeError> {
        Ok(serde_json::to_string_pretty(self)?)
    }

    pub fn from_json(raw: &str) -> Result<Self, EditorSerializeError> {
        let bundle: Self = serde_json::from_str(raw)?;
        if bundle.schema_version != pr_world::LEVEL_SCHEMA_VERSION {
            return Err(EditorSerializeError::UnsupportedSchemaVersion(
                bundle.schema_version,
            ));
        }
        validate_level(&bundle.level)
            .map_err(|e| EditorSerializeError::InvalidGeometry(e.to_string()))?;
        Ok(bundle)
    }

    pub fn verify_canonical_hash(&self) -> bool {
        hash_authored_stage(&self.level, &self.plan) == self.canonical_hash_hex
    }
}

/// Runs fast static author-time checks for dangling switches, par caps, and DAG hygiene.
pub fn lint_level_manifest(level: &LevelManifest) -> Vec<EditorLintFinding> {
    let mut findings = Vec::new();
    let mut target_ids = HashSet::new();
    for t in &level.targets {
        if !target_ids.insert(t.id.as_str()) {
            findings.push(EditorLintFinding {
                severity: LintSeverity::Error,
                code: "E_DUP_TARGET".into(),
                message: format!("duplicate target id '{}'", t.id),
                entity_id: Some(t.id.clone()),
            });
        }
        if t.class == TargetClass::PowerSwitch
            && t.toggles_screen_ids.is_empty()
            && t.toggles_field_ids.is_empty()
            && t.starts_gate_id.is_none()
        {
            findings.push(EditorLintFinding {
                severity: LintSeverity::Warning,
                code: "W_NOOP_SWITCH".into(),
                message: format!(
                    "PowerSwitch '{}' has no screen toggles, field toggles, or gate trigger",
                    t.id
                ),
                entity_id: Some(t.id.clone()),
            });
        }
        if t.class == TargetClass::DelayedCausalTrigger && t.delayed_emitter.is_none() {
            findings.push(EditorLintFinding {
                severity: LintSeverity::Error,
                code: "E_MISSING_EMITTER".into(),
                message: format!(
                    "DelayedCausalTrigger '{}' missing delayed_emitter spec",
                    t.id
                ),
                entity_id: Some(t.id.clone()),
            });
        }
    }

    if let Some(cap) = level.difficulty.pulse_capacitor_limit {
        let required_non_delayed = level
            .targets
            .iter()
            .filter(|t| {
                !t.optional
                    && t.class != TargetClass::SurveyReflector
                    && t.min_bounces_required == 0
            })
            .count() as u32;
        if cap == 0 {
            findings.push(EditorLintFinding {
                severity: LintSeverity::Error,
                code: "E_ZERO_CAPACITOR".into(),
                message: "pulse_capacitor_limit cannot be 0".into(),
                entity_id: None,
            });
        } else if cap < level.difficulty.par_shots {
            findings.push(EditorLintFinding {
                severity: LintSeverity::Warning,
                code: "W_PAR_EXCEEDS_CAP".into(),
                message: format!(
                    "par_shots ({}) exceeds pulse_capacitor_limit ({}) while {} direct targets exist",
                    level.difficulty.par_shots, cap, required_non_delayed
                ),
                entity_id: None,
            });
        }
    }

    if level.coverage_labels.is_empty() {
        findings.push(EditorLintFinding {
            severity: LintSeverity::Warning,
            code: "W_NO_LABELS".into(),
            message: "level declares no CoverageLabel tags".into(),
            entity_id: None,
        });
    }

    if level.author_notes.trim().is_empty() {
        findings.push(EditorLintFinding {
            severity: LintSeverity::Info,
            code: "I_EMPTY_NOTES".into(),
            message: "author_notes is empty".into(),
            entity_id: None,
        });
    }

    findings
}

/// Computes a structural revision summary between `before` and `after`.
pub fn diff_level_revisions(before: &LevelManifest, after: &LevelManifest) -> LevelRevisionDiff {
    let before_cov: BTreeSet<String> = before
        .coverage_labels
        .iter()
        .map(|l| format!("{l:?}"))
        .collect();
    let after_cov: BTreeSet<String> = after
        .coverage_labels
        .iter()
        .map(|l| format!("{l:?}"))
        .collect();

    let empty_plan = ReferenceSolutionPlan {
        actions: vec![],
        field_note: String::new(),
    };
    let h0 = hash_authored_stage(before, &empty_plan);
    let h1 = hash_authored_stage(after, &empty_plan);

    LevelRevisionDiff {
        level_id: after.id.clone(),
        hash_changed: h0 != h1,
        title_changed: before.title != after.title,
        platforms_delta: after.platforms.len() as isize - before.platforms.len() as isize,
        obstacles_delta: after.obstacles.len() as isize - before.obstacles.len() as isize,
        targets_delta: after.targets.len() as isize - before.targets.len() as isize,
        screens_delta: after.screens.len() as isize - before.screens.len() as isize,
        fields_delta: after.refracting_fields.len() as isize - before.refracting_fields.len() as isize,
        coverage_added: after_cov.difference(&before_cov).cloned().collect(),
        coverage_removed: before_cov.difference(&after_cov).cloned().collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;

    #[test]
    fn authored_bundle_roundtrip_hash_and_lint_work() {
        let catalog = CampaignCatalog::load_default();
        let finale = catalog.find("ch06_06").expect("finale exists");
        let bundle = AuthoredStageBundle::seal(finale.level.clone(), finale.plan.clone())
            .expect("finale seals cleanly");
        assert!(bundle.verify_canonical_hash());

        let json = bundle.to_pretty_json().expect("serializes");
        let restored = AuthoredStageBundle::from_json(&json).expect("deserializes");
        assert!(restored.verify_canonical_hash());

        let mut modified = finale.level.clone();
        modified.title = "Zenith Overpass Revised".into();
        let diff = diff_level_revisions(&finale.level, &modified);
        assert!(diff.hash_changed);
        assert!(diff.title_changed);

        let lints = lint_level_manifest(&finale.level);
        assert!(
            !lints.iter().any(|f| f.severity == LintSeverity::Error),
            "finale should have zero lint errors: {:?}",
            lints
        );
    }
}
