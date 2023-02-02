# ADR-0010: Canonical Score Tie-Break Ordering and Explicit Assist Penalties

## Context

Precision puzzle runs can yield equal total scores across different shot counts, collectibles, elapsed ticks, or accessibility assist choices.

## Decision

`crates/pr-math/src/hash.rs` (`compare_score_tie_keys`) and `crates/pr-campaign/src/scoring.rs` enforce a seven-step deterministic tie-break order: total score, optional collectibles, fewer shots fired, higher accuracy, fewer elapsed ticks, fewer restarts, and canonical trace SHA-256 order. Accessibility assists (`aim_assist_snap`, `extended_window_assist`) remain usable in settings and apply explicit recorded point deductions (`-250` each).

## Consequences

- Leaderboard and save-record comparisons never exhibit non-deterministic tie flips.
- Assisted completions remain distinguishable in score breakdowns and G04 records.
