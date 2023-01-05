use crate::builder::*;
use pr_math::{Aabb, Quat, Vec3};
use pr_world::*;

pub fn chapter_02_stages() -> Vec<AuthoredStage> {
    vec![
        stage_02_01(),
        stage_02_02(),
        stage_02_03(),
        stage_02_04(),
        stage_02_05(),
        stage_02_06(),
    ]
}

fn stage_02_01() -> AuthoredStage {
    let theme = SkylineTheme::MistGantry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::new(6.5, 0.0, 0.0);
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch02_01".into(),
        title: "Crosswind Drift".into(),
        subtitle: "Steady lateral windage compensation".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 2,
            index_in_chapter: 1,
            nominal_range_u: 44.0,
            crosswind_magnitude: 6.5,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 240,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::WindDriftCompensation,
            CoverageLabel::ZoomAndZeroing,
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
            label: "Gantry Elevator".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch02_01_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.27, 0.33, 0.39],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_sphere(
                "ch02_01_sensor",
                TargetClass::Sensor,
                Vec3::new(-2.0, 3.5, -36.0),
                0.9,
                "S-201",
                [0.20, 0.90, 0.85],
            ),
            make_target_plate(
                "ch02_01_banner",
                TargetClass::Banner,
                Vec3::new(5.0, 5.2, -46.0),
                Quat::IDENTITY,
                Vec3::new(1.2, 2.0, 0.16),
                "B-201",
                [0.92, 0.32, 0.44],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_wind_pair".into(),
                label: "Compensate +X crosswind for S-201 and B-201".into(),
                required_target_ids: vec!["ch02_01_sensor".into(), "ch02_01_banner".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch02_01", spawn, Vec3::new(2.0, 4.0, -40.0)),
        skyline_props: make_standard_skyline(201, theme),
        author_notes: "Steady +X crosswind deflects pulse arcs right; lead left into the wind.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_01_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_01_banner".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Aim upwind (-X) to counter +6.5 U/T2 crosswind drift.".into(),
        },
    }
}

fn stage_02_02() -> AuthoredStage {
    let theme = SkylineTheme::MistGantry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let weather = weather_preset(theme);

    let mut drone = make_target_sphere(
        "ch02_02_shuttle_drone",
        TargetClass::Drone,
        Vec3::new(0.0, 4.2, -32.0),
        1.0,
        "D-202",
        [0.95, 0.52, 0.25],
    );
    drone.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(7.5, 0.0, 0.0),
            period_ticks: 180,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch02_02".into(),
        title: "Shuttle Drone Lane".into(),
        subtitle: "Leading a patrolling drone across crosswind mist".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 2,
            index_in_chapter: 2,
            nominal_range_u: 40.0,
            crosswind_magnitude: 4.5,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 260,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MovingDroneLead,
            CoverageLabel::WindDriftCompensation,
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
            label: "Mist Span Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch02_02_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.27, 0.33, 0.39],
            restricted_contact: false,
        }],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            drone,
            make_target_sphere(
                "ch02_02_sensor",
                TargetClass::Sensor,
                Vec3::new(-6.0, 3.0, -40.0),
                0.9,
                "S-202",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_shuttle".into(),
                label: "Intercept shuttle drone D-202 and sensor S-202".into(),
                required_target_ids: vec![
                    "ch02_02_shuttle_drone".into(),
                    "ch02_02_sensor".into(),
                ],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch02_02", spawn, Vec3::new(0.0, 4.0, -34.0)),
        skyline_props: make_standard_skyline(202, theme),
        author_notes: "Teaches lead estimation on a linear-oscillating drone under crosswind.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_02_shuttle_drone".into(),
                    lead_ticks: 21,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_02_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Lead the horizontal shuttle drone by ~21 ticks of flight time.".into(),
        },
    }
}

fn stage_02_03() -> AuthoredStage {
    let theme = SkylineTheme::MistGantry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut weather = weather_preset(theme);
    weather.gust_amplitude = Vec3::new(3.2, 0.0, 0.0);

    let mut orbit_drone = make_target_sphere(
        "ch02_03_orbit_drone",
        TargetClass::Drone,
        Vec3::new(0.0, 5.5, -36.0),
        0.95,
        "D-203",
        [0.95, 0.52, 0.25],
    );
    orbit_drone.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::EllipticalOrbit {
            radius_a: Vec3::new(6.8, 0.0, 0.0),
            radius_b: Vec3::new(0.0, 2.2, 3.5),
            period_ticks: 210,
            phase_ticks: 25,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch02_03".into(),
        title: "Orbital Relay".into(),
        subtitle: "Elliptical drone orbit around central spire".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 2,
            index_in_chapter: 3,
            nominal_range_u: 44.0,
            crosswind_magnitude: 6.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 300,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MovingDroneLead,
            CoverageLabel::WindDriftCompensation,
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
            label: "Spire Catwalk".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch02_03_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.27, 0.33, 0.39],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch02_03_central_spire".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-1.8, -2.0, -37.8), Vec3::new(1.8, 7.5, -34.2)),
            color_rgb: [0.35, 0.39, 0.44],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            orbit_drone,
            make_target_sphere(
                "ch02_03_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(0.0, 9.6, -36.0),
                0.75,
                "OPT-3",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_orbit".into(),
                label: "Strike orbiting drone D-203 when clear of central spire".into(),
                required_target_ids: vec!["ch02_03_orbit_drone".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch02_03", spawn, Vec3::new(0.0, 5.5, -36.0)),
        skyline_props: make_standard_skyline(203, theme),
        author_notes: "Drone passes behind the central spire; wait for the open outer arc.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::WaitUntilTick(35),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_03_orbit_drone".into(),
                    lead_ticks: 24,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_03_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Wait until D-203 clears the spire silhouette, then lead the orbit arc.".into(),
        },
    }
}

