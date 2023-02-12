# Limitations and Unfavorable Results

## Known Technical Boundaries

1. **Software Rasterizer Frame Latency**: `pr-render` runs on the CPU without GPU acceleration so CI environments can produce deterministic PNG captures identically across Linux and macOS. Consequently, dense `1600x900` scenes with `360` spires and full-frame depth-of-field run at tens of milliseconds per frame on CPU, whereas interactive play relies on the WebGL2 GPU renderer (`web/src/renderer3d.ts`).
2. **Depth-of-Field Approximation in WebGL2**: The interactive WebGL2 fragment shader applies a single-pass focal-plane mist/contrast cue rather than a multi-pass separable bokeh filter to keep 60 Hz frame pacing lightweight in browser tabs. The native `pr-render` CPU pass performs neighborhood circle-of-confusion filtering.
3. **Blind-Play Agent Scope**: `pr-blindplay` exercises a heuristic non-oracle solver across perturbed wind/yaw variants and validates onboarding friction and accessibility assists, but cannot replace live human playtesting for subjective camera feel or UI discoverability. On advanced multi-hop reflector and delayed-resonator chapters, unassisted blind-play completion rates drop below Chapter 1 rates because the blind heuristic does not perform multi-bounce geometric search.
4. **Input Capture**: Web Gamepad API support in `web/src/input.ts` follows standard W3C button/axis mapping (`axes[0..3]`, `buttons[0,2,3,4,5,6,7,10]`); non-standard third-party controllers may require browser-level mapping.
