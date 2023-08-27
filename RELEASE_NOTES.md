# Parallax Range v0.1.0

Parallax Range is a first-person precision optics puzzle campaign set across an elevated city of viaducts, gantries, foundries, refracting glass terraces, sodium overpasses, and zenith radio spires. This release packages the deterministic Rust simulation engine, 36-stage authored campaign, Khronos glTF 2.0 exporter, software 3D renderer, interactive WebGL2 browser client, level editor, multi-seed blind-play harness, and independent replay verifier.

## Key Features Included in v0.1.0

- **Elevated City Precision Campaign (`pr-campaign`, `pr-world`)**: Six chapters (`DawnViaduct`, `MistGantry`, `AmberFoundry`, `GlassRefractor`, `SodiumOverpass`, `ZenithDusk`) with six authored levels per chapter (36 campaign stages), plus parametric procedural practice lanes (`is_campaign = false`) excluded from campaign counts.
- **Deterministic Swept Pulse Physics and Optics (`pr-math`, `pr-pulse`)**: Fixed 60 Hz simulation in dimensionless units (`U`, `T`, `K`, `I`) using 8-substep swept sphere collisions, minimum-`t` occlusion ordering, camera sway with breath hold, discrete zoom (`1x`, `2.5x`, `6x`, `12x`), elevation zeroing in `mrad`, depth-of-field focal distance, refracting fields, angled survey reflectors, start-gated timing windows, and delayed causal resonators.
- **Khronos glTF 2.0 Export and Native 3D Renderer (`pr-gltf`, `pr-render`)**: Validated `.gltf` and binary `.glb` exports alongside a CPU software renderer supporting linear depth buffering, procedural skybox strata, directional PCF shadow maps, bloom and depth-of-field post-processing, camera timeline strips, and four-preset render latency benchmarks.
- **Interactive WebGL2 Client (`pr-server`, `web/`)**: Axum HTTP/WebSocket backend paired with a TypeScript WebGL2 viewport, PointerLock/keyboard/gamepad controls, procedural Web Audio synthesis, live objective DAG visualization, replay scrubber, Finale one-tick comparator, play journal, and editor controls.
- **Audit and Independent Verification (`pr-replay`, `pr-editor`, `pr-blindplay`, `pr-verify`, `pr-cli`)**: Sealed `.replay.json` bundles re-executed from tick 0, 64-substep RK4 oracle property tests, multi-seed blind-play sweeps with accessibility assist cohorts, compatibility and schema migration checks, and five semantic negative controls.

## Verification Highlights (`parallax-range`)

- **Gate G01 (Campaign Content, GLB, Captures)**: 36/36 unique authored campaign stages validated and solved via raw `PlayerInputFrame` traces; all 36 binary `.glb` exports passed Khronos validation; 20 distinct mechanics covered; 7 native PNG captures rendered.
- **Gate G02 (Clean-Start to Credits)**: Clean-start profile progression verified sequentially from `ch01_01` through `ch06_06` credits without shortcut unlocks.
- **Gate G03 (Independent RK4 Oracle)**: 8 property-test scenarios checked against an independent 64-substep RK4 segment oracle; maximum observed endpoint deviation `0.0568 U`.
- **Gate G04 (Blind-Play and Accessibility Assists)**: 33/36 blind-play variant completions across multi-seed runs; accessibility assist validation confirmed score deductions on gameplay assists while non-assists (`reduced_shake`, `high_contrast_reticle`) incur zero penalty.
- **Gate G05 (Compatibility and Semantic Negative Controls)**: Save recovery, failed mission, replay rewind seeking, and schema v1-to-v2 curriculum migration passed; 5/5 semantic negative controls with recomputed hashes rejected by the verifier.
- **Gate G06 (Render Latency Scaling and Finale Timing Boundary)**: Measured across four predeclared CPU raster presets on `ch06_06` (`Compact480p`: p50 `6.06 ms`, `Standard720p`: p50 `22.56 ms`, `Dense900p`: p50 `63.75 ms`, `Reference1080p`: p50 `137.03 ms`). Finale `ch06_06` exact trace completes (`score = 4550`, `tick = 235`), while the `+1` tick mistimed variant fails at `dt = 31` (`valid_distinct_outcomes = true`).

## Release Assets and Integrity

Platform archives for `linux-x86_64` and `macos-arm64` include the `parallax-range` binary, compiled `web/` bundle, and acceptance/verification evidence archives, accompanied by `SHA256SUMS.txt`.

To verify downloaded assets locally:

```sh
sha256sum -c SHA256SUMS.txt
./parallax-range doctor
./parallax-range acceptance --out runs/acceptance
./parallax-range verify --bundle runs/acceptance --run-negative-controls
```

See [docs/limitations.md](docs/limitations.md) for measured blind-play failure modes, software vs WebGL2 renderer scope boundaries, and known edge cases.
