use crate::builder::{
    AuthoredStage, ReferenceAction, ReferenceSolutionPlan, bisector_orientation_for_bounce,
    default_camera_timeline, make_standard_skyline, make_target_plate, make_target_sphere,
    weather_preset,
};
use pr_math::{Aabb, Obb, Quat, SplitMix64, Vec3};
use pr_world::*;
use serde::{Deserialize, Serialize};

/// Parametric training drill scenarios excluded from the 36-level elevated city campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PracticeScenarioKind {
    VerticalDropDrill,
    CrosswindCorridorDrill,
    ThinLouverSlotDrill,
    DoubleReflectorCornerDrill,
    RefractorLensCurveDrill,
    NoncontactRimDrill,
    StartGateCadenceDrill,
    DelayedCausalSyncDrill,
}

impl PracticeScenarioKind {
    /// Returns all 8 parametric drill archetypes in curriculum progression order.
    pub const fn all() -> [PracticeScenarioKind; 8] {
        [
            PracticeScenarioKind::VerticalDropDrill,
            PracticeScenarioKind::CrosswindCorridorDrill,
            PracticeScenarioKind::ThinLouverSlotDrill,
            PracticeScenarioKind::DoubleReflectorCornerDrill,
            PracticeScenarioKind::RefractorLensCurveDrill,
            PracticeScenarioKind::NoncontactRimDrill,
            PracticeScenarioKind::StartGateCadenceDrill,
            PracticeScenarioKind::DelayedCausalSyncDrill,
        ]
    }

    pub const fn code(self) -> &'static str {
        match self {
            PracticeScenarioKind::VerticalDropDrill => "drop",
            PracticeScenarioKind::CrosswindCorridorDrill => "wind",
            PracticeScenarioKind::ThinLouverSlotDrill => "louver",
            PracticeScenarioKind::DoubleReflectorCornerDrill => "double_refl",
            PracticeScenarioKind::RefractorLensCurveDrill => "refract",
            PracticeScenarioKind::NoncontactRimDrill => "noncontact",
            PracticeScenarioKind::StartGateCadenceDrill => "gate_cadence",
            PracticeScenarioKind::DelayedCausalSyncDrill => "delayed_sync",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            PracticeScenarioKind::VerticalDropDrill => "Elevation Zeroing Range",
            PracticeScenarioKind::CrosswindCorridorDrill => "Crosswind Shear Corridor",
            PracticeScenarioKind::ThinLouverSlotDrill => "Thin Louver Aperture Range",
            PracticeScenarioKind::DoubleReflectorCornerDrill => "Twin Survey Reflector Bank",
            PracticeScenarioKind::RefractorLensCurveDrill => "Optical Refracting Field Lane",
            PracticeScenarioKind::NoncontactRimDrill => "Suspended Rim Noncontact Pad",
            PracticeScenarioKind::StartGateCadenceDrill => "Dual-Gate Cadence Range",
            PracticeScenarioKind::DelayedCausalSyncDrill => "Delayed Resonator Sync",
        }
    }
}

/// Difficulty scaling presets for parametric practice lanes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PracticeDifficultyTier {
    Tier1,
    Tier2,
    Tier3,
}

impl PracticeDifficultyTier {
    pub const fn range_scale(self) -> f64 {
        match self {
            PracticeDifficultyTier::Tier1 => 1.0,
            PracticeDifficultyTier::Tier2 => 1.25,
            PracticeDifficultyTier::Tier3 => 1.5,
        }
    }

    pub const fn wind_scale(self) -> f64 {
        match self {
            PracticeDifficultyTier::Tier1 => 0.75,
            PracticeDifficultyTier::Tier2 => 1.0,
            PracticeDifficultyTier::Tier3 => 1.3,
        }
    }

    pub const fn window_slack_ticks(self) -> u32 {
        match self {
            PracticeDifficultyTier::Tier1 => 60,
            PracticeDifficultyTier::Tier2 => 44,
            PracticeDifficultyTier::Tier3 => 30,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            PracticeDifficultyTier::Tier1 => "t1",
            PracticeDifficultyTier::Tier2 => "t2",
            PracticeDifficultyTier::Tier3 => "t3",
        }
    }
}

#[derive(Debug, Clone)]
struct PracticeAssembly {
    theme: SkylineTheme,
    nominal_range_u: f64,
    crosswind: Vec3,
    timing_window_ticks: u32,
    reflector_hops: u32,
    par_shots: u32,
    par_ticks: u32,
    coverage: Vec<CoverageLabel>,
    platforms: Vec<PlatformBlock>,
    obstacles: Vec<ObstacleBlock>,
    screens: Vec<ProtectiveScreen>,
    fields: Vec<RefractingField>,
    targets: Vec<TargetEntity>,
    routes: Vec<ScriptedRoute>,
    dag_nodes: Vec<ObjectiveNode>,
    actions: Vec<ReferenceAction>,
    note: String,
    exit_pos: Vec3,
}

