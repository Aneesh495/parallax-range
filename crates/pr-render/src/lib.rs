//! Native 3D software rasterizer, depth-of-field post-processor, pulse/HUD overlay renderer,
//! reusable camera timeline frame exporter, and dense skyline latency profiler.

pub mod bench;
pub mod bitmap_font;
pub mod bloom_dof;
pub mod city_panorama;
pub mod debug_views;
pub mod framebuffer;
pub mod hud_telemetry;
pub mod lighting;
pub mod overlay;
pub mod postfx;
pub mod raster;
pub mod raytracer;
pub mod scene_culling;
pub mod shadow_map;
pub mod skybox_raster;
pub mod timeline_strip;

pub use bench::{
    HardwareRenderPreset, RenderBenchmarkReport, RenderPresetMetrics, run_skyline_render_benchmark,
};
pub use bitmap_font::draw_bitmap_text;
pub use bloom_dof::{
    BloomDofConfig, PostPassReport, apply_bloom_and_dof_pass, compute_coc_factor,
    extract_bright_highlights, separable_gaussian_blur,
};
pub use city_panorama::{
    PanoramaEnvironmentMap, PanoramaRenderStats, render_district_contact_sheet,
};
pub use debug_views::{
    RenderDebugView, render_coc_focus_map, render_complexity_tile_heatmap, render_depth_heatmap,
};
pub use framebuffer::{Framebuffer, RenderError};
pub use hud_telemetry::{HudTelemetryReadout, ScopeHudOptions, render_detailed_scope_hud};
pub use lighting::{sample_sun_shadow, shade_surface_lit};
pub use overlay::{draw_hud_and_pulse_overlays, render_world_frame};
pub use postfx::{aces_tonemap_rgb, apply_scope_vignette_and_bloom};
pub use raster::{RenderCamera, render_level_scene};
pub use raytracer::{RaytracerConfig, raytrace_level_scene};
pub use scene_culling::{FrustumCullReport, cull_level_against_frustum, sort_translucent_back_to_front};
pub use shadow_map::{ShadowMapBuffer, ShadowMapMetrics, build_level_shadow_map};
pub use skybox_raster::{SkyboxConfig, SkyboxPassMetrics, render_procedural_skybox};
pub use timeline_strip::{compose_storyboard_grid, render_camera_timeline_strip, render_comparison_pair};
