use crate::optics::{PulseStopReason, PulseTrace};
use pr_math::Vec3;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SpectacleBurstKind {
    MuzzlePulse,
    ReflectorSpark,
    TargetActivationRing,
    ScreenDeflectionRipple,
    DelayedResonatorBurst,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpectacleCue {
    pub kind: SpectacleBurstKind,
    pub world_pos: Vec3,
    pub tick: u32,
    pub radius_u: f32,
    pub color_rgb: [f32; 3],
}

/// Extracts deterministic visual spectacle cues from pulse traces when `spectacle_effects` is enabled.
pub fn extract_spectacle_cues(traces: &[PulseTrace], current_tick: u32, spectacle_enabled: bool) -> Vec<SpectacleCue> {
    if !spectacle_enabled {
        return Vec::new();
    }
    let mut cues = Vec::new();
    for tr in traces {
        if current_tick.saturating_sub(tr.fired_tick) <= 18 {
            cues.push(SpectacleCue {
                kind: if tr.is_delayed_emission {
                    SpectacleBurstKind::DelayedResonatorBurst
                } else {
                    SpectacleBurstKind::MuzzlePulse
                },
                world_pos: tr.origin,
                tick: tr.fired_tick,
                radius_u: 1.4,
                color_rgb: if tr.is_delayed_emission {
                    [0.86, 0.44, 0.98]
                } else {
                    [0.28, 0.94, 0.88]
                },
            });
        }
        for b in &tr.bounces {
            if current_tick.saturating_sub(b.tick) <= 24 {
                cues.push(SpectacleCue {
                    kind: SpectacleBurstKind::ReflectorSpark,
                    world_pos: b.point,
                    tick: b.tick,
                    radius_u: 2.1,
                    color_rgb: [0.98, 0.85, 0.28],
                });
            }
        }
        if let Some(PulseStopReason::ActivatedTarget(_)) = &tr.stop_reason {
            if let Some(last) = tr.points.last() {
                cues.push(SpectacleCue {
                    kind: SpectacleBurstKind::TargetActivationRing,
                    world_pos: last.position,
                    tick: last.tick_f.round() as u32,
                    radius_u: 2.8,
                    color_rgb: [0.25, 0.96, 0.56],
                });
            }
        }
        for occ in &tr.occlusions {
            if occ.kind == "ProtectiveScreen" && current_tick.saturating_sub(occ.tick) <= 24 {
                cues.push(SpectacleCue {
                    kind: SpectacleBurstKind::ScreenDeflectionRipple,
                    world_pos: occ.point,
                    tick: occ.tick,
                    radius_u: 1.8,
                    color_rgb: [0.98, 0.42, 0.28],
                });
            }
        }
    }
    cues
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PlayerInputFrame, PulsePhysicsConfig, ScopeSettings};
    use crate::diagnostics::summarize_pulse_trace;
    use crate::rangefinder::sample_scope_rangefinder;
    use crate::sim::SimulationWorld;
    use pr_math::{Aabb, CameraTimeline, Quat};
    use pr_world::*;

    #[test]
    fn rangefinder_diagnostics_and_spectacle_cues_work() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "rf_test".into(),
            title: "Rangefinder".into(),
            subtitle: "".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 25.0,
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
                mist_density: 0.0,
                fog_color_rgb: [0.5, 0.5, 0.6],
                sky_top_rgb: [0.2, 0.3, 0.5],
                sky_horizon_rgb: [0.6, 0.6, 0.6],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.0),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-30.0, -10.0, -50.0), Vec3::new(30.0, 30.0, 20.0)),
            platforms: vec![PlatformBlock {
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-5.0, -1.0, -5.0), Vec3::new(5.0, 0.0, 5.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "s1".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 1.65, -24.0),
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
                    callout_label: "S1".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.9, 0.85],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o1".into(),
                    label: "S1".into(),
                    required_target_ids: vec!["s1".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: "".into(),
        };

        let mut world = SimulationWorld::new(level, PulsePhysicsConfig::default(), ScopeSettings::default()).unwrap();
        let rf = sample_scope_rangefinder(&world);
        assert_eq!(rf.hit_id.as_deref(), Some("s1"));
        assert!((rf.distance_u - 23.0).abs() < 0.2);

        world.step_tick(&PlayerInputFrame {
            tick: 0,
            fire_pulse: true,
            hold_breath: true,
            absolute_yaw: Some(0.0),
            absolute_pitch: Some(0.025),
            ..Default::default()
        });
        for t in 1..25 {
            world.step_tick(&PlayerInputFrame {
                tick: t,
                ..Default::default()
            });
        }
        let summary = summarize_pulse_trace(&world.pulse_traces[0]);
        assert!(summary.arc_length_u > 15.0);
        let cues = extract_spectacle_cues(&world.pulse_traces, world.tick, true);
        assert!(!cues.is_empty());
        assert!(extract_spectacle_cues(&world.pulse_traces, world.tick, false).is_empty());
    }
}