fn default_deck(id: &str) -> PlatformBlock {
    PlatformBlock {
        id: id.into(),
        bounds: Aabb::new(Vec3::new(-9.0, -1.5, -10.0), Vec3::new(9.0, 0.0, 10.0)),
        color_rgb: [0.24, 0.28, 0.34],
        restricted_contact: false,
    }
}

fn build_drop_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    spawn_eye: Vec3,
) -> PracticeAssembly {
    let range_u = (32.0 + rng.range_f64(0.0, 12.0)) * tier.range_scale();
    let dish_pos = Vec3::new(rng.range_f64(-4.0, 4.0), rng.range_f64(2.5, 6.5), -range_u);
    let _ = spawn_eye;
    let sensor = make_target_sphere(
        "p_drop_dish",
        TargetClass::Sensor,
        dish_pos,
        1.1,
        "DROP-01",
        [0.24, 0.88, 0.86],
    );
    let mut optional_prism = make_target_sphere(
        "p_drop_prism",
        TargetClass::OptionalCollectible,
        dish_pos + Vec3::new(5.5, 2.2, 4.0),
        0.75,
        "OPT-01",
        [0.98, 0.86, 0.24],
    );
    optional_prism.optional = true;

    PracticeAssembly {
        theme: SkylineTheme::DawnViaduct,
        nominal_range_u: range_u,
        crosswind: Vec3::ZERO,
        timing_window_ticks: 0,
        reflector_hops: 0,
        par_shots: 1,
        par_ticks: 210,
        coverage: vec![
            CoverageLabel::BasicSightline,
            CoverageLabel::ZoomAndZeroing,
            CoverageLabel::OptionalCollectible,
        ],
        platforms: vec![default_deck("p_drop_deck")],
        obstacles: vec![ObstacleBlock {
            id: "p_drop_parapet".into(),
            kind: ObstacleKind::Parapet,
            bounds: Aabb::new(Vec3::new(-9.0, 0.0, -9.8), Vec3::new(9.0, 0.9, -9.1)),
            color_rgb: [0.30, 0.34, 0.40],
            decorative_skyline: false,
        }],
        screens: vec![],
        fields: vec![],
        targets: vec![sensor, optional_prism],
        routes: vec![],
        dag_nodes: vec![ObjectiveNode {
            id: "p_drop_obj".into(),
            label: "Calibrate elevation drop onto distant telemetry dish".into(),
            required_target_ids: vec!["p_drop_dish".into()],
            depends_on: vec![],
            max_elapsed_ticks: None,
            noncontact_required: false,
            unlocks_exit: true,
        }],
        actions: vec![
            ReferenceAction::CycleZoom(1),
            ReferenceAction::AimAndFireTarget {
                target_id: "p_drop_dish".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WalkToExit,
        ],
        note: "Practice elevation zeroing and gravity drop over quiet viaduct air.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

fn build_crosswind_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    _spawn_eye: Vec3,
) -> PracticeAssembly {
    let range_u = (30.0 + rng.range_f64(0.0, 10.0)) * tier.range_scale();
    let sign = if rng.next_u64() % 2 == 0 { 1.0 } else { -1.0 };
    let wind_x = sign * rng.range_f64(5.5, 9.0) * tier.wind_scale();
    let banner_pos = Vec3::new(rng.range_f64(-3.5, 3.5), 3.4, -range_u * 0.72);
    let drone_pos = Vec3::new(0.0, 4.6, -range_u);

    let mut banner = make_target_sphere(
        "p_wind_banner",
        TargetClass::Banner,
        banner_pos,
        1.1,
        "BAN-W",
        [0.92, 0.44, 0.28],
    );
    banner.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::PendulumSway {
            axis: Vec3::UNIT_Z,
            max_angle_rad: 0.28,
            arm_offset: Vec3::new(1.2, -0.45, 0.0),
            period_ticks: 150,
            phase_ticks: 20,
        },
        ..Default::default()
    };

    let mut drone = make_target_sphere(
        "p_wind_drone",
        TargetClass::Drone,
        drone_pos,
        1.0,
        "DRN-W",
        [0.24, 0.86, 0.94],
    );
    drone.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(5.0, 0.5, 0.0),
            period_ticks: 180,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    PracticeAssembly {
        theme: SkylineTheme::MistGantry,
        nominal_range_u: range_u,
        crosswind: Vec3::new(wind_x, 0.0, 0.0),
        timing_window_ticks: 0,
        reflector_hops: 0,
        par_shots: 2,
        par_ticks: 300,
        coverage: vec![
            CoverageLabel::WindDriftCompensation,
            CoverageLabel::BannerHarmonicTiming,
            CoverageLabel::MovingDroneLead,
        ],
        platforms: vec![default_deck("p_wind_deck")],
        obstacles: vec![ObstacleBlock {
            id: "p_wind_pylon".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-12.0, -4.0, -range_u * 0.5), Vec3::new(-9.5, 14.0, -range_u * 0.5 + 2.5)),
            color_rgb: [0.32, 0.36, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![],
        fields: vec![],
        targets: vec![banner, drone],
        routes: vec![],
        dag_nodes: vec![
            ObjectiveNode {
                id: "p_wind_n1".into(),
                label: "Strike harmonic signal banner in wind shear".into(),
                required_target_ids: vec!["p_wind_banner".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: false,
            },
            ObjectiveNode {
                id: "p_wind_n2".into(),
                label: "Lead patrol drone through lateral wind corridor".into(),
                required_target_ids: vec!["p_wind_drone".into()],
                depends_on: vec!["p_wind_n1".into()],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            },
        ],
        actions: vec![
            ReferenceAction::CycleZoom(1),
            ReferenceAction::AimAndFireTarget {
                target_id: "p_wind_banner".into(),
                lead_ticks: 14,
                hold_breath: true,
            },
            ReferenceAction::WaitTicks(24),
            ReferenceAction::AimAndFireTarget {
                target_id: "p_wind_drone".into(),
                lead_ticks: 18,
                hold_breath: true,
            },
            ReferenceAction::WalkToExit,
        ],
        note: "Track lateral wind drift across harmonic banner and patrolling relay drone.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

fn build_louver_slot_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    _spawn_eye: Vec3,
) -> PracticeAssembly {
    let range_u = 34.0 * tier.range_scale();
    let slot_half_w = match tier {
        PracticeDifficultyTier::Tier1 => 2.1,
        PracticeDifficultyTier::Tier2 => 1.5,
        PracticeDifficultyTier::Tier3 => 1.05,
    };
    let slot_z = -18.0;
    let center_x = rng.range_f64(-1.5, 1.5);
    let target_pos = Vec3::new(center_x, 2.2, -range_u);

    let left_wall = ObstacleBlock {
        id: "p_louver_left".into(),
        kind: ObstacleKind::ThinLouver,
        bounds: Aabb::new(
            Vec3::new(-16.0, -1.0, slot_z - 0.14),
            Vec3::new(center_x - slot_half_w, 12.0, slot_z + 0.14),
        ),
        color_rgb: [0.36, 0.34, 0.32],
        decorative_skyline: false,
    };
    let right_wall = ObstacleBlock {
        id: "p_louver_right".into(),
        kind: ObstacleKind::ThinLouver,
        bounds: Aabb::new(
            Vec3::new(center_x + slot_half_w, -1.0, slot_z - 0.14),
            Vec3::new(16.0, 12.0, slot_z + 0.14),
        ),
        color_rgb: [0.36, 0.34, 0.32],
        decorative_skyline: false,
    };
    let lintel = ObstacleBlock {
        id: "p_louver_lintel".into(),
        kind: ObstacleKind::GantryBeam,
        bounds: Aabb::new(
            Vec3::new(center_x - slot_half_w, 4.6, slot_z - 0.2),
            Vec3::new(center_x + slot_half_w, 12.0, slot_z + 0.2),
        ),
        color_rgb: [0.30, 0.28, 0.28],
        decorative_skyline: false,
    };

    let dish = make_target_sphere(
        "p_louver_dish",
        TargetClass::Sensor,
        target_pos,
        1.0,
        "SLOT-01",
        [0.95, 0.72, 0.28],
    );

    PracticeAssembly {
        theme: SkylineTheme::AmberFoundry,
        nominal_range_u: range_u,
        crosswind: Vec3::ZERO,
        timing_window_ticks: 0,
        reflector_hops: 0,
        par_shots: 1,
        par_ticks: 220,
        coverage: vec![CoverageLabel::CameraSwayHold, CoverageLabel::BasicSightline],
        platforms: vec![default_deck("p_louver_deck")],
        obstacles: vec![left_wall, right_wall, lintel],
        screens: vec![],
        fields: vec![],
        targets: vec![dish],
        routes: vec![],
        dag_nodes: vec![ObjectiveNode {
            id: "p_louver_obj".into(),
            label: "Thread pulse cleanly through thin steel louver slit".into(),
            required_target_ids: vec!["p_louver_dish".into()],
            depends_on: vec![],
            max_elapsed_ticks: None,
            noncontact_required: false,
            unlocks_exit: true,
        }],
        actions: vec![
            ReferenceAction::CycleZoom(2),
            ReferenceAction::AimAndFireTarget {
                target_id: "p_louver_dish".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WalkToExit,
        ],
        note: "Thread narrow steel louvers at elevated zoom with breath stabilization.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

fn build_double_reflector_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    spawn_eye: Vec3,
) -> PracticeAssembly {
    let shift = rng.range_f64(-0.6, 0.6);
    let r1_pos = Vec3::new(-9.0 + shift, 2.2, -22.0);
    let r2_pos = Vec3::new(8.5 + shift, 2.0, -22.0);
    let final_pos = Vec3::new(8.5 + shift, 1.5, -34.0 - 4.0 * tier.range_scale());

    let rot1 = bisector_orientation_for_bounce(spawn_eye, r1_pos, r2_pos);
    let rot2 = bisector_orientation_for_bounce(r1_pos, r2_pos, final_pos);

    let r1 = make_target_plate(
        "p_dbl_r1",
        TargetClass::SurveyReflector,
        r1_pos,
        rot1,
        Vec3::new(2.4, 2.4, 0.16),
        "MR-A",
        [0.98, 0.84, 0.28],
    );
    let r2 = make_target_plate(
        "p_dbl_r2",
        TargetClass::SurveyReflector,
        r2_pos,
        rot2,
        Vec3::new(2.4, 2.4, 0.16),
        "MR-B",
        [0.96, 0.68, 0.24],
    );
    let mut final_sens = make_target_sphere(
        "p_dbl_target",
        TargetClass::Sensor,
        final_pos,
        1.4,
        "S-DBL",
        [0.24, 0.94, 0.72],
    );
    final_sens.min_bounces_required = 2;

    PracticeAssembly {
        theme: SkylineTheme::GlassRefractor,
        nominal_range_u: 44.0 * tier.range_scale(),
        crosswind: Vec3::ZERO,
        timing_window_ticks: 0,
        reflector_hops: 2,
        par_shots: 1,
        par_ticks: 260,
        coverage: vec![
            CoverageLabel::SurveyReflectorBounce,
            CoverageLabel::MultiReflectorChain,
            CoverageLabel::BlockedEasyPath,
        ],
        platforms: vec![default_deck("p_dbl_deck")],
        obstacles: vec![ObstacleBlock {
            id: "p_dbl_baffle".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(
                Vec3::new(1.5, 0.0, -15.5),
                Vec3::new(14.0, 9.0, -14.0),
            ),
            color_rgb: [0.28, 0.34, 0.42],
            decorative_skyline: false,
        }],
        screens: vec![],
        fields: vec![],
        targets: vec![r1, r2, final_sens],
        routes: vec![],
        dag_nodes: vec![ObjectiveNode {
            id: "p_dbl_obj".into(),
            label: "Chain two survey reflectors around steel baffle".into(),
            required_target_ids: vec!["p_dbl_target".into()],
            depends_on: vec![],
            max_elapsed_ticks: None,
            noncontact_required: false,
            unlocks_exit: true,
        }],
        actions: vec![
            ReferenceAction::AimAndFireTarget {
                target_id: "p_dbl_r1".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WaitTicks(55),
            ReferenceAction::WalkToExit,
        ],
        note: "Bank one pulse across two calibrated survey reflectors around an occluding baffle.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

fn build_refraction_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    _spawn_eye: Vec3,
) -> PracticeAssembly {
    let range_u = 36.0 * tier.range_scale();
    let dir_sign = if rng.next_u64() % 2 == 0 { 1.0 } else { -1.0 };
    let switch_pos = Vec3::new(-5.0 * dir_sign, 2.0, -18.0);
    let dish_pos = Vec3::new(5.5 * dir_sign, 2.4, -range_u);

    let mut sw = make_target_sphere(
        "p_ref_switch",
        TargetClass::PowerSwitch,
        switch_pos,
        0.95,
        "SW-RF",
        [0.34, 0.88, 0.96],
    );
    sw.toggles_field_ids = vec!["p_ref_lens".into()];
    sw.toggles_screen_ids = vec!["p_ref_screen".into()];

    let dish = make_target_sphere(
        "p_ref_dish",
        TargetClass::Sensor,
        dish_pos,
        1.15,
        "S-RF",
        [0.24, 0.92, 0.82],
    );

    let screen = ProtectiveScreen {
        id: "p_ref_screen".into(),
        obb: Obb::new(
            Vec3::new(dish_pos.x, 2.5, dish_pos.z + 3.0),
            Vec3::new(3.6, 3.2, 0.25),
            Quat::IDENTITY,
        ),
        initially_active: true,
        color_rgb: [0.22, 0.78, 0.96],
    };

    let field = RefractingField {
        id: "p_ref_lens".into(),
        bounds: Aabb::new(
            Vec3::new(-12.0, -2.0, -range_u + 4.0),
            Vec3::new(12.0, 9.0, -14.0),
        ),
        initially_active: true,
        refractive_index_i: 1.32,
        deflection_accel: Vec3::new(dir_sign * 4.5, 0.0, 0.0),
        color_rgb: [0.26, 0.72, 0.94],
    };

    PracticeAssembly {
        theme: SkylineTheme::GlassRefractor,
        nominal_range_u: range_u,
        crosswind: Vec3::ZERO,
        timing_window_ticks: 0,
        reflector_hops: 0,
        par_shots: 2,
        par_ticks: 290,
        coverage: vec![
            CoverageLabel::PowerSwitchCircuit,
            CoverageLabel::ProtectiveScreenBypass,
            CoverageLabel::RefractingFieldBend,
        ],
        platforms: vec![default_deck("p_ref_deck")],
        obstacles: vec![],
        screens: vec![screen],
        fields: vec![field],
        targets: vec![sw, dish],
        routes: vec![],
        dag_nodes: vec![
            ObjectiveNode {
                id: "p_ref_n1".into(),
                label: "Trip circuit breaker inside refracting atrium".into(),
                required_target_ids: vec!["p_ref_switch".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: false,
            },
            ObjectiveNode {
                id: "p_ref_n2".into(),
                label: "Tag exposed glass sensor after field drops".into(),
                required_target_ids: vec!["p_ref_dish".into()],
                depends_on: vec!["p_ref_n1".into()],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            },
        ],
        actions: vec![
            ReferenceAction::AimAndFireTarget {
                target_id: "p_ref_switch".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WaitTicks(14),
            ReferenceAction::AimAndFireTarget {
                target_id: "p_ref_dish".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WalkToExit,
        ],
        note: "Compensate active refractive deflection to drop the protective screen, then clean-shot the dish.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

fn build_noncontact_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    _spawn_eye: Vec3,
) -> PracticeAssembly {
    let range_u = 30.0 * tier.range_scale();
    let dest_x = if rng.next_u64() % 2 == 0 { 6.2 } else { -6.2 };
    let safe_pad = PlatformBlock {
        id: "p_nc_safe_spawn".into(),
        bounds: Aabb::new(Vec3::new(-9.0, -1.5, -2.0), Vec3::new(9.0, 0.0, 9.0)),
        color_rgb: [0.24, 0.28, 0.34],
        restricted_contact: false,
    };
    let bridge_walk = PlatformBlock {
        id: "p_nc_flank".into(),
        bounds: Aabb::new(
            Vec3::new(dest_x - 2.2, -1.5, -12.0),
            Vec3::new(dest_x + 2.2, 0.0, -1.8),
        ),
        color_rgb: [0.28, 0.32, 0.38],
        restricted_contact: false,
    };
    let restricted_center = PlatformBlock {
        id: "p_nc_restricted_apron".into(),
        bounds: Aabb::new(Vec3::new(-3.2, -1.5, -11.5), Vec3::new(3.2, 0.02, -2.5)),
        color_rgb: [0.76, 0.22, 0.22],
        restricted_contact: true,
    };
    let exit_pad = PlatformBlock {
        id: "p_nc_exit_pad".into(),
        bounds: Aabb::new(Vec3::new(-9.0, -1.5, -16.0), Vec3::new(9.0, 0.0, -11.8)),
        color_rgb: [0.24, 0.28, 0.34],
        restricted_contact: false,
    };

    let mut plate = make_target_plate(
        "p_nc_plate",
        TargetClass::MechanicalPlate,
        Vec3::new(dest_x, 2.2, -range_u),
        Quat::IDENTITY,
        Vec3::new(1.3, 1.3, 0.18),
        "MP-NC",
        [0.95, 0.62, 0.24],
    );
    plate.periodic_track = PeriodicTrack {
        waveform: PeriodicWaveform::LinearShuttle {
            amplitude: Vec3::new(2.4, 0.4, 0.0),
            period_ticks: 180,
            phase_ticks: 0,
        },
        ..Default::default()
    };

    PracticeAssembly {
        theme: SkylineTheme::SodiumOverpass,
        nominal_range_u: range_u,
        crosswind: Vec3::new(-3.2 * tier.wind_scale(), 0.0, 0.0),
        timing_window_ticks: 0,
        reflector_hops: 0,
        par_shots: 1,
        par_ticks: 310,
        coverage: vec![
            CoverageLabel::NoncontactConstraint,
            CoverageLabel::RooftopReposition,
            CoverageLabel::MovingDroneLead,
        ],
        platforms: vec![safe_pad, bridge_walk, restricted_center, exit_pad],
        obstacles: vec![ObstacleBlock {
            id: "p_nc_pillar".into(),
            kind: ObstacleKind::TowerPillar,
            bounds: Aabb::new(Vec3::new(-1.8, 0.0, -14.5), Vec3::new(1.8, 8.5, -13.0)),
            color_rgb: [0.34, 0.28, 0.26],
            decorative_skyline: false,
        }],
        screens: vec![],
        fields: vec![],
        targets: vec![plate],
        routes: vec![],
        dag_nodes: vec![ObjectiveNode {
            id: "p_nc_obj".into(),
            label: "Flank around restricted apron and strike moving mechanical shutter".into(),
            required_target_ids: vec!["p_nc_plate".into()],
            depends_on: vec![],
            max_elapsed_ticks: None,
            noncontact_required: true,
            unlocks_exit: true,
        }],
        actions: vec![
            ReferenceAction::MoveTo {
                destination: Vec3::new(dest_x, 0.0, 1.0),
                sprint: true,
                jump_midway: false,
            },
            ReferenceAction::MoveTo {
                destination: Vec3::new(dest_x, 0.0, -13.0),
                sprint: true,
                jump_midway: false,
            },
            ReferenceAction::AimAndFireTarget {
                target_id: "p_nc_plate".into(),
                lead_ticks: 8,
                hold_breath: true,
            },
            ReferenceAction::WalkToExit,
        ],
        note: "Flank via side walkway around crimson restricted apron before engaging mechanical shutter.".into(),
        exit_pos: Vec3::new(dest_x, 1.0, -14.0),
    }
}

fn build_start_gate_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    _spawn_eye: Vec3,
) -> PracticeAssembly {
    let range_u = 32.0 * tier.range_scale();
    let gate_max = 40 + tier.window_slack_ticks();
    let gate_id = "p_gate_alpha".to_string();
    let shift_x = rng.range_f64(-2.0, 2.0);

    let mut starter = make_target_sphere(
        "p_gate_starter",
        TargetClass::PowerSwitch,
        Vec3::new(-4.5 + shift_x, 2.2, -20.0),
        1.0,
        "GT-0",
        [0.98, 0.80, 0.22],
    );
    starter.starts_gate_id = Some(gate_id.clone());

    let mut gated_a = make_target_sphere(
        "p_gate_follow",
        TargetClass::Sensor,
        Vec3::new(4.5 + shift_x, 2.4, -range_u),
        1.05,
        "GT-1",
        [0.24, 0.92, 0.88],
    );
    gated_a.required_gate_window = Some((gate_id.clone(), 4, gate_max));

    PracticeAssembly {
        theme: SkylineTheme::SodiumOverpass,
        nominal_range_u: range_u,
        crosswind: Vec3::ZERO,
        timing_window_ticks: gate_max,
        reflector_hops: 0,
        par_shots: 2,
        par_ticks: 240,
        coverage: vec![
            CoverageLabel::StartGatedSequence,
            CoverageLabel::TimeWindowChallenge,
            CoverageLabel::ResourceCapPar,
        ],
        platforms: vec![default_deck("p_gate_deck")],
        obstacles: vec![],
        screens: vec![],
        fields: vec![],
        targets: vec![starter, gated_a],
        routes: vec![],
        dag_nodes: vec![
            ObjectiveNode {
                id: "p_gate_n1".into(),
                label: "Arm start-gate telemetry beacon".into(),
                required_target_ids: vec!["p_gate_starter".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: false,
            },
            ObjectiveNode {
                id: "p_gate_n2".into(),
                label: "Hit coupled sensor inside active gate window".into(),
                required_target_ids: vec!["p_gate_follow".into()],
                depends_on: vec!["p_gate_n1".into()],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            },
        ],
        actions: vec![
            ReferenceAction::AimAndFireTarget {
                target_id: "p_gate_starter".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WaitGateElapsed {
                gate_id,
                offset_ticks: 8,
            },
            ReferenceAction::AimAndFireTarget {
                target_id: "p_gate_follow".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WalkToExit,
        ],
        note: "Practice rhythm transition between start-gate switch and coupled relay dish.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

fn build_delayed_sync_drill(
    rng: &mut SplitMix64,
    tier: PracticeDifficultyTier,
    _spawn_eye: Vec3,
) -> PracticeAssembly {
    let delay = match tier {
        PracticeDifficultyTier::Tier1 => 32,
        PracticeDifficultyTier::Tier2 => 40,
        PracticeDifficultyTier::Tier3 => 48,
    };
    let y_mid = rng.range_f64(2.1, 3.0);
    let mut trig = make_target_sphere(
        "p_dl_resonator",
        TargetClass::DelayedCausalTrigger,
        Vec3::new(-5.5, y_mid, -22.0),
        1.05,
        "DL-R",
        [0.86, 0.42, 0.96],
    );
    trig.delayed_emitter = Some(DelayedEmitterSpec {
        delay_ticks: delay,
        emit_direction: Vec3::new(1.0, 0.025, 0.0).normalized(),
        emit_speed: 112.0,
        emit_gravity_scale: 0.25,
        muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
    });

    let gate_id = "p_dl_gate".to_string();
    let mut gate_sw = make_target_sphere(
        "p_dl_arm",
        TargetClass::PowerSwitch,
        Vec3::new(-5.5, y_mid + 3.0, -22.0),
        0.95,
        "DL-ARM",
        [0.98, 0.80, 0.24],
    );
    gate_sw.starts_gate_id = Some(gate_id.clone());

    let mut echo_sensor = make_target_sphere(
        "p_dl_echo",
        TargetClass::Sensor,
        Vec3::new(10.5, y_mid, -22.0),
        1.25,
        "DL-E",
        [0.22, 0.92, 0.76],
    );
    echo_sensor.required_gate_window = Some((gate_id.clone(), 4, delay + 28));

    PracticeAssembly {
        theme: SkylineTheme::ZenithDusk,
        nominal_range_u: 32.0 * tier.range_scale(),
        crosswind: Vec3::ZERO,
        timing_window_ticks: 30,
        reflector_hops: 0,
        par_shots: 2,
        par_ticks: 290,
        coverage: vec![
            CoverageLabel::DelayedCausalTrigger,
            CoverageLabel::StartGatedSequence,
            CoverageLabel::BlockedEasyPath,
        ],
        platforms: vec![default_deck("p_dl_deck")],
        obstacles: vec![ObstacleBlock {
            id: "p_dl_shutter".into(),
            kind: ObstacleKind::BlockedEasyShutter,
            bounds: Aabb::new(Vec3::new(3.5, -1.0, -17.5), Vec3::new(14.5, 9.0, -16.0)),
            color_rgb: [0.30, 0.26, 0.38],
            decorative_skyline: false,
        }],
        screens: vec![],
        fields: vec![],
        targets: vec![trig, gate_sw, echo_sensor],
        routes: vec![],
        dag_nodes: vec![
            ObjectiveNode {
                id: "p_dl_n1".into(),
                label: "Charge delayed resonator then immediately arm receiver gate".into(),
                required_target_ids: vec!["p_dl_resonator".into(), "p_dl_arm".into()],
                depends_on: vec![],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: false,
            },
            ObjectiveNode {
                id: "p_dl_n2".into(),
                label: "Catch delayed emission inside synchronized gate window".into(),
                required_target_ids: vec!["p_dl_echo".into()],
                depends_on: vec!["p_dl_n1".into()],
                max_elapsed_ticks: None,
                noncontact_required: false,
                unlocks_exit: true,
            },
        ],
        actions: vec![
            ReferenceAction::AimAndFireTarget {
                target_id: "p_dl_resonator".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WaitTicks(16),
            ReferenceAction::AimAndFireTarget {
                target_id: "p_dl_arm".into(),
                lead_ticks: 0,
                hold_breath: true,
            },
            ReferenceAction::WaitTicks(delay + 28),
            ReferenceAction::WalkToExit,
        ],
        note: "Pair delayed causal emission with timed receiver gate behind a shutter wall.".into(),
        exit_pos: Vec3::new(0.0, 1.0, -6.5),
    }
}

/// Deterministically builds one parametric training drill (`is_campaign: false`).
pub fn generate_practice_scenario(
    seed: u64,
    kind: PracticeScenarioKind,
    tier: PracticeDifficultyTier,
) -> AuthoredStage {
    let mut rng = SplitMix64::new(seed ^ ((kind as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)));
    let spawn = Vec3::new(0.0, 0.0, 5.0);
    let spawn_eye = spawn + Vec3::new(0.0, 1.65, 0.0);

    let asm = match kind {
        PracticeScenarioKind::VerticalDropDrill => build_drop_drill(&mut rng, tier, spawn_eye),
        PracticeScenarioKind::CrosswindCorridorDrill => {
            build_crosswind_drill(&mut rng, tier, spawn_eye)
        }
        PracticeScenarioKind::ThinLouverSlotDrill => {
            build_louver_slot_drill(&mut rng, tier, spawn_eye)
        }
        PracticeScenarioKind::DoubleReflectorCornerDrill => {
            build_double_reflector_drill(&mut rng, tier, spawn_eye)
        }
        PracticeScenarioKind::RefractorLensCurveDrill => {
            build_refraction_drill(&mut rng, tier, spawn_eye)
        }
        PracticeScenarioKind::NoncontactRimDrill => build_noncontact_drill(&mut rng, tier, spawn_eye),
        PracticeScenarioKind::StartGateCadenceDrill => {
            build_start_gate_drill(&mut rng, tier, spawn_eye)
        }
        PracticeScenarioKind::DelayedCausalSyncDrill => {
            build_delayed_sync_drill(&mut rng, tier, spawn_eye)
        }
    };

    let mut weather = weather_preset(asm.theme);
    weather.base_wind = asm.crosswind;
    if asm.crosswind.length() < 0.05 {
        weather.gust_amplitude = Vec3::ZERO;
        weather.spatial_turbulence = 0.0;
    }

    let id = format!("drill_{}_{}_{}", kind.code(), tier.label(), seed);
    let focus = asm
        .targets
        .first()
        .map(|t| t.base_position)
        .unwrap_or(Vec3::new(0.0, 2.0, -24.0));

    let level = LevelManifest {
        schema_version: LEVEL_SCHEMA_VERSION,
        id: id.clone(),
        title: format!("{} ({})", kind.title(), tier.label().to_uppercase()),
        subtitle: asm.note.clone(),
        is_campaign: false,
        theme: asm.theme,
        difficulty: DifficultyDrivers {
            chapter: 0,
            index_in_chapter: 0,
            nominal_range_u: asm.nominal_range_u,
            crosswind_magnitude: asm.crosswind.length(),
            timing_window_ticks: asm.timing_window_ticks,
            reflector_hops: asm.reflector_hops,
            par_shots: asm.par_shots,
            par_ticks: asm.par_ticks,
            pulse_capacitor_limit: if kind == PracticeScenarioKind::StartGateCadenceDrill {
                Some(3)
            } else {
                None
            },
        },
        coverage_labels: asm.coverage,
        weather,
        spawn: SpawnPose {
            position: spawn,
            yaw_rad: 0.0,
            pitch_rad: 0.0,
        },
        exit: ExitZone {
            center: asm.exit_pos,
            half_extents: Vec3::new(1.8, 1.6, 1.8),
            label: "Drill Exit".into(),
        },
        world_bounds: Aabb::new(Vec3::new(-65.0, -14.0, -110.0), Vec3::new(65.0, 50.0, 30.0)),
        platforms: asm.platforms,
        obstacles: asm.obstacles,
        screens: asm.screens,
        refracting_fields: asm.fields,
        targets: asm.targets,
        scripted_routes: asm.routes,
        objective_dag: ObjectiveDag {
            nodes: asm.dag_nodes,
        },
        camera_timeline: default_camera_timeline(&id, spawn, focus),
        skyline_props: make_standard_skyline(seed, asm.theme),
        author_notes: "Procedural drill pack scenario excluded from the 36-level campaign count.".into(),
    };

    AuthoredStage {
        level,
        plan: ReferenceSolutionPlan {
            actions: asm.actions,
            field_note: asm.note,
        },
    }
}

/// Generates all 8 parametric drill scenarios for a given `seed` and `tier`.
pub fn generate_practice_suite(
    seed: u64,
    tier: PracticeDifficultyTier,
) -> Vec<AuthoredStage> {
    PracticeScenarioKind::all()
        .into_iter()
        .map(|kind| generate_practice_scenario(seed, kind, tier))
        .collect()
}

/// Summary metrics verified across a generated practice suite.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PracticeSuiteReport {
    pub seed: u64,
    pub tier: PracticeDifficultyTier,
    pub scenario_count: usize,
    pub passed_count: usize,
    pub campaign_flags_all_false: bool,
    pub covered_labels: usize,
    pub diagnostics: Vec<String>,
}

/// Executes and verifies all 8 parametric drill scenarios at runtime.
pub fn audit_practice_suite(seed: u64, tier: PracticeDifficultyTier) -> PracticeSuiteReport {
    use crate::builder::synthesize_reference_inputs;
    use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
    use std::collections::HashSet;

    let suite = generate_practice_suite(seed, tier);
    let mut passed = 0usize;
    let mut all_non_campaign = true;
    let mut labels = HashSet::new();
    let mut diagnostics = Vec::new();

    for stage in &suite {
        if stage.level.is_campaign {
            all_non_campaign = false;
        }
        if let Err(err) = validate_level(&stage.level) {
            diagnostics.push(format!("{}: validate_level err: {err}", stage.level.id));
            continue;
        }
        for c in &stage.level.coverage_labels {
            labels.insert(*c);
        }
        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
        let mut world = match SimulationWorld::new(stage.level.clone(), cfg, settings) {
            Ok(w) => w,
            Err(err) => {
                diagnostics.push(format!("{}: sim init err: {err}", stage.level.id));
                continue;
            }
        };
        for inp in &inputs {
            world.step_tick(inp);
        }
        if world.completed && !world.noncontact_violated {
            passed += 1;
        } else {
            diagnostics.push(format!(
                "{}: completed={} nc={} failed={:?} activated={:?} pos=({:.2},{:.2},{:.2})",
                stage.level.id,
                world.completed,
                world.noncontact_violated,
                world.failed_reason,
                world.activated_targets,
                world.player.position.x,
                world.player.position.y,
                world.player.position.z
            ));
        }
    }

    PracticeSuiteReport {
        seed,
        tier,
        scenario_count: suite.len(),
        passed_count: passed,
        campaign_flags_all_false: all_non_campaign,
        covered_labels: labels.len(),
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn practice_pack_suite_completes_cleanly() {
        for tier in [PracticeDifficultyTier::Tier1, PracticeDifficultyTier::Tier2] {
            let report = audit_practice_suite(1042, tier);
            assert_eq!(report.scenario_count, 8);
            assert!(
                report.campaign_flags_all_false,
                "practice lanes must never set is_campaign=true"
            );
            assert_eq!(
                report.passed_count, report.scenario_count,
                "all 8 practice scenarios failed to pass at tier {:?}: {:?}",
                tier, report
            );
            assert!(report.covered_labels >= 15);
        }
    }
}
