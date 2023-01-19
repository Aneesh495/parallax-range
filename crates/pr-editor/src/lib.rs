//! Level editor session with undo/redo, play-in-place verification, reference solution validation,
//! layout similarity auditing, and mechanic coverage matrices.

pub mod audit;
pub mod session;

pub use audit::{
    CampaignCoverageReport, LayoutAuditReport, MechanicReuseRecord, audit_campaign_coverage,
    audit_layout_uniqueness,
};
pub use session::{EditorCommand, EditorError, EditorSession, PlayInPlaceReport};
