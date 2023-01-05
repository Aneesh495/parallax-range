use crate::builder::*;
use pr_math::{Aabb, Obb, Quat, Vec3};
use pr_world::*;

pub fn chapter_04_stages() -> Vec<AuthoredStage> {
    vec![
        stage_04_01(),
        stage_04_02(),
        stage_04_03(),
        stage_04_04(),
        stage_04_05(),
        stage_04_06(),
    ]
}

fn stage_04_01() -> AuthoredStage {
    let theme = SkylineTheme::GlassRefractor;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r_pos = Vec3::new(-9.0, 2.2, -22.0);
    let s_pos = Vec3::new(8.0, 1.8, -22.0);
    let r_rot = bisector_orientation_for_bounce(eye, r_pos, s_pos);

    let refl = make_target_plate(
        "ch04_01_refl",
        TargetClass::SurveyReflector,
        r_pos,
        r_rot,
        Vec3::new(2.4, 2.4, 0.16),
        "R-401",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch04_01_sensor",
        TargetClass::Sensor,
        s_pos,
        1.25,
        "S-401",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch04_01".into(),
        title: "First Survey Mirror".into(),
        subtitle: "Single-bounce reflector around a solid glass parapet".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 4,
            index_in_chapter: 1,
            nominal_range_u: 46.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 1,
            par_shots: 1,
            par_ticks: 200,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::BlockedEasyPath,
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
            label: "Mirror Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch04_01_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.24, 0.34, 0.40],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch04_01_blocker".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(2.5, 0.0, -16.0), Vec3::new(12.0, 7.0, -14.5)),
            color_rgb: [0.35, 0.42, 0.48],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![refl, sens],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_refl_1".into(),
                label: "Bounce pulse off R-401 into shielded sensor S-401".into(),
                required_target_ids: vec!["ch04_01_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch04_01", spawn, r_pos),
        skyline_props: make_standard_skyline(401, theme),
        author_notes: "Blocked direct path forces a 1-hop bounce via survey reflector R-401.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_01_refl".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(35),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Strike reflector R-401 to bank around the opaque east shutter.".into(),
        },
    }
}

fn stage_04_02() -> AuthoredStage {
    let theme = SkylineTheme::GlassRefractor;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch04_02".into(),
        title: "Prism Field Bend".into(),
        subtitle: "Refracting volume curves pulse arc around a tower".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 4,
            index_in_chapter: 2,
            nominal_range_u: 46.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 1,
            par_ticks: 220,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::RefractingFieldBend,
            CoverageLabel::BlockedEasyPath,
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
            label: "Prism Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch04_02_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.24, 0.34, 0.40],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch04_02_tower".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-2.2, 0.0, -25.0), Vec3::new(2.2, 8.0, -21.0)),
            color_rgb: [0.32, 0.38, 0.44],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![RefractingField {
            id: "rf_402".into(),
            bounds: Aabb::new(Vec3::new(-12.0, 0.0, -34.0), Vec3::new(-2.5, 9.0, -14.0)),
            initially_active: true,
            refractive_index_i: 1.35,
            deflection_accel: Vec3::new(124.0, 4.0, 0.0),
            color_rgb: [0.32, 0.85, 0.96],
        }],
        targets: vec![make_target_sphere(
            "ch04_02_drone",
            TargetClass::Drone,
            Vec3::new(0.0, 3.6, -50.0),
            1.45,
            "D-402",
            [0.95, 0.52, 0.25],
        )],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_refract".into(),
                label: "Bend pulse through prism field rf_402 around the central tower".into(),
                required_target_ids: vec!["ch04_02_drone".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch04_02", spawn, Vec3::new(-3.0, 3.6, -28.0)),
        skyline_props: make_standard_skyline(402, theme),
        author_notes: "Firing through the left refracting field bends the arc rightward behind the tower.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFirePoint {
                    point: Vec3::new(-5.2, 3.4, -22.0),
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(40),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Aim through the cyan refracting prism zone to curve behind the central tower.".into(),
        },
    }
}

