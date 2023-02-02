# ADR-0003: Directed Acyclic Graph Objective State Machine

## Context

Later chapters require sequenced dependencies: lowering protective screens before hitting sensors, starting timed gates before triggering downstream relays, and enforcing noncontact deck constraints until an objective closes.

## Decision

Each level declares an explicit `ObjectiveDag` in `crates/pr-world/src/dag.rs`. On validation (`validate_level`), depth-first search rejects cycles, missing dependencies, and unknown target references. At runtime, `evaluate_statuses` computes fixed-point `Locked`, `Available`, and `Completed` states from `activated_targets` and `noncontact_violated`.

## Consequences

- The exit beacon unlocks strictly when all `unlocks_exit` nodes satisfy both target activation and contact constraints.
- Both the WebGL2 sidebar and CLI verification report identical objective DAG progress.
