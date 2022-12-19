# Parallax Range

Parallax Range is a rendered first-person precision puzzle campaign set across an elevated city of rooftops, towers, bridge gantries, and weather-laden platforms. Players align long-distance shots through a fictional pulse scope with zoom levels, zeroing elevation, harmonic camera sway, depth-of-field controls, and deterministic pulse optics across 36 authored levels and procedural practice lanes.

![Parallax Range System Architecture](docs/diagrams/01-system-architecture.svg)

## Workspace Layout

- `crates/pr-math`: Deterministic fixed-step 3D math, continuous swept collision primitives, camera timeline splines, and tie-break ordering.
- `crates/pr-world`: Versioned elevated-city level schemas, periodic tracks, scripted mechanical routes, refracting fields, target classes, and objective DAGs.
- `crates/pr-pulse`: Deterministic 3D pulse arc integrator, occlusion ordering, reflector chain bouncing, start-gated sequences, and delayed causal triggers.
- `crates/pr-campaign`: 36 authored levels across six chapters, procedural practice lane generator, unlock persistence, scoring, and stage-by-stage play journal.
- `crates/pr-replay`: Per-pulse replay trace recorder, one-tick mistimed variant builder, rewind state machine, and SHA-256 hash verification.
- `crates/pr-editor`: Interactive level editor state, undo/redo, play-in-place validation, coverage label audits, and layout similarity checks.
- `crates/pr-gltf`: Khronos glTF 2.0 (`.gltf` and `.glb`) level and prop exporter with structural validator.
- `crates/pr-render`: Native 3D software rasterizer with z-buffering, directional lighting, fog, depth-of-field pass, and pulse/HUD overlays.
- `crates/pr-blindplay`: Multi-seed blind-play agent harness for difficulty telemetry and accessibility assist evaluation.
- `crates/pr-verify`: Independent fine-substep segment oracle, clean-start campaign checks, compatibility migrations, and semantic negative controls.
- `crates/pr-server`: Local HTTP/WebSocket server bridging the Rust simulation core to the interactive WebGL2 client.
- `crates/pr-cli`: Command-line entry point (`parallax-range`) for `bootstrap`, `demo`, `test`, `acceptance`, `verify`, `release`, and tooling workflows.
- `web/`: Interactive WebGL2 + WebAudio first-person game, per-pulse replay overlay, chapter select, play journal, and level editor.

## Quick Start

```sh
make bootstrap
make build
make test
make demo
make serve
```

Then open `http://127.0.0.1:8788` in a WebGL2-capable browser.