fn stage_04_03() -> AuthoredStage {
    let theme = SkylineTheme::GlassRefractor;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r1_pos = Vec3::new(-9.0, 1.8, -20.0);
    let r2_pos = Vec3::new(9.0, 1.5, -20.0);
    let s_pos = Vec3::new(9.0, 1.0, -36.0);
    let r1_rot = bisector_orientation_for_bounce(eye, r1_pos, r2_pos);
    let r2_rot = bisector_orientation_for_bounce(r1_pos, r2_pos, s_pos);

    let r1 = make_target_plate(
        "ch04_03_r1",
        TargetClass::SurveyReflector,
        r1_pos,
        r1_rot,
        Vec3::new(2.6, 2.6, 0.16),
        "R-403A",
        [0.95, 0.84, 0.28],
    );
    let r2 = make_target_plate(
        "ch04_03_r2",
        TargetClass::SurveyReflector,
        r2_pos,
        r2_rot,
        Vec3::new(2.8, 2.8, 0.16),
        "R-403B",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch04_03_sensor",
        TargetClass::Sensor,
        s_pos,
        1.7,
        "S-403",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 2;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch04_03".into(),
        title: "Twin Reflector Corner".into(),
        subtitle: "Two-hop optical chain around courtyard wall".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 4,
            index_in_chapter: 3,
            nominal_range_u: 60.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 2,
            par_shots: 2,
            par_ticks: 260,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MultiReflectorChain,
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
            label: "Courtyard Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch04_03_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.24, 0.34, 0.40],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch04_03_baffle".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(1.5, 0.0, -25.0), Vec3::new(7.4, 7.0, -23.5)),
            color_rgb: [0.35, 0.42, 0.48],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            r1,
            r2,
            sens,
            make_target_sphere(
                "ch04_03_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(0.0, 7.8, -28.0),
                0.75,
                "OPT-6",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_two_hop".into(),
                label: "Chain R-403A -> R-403B -> S-403".into(),
                required_target_ids: vec!["ch04_03_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch04_03", spawn, Vec3::new(0.0, 3.0, -24.0)),
        skyline_props: make_standard_skyline(403, theme),
        author_notes: "S-403 requires >= 2 bounces before accepting activation.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_03_r1".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(50),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_03_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Hit R-403A cleanly to drive the two-bounce optical path into S-403.".into(),
        },
    }
}

