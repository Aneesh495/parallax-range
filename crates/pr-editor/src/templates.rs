use crate::session::EditorCommand;
use pr_math::{Aabb, Obb, Quat, Vec3};
use pr_world::{
    ObstacleBlock, ObstacleKind, PeriodicTrack, PinnedTargetGeometry, PlatformBlock,
    ProtectiveScreen, RefractingField, TargetClass, TargetEntity, TargetShape,
};

/// Prefab insertion templates for the interactive level editor.
pub fn cmd_insert_skybridge_deck(id: &str, min: Vec3, max: Vec3, restricted_contact: bool) -> EditorCommand {
    EditorCommand::AddPlatform(PlatformBlock {
        id: id.into(),
        bounds: Aabb::new(min, max),
        color_rgb: if restricted_contact {
            [0.68, 0.24, 0.28]
        } else {
            [0.30, 0.34, 0.40]
        },
        restricted_contact,
    })
}

pub fn cmd_insert_parapet_wall(id: &str, min: Vec3, max: Vec3, kind: ObstacleKind) -> EditorCommand {
    EditorCommand::AddObstacle(ObstacleBlock {
        id: id.into(),
        kind,
        bounds: Aabb::new(min, max),
        color_rgb: [0.42, 0.44, 0.48],
        decorative_skyline: false,
    })
}

pub fn cmd_insert_protective_screen(id: &str, center: Vec3, half_extents: Vec3, yaw_rad: f64) -> EditorCommand {
    EditorCommand::AddScreen(ProtectiveScreen {
        id: id.into(),
        obb: Obb::new(
            center,
            half_extents,
            Quat::from_axis_angle(Vec3::UNIT_Y, yaw_rad),
        ),
        initially_active: true,
        color_rgb: [0.95, 0.45, 0.22],
    })
}

pub fn cmd_insert_refracting_zone(id: &str, min: Vec3, max: Vec3, index_i: f64, accel: Vec3) -> EditorCommand {
    EditorCommand::AddRefractingField(RefractingField {
        id: id.into(),
        bounds: Aabb::new(min, max),
        initially_active: true,
        refractive_index_i: index_i,
        deflection_accel: accel,
        color_rgb: [0.32, 0.85, 0.96],
    })
}

pub fn cmd_insert_survey_reflector(id: &str, pos: Vec3, yaw_rad: f64) -> EditorCommand {
    EditorCommand::AddTarget(TargetEntity {
        id: id.into(),
        class: TargetClass::SurveyReflector,
        base_position: pos,
        base_orientation: Quat::from_axis_angle(Vec3::UNIT_Y, yaw_rad),
        shape: TargetShape::PlateObb {
            half_extents: Vec3::new(2.2, 2.2, 0.16),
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
            wireframe_half_extents: Vec3::new(2.2, 2.2, 0.2),
            callout_label: id.to_uppercase(),
            always_pinned: true,
        },
        accent_rgb: [0.95, 0.84, 0.28],
    })
}
