# Operator Runbook

## Prerequisites

- Rust toolchain (`rustc` / `cargo`, edition 2024)
- Node.js 20+ and npm (for `web/` TypeScript build)
- Graphviz `dot` (for rendering `docs/diagrams/*.dot`)

## Standard Workflows

1. Bootstrap and sanity check:
   `make bootstrap && make build && make doctor`
2. Full test and diagram generation:
   `make test && make docs`
3. Run Finale demonstration and inspect generated captures:
   `make demo`
4. Run full G01-G06 acceptance campaign and independent verification:
   `make acceptance && make verify`
5. Launch interactive WebGL2 client:
   `make serve` and visit `http://127.0.0.1:8788`.

## Failure and Recovery Procedures

- **Corrupted or truncated save file**: `load_or_recover_save` automatically detects primary checksum failure and restores `<save>.bak`, deleting any incomplete `.tmp` file.
- **Clipped editor geometry**: `EditorSession::verify_play_in_place` reports `valid_geometry: false` with the exact conflicting target and obstacle IDs; call `Undo` (`POST /api/editor/undo`) or move the entity outside solid geometry.
- **Verification rejection**: `parallax-range verify --bundle runs/acceptance --run-negative-controls` prints exact hash mismatches or replay divergence reasons and exits non-zero. Do not promote a release build if any gate or negative control fails.
