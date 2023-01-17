//! Native 3D software rasterizer, depth-of-field post-processor, pulse/HUD overlay renderer,
//! reusable camera timeline frame exporter, and dense skyline latency profiler.

pub mod bench;
pub mod framebuffer;
pub mod overlay;
pub mod raster;

pub use bench::{
    HardwareRenderPreset, RenderBenchmarkReport, RenderPresetMetrics, run_skyline_render_benchmark,
};
pub use framebuffer::{Framebuffer, RenderError};
pub use overlay::{draw_hud_and_pulse_overlays, render_world_frame};
pub use raster::{RenderCamera, render_level_scene};
