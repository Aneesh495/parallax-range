# ADR-0006: Khronos glTF 2.0 Binary Packing and Structural Validation

## Context

Elevated city levels, target geometries, and props should be inspectable in standard 3D asset tools without custom binary parsers.

## Decision

`crates/pr-gltf` exports every `LevelManifest` to JSON `.gltf` and binary `.glb` containers conforming to the Khronos glTF 2.0 specification (header magic `0x46546C67`, aligned JSON and BIN chunks, PBR metallic-roughness materials, perspective camera node, and per-node extras). `validate_glb_bytes` parses and bounds-checks every exported `.glb` during `doctor` and `acceptance`.

## Consequences

- Any level can be downloaded directly from the web UI (`/api/gltf/:id`) or exported via CLI (`export-gltf`) and opened in glTF-compliant viewers.
