use crate::builder::*;
use pr_math::{Aabb, Quat, Vec3};
use pr_world::*;

pub fn chapter_01_stages() -> Vec<AuthoredStage> {
    vec![
        stage_01_01(),
        stage_01_02(),
        stage_01_03(),
        stage_01_04(),
        stage_01_05(),
        stage_01_06(),
    ]
}

fn stage_01_01() -> AuthoredStage {
    let theme = SkylineTheme::DawnViaduct;
    let spawn = Vec3::new(0.0, 0.0, 6.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch01_01".into(),
        title: "Overpass Sightline".into(),
        subtitle: "First rooftop deck and calibration sensor".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 1,
            index_in_chapter: 1,
            nominal_range_u: 26.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 1,
            par_ticks: 160,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![CoverageLabel::BasicSightline],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Viaduct Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-45.0, -10.0, -70.0), Vec3::new(45.0, 40.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch01_01_deck".into(),
            bounds: Aabb::new(Vec3::new(-7.0, -1.5, -10.0), Vec3::new(7.0, 0.0, 9.0)),
            color_rgb: [0.30, 0.34, 0.40],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch01_01_low_rail".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(-7.0, 0.0, -10.0), Vec3::new(-2.5, 1.0, -9.4)),
            color_rgb: [0.42, 0.44, 0.48],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![make_target_sphere(
            "ch01_01_sensor",
            TargetClass::Sensor,
            Vec3::new(0.0, 3.2, -20.0),
            1.0,
            "S-101",
            [0.20, 0.90, 0.85],
        )],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_activate_s101".into(),
                label: "Align and pulse sensor S-101".into(),
                required_target_ids: vec!["ch01_01_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch01_01", spawn, Vec3::new(0.0, 3.2, -20.0)),
        skyline_props: make_standard_skyline(101, theme),
        author_notes: "Introduces scope sightline, firing, and walking into the exit beacon.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_01_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Stationary calibration sensor across the first viaduct gap.".into(),
        },
    }
}

