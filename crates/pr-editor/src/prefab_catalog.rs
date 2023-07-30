use crate::session::{EditorCommand, EditorError, EditorSession};
use crate::templates::{
    cmd_insert_parapet_wall, cmd_insert_protective_screen, cmd_insert_refracting_zone,
    cmd_insert_skybridge_deck,
};
use pr_math::{Aabb, Quat, Vec3};
use pr_world::{
    CoverageLabel, ObstacleKind, PeriodicTrack, PinnedTargetGeometry, TargetClass, TargetEntity,
    TargetShape,
};
use serde::{Deserialize, Serialize};

/// Reusable multi-part puzzle architecture modules insertable inside the level editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorPrefabKind {
    ReflectorCourtyard,
    LouverSlotWall,
    FlankNoncontactBridge,
    RefractorLensGallery,
    DelayedEchoAlcove,
}

/// Generated multi-command prefab assembly ready for atomic insertion into an `EditorSession`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrefabAssembly {
    pub kind: EditorPrefabKind,
    pub label: String,
    pub commands: Vec<EditorCommand>,
    pub bounding_box: Aabb,
    pub coverage_hints: Vec<CoverageLabel>,
}

fn make_prefab_target(
    id: &str,
    class: TargetClass,
    pos: Vec3,
    rot: Quat,
    shape: TargetShape,
    callout: &str,
    rgb: [f32; 3],
) -> TargetEntity {
    let half = match shape {
        TargetShape::Sphere { radius } => Vec3::splat(radius * 1.1),
        TargetShape::PlateObb { half_extents } => half_extents,
    };
    TargetEntity {
        id: id.into(),
        class,
        base_position: pos,
        base_orientation: rot,
        shape,
        periodic_track: PeriodicTrack::default(),
        scripted_route_id: None,
        starts_gate_id: None,
        required_gate_window: None,
        toggles_screen_ids: vec![],
        toggles_field_ids: vec![],
        optional: class == TargetClass::OptionalCollectible,
        min_bounces_required: 0,
        reflector_gain: 1.0,
        delayed_emitter: None,
        pinned_geometry: PinnedTargetGeometry {
            anchor_local: Vec3::ZERO,
            wireframe_half_extents: half,
            callout_label: callout.into(),
            always_pinned: true,
        },
        accent_rgb: rgb,
    }
}

