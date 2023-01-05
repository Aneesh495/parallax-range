use pr_math::{CanonicalHasher, ScoreTieKey, compare_score_tie_keys};
use pr_pulse::ScopeSettings;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

pub const SAVE_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Error)]
pub enum PersistenceError {
    #[error("unsupported save schema version {0}")]
    UnsupportedVersion(u32),
    #[error("save file checksum mismatch (expected {expected}, computed {computed})")]
    ChecksumMismatch { expected: String, computed: String },
    #[error("I/O failure on '{path}': {message}")]
    Io { path: String, message: String },
    #[error("JSON parse error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Per-level unlocked and best-run persistence record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelProgressRecord {
    pub level_id: String,
    pub unlocked: bool,
    pub completed: bool,
    pub attempts: u32,
    pub best_tie_key: Option<ScoreTieKey>,
}

/// Legacy v1 save file layout retained for G05 compatibility migration tests.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignSaveStateV1 {
    pub schema_version: u32,
    pub profile_id: String,
    pub completed_ids: Vec<String>,
    pub best_scores: BTreeMap<String, u64>,
}

/// Versioned campaign unlock persistence and accessibility/settings record.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignSaveState {
    pub schema_version: u32,
    pub profile_id: String,
    pub clean_start_verified: bool,
    pub chapter_select_unlocked: bool,
    pub highest_unlocked_index: usize,
    pub settings: ScopeSettings,
    pub progress: BTreeMap<String, LevelProgressRecord>,
    pub credits_unlocked: bool,
    pub integrity_sha256: String,
}

impl CampaignSaveState {
    /// Creates a fresh clean-start save where only `ch01_01` is unlocked (no shortcut unlocks).
    pub fn new_clean_start(profile_id: impl Into<String>, level_ids: &[String]) -> Self {
        let mut progress = BTreeMap::new();
        for (idx, id) in level_ids.iter().enumerate() {
            progress.insert(
                id.clone(),
                LevelProgressRecord {
                    level_id: id.clone(),
                    unlocked: idx == 0,
                    completed: false,
                    attempts: 0,
                    best_tie_key: None,
                },
            );
        }
        let mut state = Self {
            schema_version: SAVE_SCHEMA_VERSION,
            profile_id: profile_id.into(),
            clean_start_verified: true,
            chapter_select_unlocked: false,
            highest_unlocked_index: 0,
            settings: ScopeSettings::default(),
            progress,
            credits_unlocked: false,
            integrity_sha256: String::new(),
        };
        state.recompute_checksum();
        state
    }

    pub fn compute_checksum(&self) -> String {
        let mut h = CanonicalHasher::new();
        h.update_u32(self.schema_version);
        h.update_str(&self.profile_id);
        h.update_bool(self.clean_start_verified);
        h.update_bool(self.chapter_select_unlocked);
        h.update_u64(self.highest_unlocked_index as u64);
        h.update_bool(self.credits_unlocked);
        h.update_bool(self.settings.reduced_shake);
        h.update_bool(self.settings.spectacle_effects);
        h.update_bool(self.settings.aim_assist_snap);
        h.update_bool(self.settings.extended_window_assist);
        for (k, rec) in &self.progress {
            h.update_str(k);
            h.update_bool(rec.unlocked);
            h.update_bool(rec.completed);
            h.update_u32(rec.attempts);
            if let Some(tk) = &rec.best_tie_key {
                h.update_u64(tk.total_score);
                h.update_str(&tk.trace_sha256);
            }
        }
        h.finish_hex()
    }

    pub fn recompute_checksum(&mut self) {
        self.integrity_sha256 = self.compute_checksum();
    }

    pub fn verify_integrity(&self) -> Result<(), PersistenceError> {
        if self.schema_version != SAVE_SCHEMA_VERSION {
            return Err(PersistenceError::UnsupportedVersion(self.schema_version));
        }
        let computed = self.compute_checksum();
        if computed != self.integrity_sha256 {
            return Err(PersistenceError::ChecksumMismatch {
                expected: self.integrity_sha256.clone(),
                computed,
            });
        }
        Ok(())
    }

