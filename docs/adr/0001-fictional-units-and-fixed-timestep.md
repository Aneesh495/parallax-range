# ADR-0001: Fixed 60 Hz Fictional Physics and Arbitrary Dimensionless Units

## Context

Parallax Range models long-distance pulse shots with drop, crosswind drift, scope zeroing, camera sway, and timing windows. Real-world ballistics tables and hardware-dependent frame intervals would introduce platform drift and distract from readable puzzle constraints.

## Decision

We standardize on arbitrary dimensionless units (`U` for space, `T` for nominal seconds at fixed `TICK_HZ = 60`, `K` for pulse capacitor charge, and `I` for refractive index) in `crates/pr-math/src/lib.rs` and `crates/pr-pulse/src/config.rs`. All simulation stepping occurs in fixed `DT_T = 1.0 / 60.0` increments driven by explicit `PlayerInputFrame` records.

## Consequences

- Simulation outputs and SHA-256 state hashes remain identical across Linux x86_64, macOS ARM64, interactive WebGL2 sessions, and headless CLI runs.
- Level authors tune puzzle distances and timing windows directly in integer ticks and `U` without unit conversion layers.
