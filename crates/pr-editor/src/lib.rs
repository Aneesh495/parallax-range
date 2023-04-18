//! Level editor session with undo/redo, play-in-place verification, reference solution validation,
//! layout similarity auditing, and mechanic coverage matrices.

pub mod audit;
pub mod diagnostics;
pub mod session;
pub mod templates;

pub use audit::{
    CampaignCoverageReport, LayoutAuditReport, MechanicReuseRecord, audit_campaign_coverage,
    audit_layout_uniqueness,
};
pub use diagnostics::{LevelDesignDiagnostics, TargetSightlineReport, analyze_level_design};
pub use session::{EditorCommand, EditorError, EditorSession, PlayInPlaceReport};
pub use templates::{
    cmd_insert_parapet_wall, cmd_insert_protective_screen, cmd_insert_refracting_zone,
    cmd_insert_skybridge_deck, cmd_insert_survey_reflector,
};