fn stage_02_04() -> AuthoredStage {
    let theme = SkylineTheme::MistGantry;
    let spawn = Vec3::new(0.0, 0.0, 9.0);
    let weather = weather_preset(theme);

    let mut fig8 = make_target_sphere(
        "ch02_04_fig8_drone",
        TargetClass::Drone,
        Vec3::new(0.0, 5.0, -34.0),
        0.95,
        "D-204",
        [0.95, 0.52, 0.25],
    );
    fig8.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::FigureEight {
            amplitude_x: Vec3::new(6.5, 0.0, 0.0),
            amplitude_y: Vec3::new(0.0, 2.4, 0.0),
            period_ticks: 240,
            phase_ticks: 10,
        },
        ..Default::default()
    };

    let mut sway_banner = make_target_plate(
        "ch02_04_sway_banner",
        TargetClass::Banner,
        Vec3::new(-7.0, 5.8, -42.0),
        Quat::IDENTITY,
        Vec3::new(1.2, 2.2, 0.16),
        "B-204",
        [0.92, 0.32, 0.44],
    );
    sway_banner.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::PendulumSway {
            axis: Vec3::UNIT_Z,
            max_angle_rad: 0.38,
            arm_offset: Vec3::new(0.0, -2.5, 0.0),
            period_ticks: 140,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch02_04".into(),
        title: "Lissajous Spire".into(),
        subtitle: "Figure-eight drone and wind-swaying banner".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 2,
            index_in_chapter: 4,
            nominal_range_u: 50.0,
            crosswind_magnitude: 4.5,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 320,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MovingDroneLead,
            CoverageLabel::BannerHarmonicTiming,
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
            label: "Spire Bridge Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch02_04_south".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, 0.0), Vec3::new(6.0, 0.0, 12.0)),
                color_rgb: [0.27, 0.33, 0.39],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch02_04_north".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, -18.0), Vec3::new(6.0, 0.0, -2.5)),
                color_rgb: [0.30, 0.36, 0.42],
                restricted_contact: false,
            },
        ],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![fig8, sway_banner],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_lissajous".into(),
                label: "Hit figure-eight drone D-204 and pendulum banner B-204".into(),
                required_target_ids: vec![
                    "ch02_04_fig8_drone".into(),
                    "ch02_04_sway_banner".into(),
                ],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch02_04", spawn, Vec3::new(-2.0, 5.0, -38.0)),
        skyline_props: make_standard_skyline(204, theme),
        author_notes: "Tracks figure-eight vertical+horizontal velocities and banner pendulum apex.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_04_fig8_drone".into(),
                    lead_ticks: 24,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_04_sway_banner".into(),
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
            field_note: "Lead the Lissajous crossover and jump the mist bridge to the exit.".into(),
        },
    }
}

fn stage_02_05() -> AuthoredStage {
    let theme = SkylineTheme::MistGantry;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let weather = weather_preset(theme);

    let mut dwell_plate = make_target_plate(
        "ch02_05_dwell_plate",
        TargetClass::MechanicalPlate,
        Vec3::new(-4.5, 3.6, -34.0),
        Quat::IDENTITY,
        Vec3::new(1.3, 1.3, 0.18),
        "P-205",
        [0.85, 0.72, 0.32],
    );
    dwell_plate.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::DwellShuttle {
            offset: Vec3::new(9.0, 0.0, 0.0),
            move_ticks: 45,
            dwell_ticks: 40,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch02_05".into(),
        title: "Dwell Window Ridge".into(),
        subtitle: "Catching a dwell-shuttle plate between concrete piers".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 2,
            index_in_chapter: 5,
            nominal_range_u: 46.0,
            crosswind_magnitude: 4.5,
            timing_window_ticks: 40,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 300,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MovingDroneLead,
            CoverageLabel::WindDriftCompensation,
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
            label: "Ridge Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch02_05_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.27, 0.33, 0.39],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch02_05_left_pier".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-7.0, 0.0, -32.0), Vec3::new(-2.2, 7.0, -29.5)),
            color_rgb: [0.38, 0.42, 0.46],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            dwell_plate,
            make_target_sphere(
                "ch02_05_sensor",
                TargetClass::Sensor,
                Vec3::new(-12.5, 6.0, -48.0),
                0.95,
                "S-205",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_dwell".into(),
                label: "Strike P-205 during east dwell and S-205".into(),
                required_target_ids: vec![
                    "ch02_05_dwell_plate".into(),
                    "ch02_05_sensor".into(),
                ],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch02_05", spawn, Vec3::new(1.0, 4.0, -38.0)),
        skyline_props: make_standard_skyline(205, theme),
        author_notes: "Plate rests behind left pier at alpha=0, dwells in the open at alpha=1.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::WaitUntilTick(48),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_05_dwell_plate".into(),
                    lead_ticks: 22,
                    hold_breath: true,
                },
                ReferenceAction::CycleZoom(1),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_05_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Wait for P-205 to reach its east dwell window clear of the concrete pier.".into(),
        },
    }
}

