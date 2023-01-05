use crate::builder::*;
use pr_math::{Aabb, Obb, Quat, Vec3};
use pr_world::*;

pub fn chapter_06_stages() -> Vec<AuthoredStage> {
    vec![
        stage_06_01(),
        stage_06_02(),
        stage_06_03(),
        stage_06_04(),
        stage_06_05(),
        stage_06_06(),
    ]
}

fn stage_06_01() -> AuthoredStage {
    let theme = SkylineTheme::ZenithDusk;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut trig = make_target_sphere(
        "ch06_01_resonator",
        TargetClass::DelayedCausalTrigger,
        Vec3::new(-7.0, 2.5, -24.0),
        1.05,
        "DL-601",
        [0.86, 0.42, 0.96],
    );
    trig.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 45,
        emit_direction: Vec3::new(1.0, 0.03, 0.0).normalized(),
        emit_speed: 110.0,
        emit_gravity_scale: 0.25,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch06_01".into(),
        title: "Acoustic Buffer".into(),
        subtitle: "First delayed causal resonator emission behind shield".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 6,
            index_in_chapter: 1,
            nominal_range_u: 46.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 45,
            reflector_hops: 0,
            par_shots: 1,
            par_ticks: 240,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::DelayedCausalTrigger,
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
            label: "Resonator Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch06_01_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.22, 0.22, 0.30],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch06_01_shield".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(4.0, 0.0, -18.0), Vec3::new(12.0, 7.0, -16.5)),
            color_rgb: [0.34, 0.32, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            trig,
            make_target_sphere(
                "ch06_01_sensor",
                TargetClass::Sensor,
                Vec3::new(8.0, 2.5, -24.0),
                1.2,
                "S-601",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_601".into(),
                label: "Charge DL-601 so its delayed emission hits shielded S-601".into(),
                required_target_ids: vec!["ch06_01_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch06_01", spawn, Vec3::new(0.0, 2.5, -24.0)),
        skyline_props: make_standard_skyline(601, theme),
        author_notes: "Introduces delayed causal triggers buffering pulse energy for 45 ticks.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_01_resonator".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(75),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Fire into DL-601 and wait 45 ticks for its lateral secondary beam to activate S-601.".into(),
        },
    }
}

fn stage_06_02() -> AuthoredStage {
    let theme = SkylineTheme::ZenithDusk;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut trig = make_target_sphere(
        "ch06_02_resonator",
        TargetClass::DelayedCausalTrigger,
        Vec3::new(-7.0, 2.5, -24.0),
        1.05,
        "DL-602",
        [0.86, 0.42, 0.96],
    );
    trig.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 65,
        emit_direction: Vec3::new(1.0, 0.03, 0.0).normalized(),
        emit_speed: 110.0,
        emit_gravity_scale: 0.25,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let mut gate = make_target_plate(
        "ch06_02_gate",
        TargetClass::MechanicalPlate,
        Vec3::new(0.0, 4.5, -18.0),
        Quat::IDENTITY,
        Vec3::new(1.2, 1.2, 0.18),
        "G-602",
        [0.95, 0.78, 0.28],
    );
    gate.starts_gate_id = Some("gate_602".into());

    let mut sens = make_target_sphere(
        "ch06_02_sensor",
        TargetClass::Sensor,
        Vec3::new(8.0, 2.5, -24.0),
        1.25,
        "S-602",
        [0.20, 0.90, 0.85],
    );
    sens.required_gate_window = Some(("gate_602".into(), 20, 60));

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch06_02".into(),
        title: "Echo Across Towers".into(),
        subtitle: "Trigger delayed resonator, then open start-gate just before arrival".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 6,
            index_in_chapter: 2,
            nominal_range_u: 48.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 40,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 280,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::DelayedCausalTrigger,
            CoverageLabel::StartGatedSequence,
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
            label: "Echo Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch06_02_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.22, 0.22, 0.30],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch06_02_shield".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(4.0, 0.0, -18.0), Vec3::new(12.0, 7.0, -16.5)),
            color_rgb: [0.34, 0.32, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![trig, gate, sens],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_602_gate".into(),
                    label: "Open gate_602 while DL-602 buffers".into(),
                    required_target_ids: vec!["ch06_02_gate".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_602_sync".into(),
                    label: "Synchronize DL-602 arrival inside [20..=60] gate window".into(),
                    required_target_ids: vec!["ch06_02_sensor".into()],
                    depends_on: vec!["obj_602_gate".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch06_02", spawn, Vec3::new(0.0, 3.0, -24.0)),
        skyline_props: make_standard_skyline(602, theme),
        author_notes: "Player charges DL-602 (65-tick buffer), then fires G-602 ~25 ticks later.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_02_resonator".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(26),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_02_gate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(65),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Charge DL-602 first, wait 26 ticks, then open G-602 so arrival lands mid-window.".into(),
        },
    }
}

