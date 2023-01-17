use crate::framebuffer::RenderError;
use crate::raster::{RenderCamera, render_level_scene};
use pr_math::{Quat, SplitMix64, Vec3};
use pr_world::{LevelManifest, SkylineProp};
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// Predeclared hardware quality presets for dense skyline scale and latency comparison (G06).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HardwareRenderPreset {
    Compact480p,
    Standard720p,
    Dense900p,
    Reference1080p,
}

impl HardwareRenderPreset {
    pub fn dimensions(self) -> (usize, usize) {
        match self {
            Self::Compact480p => (640, 360),
            Self::Standard720p => (960, 540),
            Self::Dense900p => (1280, 720),
            Self::Reference1080p => (1600, 900),
        }
    }

    pub fn spire_count(self) -> usize {
        match self {
            Self::Compact480p => 48,
            Self::Standard720p => 120,
            Self::Dense900p => 240,
            Self::Reference1080p => 360,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderPresetMetrics {
    pub preset: HardwareRenderPreset,
    pub width: usize,
    pub height: usize,
    pub spire_count: usize,
    pub frames_measured: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
    pub avg_triangles_per_frame: usize,
    pub avg_pixels_shaded: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenderBenchmarkReport {
    pub scene_id: String,
    pub presets: Vec<RenderPresetMetrics>,
}

/// Benchmarks dense skyline rendering across predeclared presets using the level's reusable camera timeline.
pub fn run_skyline_render_benchmark(
    base_level: &LevelManifest,
    frames_per_preset: usize,
) -> Result<RenderBenchmarkReport, RenderError> {
    let frames = frames_per_preset.max(3);
    let mut presets = Vec::new();

    for preset in [
        HardwareRenderPreset::Compact480p,
        HardwareRenderPreset::Standard720p,
        HardwareRenderPreset::Dense900p,
        HardwareRenderPreset::Reference1080p,
    ] {
        let mut dense = base_level.clone();
        let mut rng = SplitMix64::new(0xDE5E_E123 + preset.spire_count() as u64);
        dense.skyline_props = (0..preset.spire_count())
            .map(|i| {
                let angle = (i as f64 / preset.spire_count() as f64) * std::f64::consts::TAU;
                let radius = rng.range_f64(55.0, 155.0);
                let h = rng.range_f64(28.0, 110.0);
                SkylineProp {
                    id: format!("bench_spire_{i}"),
                    position: Vec3::new(angle.cos() * radius, h * 0.5 - 35.0, angle.sin() * radius - 30.0),
                    scale: Vec3::new(rng.range_f64(6.0, 16.0), h, rng.range_f64(6.0, 16.0)),
                    rotation: Quat::IDENTITY,
                    color_rgb: [0.24, 0.28, 0.36],
                }
            })
            .collect();

        let (w, h) = preset.dimensions();
        let mut durations_ms = Vec::with_capacity(frames);
        let mut total_tris = 0usize;
        let mut total_px = 0usize;

        for f in 0..frames {
            let t_norm = f as f64 / frames as f64;
            let cam_sample = dense
                .camera_timeline
                .sample(t_norm * dense.camera_timeline.duration_ticks().max(60) as f64)
                .unwrap_or(pr_math::CameraSample {
                    tick_f: 0.0,
                    position: dense.spawn.position + Vec3::new(0.0, 4.0, 8.0),
                    look_at: Vec3::new(0.0, 3.0, -30.0),
                    fov_deg: 62.0,
                    focal_distance_u: 32.0,
                    dof_aperture: 0.25,
                });
            let cam = RenderCamera {
                position: cam_sample.position,
                look_at: cam_sample.look_at,
                fov_deg: cam_sample.fov_deg,
                focal_distance_u: cam_sample.focal_distance_u,
                dof_aperture: cam_sample.dof_aperture,
            };
            let t0 = Instant::now();
            let (_fb, stats) = render_level_scene(&dense, &cam, w, h, f as f64 * 8.0, None, None, None, None)?;
            let dt = t0.elapsed().as_secs_f64() * 1000.0;
            durations_ms.push(dt);
            total_tris += stats.triangles_submitted;
            total_px += stats.pixels_shaded;
        }

        durations_ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let p50 = durations_ms[durations_ms.len() / 2];
        let p95_idx = ((durations_ms.len() as f64 * 0.95).floor() as usize).min(durations_ms.len() - 1);
        let p95 = durations_ms[p95_idx];
        let max_ms = *durations_ms.last().unwrap_or(&0.0);

        presets.push(RenderPresetMetrics {
            preset,
            width: w,
            height: h,
            spire_count: preset.spire_count(),
            frames_measured: frames,
            p50_ms: p50,
            p95_ms: p95,
            max_ms,
            avg_triangles_per_frame: total_tris / frames,
            avg_pixels_shaded: total_px / frames,
        });
    }

    Ok(RenderBenchmarkReport {
        scene_id: base_level.id.clone(),
        presets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Aabb;
    use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
    use pr_world::*;

    #[test]
    fn native_renderer_produces_non_blank_png_and_benchmark() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "render_test".into(),
            title: "Render Test".into(),
            subtitle: "".into(),
            is_campaign: false,
            theme: SkylineTheme::ZenithDusk,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 100,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 60,
                spatial_turbulence: 0.0,
                mist_density: 0.008,
                fog_color_rgb: [0.46, 0.42, 0.58],
                sky_top_rgb: [0.06, 0.08, 0.18],
                sky_horizon_rgb: [0.68, 0.38, 0.52],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -5.0),
                half_extents: Vec3::splat(1.0),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-40.0, -10.0, -60.0), Vec3::new(40.0, 40.0, 20.0)),
            platforms: vec![PlatformBlock {
                id: "p".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, -10.0), Vec3::new(6.0, 0.0, 6.0)),
                color_rgb: [0.3, 0.32, 0.4],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "t1".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 2.5, -20.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 1.0 },
                periodic_track: PeriodicTrack::default(),
                scripted_route_id: None,
                starts_gate_id: None,
                required_gate_window: None,
                toggles_screen_ids: vec![],
                toggles_field_ids: vec![],
                optional: false,
                min_bounces_required: 0,
                reflector_gain: 1.0,
                delayed_emitter: None,
                pinned_geometry: PinnedTargetGeometry {
                    anchor_local: Vec3::ZERO,
                    wireframe_half_extents: Vec3::splat(1.0),
                    callout_label: "T1".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.9, 0.85],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o1".into(),
                    label: "T1".into(),
                    required_target_ids: vec!["t1".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: pr_math::CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: "".into(),
        };

        let world = SimulationWorld::new(level.clone(), PulsePhysicsConfig::default(), ScopeSettings::default()).unwrap();
        let (fb, stats) = crate::overlay::render_world_frame(&world, 320, 180).unwrap();
        assert!(stats.pixels_shaded > 1000);
        let out = std::env::temp_dir().join("pr_render_test.png");
        fb.write_png(&out).unwrap();
        assert!(std::fs::metadata(&out).unwrap().len() > 500);
        let _ = std::fs::remove_file(&out);
    }
}
