//! Multi-seed blind-play agent harness, level variant generator, error taxonomy,
//! onboarding friction analysis, and explicit accessibility assist validation (G04).

pub mod agent;
pub mod report;

pub use agent::{BlindPlayConfig, BlindPlayErrorKind, run_blind_play_trial};
pub use report::{
    AccessibilityAssistReport, BlindPlayLevelReport, BlindPlaySuiteReport,
    run_accessibility_validation, run_blind_play_suite,
};
