# ADR-0005: Delayed Causal Trigger Buffering for Multi-Pulse Convergence

## Context

Chapter 6 finale puzzles need causal decoupling where an earlier pulse charges a remote relay and releases a secondary beam after a deterministic delay while the player moves rooftops or fires a start gate.

## Decision

`TargetClass::DelayedCausalTrigger` queues a `PendingDelayedEmission` record inside `SimulationWorld` (`crates/pr-pulse/src/sim.rs`) scheduled for `self.tick + spec.delay_ticks`. When that tick arrives, the delayed beam spawns from the relay's calibrated world-space muzzle and writes a distinct `is_delayed_emission = true` `PulseTrace`.

## Consequences

- Players must synchronize rooftop traversal and gate timing with buffered emissions.
- One-tick timing shifts on either the gate or resonator cleanly alter convergence outcomes.
