use crate::builder::*;
use pr_math::{Aabb, Obb, Quat, Vec3};
use pr_world::*;

pub fn chapter_05_stages() -> Vec<AuthoredStage> {
    vec![
        stage_05_01(),
        stage_05_02(),
        stage_05_03(),
        stage_05_04(),
        stage_05_05(),
        stage_05_06(),
    ]
}

fn stage_05_01() -> AuthoredStage {
    let theme = SkylineTheme::SodiumOverpass;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut sw = make_target_plate(
        "ch05_01_sw",
        TargetClass::PowerSwitch,
        Vec3::new(-8.0, 3.0, -22.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-501",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_501".into()];

    let mut drone = make_target_sphere(
        "ch05_01_drone",
        TargetClass::Drone,
        Vec3::new(4.0, 4.2, -38.0),
        0.95,
        "D-501",
        [0.95, 0.52, 0.25],
    );
    drone.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(4.5, 0.0, 0.0),
            period_ticks: 160,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch05_01".into(),
        title: "Capacitor Discipline".into(),
        subtitle: "Strict 3-shot pulse capacitor cap under crosswind".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 5,
            index_in_chapter: 1,
            nominal_range_u: 48.0,
            crosswind_magnitude: 6.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 3,
            par_ticks: 280,
            pulse_capacitor_limit: Some(3),
        },
        coverage_labels: vec![
            CoverageLabel::ResourceCapPar,
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::WindDriftCompensation,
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
            label: "Capacitor Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch05_01_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.30, 0.27, 0.24],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![ProtectiveScreen {
            id: "scr_501".into(),
            obb: Obb::new(
                Vec3::new(4.0, 4.2, -31.0),
                Vec3::new(6.0, 3.8, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![
            sw,
            drone,
            make_target_sphere(
                "ch05_01_sensor",
                TargetClass::Sensor,
                Vec3::new(-3.0, 5.5, -48.0),
                0.9,
                "S-501",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_cap_sw".into(),
                    label: "Drop scr_501 with SW-501".into(),
                    required_target_ids: vec!["ch05_01_sw".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_cap_targets".into(),
                    label: "Hit D-501 and S-501 within 3-shot capacitor limit".into(),
                    required_target_ids: vec![
                        "ch05_01_drone".into(),
                        "ch05_01_sensor".into(),
                    ],
                    depends_on: vec!["obj_cap_sw".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch05_01", spawn, Vec3::new(0.0, 4.5, -38.0)),
        skyline_props: make_standard_skyline(501, theme),
        author_notes: "Zero wasted pulses permitted with 3-shot capacitor cap.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_01_sw".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(22),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_01_drone".into(),
                    lead_ticks: 24,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_01_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Spend all three capacitor charges cleanly with zero misses.".into(),
        },
    }
}

fn stage_05_02() -> AuthoredStage {
    let theme = SkylineTheme::SodiumOverpass;
    let spawn = Vec3::new(-6.0, 0.0, 8.0);
    let vantage_east = Vec3::new(6.0, 0.0, -10.0);
    let eye_east = vantage_east + Vec3::new(0.0, 1.65, 0.0);
    let r_pos = Vec3::new(10.0, 2.5, -28.0);
    let s_pos = Vec3::new(-7.0, 2.2, -28.0);
    let r_rot = bisector_orientation_for_bounce(eye_east, r_pos, s_pos);

    let mut sw = make_target_plate(
        "ch05_02_sw",
        TargetClass::PowerSwitch,
        Vec3::new(-6.0, 3.0, -20.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-502",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_502".into()];

    let refl = make_target_plate(
        "ch05_02_refl",
        TargetClass::SurveyReflector,
        r_pos,
        r_rot,
        Vec3::new(2.5, 2.5, 0.16),
        "R-502",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch05_02_sensor",
        TargetClass::Sensor,
        s_pos,
        1.3,
        "S-502",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch05_02".into(),
        title: "Split Vantage Overpass".into(),
        subtitle: "Switch from west roof, cross skybridge, bounce from east tower".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 5,
            index_in_chapter: 2,
            nominal_range_u: 44.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 1,
            par_shots: 2,
            par_ticks: 380,
            pulse_capacitor_limit: Some(3),
        },
        coverage_labels: vec![
            CoverageLabel::RooftopReposition,
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::ResourceCapPar,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(6.0, 1.0, -14.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "East Tower Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch05_02_west_pad".into(),
                bounds: Aabb::new(Vec3::new(-9.0, -1.5, 4.0), Vec3::new(-2.0, 0.0, 11.0)),
                color_rgb: [0.30, 0.27, 0.24],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch05_02_bridge".into(),
                bounds: Aabb::new(Vec3::new(-4.0, -1.5, -2.0), Vec3::new(8.0, 0.0, 5.0)),
                color_rgb: [0.34, 0.30, 0.27],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch05_02_east_pad".into(),
                bounds: Aabb::new(Vec3::new(2.0, -1.5, -17.0), Vec3::new(9.5, 0.0, -1.5)),
                color_rgb: [0.30, 0.27, 0.24],
                restricted_contact: false,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch05_02_west_shutter".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(-10.0, 0.0, -25.0), Vec3::new(-3.0, 7.0, -23.5)),
            color_rgb: [0.40, 0.35, 0.30],
            decorative_skyline: false,
        }],
        screens: vec![ProtectiveScreen {
            id: "scr_502".into(),
            obb: Obb::new(
                Vec3::new(10.0, 2.5, -21.0),
                Vec3::new(4.0, 4.0, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![sw, refl, sens],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_502_sw".into(),
                    label: "Flip SW-502 from west roof".into(),
                    required_target_ids: vec!["ch05_02_sw".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_502_refl".into(),
                    label: "Cross to east vantage and bounce R-502 into S-502".into(),
                    required_target_ids: vec!["ch05_02_sensor".into()],
                    depends_on: vec!["obj_502_sw".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch05_02", spawn, r_pos),
        skyline_props: make_standard_skyline(502, theme),
        author_notes: "Requires two distinct vantages connected by an elevated skybridge.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_02_sw".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::MoveTo {
                    destination: Vec3::new(6.0, 0.0, 1.0),
                    sprint: true,
                    jump_midway: false,
                },
                ReferenceAction::MoveTo {
                    destination: vantage_east,
                    sprint: true,
                    jump_midway: false,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_02_refl".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(35),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Lower scr_502 from the west roof, sprint to the east tower, then bounce into S-502.".into(),
        },
    }
}

fn stage_05_03() -> AuthoredStage {
    let theme = SkylineTheme::SodiumOverpass;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r_pos = Vec3::new(-8.0, 2.3, -22.0);
    let s_pos = Vec3::new(7.0, 1.9, -22.0);
    let r_rot = bisector_orientation_for_bounce(eye, r_pos, s_pos);

    let refl = make_target_plate(
        "ch05_03_refl",
        TargetClass::SurveyReflector,
        r_pos,
        r_rot,
        Vec3::new(2.5, 2.5, 0.16),
        "R-503",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch05_03_sensor",
        TargetClass::Sensor,
        s_pos,
        1.35,
        "S-503",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut drone = make_target_sphere(
        "ch05_03_drone",
        TargetClass::Drone,
        Vec3::new(0.0, 5.2, -38.0),
        0.95,
        "D-503",
        [0.95, 0.52, 0.25],
    );
    drone.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(5.5, 0.0, 0.0),
            period_ticks: 160,
            phase_ticks: 20,
        },
        ..Default::default()
    };

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::new(-2.0, 0.0, 0.0);
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch05_03".into(),
        title: "Crosswind Ricochet".into(),
        subtitle: "Wind-compensated reflector bank and rapid drone intercept".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 5,
            index_in_chapter: 3,
            nominal_range_u: 52.0,
            crosswind_magnitude: 2.0,
            timing_window_ticks: 0,
            reflector_hops: 1,
            par_shots: 2,
            par_ticks: 240,
            pulse_capacitor_limit: Some(3),
        },
        coverage_labels: vec![
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::MovingDroneLead,
            CoverageLabel::WindDriftCompensation,
            CoverageLabel::TimeWindowChallenge,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Ricochet Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch05_03_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.30, 0.27, 0.24],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch05_03_wall".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(3.0, 0.0, -16.0), Vec3::new(10.0, 6.5, -14.5)),
            color_rgb: [0.40, 0.35, 0.30],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![refl, sens, drone],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_503".into(),
                label: "Bounce into S-503 and intercept D-503 rapidly".into(),
                required_target_ids: vec!["ch05_03_sensor".into(), "ch05_03_drone".into()],
                depends_on: vec![],
                max_elapsed_ticks: Some(420),
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch05_03", spawn, Vec3::new(0.0, 4.0, -28.0)),
        skyline_props: make_standard_skyline(503, theme),
        author_notes: "Combines crosswind reflector bounce with moving drone intercept under par timer.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_03_refl".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_03_drone".into(),
                    lead_ticks: 24,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Lead wind onto R-503, immediately track D-503, and rush the exit.".into(),
        },
    }
}

fn stage_05_04() -> AuthoredStage {
    let theme = SkylineTheme::SodiumOverpass;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut gate = make_target_plate(
        "ch05_04_gate",
        TargetClass::MechanicalPlate,
        Vec3::new(-7.0, 3.0, -22.0),
        Quat::IDENTITY,
        Vec3::new(1.2, 1.2, 0.18),
        "G-504",
        [0.95, 0.78, 0.28],
    );
    gate.starts_gate_id = Some("gate_504".into());
    gate.toggles_screen_ids = vec!["scr_504".into()];

    let mut sens = make_target_sphere(
        "ch05_04_sensor",
        TargetClass::Sensor,
        Vec3::new(3.0, 4.0, -40.0),
        1.1,
        "S-504",
        [0.20, 0.90, 0.85],
    );
    sens.required_gate_window = Some(("gate_504".into(), 22, 95));

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch05_04".into(),
        title: "Refracted Gate Window".into(),
        subtitle: "Refracting lens behind a start-gated shutter".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 5,
            index_in_chapter: 4,
            nominal_range_u: 52.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 73,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 260,
            pulse_capacitor_limit: Some(3),
        },
        coverage_labels: vec![
            CoverageLabel::StartGatedSequence,
            CoverageLabel::RefractingFieldBend,
            CoverageLabel::ProtectiveScreenBypass,
            CoverageLabel::OptionalCollectible,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Lens Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch05_04_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.30, 0.27, 0.24],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch05_04_pillar".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(2.0, 0.0, -28.0), Vec3::new(5.0, 7.0, -25.0)),
            color_rgb: [0.38, 0.34, 0.30],
            decorative_skyline: false,
        }],
        screens: vec![ProtectiveScreen {
            id: "scr_504".into(),
            obb: Obb::new(
                Vec3::new(-1.0, 4.0, -20.0),
                Vec3::new(5.0, 3.8, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![RefractingField {
            id: "rf_504".into(),
            bounds: Aabb::new(Vec3::new(-6.0, 0.0, -36.0), Vec3::new(1.5, 8.0, -21.0)),
            initially_active: true,
            refractive_index_i: 1.32,
            deflection_accel: Vec3::new(320.0, 12.0, 0.0),
            color_rgb: [0.32, 0.85, 0.96],
        }],
        targets: vec![
            gate,
            sens,
            make_target_sphere(
                "ch05_04_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(8.5, 7.0, -34.0),
                0.75,
                "OPT-8",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_504_gate".into(),
                    label: "Start gate_504 and drop scr_504".into(),
                    required_target_ids: vec!["ch05_04_gate".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_504_core".into(),
                    label: "Curve through rf_504 into S-504 during gate window".into(),
                    required_target_ids: vec!["ch05_04_sensor".into()],
                    depends_on: vec!["obj_504_gate".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch05_04", spawn, Vec3::new(0.0, 4.0, -30.0)),
        skyline_props: make_standard_skyline(504, theme),
        author_notes: "Gate plate simultaneously opens the screen and starts the timing clock.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_04_gate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitGateElapsed {
                    gate_id: "gate_504".into(),
                    offset_ticks: 24,
                },
                ReferenceAction::AimAndFirePoint {
                    point: Vec3::new(-2.8, 3.6, -28.0),
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_04_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Hit G-504, thread rf_504 on timing, then collect OPT-8 with the spare charge.".into(),
        },
    }
}

fn stage_05_05() -> AuthoredStage {
    let theme = SkylineTheme::SodiumOverpass;
    let spawn = Vec3::new(-6.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r1_pos = Vec3::new(-7.0, 1.8, -20.0);
    let r2_pos = Vec3::new(7.0, 1.5, -20.0);
    let s_pos = Vec3::new(7.0, 1.1, -35.0);

    let mut sw = make_target_plate(
        "ch05_05_sw",
        TargetClass::PowerSwitch,
        Vec3::new(6.0, 3.2, -12.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-505",
        [0.25, 0.92, 0.45],
    );
    sw.starts_gate_id = Some("rail_505".into());
    sw.toggles_screen_ids = vec!["scr_505".into()];

    let r1 = make_target_plate(
        "ch05_05_r1",
        TargetClass::SurveyReflector,
        r1_pos,
        bisector_orientation_for_bounce(eye, r1_pos, r2_pos),
        Vec3::new(2.6, 2.6, 0.16),
        "R-505A",
        [0.95, 0.84, 0.28],
    );
    let r2 = make_target_plate(
        "ch05_05_r2",
        TargetClass::SurveyReflector,
        r2_pos,
        bisector_orientation_for_bounce(r1_pos, r2_pos, s_pos),
        Vec3::new(2.8, 2.8, 0.16),
        "R-505B",
        [0.95, 0.84, 0.28],
    );

    let mut rail_sensor = make_target_sphere(
        "ch05_05_sensor",
        TargetClass::Sensor,
        Vec3::new(13.0, 1.1, -35.0),
        1.7,
        "S-505",
        [0.20, 0.90, 0.85],
    );
    rail_sensor.min_bounces_required = 2;
    rail_sensor.scripted_route_id = Some("route_505".into());

    let route = ScriptedRoute {
        id: "route_505".into(),
        trigger_source_id: "rail_505".into(),
        loop_after_trigger: false,
        total_duration_ticks: 90,
        waypoints: vec![
            ScriptedWaypoint {
                tick_offset: 0,
                position_offset: Vec3::ZERO,
                rotation_offset: Quat::IDENTITY,
            },
            ScriptedWaypoint {
                tick_offset: 40,
                position_offset: Vec3::new(-6.0, 0.0, 0.0),
                rotation_offset: Quat::IDENTITY,
            },
            ScriptedWaypoint {
                tick_offset: 90,
                position_offset: Vec3::new(-6.0, 0.0, 0.0),
                rotation_offset: Quat::IDENTITY,
            },
        ],
    };

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch05_05".into(),
        title: "Noncontact Relay Run".into(),
        subtitle: "Scripted rail alignment + 2-hop mirror + noncontact perimeter".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 5,
            index_in_chapter: 5,
            nominal_range_u: 60.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 50,
            reflector_hops: 2,
            par_shots: 2,
            par_ticks: 300,
            pulse_capacitor_limit: Some(4),
        },
        coverage_labels: vec![
            CoverageLabel::NoncontactConstraint,
            CoverageLabel::ScriptedMechanicalRoute,
            CoverageLabel::MultiReflectorChain,
            CoverageLabel::ResourceCapPar,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(-6.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Relay Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch05_05_safe_west".into(),
                bounds: Aabb::new(Vec3::new(-9.0, -1.5, -10.0), Vec3::new(-3.0, 0.0, 11.0)),
                color_rgb: [0.30, 0.27, 0.24],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch05_05_restricted_east".into(),
                bounds: Aabb::new(Vec3::new(-2.8, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
                color_rgb: [0.68, 0.24, 0.28],
                restricted_contact: true,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch05_05_shield_wall".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(0.0, 0.0, -27.0), Vec3::new(5.2, 6.5, -25.5)),
            color_rgb: [0.40, 0.35, 0.30],
            decorative_skyline: false,
        }],
        screens: vec![ProtectiveScreen {
            id: "scr_505".into(),
            obb: Obb::new(
                Vec3::new(0.0, 2.5, -20.0),
                Vec3::new(0.2, 3.5, 4.0),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![sw, r1, r2, rail_sensor],
        scripted_routes: vec![route],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_505_rail".into(),
                    label: "Flip SW-505 to align S-505 rail and open scr_505".into(),
                    required_target_ids: vec!["ch05_05_sw".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: true,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_505_chain".into(),
                    label: "Chain R-505A -> R-505B into aligned S-505".into(),
                    required_target_ids: vec!["ch05_05_sensor".into()],
                    depends_on: vec!["obj_505_rail".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: true,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch05_05", spawn, Vec3::new(0.0, 2.5, -22.0)),
        skyline_props: make_standard_skyline(505, theme),
        author_notes: "S-505 moves into the reflector focal point only after SW-505 activates route_505.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_05_sw".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitGateElapsed {
                    gate_id: "rail_505".into(),
                    offset_ticks: 45,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_05_r1".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(55),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Wait for S-505 to rail-dock at (7, 1.9, -35), then send the 2-hop mirror pulse.".into(),
        },
    }
}

fn stage_05_06() -> AuthoredStage {
    let theme = SkylineTheme::SodiumOverpass;
    let spawn = Vec3::new(0.0, 0.0, 9.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r_pos = Vec3::new(-9.0, 2.4, -22.0);
    let s_pos = Vec3::new(8.0, 2.0, -22.0);

    let mut sw = make_target_plate(
        "ch05_06_sw",
        TargetClass::PowerSwitch,
        Vec3::new(8.0, 3.6, -15.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-506",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_506".into()];

    let mut drone = make_target_sphere(
        "ch05_06_drone",
        TargetClass::Drone,
        Vec3::new(0.0, 5.2, -34.0),
        1.0,
        "D-506",
        [0.95, 0.52, 0.25],
    );
    drone.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(6.0, 0.0, 0.0),
            period_ticks: 180,
            phase_ticks: 10,
        },
        ..Default::default()
    };

    let mut banner = make_target_plate(
        "ch05_06_banner",
        TargetClass::Banner,
        Vec3::new(-8.5, 6.8, -46.0),
        Quat::IDENTITY,
        Vec3::new(1.4, 2.2, 0.16),
        "B-506",
        [0.92, 0.32, 0.44],
    );
    banner.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::PendulumSway {
            axis: Vec3::UNIT_Z,
            max_angle_rad: 0.28,
            arm_offset: Vec3::new(0.0, -2.5, 0.0),
            period_ticks: 150,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let refl = make_target_plate(
        "ch05_06_refl",
        TargetClass::SurveyReflector,
        r_pos,
        bisector_orientation_for_bounce(eye, r_pos, s_pos),
        Vec3::new(2.5, 2.5, 0.16),
        "R-506",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch05_06_sensor",
        TargetClass::Sensor,
        s_pos,
        1.35,
        "S-506",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::new(-1.5, 0.0, 0.0);
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch05_06".into(),
        title: "Overpass Convergence".into(),
        subtitle: "Resource-capped synthesis of switches, drones, banners, and reflectors".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 5,
            index_in_chapter: 6,
            nominal_range_u: 58.0,
            crosswind_magnitude: 1.5,
            timing_window_ticks: 0,
            reflector_hops: 1,
            par_shots: 4,
            par_ticks: 420,
            pulse_capacitor_limit: Some(5),
        },
        coverage_labels: vec![
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::MovingDroneLead,
            CoverageLabel::BannerHarmonicTiming,
            CoverageLabel::ResourceCapPar,
            CoverageLabel::OptionalCollectible,
            CoverageLabel::RooftopReposition,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -14.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Zenith Spire Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-60.0, -10.0, -95.0), Vec3::new(60.0, 50.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch05_06_south".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, 0.0), Vec3::new(6.0, 0.0, 12.0)),
                color_rgb: [0.30, 0.27, 0.24],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch05_06_north".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, -18.0), Vec3::new(6.0, 0.0, -2.5)),
                color_rgb: [0.34, 0.30, 0.27],
                restricted_contact: false,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch05_06_shutter".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(4.0, 0.0, -19.5), Vec3::new(11.0, 6.0, -18.2)),
            color_rgb: [0.40, 0.35, 0.30],
            decorative_skyline: false,
        }],
        screens: vec![ProtectiveScreen {
            id: "scr_506".into(),
            obb: Obb::new(
                Vec3::new(0.0, 5.5, -40.0),
                Vec3::new(6.0, 4.0, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![
            sw,
            drone,
            banner,
            refl,
            sens,
            make_target_sphere(
                "ch05_06_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(-9.0, 8.2, -36.0),
                0.8,
                "OPT-9",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_506_sw".into(),
                    label: "Drop scr_506 via SW-506".into(),
                    required_target_ids: vec!["ch05_06_sw".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_506_main".into(),
                    label: "Clear D-506, B-506, and bounced S-506 within 5-shot cap".into(),
                    required_target_ids: vec![
                        "ch05_06_drone".into(),
                        "ch05_06_banner".into(),
                        "ch05_06_sensor".into(),
                    ],
                    depends_on: vec!["obj_506_sw".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch05_06", spawn, Vec3::new(0.0, 5.0, -34.0)),
        skyline_props: make_standard_skyline(506, theme),
        author_notes: "Chapter 5 capstone combining 4 required targets + 1 optional prism in 5 charges.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_06_sw".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_06_refl".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_06_drone".into(),
                    lead_ticks: 22,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_06_banner".into(),
                    lead_ticks: 28,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch05_06_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::MoveTo {
                    destination: Vec3::new(0.0, 0.0, -9.0),
                    sprint: true,
                    jump_midway: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Hit SW-506 first, bounce R-506, intercept D-506 and B-506, grab OPT-9, jump span.".into(),
        },
    }
}
