# ADR-0007: Native Software Rasterizer and Depth-of-Field Post-Pass

## Context

Headless CI runners and automated acceptance suites need deterministic 3D frame captures and hardware-preset skyline latency measurements without requiring GPU drivers or windowing sessions.

## Decision

`crates/pr-render` implements a pure-Rust software triangle rasterizer with linear depth buffering in `U`, directional sun and mist attenuation, translucent screen/field blending, a depth-of-field circle-of-confusion pass, and scope HUD/pulse trajectory overlays (`render_world_frame`). The interactive browser client shares the same scene semantics over WebGL2 (`web/src/renderer3d.ts`).

## Consequences

- Deterministic PNG captures render identically on `ubuntu-latest` and `macos-arm64` runners.
- CPU rasterization latency at 900p+ dense skyline presets is higher than hardware GPU rendering, documented explicitly in performance benchmarks.
