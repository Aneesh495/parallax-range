# ADR-0008: Independent 64-Substep RK4 Segment Oracle

## Context

Checking `pr-pulse` only against itself cannot catch integrator drift, substep tunneling, or edge-case ordering defects near thin plates and moving targets.

## Decision

`crates/pr-verify/src/oracle.rs` implements an independent 64-substep-per-tick fourth-order Runge-Kutta (`RK4`) integrator paired with continuous segment sweeps directly on `pr-math::geom`. Gate G03 compares pulse endpoints, bounce counts, and activated targets across ballistic, crosswind, thin louver, refracting, reflector, and moving drone cases.

## Consequences

- Integrator and occlusion bugs surface as measurable spatial discrepancies (`endpoint_error_u`) during `test` and `acceptance`.
