# Walkthrough 02: Finale Sequence, Replay Witnesses, and One-Tick Sensitivity

This walkthrough follows `ch06_06` ("Zenith Overpass Finale") in `crates/pr-campaign/src/levels_ch06.rs` and its replay verification in `crates/pr-replay/`.

## 1. Blocked Easy Path and Rooftop Crossing

- Direct sightlines from the north vantage to `ch06_06_core` are blocked by `ch06_06_blocked_easy_path` and `min_bounces_required = 1`.
- From the south spawn deck, the player fires `ch06_06_switch` to drop `scr_606_bridge`, then sprints across `ch06_06_skybridge` onto `ch06_06_north_deck`.

## 2. Delayed Resonator and Start-Gate Convergence

- Firing `ch06_06_resonator` (`DL-ZEN`) queues a `PendingDelayedEmission` (`delay_ticks = 45`).
- After waiting `33` ticks, firing `ch06_06_gate` (`G-ZEN`) starts `zenith_gate` with valid window `[32..=48]` ticks.
- When `DL-ZEN` emits at `hit + 45`, its beam strikes `ch06_06_reflector` (`R-ZEN`) and bounces behind the shutter into `ch06_06_core` at `dt = 32` ticks, unlocking `ch06_06_core` and allowing the player to collect `ch06_06_optional_prism` and walk into `Zenith Beacon Exit`.

## 3. One-Tick Mistimed Variant

- `build_one_tick_mistimed_variant(&exact, 2, 1)` (`crates/pr-replay/src/variant.rs`) shifts the `ch06_06_gate` shot by `+1` tick while holding the rest of the input timeline fixed.
- The delayed reflected beam arrives at `dt = 31`, triggers `TargetRejected` (`window missed for gate 'zenith_gate'`), leaves the exit locked, and produces a distinct verified `final_state_sha256`.