/// Synthesizes a multi-part city puzzle assembly anchored around `anchor` with unique suffix `tag`.
pub fn build_editor_prefab(
    kind: EditorPrefabKind,
    tag: &str,
    anchor: Vec3,
) -> PrefabAssembly {
    match kind {
        EditorPrefabKind::ReflectorCourtyard => {
            let deck = cmd_insert_skybridge_deck(
                &format!("{tag}_deck"),
                anchor + Vec3::new(-9.0, -1.5, -9.0),
                anchor + Vec3::new(9.0, 0.0, 9.0),
                false,
            );
            let baffle = cmd_insert_parapet_wall(
                &format!("{tag}_baffle"),
                anchor + Vec3::new(-1.5, 0.0, -1.0),
                anchor + Vec3::new(8.5, 6.5, 0.5),
                ObstacleKind::BlockedEasyShutter,
            );
            let mirror = EditorCommand::AddTarget(make_prefab_target(
                &format!("{tag}_mirror"),
                TargetClass::SurveyReflector,
                anchor + Vec3::new(-6.0, 2.2, 0.0),
                Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_4),
                TargetShape::PlateObb {
                    half_extents: Vec3::new(2.0, 2.0, 0.16),
                },
                "PF-R",
                [0.95, 0.84, 0.28],
            ));
            let mut receiver = make_prefab_target(
                &format!("{tag}_sensor"),
                TargetClass::Sensor,
                anchor + Vec3::new(5.5, 2.2, -5.5),
                Quat::IDENTITY,
                TargetShape::Sphere { radius: 1.0 },
                "PF-S",
                [0.24, 0.92, 0.84],
            );
            receiver.min_bounces_required = 1;
            PrefabAssembly {
                kind,
                label: "Reflector Courtyard".into(),
                commands: vec![deck, baffle, mirror, EditorCommand::AddTarget(receiver)],
                bounding_box: Aabb::new(
                    anchor + Vec3::new(-9.0, -1.5, -9.0),
                    anchor + Vec3::new(9.0, 6.5, 9.0),
                ),
                coverage_hints: vec![
                    CoverageLabel::SurveyReflectorBounce,
                    CoverageLabel::BlockedEasyPath,
                ],
            }
        }
        EditorPrefabKind::LouverSlotWall => {
            let w_l = cmd_insert_parapet_wall(
                &format!("{tag}_l"),
                anchor + Vec3::new(-10.0, 0.0, -0.15),
                anchor + Vec3::new(-1.4, 8.0, 0.15),
                ObstacleKind::ThinLouver,
            );
            let w_r = cmd_insert_parapet_wall(
                &format!("{tag}_r"),
                anchor + Vec3::new(1.4, 0.0, -0.15),
                anchor + Vec3::new(10.0, 8.0, 0.15),
                ObstacleKind::ThinLouver,
            );
            let lintel = cmd_insert_parapet_wall(
                &format!("{tag}_top"),
                anchor + Vec3::new(-1.4, 4.2, -0.2),
                anchor + Vec3::new(1.4, 8.0, 0.2),
                ObstacleKind::GantryBeam,
            );
            PrefabAssembly {
                kind,
                label: "Louver Aperture Wall".into(),
                commands: vec![w_l, w_r, lintel],
                bounding_box: Aabb::new(
                    anchor + Vec3::new(-10.0, 0.0, -0.2),
                    anchor + Vec3::new(10.0, 8.0, 0.2),
                ),
                coverage_hints: vec![CoverageLabel::CameraSwayHold],
            }
        }
        EditorPrefabKind::FlankNoncontactBridge => {
            let restricted = cmd_insert_skybridge_deck(
                &format!("{tag}_restricted"),
                anchor + Vec3::new(-3.0, -1.5, -5.0),
                anchor + Vec3::new(3.0, 0.0, 5.0),
                true,
            );
            let flank = cmd_insert_skybridge_deck(
                &format!("{tag}_flank"),
                anchor + Vec3::new(4.8, -1.5, -5.5),
                anchor + Vec3::new(7.8, 0.2, 5.5),
                false,
            );
            PrefabAssembly {
                kind,
                label: "Flank Noncontact Catwalk".into(),
                commands: vec![restricted, flank],
                bounding_box: Aabb::new(
                    anchor + Vec3::new(-3.0, -1.5, -5.5),
                    anchor + Vec3::new(7.8, 0.2, 5.5),
                ),
                coverage_hints: vec![
                    CoverageLabel::NoncontactConstraint,
                    CoverageLabel::RooftopReposition,
                ],
            }
        }
        EditorPrefabKind::RefractorLensGallery => {
            let field_id = format!("{tag}_lens");
            let screen_id = format!("{tag}_scr");
            let lens = cmd_insert_refracting_zone(
                &field_id,
                anchor + Vec3::new(-8.0, -1.0, -6.0),
                anchor + Vec3::new(8.0, 7.0, 6.0),
                1.34,
                Vec3::new(4.5, 0.0, 0.0),
            );
            let scr = cmd_insert_protective_screen(
                &screen_id,
                anchor + Vec3::new(0.0, 2.5, -7.0),
                Vec3::new(3.2, 2.8, 0.25),
                0.0,
            );
            let mut sw = make_prefab_target(
                &format!("{tag}_sw"),
                TargetClass::PowerSwitch,
                anchor + Vec3::new(-5.5, 2.2, 2.0),
                Quat::IDENTITY,
                TargetShape::Sphere { radius: 0.9 },
                "SW-PF",
                [0.32, 0.88, 0.96],
            );
            sw.toggles_field_ids.push(field_id);
            sw.toggles_screen_ids.push(screen_id);
            PrefabAssembly {
                kind,
                label: "Refractor Lens Gallery".into(),
                commands: vec![lens, scr, EditorCommand::AddTarget(sw)],
                bounding_box: Aabb::new(
                    anchor + Vec3::new(-8.0, -1.0, -7.5),
                    anchor + Vec3::new(8.0, 7.0, 6.0),
                ),
                coverage_hints: vec![
                    CoverageLabel::RefractingFieldBend,
                    CoverageLabel::ProtectiveScreenBypass,
                    CoverageLabel::PowerSwitchCircuit,
                ],
            }
        }
        EditorPrefabKind::DelayedEchoAlcove => {
            let mut reson = make_prefab_target(
                &format!("{tag}_resonator"),
                TargetClass::DelayedCausalTrigger,
                anchor,
                Quat::IDENTITY,
                TargetShape::Sphere { radius: 1.0 },
                "DL-PF",
                [0.86, 0.42, 0.96],
            );
            reson.delayed_emitter = Some(pr_world::DelayedEmitterSpec {
                delay_ticks: 36,
                emit_direction: Vec3::new(1.0, 0.03, 0.0).normalized(),
                emit_speed: 110.0,
                emit_gravity_scale: 0.25,
                muzzle_offset: Vec3::new(1.2, 0.0, 0.0),
            });
            let echo = make_prefab_target(
                &format!("{tag}_echo"),
                TargetClass::Sensor,
                anchor + Vec3::new(12.0, 0.0, 0.0),
                Quat::IDENTITY,
                TargetShape::Sphere { radius: 1.1 },
                "EC-PF",
                [0.24, 0.92, 0.82],
            );
            PrefabAssembly {
                kind,
                label: "Delayed Echo Alcove".into(),
                commands: vec![EditorCommand::AddTarget(reson), EditorCommand::AddTarget(echo)],
                bounding_box: Aabb::new(
                    anchor + Vec3::new(-1.5, -1.5, -1.5),
                    anchor + Vec3::new(13.5, 1.5, 1.5),
                ),
                coverage_hints: vec![CoverageLabel::DelayedCausalTrigger],
            }
        }
    }
}

/// Applies every command inside `assembly` sequentially to `session`.
pub fn apply_prefab_to_session(
    session: &mut EditorSession,
    assembly: &PrefabAssembly,
) -> Result<usize, EditorError> {
    let mut applied = 0usize;
    for cmd in &assembly.commands {
        session.apply(cmd.clone())?;
        applied += 1;
    }
    Ok(applied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;

    #[test]
    fn editor_prefab_catalog_builds_and_applies_undoably() {
        let catalog = CampaignCatalog::load_default();
        let stage = catalog.stages[0].clone();
        let mut session = EditorSession::new(stage.level, stage.plan);
        let init_obs = session.level.obstacles.len();

        let wall = build_editor_prefab(
            EditorPrefabKind::LouverSlotWall,
            "prefab_w1",
            Vec3::new(0.0, 0.0, -14.0),
        );
        let count = apply_prefab_to_session(&mut session, &wall).expect("applies prefab");
        assert_eq!(count, 3);
        assert_eq!(session.level.obstacles.len(), init_obs + 3);

        for _ in 0..count {
            session.undo().expect("undo reverts step");
        }
        assert_eq!(session.level.obstacles.len(), init_obs);
    }
}