    /// Records a level run result, unlocks the next campaign stage on completion, and updates credits.
    pub fn record_level_result(
        &mut self,
        ordered_level_ids: &[String],
        level_id: &str,
        completed: bool,
        tie_key: ScoreTieKey,
    ) {
        let entry = self
            .progress
            .entry(level_id.to_string())
            .or_insert_with(|| LevelProgressRecord {
                level_id: level_id.to_string(),
                unlocked: true,
                completed: false,
                attempts: 0,
                best_tie_key: None,
            });
        entry.attempts += 1;

        if completed {
            entry.completed = true;
            let take_new = match &entry.best_tie_key {
                None => true,
                Some(prev) => compare_score_tie_keys(&tie_key, prev).0 == Ordering::Greater,
            };
            if take_new {
                entry.best_tie_key = Some(tie_key);
            }

            if let Some(pos) = ordered_level_ids.iter().position(|id| id == level_id) {
                if pos + 1 < ordered_level_ids.len() {
                    let next_id = &ordered_level_ids[pos + 1];
                    if let Some(next_rec) = self.progress.get_mut(next_id) {
                        next_rec.unlocked = true;
                    }
                    self.highest_unlocked_index = self.highest_unlocked_index.max(pos + 1);
                    if pos + 1 >= 6 {
                        self.chapter_select_unlocked = true;
                    }
                } else {
                    self.credits_unlocked = true;
                }
            }
        }
        self.recompute_checksum();
    }
}

/// Migrates a v1 save file into a v2 `CampaignSaveState` with valid checksum.
pub fn migrate_save_v1_to_v2(
    v1: CampaignSaveStateV1,
    ordered_level_ids: &[String],
) -> Result<CampaignSaveState, PersistenceError> {
    if v1.schema_version != 1 {
        return Err(PersistenceError::UnsupportedVersion(v1.schema_version));
    }
    let mut state = CampaignSaveState::new_clean_start(v1.profile_id, ordered_level_ids);
    state.clean_start_verified = false;
    for (idx, id) in ordered_level_ids.iter().enumerate() {
        let done = v1.completed_ids.iter().any(|c| c == id);
        if done {
            let score = v1.best_scores.get(id).copied().unwrap_or(1000);
            let tk = ScoreTieKey {
                total_score: score,
                optional_collectibles: 0,
                shots_fired: 1,
                accuracy_millipct: 100_000,
                elapsed_ticks: 180,
                restarts: 0,
                trace_sha256: format!("migrated_v1_{id}"),
            };
            state.record_level_result(ordered_level_ids, id, true, tk);
            state.highest_unlocked_index = state.highest_unlocked_index.max(idx);
        }
    }
    state.recompute_checksum();
    Ok(state)
}

fn backup_path_for(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".bak");
    PathBuf::from(s)
}

fn temp_path_for(path: &Path) -> PathBuf {
    let mut s = path.as_os_str().to_os_string();
    s.push(".tmp");
    PathBuf::from(s)
}

/// Atomically writes `state` via `.bak` + `.tmp` + rename so interrupted writes never destroy saves.
pub fn save_state_atomic(path: &Path, state: &mut CampaignSaveState) -> Result<(), PersistenceError> {
    state.recompute_checksum();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| PersistenceError::Io {
            path: parent.display().to_string(),
            message: e.to_string(),
        })?;
    }
    if path.exists() {
        let bak = backup_path_for(path);
        let _ = fs::copy(path, &bak);
    }
    let tmp = temp_path_for(path);
    let bytes = serde_json::to_vec_pretty(state)?;
    fs::write(&tmp, bytes).map_err(|e| PersistenceError::Io {
        path: tmp.display().to_string(),
        message: e.to_string(),
    })?;
    fs::rename(&tmp, path).map_err(|e| PersistenceError::Io {
        path: path.display().to_string(),
        message: e.to_string(),
    })?;
    Ok(())
}

/// Loads `path`, automatically falling back to `.bak` if primary save is truncated or corrupt.
pub fn load_or_recover_save(
    path: &Path,
) -> Result<(CampaignSaveState, bool), PersistenceError> {
    if let Ok(raw) = fs::read(path) {
        if let Ok(parsed) = serde_json::from_slice::<CampaignSaveState>(&raw) {
            if parsed.verify_integrity().is_ok() {
                return Ok((parsed, false));
            }
        }
    }
    let bak = backup_path_for(path);
    let raw_bak = fs::read(&bak).map_err(|e| PersistenceError::Io {
        path: bak.display().to_string(),
        message: e.to_string(),
    })?;
    let parsed_bak: CampaignSaveState = serde_json::from_slice(&raw_bak)?;
    parsed_bak.verify_integrity()?;
    // Restore primary from verified backup and clean stale temp file if present.
    let _ = fs::remove_file(temp_path_for(path));
    let _ = fs::copy(&bak, path);
    Ok((parsed_bak, true))
}