fn stage_01_02() -> AuthoredStage {
    let theme = SkylineTheme::DawnViaduct;
    let spawn = Vec3::new(-4.0, 0.0, 7.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch01_02".into(),
        title: "Two-Tier Parapet".into(),
        subtitle: "Near drone and long-range zeroing dish".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 1,
            index_in_chapter: 2,
            nominal_range_u: 58.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 240,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![CoverageLabel::BasicSightline, CoverageLabel::ZoomAndZeroing],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(5.0, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "East Tower Lift".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-50.0, -10.0, -90.0), Vec3::new(50.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch01_02_west_deck".into(),
                bounds: Aabb::new(Vec3::new(-8.0, -1.5, -10.0), Vec3::new(8.0, 0.0, 10.0)),
                color_rgb: [0.29, 0.34, 0.41],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch01_02_step_pad".into(),
                bounds: Aabb::new(Vec3::new(1.5, 0.0, -10.0), Vec3::new(8.0, 0.4, -3.5)),
                color_rgb: [0.35, 0.39, 0.46],
                restricted_contact: false,
            },
        ],
        obstacles: vec![ObstacleBlock {
            id: "ch01_02_mid_pillar".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-2.0, 0.0, -24.0), Vec3::new(1.0, 6.0, -21.0)),
            color_rgb: [0.38, 0.41, 0.47],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_sphere(
                "ch01_02_drone",
                TargetClass::Drone,
                Vec3::new(-6.0, 3.8, -18.0),
                0.95,
                "D-102",
                [0.95, 0.52, 0.25],
            ),
            make_target_sphere(
                "ch01_02_far_sensor",
                TargetClass::Sensor,
                Vec3::new(8.0, 6.5, -52.0),
                1.05,
                "S-102",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_near".into(),
                    label: "Clear hover drone D-102".into(),
                    required_target_ids: vec!["ch01_02_drone".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_far".into(),
                    label: "Zoom and hit distant sensor S-102".into(),
                    required_target_ids: vec!["ch01_02_far_sensor".into()],
                    depends_on: vec!["obj_near".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch01_02", spawn, Vec3::new(4.0, 5.0, -35.0)),
        skyline_props: make_standard_skyline(102, theme),
        author_notes: "Teaches scope zoom cycling and arc drop compensation at 58 U.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_02_drone".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::CycleZoom(2),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_02_far_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Engage 6x magnification for the 58 U tower sensor after clearing the near drone.".into(),
        },
    }
}

fn stage_01_03() -> AuthoredStage {
    let theme = SkylineTheme::DawnViaduct;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch01_03".into(),
        title: "Signal Banner Deck".into(),
        subtitle: "Breath stabilization and suspended banner targets".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 1,
            index_in_chapter: 3,
            nominal_range_u: 40.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 260,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::CameraSwayHold,
            CoverageLabel::OptionalCollectible,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -8.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Spire Bridge".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-50.0, -10.0, -80.0), Vec3::new(50.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch01_03_deck".into(),
            bounds: Aabb::new(Vec3::new(-8.0, -1.5, -11.0), Vec3::new(8.0, 0.0, 11.0)),
            color_rgb: [0.31, 0.33, 0.39],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch01_03_gantry".into(),
            kind: ObstacleKind::GantryBeam,
            bounds: Aabb::new(Vec3::new(-12.0, 8.5, -34.0), Vec3::new(12.0, 9.6, -32.5)),
            color_rgb: [0.44, 0.45, 0.50],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_plate(
                "ch01_03_banner",
                TargetClass::Banner,
                Vec3::new(-4.5, 5.2, -33.2),
                Quat::IDENTITY,
                Vec3::new(1.2, 2.2, 0.16),
                "B-103",
                [0.92, 0.32, 0.44],
            ),
            make_target_sphere(
                "ch01_03_sensor",
                TargetClass::Sensor,
                Vec3::new(5.5, 4.0, -33.2),
                0.85,
                "S-103",
                [0.20, 0.90, 0.85],
            ),
            make_target_sphere(
                "ch01_03_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(0.0, 11.2, -33.2),
                0.75,
                "OPT-1",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_banner_and_sensor".into(),
                label: "Activate gantry banner B-103 and sensor S-103".into(),
                required_target_ids: vec!["ch01_03_banner".into(), "ch01_03_sensor".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch01_03", spawn, Vec3::new(0.0, 5.0, -33.0)),
        skyline_props: make_standard_skyline(103, theme),
        author_notes: "Introduces signal banners and optional calibration prisms above gantries.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_03_banner".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_03_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_03_prism".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Hold breath to steady sway on the gantry banner before picking up the upper prism.".into(),
        },
    }
}

fn stage_01_04() -> AuthoredStage {
    let theme = SkylineTheme::DawnViaduct;
    let spawn = Vec3::new(-4.5, 0.0, 6.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch01_04".into(),
        title: "Armored Plate Relay".into(),
        subtitle: "Lateral parapet step for clear firing lane".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 1,
            index_in_chapter: 4,
            nominal_range_u: 38.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 2,
            par_ticks: 280,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::BasicSightline,
            CoverageLabel::RooftopReposition,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(5.5, 1.0, -7.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Parapet Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-50.0, -10.0, -80.0), Vec3::new(50.0, 45.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch01_04_deck".into(),
            bounds: Aabb::new(Vec3::new(-9.0, -1.5, -10.0), Vec3::new(9.0, 0.0, 10.0)),
            color_rgb: [0.28, 0.32, 0.38],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch01_04_cover_wall".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(-7.5, 0.0, -12.0), Vec3::new(-0.2, 5.2, -10.8)),
            color_rgb: [0.43, 0.45, 0.50],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_plate(
                "ch01_04_plate",
                TargetClass::MechanicalPlate,
                Vec3::new(-4.0, 2.8, -28.0),
                Quat::IDENTITY,
                Vec3::new(1.3, 1.3, 0.18),
                "P-104",
                [0.85, 0.72, 0.32],
            ),
            make_target_sphere(
                "ch01_04_drone",
                TargetClass::Drone,
                Vec3::new(6.8, 4.4, -36.0),
                0.95,
                "D-104",
                [0.95, 0.52, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_clear_both".into(),
                label: "Strike plate P-104 and drone D-104".into(),
                required_target_ids: vec!["ch01_04_plate".into(), "ch01_04_drone".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch01_04", spawn, Vec3::new(0.0, 3.0, -28.0)),
        skyline_props: make_standard_skyline(104, theme),
        author_notes: "Player steps right past the west parapet cover to unmask P-104.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_04_drone".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::MoveTo {
                    destination: Vec3::new(6.0, 0.0, 2.0),
                    sprint: true,
                    jump_midway: false,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_04_plate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Shoot D-104 from spawn, reposition east to clear the parapet, then hit P-104.".into(),
        },
    }
}

fn stage_01_05() -> AuthoredStage {
    let theme = SkylineTheme::DawnViaduct;
    let spawn = Vec3::new(0.0, 0.0, 10.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch01_05".into(),
        title: "Viaduct Crossing".into(),
        subtitle: "Bridge gap traversal and staggered deck targets".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 1,
            index_in_chapter: 5,
            nominal_range_u: 46.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 3,
            par_ticks: 340,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::RooftopReposition,
            CoverageLabel::ZoomAndZeroing,
            CoverageLabel::OptionalCollectible,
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
            label: "North Viaduct Hatch".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-50.0, -10.0, -90.0), Vec3::new(50.0, 45.0, 25.0)),
        platforms: vec![
            PlatformBlock {
                id: "ch01_05_south".into(),
                bounds: Aabb::new(Vec3::new(-5.0, -1.5, 0.0), Vec3::new(5.0, 0.0, 13.0)),
                color_rgb: [0.30, 0.34, 0.40],
                restricted_contact: false,
            },
            PlatformBlock {
                id: "ch01_05_north".into(),
                bounds: Aabb::new(Vec3::new(-5.0, -1.5, -18.0), Vec3::new(5.0, 0.0, -2.5)),
                color_rgb: [0.32, 0.36, 0.42],
                restricted_contact: false,
            },
        ],
        obstacles: vec![],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_sphere(
                "ch01_05_sensor",
                TargetClass::Sensor,
                Vec3::new(-5.0, 3.0, -34.0),
                0.9,
                "S-105",
                [0.20, 0.90, 0.85],
            ),
            make_target_plate(
                "ch01_05_banner",
                TargetClass::Banner,
                Vec3::new(6.0, 4.8, -40.0),
                Quat::IDENTITY,
                Vec3::new(1.2, 2.0, 0.16),
                "B-105",
                [0.92, 0.32, 0.44],
            ),
            make_target_plate(
                "ch01_05_plate",
                TargetClass::MechanicalPlate,
                Vec3::new(0.0, 6.2, -50.0),
                Quat::IDENTITY,
                Vec3::new(1.4, 1.4, 0.18),
                "P-105",
                [0.85, 0.72, 0.32],
            ),
            make_target_sphere(
                "ch01_05_prism",
                TargetClass::OptionalCollectible,
                Vec3::new(-10.0, 7.5, -42.0),
                0.75,
                "OPT-2",
                [0.96, 0.86, 0.25],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![ObjectiveNode {
                id: "obj_viaduct_trio".into(),
                label: "Activate sensor, banner, and plate before crossing gap".into(),
                required_target_ids: vec![
                    "ch01_05_sensor".into(),
                    "ch01_05_banner".into(),
                    "ch01_05_plate".into(),
                ],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            }],
        },
        camera_timeline: default_camera_timeline("ch01_05", spawn, Vec3::new(0.0, 4.5, -40.0)),
        skyline_props: make_standard_skyline(105, theme),
        author_notes: "Combines multi-target precision with sprinting jump across a 2.5 U viaduct gap.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_05_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_05_banner".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::CycleZoom(1),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_05_plate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_05_prism".into(),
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
            field_note: "Clear all three targets from the south roof, then jump the viaduct gap to exit.".into(),
        },
    }
}

fn stage_01_06() -> AuthoredStage {
    let theme = SkylineTheme::DawnViaduct;
    let spawn = Vec3::new(0.0, 0.0, 8.0);
    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: "ch01_06".into(),
        title: "Foundation Spire Trial".into(),
        subtitle: "All four foundation target classes across tiered towers".into(),
        is_campaign: true,
        theme,
        difficulty: DifficultyDrivers {
            chapter: 1,
            index_in_chapter: 6,
            nominal_range_u: 64.0,
            crosswind_magnitude: 0.0,
            timing_window_ticks: 0,
            reflector_hops: 0,
            par_shots: 4,
            par_ticks: 380,
            pulse_capacitor_limit: None,
        },
        coverage_labels: vec![
            CoverageLabel::BasicSightline,
            CoverageLabel::ZoomAndZeroing,
            CoverageLabel::CameraSwayHold,
        ],
        weather: weather_preset(theme),
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: Vec3::new(0.0, 1.0, -9.0),
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Chapter 2 Transit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-55.0, -10.0, -95.0), Vec3::new(55.0, 50.0, 25.0)),
        platforms: vec![PlatformBlock {
            id: "ch01_06_deck".into(),
            bounds: Aabb::new(Vec3::new(-9.0, -1.5, -12.0), Vec3::new(9.0, 0.0, 11.0)),
            color_rgb: [0.29, 0.34, 0.42],
            restricted_contact: false,
        }],
        obstacles: vec![ObstacleBlock {
            id: "ch01_06_center_arch".into(),
            kind: ObstacleKind::GantryBeam,
            bounds: Aabb::new(Vec3::new(-8.0, 7.0, -32.0), Vec3::new(8.0, 8.2, -30.5)),
            color_rgb: [0.40, 0.43, 0.48],
            decorative_skyline: false,
        }],
        screens: vec![],
        refracting_fields: vec![],
        targets: vec![
            make_target_sphere(
                "ch01_06_drone",
                TargetClass::Drone,
                Vec3::new(-7.0, 3.5, -22.0),
                0.9,
                "D-106",
                [0.95, 0.52, 0.25],
            ),
            make_target_plate(
                "ch01_06_banner",
                TargetClass::Banner,
                Vec3::new(7.5, 4.4, -31.2),
                Quat::IDENTITY,
                Vec3::new(1.2, 2.0, 0.16),
                "B-106",
                [0.92, 0.32, 0.44],
            ),
            make_target_plate(
                "ch01_06_plate",
                TargetClass::MechanicalPlate,
                Vec3::new(-4.5, 5.2, -46.0),
                Quat::IDENTITY,
                Vec3::new(1.3, 1.3, 0.18),
                "P-106",
                [0.85, 0.72, 0.32],
            ),
            make_target_sphere(
                "ch01_06_sensor",
                TargetClass::Sensor,
                Vec3::new(4.0, 13.5, -60.0),
                1.0,
                "S-106",
                [0.20, 0.90, 0.85],
            ),
        ],
        scripted_routes: vec![],
        objective_dag: ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "obj_low".into(),
                    label: "Clear drone D-106 and banner B-106".into(),
                    required_target_ids: vec!["ch01_06_drone".into(), "ch01_06_banner".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "obj_high".into(),
                    label: "Zero and activate plate P-106 and spire sensor S-106".into(),
                    required_target_ids: vec!["ch01_06_plate".into(), "ch01_06_sensor".into()],
                    depends_on: vec!["obj_low".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                },
            ],
        },
        camera_timeline: default_camera_timeline("ch01_06", spawn, Vec3::new(0.0, 6.0, -44.0)),
        skyline_props: make_standard_skyline(106, theme),
        author_notes: "Chapter 1 assessment integrating all four target types across 22 U to 64 U.".into(),
    };
    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: vec![
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_06_drone".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_06_banner".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::CycleZoom(2),
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_06_plate".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::AimAndFireTarget {
                    target_id: "ch01_06_sensor".into(),
                    lead_ticks: 0,
                    hold_breath: true,
                },
                ReferenceAction::WalkToExit,
            ],
            field_note: "Sequence near-to-far across the four foundation target classes.".into(),
        },
    }
}
