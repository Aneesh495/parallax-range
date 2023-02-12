# Parallax Range

Parallax Range is a first-person precision puzzle campaign set across an elevated city of rooftops, towers, bridge gantries, and weather-laden platforms. The player carries a fictional pulse scope with magnification presets, zeroing elevation dials, harmonic camera sway, depth-of-field controls, and deterministic pulse optics across 36 authored campaign stages and procedural practice lanes.

![Parallax Range System Architecture](docs/diagrams/01-system-architecture.svg)

## Core Capabilities

- **Fictional Optics and Swept Physics (`pr-math`, `pr-world`, `pr-pulse`)**: Fixed 60 Hz simulation in dimensionless units (`U`, `T`, `K`, `I`) with 8-substep continuous swept sphere collisions (`swept_sphere_aabb`, `swept_sphere_obb`, `swept_sphere_moving_sphere`), strict minimum-`t` occlusion ordering across thin louvers and active protective screens, spatial crosswind shear, refracting field volumes, angled survey reflectors, start-gated sequences, scripted mechanical routes, noncontact constraints, and delayed causal triggers.
- **36-Level Campaign and Practice Lanes (`pr-campaign`)**: Six chapters (`DawnViaduct`, `MistGantry`, `AmberFoundry`, `GlassRefractor`, `SodiumOverpass`, `ZenithDusk`) with six authored levels each, plus procedural practice lanes (`is_campaign = false`) excluded from campaign counts, canonical seven-step tie-break scoring, atomic `.bak`/`.tmp` save persistence with v1-to-v2 curriculum migration, and a stage-by-stage play journal.
- **Khronos glTF 2.0 Export and Native 3D Renderer (`pr-gltf`, `pr-render`)**: Validated `.gltf` and binary `.glb` level/prop export, CPU software 3D rasterizer with linear depth buffering, atmospheric mist, circle-of-confusion depth-of-field, pinned wireframe markers, per-pulse overlay trails, reusable `CameraTimeline` flythroughs, and four-preset skyline latency benchmarks.
- **Level Editor and Blind-Play Harness (`pr-editor`, `pr-blindplay`)**: Undo/redo editor mutations, play-in-place geometry and reference-solution verification, mechanic coverage reuse audits, multi-seed blind-play level variants with error taxonomy, and explicit accessibility assist validation (`reduced_shake`, `aim_assist_snap`, `extended_window_assist`, `high_contrast_reticle`).
- **Interactive WebGL2 and WebAudio Client (`pr-server`, `web/`)**: Axum HTTP/WebSocket server paired with a TypeScript WebGL2 viewport, PointerLock mouse + keyboard + Web Gamepad API controls, procedural Web Audio synthesis, replay scrubber, Finale one-tick mistime comparator, objective DAG panel, chapter select, play journal, and editor controls.
- **Independent Verification (`pr-replay`, `pr-verify`, `pr-cli`)**: Sealed `ReplayBundle` artifacts re-executed from tick 0, 64-substep RK4 segment oracle (`G03`), clean-start-to-credits verification (`G02`), compatibility and curriculum migration checks (`G05`), and five semantic negative controls with recomputed hashes that the verifier rejects.

## Quick Start

```sh
make bootstrap
make build
make test
make docs
make demo
make serve
```

Open `http://127.0.0.1:8788` in a WebGL2-capable browser.

## Reproducing Acceptance Gates and Verification

```sh
./target/release/parallax-range doctor
./target/release/parallax-range demo --out runs/demo
./target/release/parallax-range blind-play --seeds 5 --out runs/blind_play
./target/release/parallax-range bench --frames 6 --out runs/bench
./target/release/parallax-range acceptance --out runs/acceptance
./target/release/parallax-range verify --bundle runs/acceptance --run-negative-controls --out runs/verification.json
```

## Scope of Measured Claims

- All 36 campaign levels (`ch01_01` through `ch06_06`) are verified from clean-start unlock order through credits using deterministic raw `PlayerInputFrame` traces without shortcut unlocks.
- Finale `ch06_06` ("Zenith Overpass Finale") includes a blocked direct shutter path, bridge crossing, delayed causal trigger, survey reflector bounce, optional prism collectible, and a verified `+1` tick mistimed variant (`dt = 32` exact vs `dt = 31` rejected).
- Hardware-preset render latency measurements reflect the deterministic CPU software rasterizer (`pr-render`) used for headless captures; interactive browser play uses GPU-accelerated WebGL2 (`web/src/renderer3d.ts`).

## Documentation

- [Build and Acceptance Status](STATUS.md)
- [Architecture Specification](docs/architecture.md)
- [Architecture Decision Records](docs/adr/README.md)
- [Diagram Index](docs/diagrams/README.md)
- [Walkthroughs](docs/walkthroughs/01-pulse-optics-and-occlusion.md)
- [Data Contracts](docs/data-contracts.md)
- [Canonical Tie-Break Spec](docs/tie-break-spec.md)
- [Operator Runbook](docs/runbook.md)
- [Performance Methods](docs/performance-methods.md)
- [Limitations and Unfavorable Results](docs/limitations.md)
