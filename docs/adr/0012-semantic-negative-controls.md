# ADR-0012: Semantic Negative Controls and Tamper-Evident Verification

## Context

Ordinary file hashing only catches accidental bit corruption; an adversary or buggy exporter could embed a target inside a wall, forge a hit claim, splice a replay, or inflate a score and recompute hashes.

## Decision

`crates/pr-verify/src/compat.rs` implements five semantic negative controls (`NC-01` clipped level, `NC-02` invalid target event, `NC-03` spliced replay input, `NC-04` tampered score claim, `NC-05` forged unlock save) that mutate semantic evidence and recompute ordinary SHA-256 hashes before passing them to `verify_replay_bundle` and `verify_integrity`.

## Consequences

- Acceptance verification (`verify --run-negative-controls`) fails immediately if any negative control is accepted.
