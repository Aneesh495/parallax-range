# ADR-0009: Deterministic Replay Bundles, Rewind Checkpoints, and 1-Tick Sensitivity

## Context

Claimed campaign completions and edge-timing puzzle solutions must be reproducible from raw player inputs alone without target-location hints or shortcut state mutations.

## Decision

`crates/pr-replay` seals `ReplayBundle` artifacts containing the level manifest, physics config, scope settings, raw `PlayerInputFrame` vector, and SHA-256 hashes over level, inputs, final state, and seal (`verify_replay_bundle`). `ReplayPlayer` caches periodic state snapshots for fast rewind, and `build_one_tick_mistimed_variant` shifts decisive gate shots by 1 tick to verify boundary sensitivity.

## Consequences

- Finale `ch06_06` exact run completes at the gate window boundary (`dt = 32`), while a `+1` tick mistimed variant fails cleanly (`dt = 31`).
