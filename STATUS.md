# Parallax Range Build and Acceptance Status

- Workspace: 12 Rust crates (`pr-math`, `pr-world`, `pr-pulse`, `pr-gltf`, `pr-campaign`, `pr-replay`, `pr-render`, `pr-editor`, `pr-blindplay`, `pr-server`, `pr-verify`, `pr-cli`) plus TypeScript WebGL2 + WebAudio client (`web/`).
- Campaign content: 36 authored stages (`ch01_01` through `ch06_06`) plus 4 procedural practice lane archetypes (`is_campaign = false`).
- Acceptance gates: G01 through G06 implemented in `pr-verify` and executable via `make acceptance && make verify`.
- Finale witness: `ch06_06` ("Zenith Overpass Finale") exact edge solution (`dt = 32`) paired with verified `+1` tick mistimed rejection (`dt = 31`).
- Documentation: 12 ADRs, 12 Graphviz diagrams (`.dot`, `.svg`, `.png`), 4 source-linked walkthroughs, data contracts, runbook, tie-break spec, performance methods, and limitations.