fn stage_02_06() -> AuthoredStage {
    let theme = SkylineTheme::MistGantry;
    let spawn = Vec3::new(0.0, 0.0, 9.0);
    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::new(-7.0, 0.0, 0.0);
    weather.gust_amplitude = Vec3::new(2.4, 0.0, 0.0);
    weather.spatial_turbulence = 1.4;

    let mut d1 = make_target_sphere(
        "ch02_06_drone_a",
        TargetClass::Drone,
        Vec3::new(-4.0, 4.5, -30.0),
        0.95,
        "D-206A",
        [0.95, 0.52, 0.25],
    );
    d1.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(5.5, 0.5, 0.0),
            period_ticks: 160,
            phase_ticks: 15,
        },
        ..Default::default()
    };

    let mut d2 = make_target_sphere(
        "ch02_06_drone_b",
        TargetClass::Drone,
        Vec3::new(4.0, 6.2, -48.0),
        1.0,
        "D-206B",
        [0.95, 0.52, 0.25],
    );
    d2.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::FigureEight {
            amplitude_x: Vec3::new(5.5, 0.0, 0.0),
            amplitude_y: Vec3::new(0.0, 1.8, 0.0),
            period_ticks: 200,
            phase_ticks: 40,
        },
        ..Default::default()
    };

    let mut b = make_target_plate(
        "ch02_06_banner",
        TargetClass::Banner,
        Vec3::new(0.0, 8.0, -56.0),
        Quat::IDENTITY,
        Vec3::new(1.3, 2.2, 0.16),
        "B-206",
        [0.92, 0.32, 0.44],
    );
    b.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::PendulumSway {
            axis: Vec3::UNIT_Z,
            max_angle_rad: 0.32,
            arm_offset: Vec3::new(0.0, -2.5, 0.0),
            period_ticks: 150,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch02_06".into(),
        title: "Gantry Gale Assessment".into(),
        subtitle: "Turbulent crosswind shear across dual moving drones".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 2,
            index_in_chapter: 6,
            nominal_range_u: 64.0,
            crosswind_magnitude: 7.5,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 3,
            par_ticks: 400,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MovingDroneLead,
            CoverageLabel::WindDriftCompensation,
            CoverageLabel::BannerHarmonicTiming,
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
            label: "Foundry Elevator".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-60.0, -10.0, -95.0), Vec3::new(60.0, 50.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch02_06_south".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, 0.0), Vec3::new(6.0, 0.0, 12.0)),
                color_rgb: [0.27, 0.33, 0.39],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch02_06_north".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.5, -18.0), Vec3::new(6.0, 0.0, -2.5)),
                color_rgb: [0.30, 0.36, 0.42],
                restricted_contact: false,
            },
        ],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            d1,
            d2,
            b,
            make_target_sphere(
                "ch02_06_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(9.5, 9.5, -44.0),
                0.8,
                "OPT-4",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_drones".into(),
                    label: "Intercept moving drones D-206A and D-206B".into(),
                    required_target_ids: vec![
                        "ch02_06_drone_a".into(),
                        "ch02_06_drone_b".into(),
                    ],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_banner_final".into(),
                    label: "Hit storm banner B-206 under spatial wind shear".into(),
                    required_target_ids: vec!["ch02_06_banner".into()],
                    depends_on: vec!["obj_drones".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch02_06", spawn, Vec3::new(0.0, 6.0, -45.0)),
        skyline_props: make_standard_skyline(206, theme),
        author_notes: "Chapter 2 finale testing spatial wind turbulence and multi-target lead.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_06_drone_a".into(),
                    lead_ticks: 20,
                    hold_breath: true,
                },
                ReferenceAction::CycleZoom(1),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_06_drone_b".into(),
                    lead_ticks: 30,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_06_banner".into(),
                    lead_ticks: 35,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch02_06_prism".into(),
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
            field_note: "Lead each moving target against -7.0 U/T2 crosswind and jump the gantry gap.".into(),
        },
    }
}
