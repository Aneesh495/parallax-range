use crate::builder::{AuthoredStage, ReferenceAction, ReferenceSolutionPlan, make_standard_skyline, weather_preset};
use pr_math::{Aabb, CameraKeyframe, CameraTimeline, EasingCurve, Quat, SplitMix64, Vec3};
use pr_world::*;

/// Practice drill archetypes excluded from the 36-level campaign count.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PracticeKind {
    WindDriftLane,
    MovingDroneLane,
    ReflectorBounceLane,
    DelayedResonatorLane,
}

/// Deterministically generates a procedural practice lane (`is_campaign: false`) from `seed` and `kind`.
pub fn generate_practice_lane(seed: u64, kind: PracticeKind) -> AuthoredStage {
    let mut rng = SplitMix64::new(seed);
    let range_u = rng.range_f64(24.0, 44.0);
    let lateral = rng.range_f64(-6.0, 6.0);
    let height = rng.range_f64(2.0, 6.5);

    let (theme, wind_x, labels, targets, actions) = match kind {
        PracticeKind::WindDriftLane => {
            let wx = rng.range_f64(4.0, 9.5) * if seed % 2 == 0 { 1.0 } else { -1.0 };
            let t = TargetEntity {
                id: "prac_sensor".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(lateral, height, -range_u),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 0.9 },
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
                    wireframe_half_extents: Vec3::splat(0.95),
                    callout_label: "PRAC-W".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.25, 0.85, 0.92],
            };
            (
                SkylineTheme::MistGantry,
                wx,
                vec![CoverageLabel::WindDriftCompensation, CoverageLabel::ZoomAndZeroing],
                vec![t],
                vec![
                    ReferenceAction::AimAndFireTarget {
                        target_id: "prac_sensor".into(),
                        lead_ticks: 0,
                        hold_breath: true,
                    },
                    ReferenceAction::WalkToExit,
                ],
            )
        }
        PracticeKind::MovingDroneLane => {
            let period = 180u32;
            let amp = Vec3::new(rng.range_f64(4.0, 7.0), 0.6, 0.0);
            let t = TargetEntity {
                id: "prac_drone".into(),
                class: TargetClass::Drone,
                base_position: Vec3::new(0.0, height + 1.0, -range_u),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 0.95 },
                periodic_track: PeriodicTrack {
                    waveform: PeriodicWaveform::LinearShuttle {
                        amplitude: amp,
                        period_ticks: period,
                        phase_ticks: (seed % 90) as u32,
                    },
                    ..Default::default()
                },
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
                    callout_label: "PRAC-D".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.95, 0.52, 0.22],
            };
            (
                SkylineTheme::DawnViaduct,
                0.0,
                vec![CoverageLabel::MovingDroneLead],
                vec![t],
                vec![
                    ReferenceAction::AimAndFireTarget {
                        target_id: "prac_drone".into(),
                        lead_ticks: 18,
                        hold_breath: true,
                    },
                    ReferenceAction::WalkToExit,
                ],
            )
        }
        PracticeKind::ReflectorBounceLane => {
            let r_pos = Vec3::new(0.0, 2.2, -22.0);
            let s_pos = Vec3::new(14.0, 2.0, -22.0);
            let refl = TargetEntity {
                id: "prac_refl".into(),
                class: TargetClass::SurveyReflector,
                base_position: r_pos,
                base_orientation: Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_4),
                shape: TargetShape::PlateObb {
                    half_extents: Vec3::new(2.0, 2.0, 0.16),
                },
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
                    wireframe_half_extents: Vec3::new(2.0, 2.0, 0.2),
                    callout_label: "PRAC-R".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.96, 0.84, 0.28],
            };
            let sens = TargetEntity {
                id: "prac_bounced".into(),
                class: TargetClass::Sensor,
                base_position: s_pos,
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 1.15 },
                periodic_track: PeriodicTrack::default(),
                scripted_route_id: None,
                starts_gate_id: None,
                required_gate_window: None,
                toggles_screen_ids: vec![],
                toggles_field_ids: vec![],
                optional: false,
                min_bounces_required: 1,
                reflector_gain: 1.0,
                delayed_emitter: None,
                pinned_geometry: PinnedTargetGeometry {
                    anchor_local: Vec3::ZERO,
                    wireframe_half_extents: Vec3::splat(1.2),
                    callout_label: "PRAC-S".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.22, 0.92, 0.72],
            };
            (
                SkylineTheme::GlassRefractor,
                0.0,
                vec![CoverageLabel::SurveyReflectorBounce],
                vec![refl, sens],
                vec![
                    ReferenceAction::AimAndFireTarget {
                        target_id: "prac_refl".into(),
                        lead_ticks: 0,
                        hold_breath: true,
                    },
                    ReferenceAction::WaitTicks(40),
                    ReferenceAction::WalkToExit,
                ],
            )
        }
        PracticeKind::DelayedResonatorLane => {
            let trig = TargetEntity {
                id: "prac_delay".into(),
                class: TargetClass::DelayedCausalTrigger,
                base_position: Vec3::new(-4.0, 2.5, -20.0),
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
                delayed_emitter: Some(DelayedEmitterSpec {
                    delay_ticks: 36,
                    emit_direction: Vec3::new(1.0, 0.03, 0.0).normalized(),
                    emit_speed: 110.0,
                    emit_gravity_scale: 0.25,
                    muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
                }),
                pinned_geometry: PinnedTargetGeometry {
                    anchor_local: Vec3::ZERO,
                    wireframe_half_extents: Vec3::splat(1.0),
                    callout_label: "PRAC-DL".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.85, 0.42, 0.96],
            };
            let sens = TargetEntity {
                id: "prac_echo".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(12.0, 2.5, -20.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 1.1 },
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
                    wireframe_half_extents: Vec3::splat(1.1),
                    callout_label: "PRAC-EC".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.22, 0.92, 0.72],
            };
            (
                SkylineTheme::ZenithDusk,
                0.0,
                vec![CoverageLabel::DelayedCausalTrigger],
                vec![trig, sens],
                vec![
                    ReferenceAction::AimAndFireTarget {
                        target_id: "prac_delay".into(),
                        lead_ticks: 0,
                        hold_breath: true,
                    },
                    ReferenceAction::WaitTicks(75),
                    ReferenceAction::WalkToExit,
                ],
            )
        }
    };

    let req_id = targets.last().unwrap().id.clone();
    let mut weather = weather_preset(theme);
    weather.base_wind.x = wind_x;

    let id = format!("practice_{:?}_{}", kind, seed);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: id.clone(),
        title: format!("Practice Lane: {:?}", kind),
        subtitle: format!("Procedural drill seed {}", seed),
        is_campaign: false,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 0,
            index_in_chapter: 0,
            nominal_range_u: range_u,
            crosswind_magnitude: wind_x.abs(),
            timing_window_ticks: 0,
            reflector_hops: u32::from(kind == PracticeKind::ReflectorBounceLane),
            par_shots: 1,
            par_ticks: 240,
            pulse_capacitor_limit: None,
        },
        coverage_labels: labels,
        weather,
        spawn: SpawnPose {
            position: Vec3::new(0.0, 0.0, 4.0),
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -5.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Practice Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-50.0, -12.0, -80.0), Vec3::new(50.0, 40.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "prac_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -9.0), Vec3::new(8.0, 0.0, 8.0)),
            color_rgb: [0.27, 0.31, 0.36],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets,
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "prac_obj".into(),
                label: "Complete practice target".into(),
                required_target_ids: vec![req_id],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: CameraTimeline::new(
            "prac_cam",
            false,
            vec![CameraKeyframe {
                tick: 0,
                position: Vec3::new(0.0, 5.0, 10.0),
                look_at: Vec3::new(0.0, 2.0, -20.0),
                fov_deg: 62.0,
                focal_distance_u: 28.0,
                dof_aperture: 0.15,
                easing: EasingCurve::SmoothStep,
            }],
        ),
        skyline_props: make_standard_skyline(seed, theme),
        author_notes: "Procedural practice lane excluded from the 36 campaign levels.".into(),
    };

    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions,
            field_note: "Procedural drill lane".into(),
        },
    }
}
