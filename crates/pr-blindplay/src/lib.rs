//! Multi-seed blind-play agent harness, level variant generator, error taxonomy,
//! onboarding friction analysis, and explicit accessibility assist validation (G04).

pub mod agent;
pub mod assist_ab_study;
pub mod curriculum_audit;
pub mod heatmap;
pub mod heatmap_export;
pub mod onboarding;
pub mod report;

pub use agent::{BlindPlayConfig, BlindPlayErrorKind, run_blind_play_trial};
pub use assist_ab_study::{
    AssistAbStudyReport, AssistCohort, CohortAggregateSummary, CohortLevelOutcome,
    format_assist_ab_markdown, run_assist_ab_study,
};
pub use curriculum_audit::{
    ChapterDifficultySummary, CurriculumCurveReport, analyze_curriculum_curve,
};
pub use heatmap::{BlindPlayErrorHistogram, summarize_error_histogram};
pub use heatmap_export::{
    BlindPlayChapterHeatmap, ChapterHeatmapRow, build_chapter_error_heatmap,
    format_heatmap_markdown, render_blindplay_heatmap_svg,
};
pub use onboarding::{
    AdaptivePlayerHint, OnboardingCurveAudit, OnboardingLevelAssessment, assess_level_onboarding,
    audit_onboarding_progression, generate_level_hints,
};
pub use report::{
    AccessibilityAssistReport, BlindPlayLevelReport, BlindPlaySuiteReport,
    run_accessibility_validation, run_blind_play_suite,
};
