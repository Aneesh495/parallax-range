# ADR-0004: Refracting Optical Volumes and Survey Reflector Bisector Geometry

## Context

Chapter 4 through Chapter 6 levels require blocked-sightline puzzles solved either by bouncing pulses off angled `SurveyReflector` plates or curving trajectories through `RefractingField` prism zones.

## Decision

`RefractingField` volumes apply an optical pull `deflection_accel * refractive_index_i` and speed scaling `1 / refractive_index_i` inside their AABB bounds (`crates/pr-pulse/src/optics.rs`). `SurveyReflector` targets reflect incoming velocity across their oriented `+Z` normal (`v.reflect(n) * reflector_gain`) and support `bisector_orientation_for_bounce` during authoring (`crates/pr-campaign/src/builder.rs`).

## Consequences

- Direct easy paths can be sealed with solid shutters while preserving clean optical solutions.
- Multi-hop reflector chains remain sensitive to gravity drop across long spans, requiring calibrated vertical aiming.
