//! Native 3D software rasterizer, depth-of-field post-processor, pulse/HUD overlay renderer,
//! reusable camera timeline frame exporter, and dense skyline latency profiler.

pub mod bench;
pub mod bitmap_font;
pub mod framebuffer;
pub mod hud_telemetry;
pub mod lighting;
pub mod overlay;
pub mod postfx;
pub mod raster;
pub mod raytracer;
pub mod scene_culling;
pub mod skybox_raster;
pub mod timeline_strip;

pub use bench::{
    HardwareRenderPreset, RenderBenchmarkReport, RenderPresetMetrics, run_skyline_render_benchmark,
};
pub use bitmap_font::draw_bitmap_text;
pub use framebuffer::{Framebuffer, RenderError};
pub use hud_telemetry::{HudTelemetryReadout, ScopeHudOptions, render_detailed_scope_hud};
pub use lighting::{sample_sun_shadow, shade_surface_lit};
pub use overlay::{draw_hud_and_pulse_overlays, render_world_frame};
pub use postfx::{aces_tonemap_rgb, apply_scope_vignette_and_bloom};
pub use raster::{RenderCamera, render_level_scene};
pub use raytracer::{RaytracerConfig, raytrace_level_scene};
pub use scene_culling::{FrustumCullReport, cull_level_against_frustum, sort_translucent_back_to_front};
pub use skybox_raster::{SkyboxConfig, SkyboxPassMetrics, render_procedural_skybox};
pub use timeline_strip::{compose_storyboard_grid, render_camera_timeline_strip, render_comparison_pair};
