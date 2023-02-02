# ADR-0002: Continuous Swept Collision and Strict Occlusion Ordering

## Context

High-speed pulses (`110 U/T`) move nearly `1.83 U` per 60 Hz tick. Naive point-in-box sampling would tunnel right through thin louver slats (`0.12 U` thick), rotating reflector plates, and moving aerial drones.

## Decision

In `crates/pr-pulse/src/optics.rs` and `crates/pr-math/src/geom.rs`, every tick divides into `substeps_per_tick = 8` continuous swept sphere segments (`swept_sphere_aabb`, `swept_sphere_obb`, `swept_sphere_moving_sphere`). Within each substep, all obstacles, walkable decks, active protective screens, and targets are evaluated, and strictly the smallest normalized hit parameter `t in [0, 1]` wins.

## Consequences

- Thin architectural slats block pulses reliably without tunneling.
- Moving drone edges and protective shutters resolve in deterministic causal order.
- Substep collision cost scales linearly with active entity count per level.
