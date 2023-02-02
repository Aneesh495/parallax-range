# ADR-0011: Atomic Backup Save Persistence and v1-to-v2 Curriculum Migration

## Context

Mid-write crashes, failed missions, and schema upgrades from older curriculum versions must not corrupt campaign unlock progression or permit silent shortcut unlocks.

## Decision

`crates/pr-campaign/src/persistence.rs` writes save files via `.bak` copy, `.tmp` staging, and atomic rename (`save_state_atomic`), recovering automatically from verified backups on truncated primaries (`load_or_recover_save`). Legacy v1 level manifests (`pr-world/src/migration.rs`) and v1 save files (`migrate_save_v1_to_v2`) upgrade deterministically into v2 contracts with integrity checksums.

## Consequences

- Interrupted writes leave a recoverable `.bak` state.
- Failed missions increment attempts without unlocking downstream stages.
