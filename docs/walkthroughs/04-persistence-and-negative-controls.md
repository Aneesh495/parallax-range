# Walkthrough 04: Clean-Start Progression, Save Recovery, and Negative Controls

This walkthrough explains how `pr-campaign` and `pr-verify` protect campaign unlock state and detect forged evidence.

## 1. Clean-Start to Credits and Atomic Persistence

- `CampaignSaveState::new_clean_start` (`crates/pr-campaign/src/persistence.rs`) unlocks only `ch01_01` and sets `chapter_select_unlocked = false`.
- `run_acceptance_campaign` (`crates/pr-verify/src/gates.rs`) runs all 36 stages sequentially, verifying each stage unlocks the next only after real input execution completes `ObjectiveDag` and reaches `ExitZone`.
- `save_state_atomic` copies any existing save to `.bak`, writes `.tmp`, and renames atomically; `load_or_recover_save` automatically recovers from `.bak` if the primary save is truncated or fails its SHA-256 checksum.

## 2. Curriculum Migration and Semantic Negative Controls

- `migrate_v1_to_v2` (`crates/pr-world/src/migration.rs`) and `migrate_save_v1_to_v2` (`crates/pr-campaign/src/persistence.rs`) upgrade legacy v1 schemas while recomputing integrity seals.
- `run_negative_controls` (`crates/pr-verify/src/compat.rs`) executes five mutations with recomputed ordinary SHA-256 hashes (`NC-01` clipped target, `NC-02` phantom target claim, `NC-03` spliced replay yaw, `NC-04` inflated score, `NC-05` forged unlock save) and asserts `verify_replay_bundle` and `verify_integrity` reject all five.