fn stage_04_04() -> AuthoredStage {
    let theme = SkylineTheme::GlassRefractor;
    let spawn = Vec3::new(-6.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r_pos = Vec3::new(-6.0, 2.2, -22.0);
    let s_pos = Vec3::new(8.0, 1.8, -22.0);
    let r_rot = bisector_orientation_for_bounce(eye, r_pos, s_pos);

    let mut sw = make_target_plate(
        "ch04_04_sw",
        TargetClass::PowerSwitch,
        Vec3::new(6.0, 3.0, -16.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-404",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_404".into()];

    let refl = make_target_plate(
        "ch04_04_refl",
        TargetClass::SurveyReflector,
        r_pos,
        r_rot,
        Vec3::new(2.4, 2.4, 0.16),
        "R-404",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch04_04_sensor",
        TargetClass::Sensor,
        s_pos,
        1.25,
        "S-404",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch04_04".into(),
        title: "Noncontact Terrace".into(),
        subtitle: "Perimeter walkway with restricted central deck".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 4,
            index_in_chapter: 4,
            nominal_range_u: 46.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 1,
            par_shots: 2,
            par_ticks: 280,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::NoncontactConstraint,
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::PowerSwitchCircuit,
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
            label: "Perimeter Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch04_04_west_rim".into(),
                bounds: Aabb::new(Vec3::new(-9.0, -1.5, -10.0), Vec3::new(-3.0, 0.0, 11.0)),
                color_rgb: [0.24, 0.34, 0.40],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch04_04_restricted_center".into(),
                bounds: Aabb::new(Vec3::new(-2.8, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
                color_rgb: [0.68, 0.24, 0.28],
                restricted_contact: true,
            },
        ],
        obstacles: vec![],
        screens: vec![ProtectiveScreen {
            id: "scr_404".into(),
            obb: Obb::new(
                Vec3::new(2.0, 2.5, -22.0),
                Vec3::new(0.2, 3.5, 4.0),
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
                    id: "obj_noncontact_sw".into(),
                    label: "Keep off restricted red terrace and drop scr_404".into(),
                    required_target_ids: vec!["ch04_04_sw".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: true,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_noncontact_core".into(),
                    label: "Reflect into S-404 without stepping onto central deck".into(),
                    required_target_ids: vec!["ch04_04_sensor".into()],
                    depends_on: vec!["obj_noncontact_sw".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: true,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch04_04", spawn, Vec3::new(0.0, 2.5, -16.0)),
        skyline_props: make_standard_skyline(404, theme),
        author_notes: "Noncontact puzzle: stepping onto the red restricted terrace locks exit.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_04_sw".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(22),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_04_refl".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(35),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Stay on the west rim deck, drop scr_404, bounce via R-404, and exit north.".into(),
        },
    }
}

fn stage_04_05() -> AuthoredStage {
    let theme = SkylineTheme::GlassRefractor;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r_pos = Vec3::new(-8.0, 2.4, -22.0);
    let s_pos = Vec3::new(8.0, 2.0, -22.0);
    let r_rot = bisector_orientation_for_bounce(eye, r_pos, s_pos);

    let refl = make_target_plate(
        "ch04_05_refl",
        TargetClass::SurveyReflector,
        r_pos,
        r_rot,
        Vec3::new(2.5, 2.5, 0.16),
        "R-405",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch04_05_sensor",
        TargetClass::Sensor,
        s_pos,
        1.35,
        "S-405",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch04_05".into(),
        title: "Refracting Mirror Array".into(),
        subtitle: "Refracting field ahead of a survey reflector".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 4,
            index_in_chapter: 5,
            nominal_range_u: 48.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 1,
            par_shots: 1,
            par_ticks: 240,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::RefractingFieldBend,
            CoverageLabel::SurveyReflectorBounce,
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
            label: "Array Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -85.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch04_05_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.24, 0.34, 0.40],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch04_05_pillar".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(2.0, 0.0, -16.0), Vec3::new(10.0, 7.0, -14.5)),
            color_rgb: [0.34, 0.40, 0.46],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![RefractingField {
            id: "rf_405".into(),
            bounds: Aabb::new(Vec3::new(-14.0, 0.0, -18.0), Vec3::new(-4.0, 8.0, -11.0)),
            initially_active: true,
            refractive_index_i: 1.25,
            deflection_accel: Vec3::new(-10.0, 4.0, 0.0),
            color_rgb: [0.32, 0.85, 0.96],
        }],
        targets: vec![refl, sens],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_rf_refl".into(),
                label: "Bend through rf_405 onto R-405 to hit S-405".into(),
                required_target_ids: vec!["ch04_05_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch04_05", spawn, r_pos),
        skyline_props: make_standard_skyline(405, theme),
        author_notes: "Combines optical field bending with survey mirror reflection.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_05_refl".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(40),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Lead the refracting field pull so the pulse hits R-405 squarely.".into(),
        },
    }
}

fn stage_04_06() -> AuthoredStage {
    let theme = SkylineTheme::GlassRefractor;
    let spawn = Vec3::new(-5.0, 0.0, 8.0);
    let eye = spawn + Vec3::new(0.0, 1.65, 0.0);
    let r1_pos = Vec3::new(-10.0, 2.8, -20.0);
    let r2_pos = Vec3::new(9.0, 2.8, -20.0);
    let r3_pos = Vec3::new(9.0, 2.6, -38.0);
    let s_pos = Vec3::new(-6.0, 1.8, -38.0);

    let r1 = make_target_plate(
        "ch04_06_r1",
        TargetClass::SurveyReflector,
        r1_pos,
        bisector_orientation_for_bounce(eye, r1_pos, r2_pos + Vec3::new(0.0, 0.45, 0.0)),
        Vec3::new(2.8, 2.8, 0.16),
        "R-406A",
        [0.95, 0.84, 0.28],
    );
    let r2 = make_target_plate(
        "ch04_06_r2",
        TargetClass::SurveyReflector,
        r2_pos,
        bisector_orientation_for_bounce(r1_pos, r2_pos, r3_pos + Vec3::new(0.0, 0.65, 0.0)),
        Vec3::new(3.0, 3.0, 0.16),
        "R-406B",
        [0.95, 0.84, 0.28],
    );
    let r3 = make_target_plate(
        "ch04_06_r3",
        TargetClass::SurveyReflector,
        r3_pos,
        bisector_orientation_for_bounce(r2_pos, r3_pos, s_pos + Vec3::new(0.0, 1.1, 0.0)),
        Vec3::new(3.2, 3.2, 0.16),
        "R-406C",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch04_06_sensor",
        TargetClass::Sensor,
        s_pos,
        1.8,
        "S-406",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 3;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch04_06".into(),
        title: "Cathedral of Angles".into(),
        subtitle: "Three-hop reflector circuit with noncontact bridge".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 4,
            index_in_chapter: 6,
            nominal_range_u: 76.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 3,
            par_shots: 2,
            par_ticks: 320,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::MultiReflectorChain,
            CoverageLabel::NoncontactConstraint,
            CoverageLabel::OptionalCollectible,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(-5.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Sodium Overpass Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-60.0, -10.0, -90.0), Vec3::new(60.0, 50.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch04_06_west".into(),
                bounds: Aabb::new(Vec3::new(-9.0, -1.5, -10.0), Vec3::new(-1.5, 0.0, 11.0)),
                color_rgb: [0.24, 0.34, 0.40],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch04_06_east_restricted".into(),
                bounds: Aabb::new(Vec3::new(-1.2, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
                color_rgb: [0.68, 0.24, 0.28],
                restricted_contact: true,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch04_06_vault".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-9.0, 0.0, -30.0), Vec3::new(-2.0, 7.5, -28.0)),
            color_rgb: [0.34, 0.40, 0.46],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            r1,
            r2,
            r3,
            sens,
            make_target_sphere(
                "ch04_06_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(0.0, 9.0, -29.0),
                0.8,
                "OPT-7",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_three_hop".into(),
                label: "Chain R-406A -> R-406B -> R-406C -> S-406 while avoiding restricted deck".into(),
                required_target_ids: vec!["ch04_06_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: true,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch04_06", spawn, Vec3::new(0.0, 3.0, -29.0)),
        skyline_props: make_standard_skyline(406, theme),
        author_notes: "Chapter 4 assessment: 3-bounce reflector loop with noncontact constraint.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_06_r1".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(70),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch04_06_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Execute the three-mirror bank from the safe west terrace.".into(),
        },
    }
}