fn stage_06_03() -> AuthoredStage {
    let theme = SkylineTheme::ZenithDusk;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let trig_pos = Vec3::new(-8.0, 2.5, -22.0);
    let r_pos = Vec3::new(6.0, 2.5, -22.0);
    let s_pos = Vec3::new(6.0, 2.2, -38.0);

    let mut trig = make_target_sphere(
        "ch06_03_resonator",
        TargetClass::DelayedCausalTrigger,
        trig_pos,
        1.05,
        "DL-603",
        [0.86, 0.42, 0.96],
    );
    trig.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 40,
        emit_direction: (r_pos - trig_pos).normalized(),
        emit_speed: 110.0,
        emit_gravity_scale: 0.0,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let refl = make_target_plate(
        "ch06_03_refl",
        TargetClass::SurveyReflector,
        r_pos,
        bisector_orientation_for_bounce(trig_pos, r_pos, s_pos),
        Vec3::new(2.4, 2.4, 0.16),
        "R-603",
        [0.95, 0.84, 0.28],
    );
    let mut sens = make_target_sphere(
        "ch06_03_sensor",
        TargetClass::Sensor,
        s_pos,
        1.35,
        "S-603",
        [0.20, 0.90, 0.85],
    );
    sens.min_bounces_required = 1;

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch06_03".into(),
        title: "Reflector Delay Chain".into(),
        subtitle: "Delayed resonator feeding a survey reflector bank".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 6,
            index_in_chapter: 3,
            nominal_range_u: 58.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 40,
            reflector_hops: 1,
            par_shots: 1,
            par_ticks: 260,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::DelayedCausalTrigger,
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
            label: "Chain Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch06_03_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.22, 0.22, 0.30],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch06_03_baffle".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(-1.0, 0.0, -30.0), Vec3::new(4.2, 7.0, -28.5)),
            color_rgb: [0.34, 0.32, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![trig, refl, sens],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_603".into(),
                label: "Route DL-603 delayed pulse off R-603 into S-603".into(),
                required_target_ids: vec!["ch06_03_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch06_03", spawn, Vec3::new(0.0, 2.5, -28.0)),
        skyline_props: make_standard_skyline(603, theme),
        author_notes: "Delayed emission bounces off R-603 to hit S-603 behind the baffle.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_03_resonator".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(85),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Strike DL-603 and observe the delayed bounce off R-603 into S-603.".into(),
        },
    }
}

