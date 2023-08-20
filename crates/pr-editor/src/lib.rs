//! Level editor session with undo/redo, play-in-place verification, reference solution validation,
//! layout similarity auditing, and mechanic coverage matrices.

pub mod audit;
pub mod diagnostics;
pub mod prefab_catalog;
pub mod route_validator;
pub mod serializer;
pub mod session;
pub mod symmetry_tools;
pub mod templates;

pub use audit::{
    CampaignCoverageReport, LayoutAuditReport, MechanicReuseRecord, audit_campaign_coverage,
    audit_layout_uniqueness,
};
pub use diagnostics::{LevelDesignDiagnostics, TargetSightlineReport, analyze_level_design};
pub use prefab_catalog::{
    EditorPrefabKind, PrefabAssembly, apply_prefab_to_session, build_editor_prefab,
};
pub use route_validator::{
    RouteReachabilityReport, VantageSightCheck, audit_all_stage_routes, validate_level_routes,
};
pub use serializer::{
    AuthoredStageBundle, EditorLintFinding, EditorSerializeError, LevelRevisionDiff, LintSeverity,
    diff_level_revisions, hash_authored_stage, lint_level_manifest,
};
pub use session::{EditorCommand, EditorError, EditorSession, PlayInPlaceReport};
pub use symmetry_tools::{
    TransformOperationReport, mirror_level_across_x, snap_level_geometry_to_grid,
    translate_level_sector,
};
pub use templates::{
    cmd_insert_parapet_wall, cmd_insert_protective_screen, cmd_insert_refracting_zone,
    cmd_insert_skybridge_deck, cmd_insert_survey_reflector,
};
