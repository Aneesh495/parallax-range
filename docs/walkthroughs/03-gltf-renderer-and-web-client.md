# Walkthrough 03: Khronos glTF 2.0 Export, Native Renderer, and Interactive WebGL2 Client

This walkthrough traces how authored `LevelManifest` geometry flows to Khronos `.glb` assets, native PNG captures, and the interactive browser viewport.

## 1. Khronos glTF 2.0 Export

- `crates/pr-gltf/src/mesh.rs` constructs indexed triangle meshes (`build_box_mesh`, `build_sphere_mesh`, `build_dish_mesh`) with `POSITION` bounds, `NORMAL`, and `TEXCOORD_0`.
- `crates/pr-gltf/src/exporter.rs` packs geometry, PBR metallic-roughness materials (`alphaMode: "BLEND"` for protective screens and refracting fields), nodes, and perspective camera definitions into aligned JSON + BIN `.glb` bytes.
- `crates/pr-gltf/src/validator.rs` checks magic header `0x46546C67`, version `2`, bufferView bounds, and JSON `asset.version == "2.0"`.

## 2. Native Software Renderer and Depth-of-Field

- `crates/pr-render/src/raster.rs` rasterizes sky gradients, mist fog, platforms, obstacles, targets, and translucent volumes into an RGBA8 + linear-depth `Framebuffer`.
- `Framebuffer::apply_depth_of_field` (`crates/pr-render/src/framebuffer.rs`) blurs pixels proportionally to `|depth_u - focal_distance_u| * aperture`.
- `draw_hud_and_pulse_overlays` projects pinned target brackets, pulse trajectory polylines, bounce rings, occlusion sparks, and the scope reticle.

## 3. WebGL2 + WebAudio Server Bridge

- `crates/pr-server/src/routes.rs` exposes `/api/session/start`, `/api/session/step`, `/api/replay/load`, `/api/replay/seek`, `/api/editor/*`, `/api/gltf/:id`, and `/ws`.
- `web/src/renderer3d.ts` renders the live elevated city with GLSL ES 3.00 shaders, `web/src/input.ts` polls Mouse PointerLock + Keyboard + Gamepad API, and `web/src/audio.ts` synthesizes Web Audio feedback.
