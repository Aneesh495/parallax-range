# Architecture Specification

Parallax Range separates authored puzzle content, deterministic physics/optics simulation, rendering/asset export, and independent verification into twelve Rust crates and a TypeScript WebGL2 client.

![Parallax Range System Architecture](diagrams/01-system-architecture.svg)

## Module Boundaries

- `pr-math`: Fixed 60 Hz constants (`TICK_HZ`, `DT_T`), 3D linear algebra, swept continuous geometry intersections (`swept_sphere_aabb`, `swept_sphere_obb`, `swept_sphere_moving_sphere`), Catmull-Rom `CameraTimeline`, canonical SHA-256 hashing, and `ScoreTieKey` tie-break comparators.
- `pr-world`: Versioned `LevelManifest` (`LEVEL_SCHEMA_VERSION = 2`), v1-to-v2 curriculum migration, `PeriodicTrack`, `ScriptedRoute`, `TargetClass` definitions, `RefractingField`, `ProtectiveScreen`, `ObjectiveDag`, `CoverageLabel`, and `validate_level` anti-clip auditing.
- `pr-pulse`: `PulsePhysicsConfig` (`CONFIG_VERSION = 1`), `ScopeSettings`, `ScopeSwayState`, `SimulationWorld`, 8-substep swept pulse integrator (`step_pulse_one_tick`), reflector bounces, and `PendingDelayedEmission` causal buffers.
- `pr-gltf`: Khronos glTF 2.0 `.gltf` and `.glb` builder and binary validator (`validate_glb_bytes`).
- `pr-campaign`: 36 authored stages (`ch01_01` to `ch06_06`), procedural practice lanes (`is_campaign = false`), `CampaignSaveState` atomic `.bak`/`.tmp` persistence, scoring, and `CampaignPlayJournal`.
- `pr-replay`: `ReplayBundle` (`REPLAY_SCHEMA_VERSION = 1`), independent trace re-executor (`verify_replay_bundle`), checkpoint rewind player (`ReplayPlayer`), per-pulse overlay extractor, and 1-tick mistimed variant builder.
- `pr-render`: CPU software 3D rasterizer, depth-of-field circle-of-confusion pass, HUD/pulse overlays, and dense skyline preset profiler.
- `pr-editor`: Undo/redo `EditorSession`, `verify_play_in_place`, mechanic coverage matrix, and pairwise layout uniqueness auditor.
- `pr-blindplay`: Multi-seed blind-play agent (`run_blind_play_trial`) and accessibility assist validator.
- `pr-verify`: Independent 64-substep RK4 oracle (`oracle_trace_pulse`), compatibility suite, five semantic negative controls, and full G01-G06 acceptance runner/verifier.
- `pr-server`: Axum HTTP/1.1 + WebSocket server exposing campaign, simulation, replay, editor, glTF, and native render endpoints.
- `pr-cli`: Command-line entry point (`parallax-range`).
- `web/`: Interactive WebGL2 + WebAudio client supporting PointerLock mouse, keyboard, and Web Gamepad API controls.
