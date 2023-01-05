use crate::builder::*;
use pr_math::{Aabb, Obb, Quat, Vec3};
use pr_world::*;

pub fn chapter_03_stages() -> Vec<AuthoredStage> {
    vec![
        stage_03_01(),
        stage_03_02(),
        stage_03_03(),
        stage_03_04(),
        stage_03_05(),
        stage_03_06(),
    ]
}

fn stage_03_01() -> AuthoredStage {
    let theme = SkylineTheme::AmberFoundry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut sw = make_target_plate(
        "ch03_01_switch",
        TargetClass::PowerSwitch,
        Vec3::new(-9.0, 3.2, -22.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-301",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_301".into()];

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch03_01".into(),
        title: "Circuit Breaker".into(),
        subtitle: "Power switch drops protective shutter screen".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 3,
            index_in_chapter: 1,
            nominal_range_u: 38.0,
            crosswind_magnitude: 3.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 240,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::ProtectiveScreenBypass,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Foundry Gate".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch03_01_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.33, 0.28, 0.26],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![ProtectiveScreen {
            id: "scr_301".into(),
            obb: Obb::new(
                Vec3::new(2.0, 3.5, -28.0),
                Vec3::new(5.5, 4.0, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![
            sw,
            make_target_sphere(
                "ch03_01_sensor",
                TargetClass::Sensor,
                Vec3::new(2.0, 3.5, -36.0),
                0.95,
                "S-301",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_power".into(),
                    label: "Hit power switch SW-301 to drop screen".into(),
                    required_target_ids: vec!["ch03_01_switch".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_core".into(),
                    label: "Pulse unshielded sensor S-301".into(),
                    required_target_ids: vec!["ch03_01_sensor".into()],
                    depends_on: vec!["obj_power".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch03_01", spawn, Vec3::new(0.0, 3.5, -30.0)),
        skyline_props: make_standard_skyline(301, theme),
        author_notes: "Direct shot to S-301 is blocked by protective screen scr_301 until SW-301 flips.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_01_switch".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(22),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_01_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Trip SW-301 first, wait for pulse impact to lower scr_301, then fire at S-301.".into(),
        },
    }
}

fn stage_03_02() -> AuthoredStage {
    let theme = SkylineTheme::AmberFoundry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut gate = make_target_plate(
        "ch03_02_gate_plate",
        TargetClass::MechanicalPlate,
        Vec3::new(-5.0, 3.2, -26.0),
        Quat::IDENTITY,
        Vec3::new(1.2, 1.2, 0.18),
        "G-302",
        [0.95, 0.78, 0.28],
    );
    gate.starts_gate_id = Some("gate_302".into());

    let mut timed_sensor = make_target_sphere(
        "ch03_02_timed_sensor",
        TargetClass::Sensor,
        Vec3::new(5.5, 4.0, -34.0),
        0.95,
        "S-302",
        [0.20, 0.90, 0.85],
    );
    timed_sensor.required_gate_window = Some(("gate_302".into(), 18, 90));

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch03_02".into(),
        title: "Start-Gate Foundry".into(),
        subtitle: "Start-gated timing window sequence".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 3,
            index_in_chapter: 2,
            nominal_range_u: 40.0,
            crosswind_magnitude: 3.0,
            timing_window_ticks: 72,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 260,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::StartGatedSequence,
            CoverageLabel::TimeWindowChallenge,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Gate Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch03_02_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.33, 0.28, 0.26],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![gate, timed_sensor],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_start".into(),
                    label: "Start gate_302 via plate G-302".into(),
                    required_target_ids: vec!["ch03_02_gate_plate".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_window".into(),
                    label: "Hit S-302 within [18..=90] ticks of gate start".into(),
                    required_target_ids: vec!["ch03_02_timed_sensor".into()],
                    depends_on: vec!["obj_start".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch03_02", spawn, Vec3::new(0.0, 3.6, -30.0)),
        skyline_props: make_standard_skyline(302, theme),
        author_notes: "S-302 only accepts hits within 18..=90 ticks after G-302 initiates gate_302.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_02_gate_plate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitGateElapsed {
                    gate_id: "gate_302".into(),
                    offset_ticks: 20,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_02_timed_sensor".into(),
                    lead_ticks: 22,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Hit G-302, wait 20 ticks, then fire immediately so S-302 is struck mid-window.".into(),
        },
    }
}

fn stage_03_03() -> AuthoredStage {
    let theme = SkylineTheme::AmberFoundry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut sw = make_target_plate(
        "ch03_03_switch",
        TargetClass::PowerSwitch,
        Vec3::new(-7.0, 3.0, -24.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-303",
        [0.25, 0.92, 0.45],
    );
    sw.starts_gate_id = Some("rail_303".into());

    let mut rail_drone = make_target_sphere(
        "ch03_03_rail_drone",
        TargetClass::Drone,
        Vec3::new(0.0, 4.2, -36.0),
        1.0,
        "D-303",
        [0.95, 0.52, 0.25],
    );
    rail_drone.scripted_route_id = Some("route_303".into());

    let route = ScriptedRoute {
        id: "route_303".into(),
        trigger_source_id: "rail_303".into(),
        loop_after_trigger: false,
        total_duration_ticks: 140,
        waypoints: vec![
            ScriptedWaypoint {
                tick_offset: 0,
                position_offset: Vec3::ZERO,
                rotation_offset: Quat::IDENTITY,
            },
            ScriptedWaypoint {
                tick_offset: 70,
                position_offset: Vec3::new(10.0, 2.0, 0.0),
                rotation_offset: Quat::IDENTITY,
            },
            ScriptedWaypoint {
                tick_offset: 140,
                position_offset: Vec3::new(10.0, 2.0, 0.0),
                rotation_offset: Quat::IDENTITY,
            },
        ],
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch03_03".into(),
        title: "Rail Carriage Timing".into(),
        subtitle: "Scripted mechanical rail emerges from foundry cover".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 3,
            index_in_chapter: 3,
            nominal_range_u: 44.0,
            crosswind_magnitude: 3.0,
            timing_window_ticks: 70,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 300,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::ScriptedMechanicalRoute,
            CoverageLabel::PowerSwitchCircuit,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Rail Deck Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch03_03_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.33, 0.28, 0.26],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch03_03_bulkhead".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(-4.5, 0.0, -32.0), Vec3::new(4.5, 8.0, -30.0)),
            color_rgb: [0.44, 0.36, 0.32],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![sw, rail_drone],
        scripted_routes: vec![route],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_rail_start".into(),
                    label: "Activate rail carriage via SW-303".into(),
                    required_target_ids: vec!["ch03_03_switch".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_rail_hit".into(),
                    label: "Intercept D-303 once carriage clears bulkhead".into(),
                    required_target_ids: vec!["ch03_03_rail_drone".into()],
                    depends_on: vec!["obj_rail_start".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch03_03", spawn, Vec3::new(3.0, 4.5, -34.0)),
        skyline_props: make_standard_skyline(303, theme),
        author_notes: "D-303 rests behind a steel bulkhead until SW-303 triggers its mechanical rail.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_03_switch".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitGateElapsed {
                    gate_id: "rail_303".into(),
                    offset_ticks: 75,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_03_rail_drone".into(),
                    lead_ticks: 24,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Start the rail carriage, wait 75 ticks for it to clear the bulkhead, then fire.".into(),
        },
    }
}

fn stage_03_04() -> AuthoredStage {
    let theme = SkylineTheme::AmberFoundry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch03_04".into(),
        title: "Thin Louver Slats".into(),
        subtitle: "Threading narrow gaps past thin architectural slats".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 3,
            index_in_chapter: 4,
            nominal_range_u: 46.0,
            crosswind_magnitude: 3.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 280,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::ZoomAndZeroing,
            CoverageLabel::ProtectiveScreenBypass,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Louver Span Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch03_04_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.33, 0.28, 0.26],
            restricted_contact: false,
        }],
        obstacles: vec![
            ObstacleBlock {
                id: "ch03_04_louver_low".into(),
                kind: ObstacleKind::ThinLouver,
                bounds: Aabb::new(Vec3::new(-8.0, 0.0, -24.0), Vec3::new(8.0, 2.2, -23.88)),
                color_rgb: [0.46, 0.39, 0.34],
                decorative_skyline: false,
            },
            ObstacleBlock {
                id: "ch03_04_louver_high".into(),
                kind: ObstacleKind::ThinLouver,
                bounds: Aabb::new(Vec3::new(-8.0, 5.2, -24.0), Vec3::new(8.0, 8.5, -23.88)),
                color_rgb: [0.46, 0.39, 0.34],
                decorative_skyline: false,
            },
        ],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_sphere(
                "ch03_04_sensor_a",
                TargetClass::Sensor,
                Vec3::new(-4.0, 3.6, -38.0),
                0.85,
                "S-304A",
                [0.20, 0.90, 0.85],
            ),
            make_target_plate(
                "ch03_04_plate_b",
                TargetClass::MechanicalPlate,
                Vec3::new(4.5, 3.8, -46.0),
                Quat::IDENTITY,
                Vec3::new(1.1, 1.1, 0.16),
                "P-304B",
                [0.85, 0.72, 0.32],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_louver".into(),
                label: "Thread the 3.0 U louver slot to activate S-304A and P-304B".into(),
                required_target_ids: vec![
                    "ch03_04_sensor_a".into(),
                    "ch03_04_plate_b".into(),
                ],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch03_04", spawn, Vec3::new(0.0, 3.7, -34.0)),
        skyline_props: make_standard_skyline(304, theme),
        author_notes: "0.12 U thick louver slats test continuous swept collision without tunneling.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::CycleZoom(1),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_04_sensor_a".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_04_plate_b".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Zero precisely so the pulse arc passes cleanly through the louver aperture.".into(),
        },
    }
}

fn stage_03_05() -> AuthoredStage {
    let theme = SkylineTheme::AmberFoundry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut sw_a = make_target_plate(
        "ch03_05_sw_a",
        TargetClass::PowerSwitch,
        Vec3::new(-9.0, 3.0, -22.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-A",
        [0.25, 0.92, 0.45],
    );
    sw_a.toggles_screen_ids = vec!["scr_305_a".into()];

    let mut sw_b = make_target_plate(
        "ch03_05_sw_b",
        TargetClass::PowerSwitch,
        Vec3::new(9.0, 3.0, -22.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-B",
        [0.25, 0.92, 0.45],
    );
    sw_b.toggles_screen_ids = vec!["scr_305_b".into()];

    let mut sens = make_target_sphere(
        "ch03_05_sensor",
        TargetClass::Sensor,
        Vec3::new(0.0, 3.8, -42.0),
        0.95,
        "S-305",
        [0.20, 0.90, 0.85],
    );
    sens.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(4.0, 0.0, 0.0),
            period_ticks: 180,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch03_05".into(),
        title: "Dual Shutter Lock".into(),
        subtitle: "Paired circuit switches guarding an oscillating sensor".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 3,
            index_in_chapter: 5,
            nominal_range_u: 50.0,
            crosswind_magnitude: 3.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 3,
            par_ticks: 340,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::ProtectiveScreenBypass,
            CoverageLabel::MovingDroneLead,
            CoverageLabel::OptionalCollectible,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Shutter Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch03_05_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.33, 0.28, 0.26],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![
            ProtectiveScreen {
                id: "scr_305_a".into(),
                obb: Obb::new(
                    Vec3::new(0.0, 3.8, -32.0),
                    Vec3::new(6.5, 3.8, 0.2),
                    Quat::IDENTITY,
                ),
                initially_active: true,
                color_rgb: [0.95, 0.45, 0.22],
            },
            ProtectiveScreen {
                id: "scr_305_b".into(),
                obb: Obb::new(
                    Vec3::new(0.0, 3.8, -35.0),
                    Vec3::new(6.5, 3.8, 0.2),
                    Quat::IDENTITY,
                ),
                initially_active: true,
                color_rgb: [0.95, 0.55, 0.18],
            },
        ],
        refracting_fields: vec![],
        targets: vec![
            sw_a,
            sw_b,
            sens,
            make_target_sphere(
                "ch03_05_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(0.0, 9.2, -40.0),
                0.75,
                "OPT-5",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_breakers".into(),
                    label: "Disable both protective shutters".into(),
                    required_target_ids: vec!["ch03_05_sw_a".into(), "ch03_05_sw_b".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_core_305".into(),
                    label: "Lead and hit oscillating sensor S-305".into(),
                    required_target_ids: vec!["ch03_05_sensor".into()],
                    depends_on: vec!["obj_breakers".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch03_05", spawn, Vec3::new(0.0, 4.0, -35.0)),
        skyline_props: make_standard_skyline(305, theme),
        author_notes: "Layered dual screens require both circuit breakers before pulsing S-305.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_05_sw_a".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_05_sw_b".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(26),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_05_sensor".into(),
                    lead_ticks: 26,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_05_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Open both shutters sequentially, then lead the exposed sensor.".into(),
        },
    }
}

fn stage_03_06() -> AuthoredStage {
    let theme = SkylineTheme::AmberFoundry;
    let spawn = Vec3::new(0.0, 0.0, 9.0);

    let mut sw = make_target_plate(
        "ch03_06_switch",
        TargetClass::PowerSwitch,
        Vec3::new(-8.0, 3.0, -22.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-306",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_306".into()];
    sw.starts_gate_id = Some("gate_306".into());

    let mut rail_plate = make_target_plate(
        "ch03_06_rail_plate",
        TargetClass::MechanicalPlate,
        Vec3::new(-6.0, 4.0, -34.0),
        Quat::IDENTITY,
        Vec3::new(1.3, 1.3, 0.18),
        "P-306",
        [0.85, 0.72, 0.32],
    );
    rail_plate.scripted_route_id = Some("route_306".into());
    rail_plate.required_gate_window = Some(("gate_306".into(), 35, 115));

    let mut final_sensor = make_target_sphere(
        "ch03_06_sensor",
        TargetClass::Sensor,
        Vec3::new(7.0, 4.5, -46.0),
        0.95,
        "S-306",
        [0.20, 0.90, 0.85],
    );
    final_sensor.required_gate_window = Some(("gate_306".into(), 45, 145));

    let route = ScriptedRoute {
        id: "route_306".into(),
        trigger_source_id: "gate_306".into(),
        loop_after_trigger: false,
        total_duration_ticks: 120,
        waypoints: vec![
            ScriptedWaypoint {
                tick_offset: 0,
                position_offset: Vec3::ZERO,
                rotation_offset: Quat::IDENTITY,
            },
            ScriptedWaypoint {
                tick_offset: 55,
                position_offset: Vec3::new(8.0, 1.5, 0.0),
                rotation_offset: Quat::IDENTITY,
            },
            ScriptedWaypoint {
                tick_offset: 120,
                position_offset: Vec3::new(8.0, 1.5, 0.0),
                rotation_offset: Quat::IDENTITY,
            },
        ],
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch03_06".into(),
        title: "Foundry Cadence Trial".into(),
        subtitle: "Combined power switch, scripted rail, and start-gated window".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 3,
            index_in_chapter: 6,
            nominal_range_u: 56.0,
            crosswind_magnitude: 3.2,
            timing_window_ticks: 80,
            reflector_hops: 0,
            par_shots: 3,
            par_ticks: 360,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::ProtectiveScreenBypass,
            CoverageLabel::StartGatedSequence,
            CoverageLabel::ScriptedMechanicalRoute,
            CoverageLabel::RooftopReposition,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -14.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Refractor Ward Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch03_06_south".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, 0.0), Vec3::new(6.0, 0.0, 12.0)),
                color_rgb: [0.33, 0.28, 0.26],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch03_06_north".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, -18.0), Vec3::new(6.0, 0.0, -2.5)),
                color_rgb: [0.36, 0.30, 0.28],
                restricted_contact: false,
            },
        ],
        obstacles: vec![],
        screens: vec![ProtectiveScreen {
            id: "scr_306".into(),
            obb: Obb::new(
                Vec3::new(7.0, 4.5, -39.0),
                Vec3::new(4.0, 3.8, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![sw, rail_plate, final_sensor],
        scripted_routes: vec![route],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_gate".into(),
                    label: "Flip SW-306 to start gate_306 and drop screen".into(),
                    required_target_ids: vec!["ch03_06_switch".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_cadence".into(),
                    label: "Hit rail plate P-306 and timed sensor S-306 within gate_306 window".into(),
                    required_target_ids: vec![
                        "ch03_06_rail_plate".into(),
                        "ch03_06_sensor".into(),
                    ],
                    depends_on: vec!["obj_gate".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch03_06", spawn, Vec3::new(0.0, 4.2, -36.0)),
        skyline_props: make_standard_skyline(306, theme),
        author_notes: "Chapter 3 finale combining start-gate, rail route, shutter screen, and bridge jump.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_06_switch".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitGateElapsed {
                    gate_id: "gate_306".into(),
                    offset_ticks: 45,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_06_rail_plate".into(),
                    lead_ticks: 22,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch03_06_sensor".into(),
                    lead_ticks: 28,
                    hold_breath: true,
                },
                ReferenceAction::MoveTo {
                    destination: Vec3::new(0.0, 0.0, -9.0),
                    sprint: true,
                    jump_midway: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Trip SW-306, track the moving rail plate in window, clear S-306, then cross the span.".into(),
        },
    }
}