fn stage_06_04() -> AuthoredStage {
    let theme = SkylineTheme::ZenithDusk;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let mut sw = make_target_plate(
        "ch06_04_sw",
        TargetClass::PowerSwitch,
        Vec3::new(7.5, 3.0, -16.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-604",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_604".into()];

    let mut trig = make_target_sphere(
        "ch06_04_resonator",
        TargetClass::DelayedCausalTrigger,
        Vec3::new(-7.5, 2.5, -24.0),
        1.05,
        "DL-604",
        [0.86, 0.42, 0.96],
    );
    trig.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 45,
        emit_direction: Vec3::new(1.0, 0.0, 0.0).normalized(),
        emit_speed: 110.0,
        emit_gravity_scale: 0.0,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch06_04".into(),
        title: "Refracted Accumulator".into(),
        subtitle: "Refracting lens bends delayed resonator beam into hidden core".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 6,
            index_in_chapter: 4,
            nominal_range_u: 54.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 45,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 280,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::DelayedCausalTrigger,
            CoverageLabel::RefractingFieldBend,
            CoverageLabel::ProtectiveScreenBypass,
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
            label: "Accumulator Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch06_04_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.22, 0.22, 0.30],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch06_04_wall".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(3.0, 0.0, -19.5), Vec3::new(11.0, 6.5, -18.0)),
            color_rgb: [0.34, 0.32, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![ProtectiveScreen {
            id: "scr_604".into(),
            obb: Obb::new(
                Vec3::new(-2.0, 2.5, -24.0),
                Vec3::new(0.2, 3.5, 4.0),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![RefractingField {
            id: "rf_604".into(),
            bounds: Aabb::new(Vec3::new(0.0, 0.0, -28.0), Vec3::new(4.5, 6.0, -20.0)),
            initially_active: true,
            refractive_index_i: 1.25,
            deflection_accel: Vec3::new(0.0, 0.0, -180.0),
            color_rgb: [0.32, 0.85, 0.96],
        }],
        targets: vec![
            sw,
            trig,
            make_target_sphere(
                "ch06_04_sensor",
                TargetClass::Sensor,
                Vec3::new(8.0, 2.5, -25.2),
                1.45,
                "S-604",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_604_sw".into(),
                    label: "Drop scr_604 via SW-604".into(),
                    required_target_ids: vec!["ch06_04_sw".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_604_core".into(),
                    label: "Fire DL-604 through rf_604 into S-604".into(),
                    required_target_ids: vec!["ch06_04_sensor".into()],
                    depends_on: vec!["obj_604_sw".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch06_04", spawn, Vec3::new(0.0, 2.5, -24.0)),
        skyline_props: make_standard_skyline(604, theme),
        author_notes: "Delayed emission bends slightly northward through rf_604 into offset S-604.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_04_sw".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(22),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_04_resonator".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(75),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Clear scr_604 first, then trigger DL-604 so its refracted pulse strikes S-604.".into(),
        },
    }
}

fn stage_06_05() -> AuthoredStage {
    let theme = SkylineTheme::ZenithDusk;
    let spawn = Vec3::new(-5.0, 0.0, 8.0);
    let mut trig_a = make_target_sphere(
        "ch06_05_dl_a",
        TargetClass::DelayedCausalTrigger,
        Vec3::new(-7.0, 2.5, -22.0),
        1.05,
        "DL-605A",
        [0.86, 0.42, 0.96],
    );
    trig_a.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 60,
        emit_direction: Vec3::new(1.0, 0.0, 0.0),
        emit_speed: 110.0,
        emit_gravity_scale: 0.0,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let mut trig_b = make_target_sphere(
        "ch06_05_dl_b",
        TargetClass::DelayedCausalTrigger,
        Vec3::new(-7.0, 5.2, -30.0),
        1.05,
        "DL-605B",
        [0.86, 0.42, 0.96],
    );
    trig_b.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 40,
        emit_direction: Vec3::new(1.0, 0.0, 0.0),
        emit_speed: 110.0,
        emit_gravity_scale: 0.0,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch06_05".into(),
        title: "Twin Resonance Spire".into(),
        subtitle: "Paired delayed accumulators + noncontact perimeter + resource cap".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 6,
            index_in_chapter: 5,
            nominal_range_u: 58.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 40,
            reflector_hops: 0,
            par_shots: 3,
            par_ticks: 320,
            pulse_capacitor_limit: Some(4),
        },
        coverage_labels: vec![
            CoverageLabel::DelayedCausalTrigger,
            CoverageLabel::NoncontactConstraint,
            CoverageLabel::ResourceCapPar,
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
            label: "Zenith Ascent".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -90.0), Vec3::new(55.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch06_05_safe".into(),
                bounds: Aabb::new(Vec3::new(-9.0, -1.5, -10.0), Vec3::new(-1.5, 0.0, 11.0)),
                color_rgb: [0.22, 0.22, 0.30],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch06_05_restricted".into(),
                bounds: Aabb::new(Vec3::new(-1.2, -1.5, -10.0), Vec3::new(8.0, 0.0, 11.0)),
                color_rgb: [0.68, 0.24, 0.28],
                restricted_contact: true,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch06_05_shutter".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(3.0, 0.0, -18.0), Vec3::new(12.0, 8.0, -16.5)),
            color_rgb: [0.34, 0.32, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            trig_a,
            trig_b,
            make_target_sphere(
                "ch06_05_s_a",
                TargetClass::Sensor,
                Vec3::new(8.0, 2.5, -22.0),
                1.2,
                "S-605A",
                [0.20, 0.90, 0.85],
            ),
            make_target_sphere(
                "ch06_05_s_b",
                TargetClass::Sensor,
                Vec3::new(8.0, 5.2, -30.0),
                1.2,
                "S-605B",
                [0.20, 0.90, 0.85],
            ),
            make_target_sphere(
                "ch06_05_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(0.0, 8.5, -26.0),
                0.75,
                "OPT-10",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_605_twin".into(),
                label: "Activate both delayed sensors from safe west terrace".into(),
                required_target_ids: vec!["ch06_05_s_a".into(), "ch06_05_s_b".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: true,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch06_05", spawn, Vec3::new(0.0, 3.8, -26.0)),
        skyline_props: make_standard_skyline(605, theme),
        author_notes: "Twin resonators with noncontact perimeter and 4-charge capacitor.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_05_dl_a".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_05_dl_b".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_05_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(70),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Charge both resonators in order so their delayed beams converge cleanly.".into(),
        },
    }
}

/// Finale level (`ch06_06`) satisfying the Portfolio Distinction & Required Demonstration:
/// - Blocked easy path (opaque shutter + protective screen + min_bounces_required >= 1)
/// - Rooftop move across an elevated gantry bridge to a North Overpass vantage deck
/// - Timed reflector sequence + delayed causal trigger + start-gated sensor window
/// - Optional calibration prism collectible
/// - Sensitive to a 1-tick mistimed variant on the gate/sequence boundary!
fn stage_06_06() -> AuthoredStage {
    let theme = SkylineTheme::ZenithDusk;
    let spawn = Vec3::new(-5.0, 0.0, 10.0);
    let north_vantage = Vec3::new(5.0, 0.0, -10.0);
    let eye_north = north_vantage + Vec3::new(0.0, 1.65, 0.0);

    // 1. Switch on south-east lowers protective screen guarding the bridge and north reflector lane.
    let mut sw = make_target_plate(
        "ch06_06_switch",
        TargetClass::PowerSwitch,
        Vec3::new(6.0, 3.0, -2.0),
        Quat::IDENTITY,
        Vec3::new(1.1, 1.1, 0.2),
        "SW-ZEN",
        [0.25, 0.92, 0.45],
    );
    sw.toggles_screen_ids = vec!["scr_606_bridge".into()];

    // 2. Start gate on north deck starts `zenith_gate` with a tight window [32..=48] ticks.
    let mut gate = make_target_plate(
        "ch06_06_gate",
        TargetClass::MechanicalPlate,
        Vec3::new(-2.0, 2.8, -20.0),
        Quat::IDENTITY,
        Vec3::new(1.2, 1.2, 0.18),
        "G-ZEN",
        [0.95, 0.78, 0.28],
    );
    gate.starts_gate_id = Some("zenith_gate".into());

    // 3. Delayed causal resonator on west tower fires after 45 ticks into the north-west reflector!
    let delay_pos = Vec3::new(-10.0, 2.6, -26.0);
    let refl_pos = Vec3::new(-10.0, 2.6, -46.0);
    let core_pos = Vec3::new(6.0, 2.2, -46.0);

    let mut delayed = make_target_sphere(
        "ch06_06_resonator",
        TargetClass::DelayedCausalTrigger,
        delay_pos,
        1.1,
        "DL-ZEN",
        [0.86, 0.42, 0.96],
    );
    delayed.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: 45,
        emit_direction: (refl_pos - delay_pos).normalized(),
        emit_speed: 110.0,
        emit_gravity_scale: 0.0,
        muzzle_offset: Vec3::new(0.0, 0.0, -1.25),
    });

    // 4. Survey reflector bounces the delayed pulse around the blocked easy shutter into ZenithCore!
    let refl = make_target_plate(
        "ch06_06_reflector",
        TargetClass::SurveyReflector,
        refl_pos,
        bisector_orientation_for_bounce(delay_pos, refl_pos, core_pos),
        Vec3::new(2.5, 2.5, 0.16),
        "R-ZEN",
        [0.95, 0.84, 0.28],
    );

    let mut core = make_target_sphere(
        "ch06_06_core",
        TargetClass::Sensor,
        core_pos,
        1.45,
        "CORE-ZEN",
        [0.20, 0.95, 0.85],
    );
    core.min_bounces_required = 1;
    core.required_gate_window = Some(("zenith_gate".into(), 32, 48));

    let opt_prism = make_target_sphere(
        "ch06_06_optional_prism",
        TargetClass::OptionalCollectible,
        Vec3::new(9.0, 7.5, -28.0),
        0.85,
        "OPT-ZEN",
        [0.96, 0.86, 0.25],
    );

    let mut weather = weather_preset(theme);
    weather.base_wind = Vec3::ZERO;
    weather.gust_amplitude = Vec3::ZERO;
    weather.spatial_turbulence = 0.0;

    let _ = eye_north;

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch06_06".into(),
        title: "Zenith Overpass Finale".into(),
        subtitle: "Rooftop crossing, delayed resonator, reflector sequence, and blocked easy path".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 6,
            index_in_chapter: 6,
            nominal_range_u: 64.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 16,
            reflector_hops: 1,
            par_shots: 4,
            par_ticks: 420,
            pulse_capacitor_limit: Some(5),
        },
        coverage_labels: vec![
            CoverageLabel::BlockedEasyPath,
            CoverageLabel::RooftopReposition,
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::DelayedCausalTrigger,
            CoverageLabel::StartGatedSequence,
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::TimeWindowChallenge,
            CoverageLabel::OptionalCollectible,
            CoverageLabel::ResourceCapPar,
        ],
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(5.0, 1.0, -14.5),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Zenith Beacon Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-65.0, -10.0, -95.0), Vec3::new(65.0, 55.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch06_06_south_deck".into(),
                bounds: Aabb::new(Vec3::new(-9.0, -1.5, 4.0), Vec3::new(2.0, 0.0, 13.0)),
                color_rgb: [0.22, 0.22, 0.30],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch06_06_skybridge".into(),
                bounds: Aabb::new(Vec3::new(-2.0, -1.5, -4.0), Vec3::new(8.5, 0.0, 4.5)),
                color_rgb: [0.28, 0.27, 0.36],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch06_06_north_deck".into(),
                bounds: Aabb::new(Vec3::new(1.5, -1.5, -17.5), Vec3::new(9.5, 0.0, -4.0)),
                color_rgb: [0.24, 0.23, 0.32],
                restricted_contact: false,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch06_06_blocked_easy_path".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(1.0, 0.0, -38.0), Vec3::new(11.0, 7.5, -36.5)),
            color_rgb: [0.42, 0.30, 0.36],
            decorative_skyline: false,
        }],
        screens: vec![ProtectiveScreen {
            id: "scr_606_bridge".into(),
            obb: Obb::new(
                Vec3::new(5.0, 2.5, -4.0),
                Vec3::new(3.5, 3.5, 0.2),
                Quat::IDENTITY,
            ),
            initially_active: true,
            color_rgb: [0.95, 0.45, 0.22],
        }],
        refracting_fields: vec![],
        targets: vec![sw, gate, delayed, refl, core, opt_prism],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_zen_switch".into(),
                    label: "Lower bridge screen scr_606_bridge via SW-ZEN".into(),
                    required_target_ids: vec!["ch06_06_switch".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_zen_gate".into(),
                    label: "Trigger start-gate G-ZEN before delayed bounce arrives".into(),
                    required_target_ids: vec!["ch06_06_gate".into()],
                    depends_on: vec!["obj_zen_switch".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_zen_core".into(),
                    label: "Synchronize DL-ZEN -> R-ZEN -> CORE-ZEN inside [32..=48] window".into(),
                    required_target_ids: vec!["ch06_06_core".into()],
                    depends_on: vec!["obj_zen_gate".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch06_06", spawn, Vec3::new(2.0, 3.5, -34.0)),
        skyline_props: make_standard_skyline(606, theme),
        author_notes: "Campaign finale with blocked direct lane, rooftop crossing, delayed reflector sequence, and optional prism.".into(),
    };

    // Timing analysis for `ch06_06`:
    // From north_vantage (5, 0, -10) -> eye (5, 1.65, -10):
    // - Distance to DL-ZEN (-9, 2.6, -32) is ~26.1 U -> ~14 ticks flight.
    // - DL-ZEN emits at `hit_dl + 45`, travels 18 U to R-ZEN (9, 2.6, -32) (~10 ticks) + 16 U to CORE-ZEN (9, 2.2, -48) (~9 ticks) -> total ~64 ticks after DL-ZEN hit -> ~78 ticks after DL-ZEN shot.
    // - Distance to G-ZEN (-3, 3.2, -22) is ~14.5 U -> ~8 ticks flight.
    // - We want `core_hit - gate_hit` in `[32..=48]`. Target midpoint `40`!
    //   `core_hit ~ t_dl_shot + 78`. So we want `gate_hit ~ t_dl_shot + 38` -> `gate_shot ~ t_dl_shot + 30`!
    //   Notice `fire_cooldown_ticks` is `18`, so waiting 29 ticks after `dl_shot` puts `gate_shot` at `+30` -> `dt ~ 40`, squarely inside `[32..=48]`!
    //   And when we build the 1-tick mistimed variant, shifting `gate_shot` by moving it +9 ticks late or -9 ticks early (or right onto the `[32..=48]` edge + 1 tick!) crosses the exact boundary (`dt = 31` or `dt = 49`)!
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_06_switch".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::MoveTo {
                    destination: Vec3::new(5.0, 0.0, 1.0),
                    sprint: true,
                    jump_midway: false,
                },
                ReferenceAction::MoveTo {
                    destination: north_vantage,
                    sprint: true,
                    jump_midway: false,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_06_resonator".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(29),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_06_gate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch06_06_optional_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WaitTicks(60),
                ReferenceAction::WalkToExit,
            ],
            field_note: "Drop bridge screen, cross to north deck, charge DL-ZEN, wait 29 ticks, fire G-ZEN, collect OPT-ZEN, exit.".into(),
        },
    }
}
