//! 36-level elevated city campaign, procedural practice lanes, scoring with canonical tie-breaks,
//! atomic unlock persistence with v1->v2 migration, and stage-by-stage play journal.

pub mod builder;
pub mod catalog;
pub mod challenge;
pub mod challenge_pack;
pub mod chapter_guides;
pub mod district_props;
pub mod export_journal;
pub mod journal;
pub mod levels_ch01;
pub mod levels_ch02;
pub mod levels_ch03;
pub mod levels_ch04;
pub mod levels_ch05;
pub mod levels_ch06;
pub mod par_optimizer;
pub mod persistence;
pub mod practice;
pub mod practice_pack;
pub mod route_graph;
pub mod scoring;
pub mod story_notes;

pub use builder::{
    AuthoredStage, ReferenceAction, ReferenceSolutionPlan, solve_aim_angles_for_point,
    synthesize_reference_inputs,
};
pub use catalog::{CAMPAIGN_LEVEL_COUNT, CampaignCatalog};
pub use challenge::{ChallengeModifier, MedalRank, apply_challenge_modifier, evaluate_medal_rank};
pub use challenge_pack::{
    ChallengeExecutionSummary, DailyChallengeContract, build_weekly_gauntlet,
    execute_challenge_contract, generate_seeded_challenge,
};
pub use chapter_guides::{
    StageOpticalFieldCard, TargetCalibrationEntry, build_all_campaign_field_cards,
    format_field_cards_markdown, generate_stage_field_card,
};
pub use district_props::{
    DistrictArchProfile, DistrictSkylineAudit, district_arch_profile,
    filter_props_outside_play_corridor, generate_district_skyline,
};
pub use export_journal::export_journal_csv;
pub use journal::{CampaignPlayJournal, PlayJournalEntry, RouteWaypointSummary};
pub use par_optimizer::{
    CampaignParAuditReport, StageParAudit, audit_campaign_par_calibration,
    audit_stage_par_calibration,
};
pub use persistence::{
    CampaignSaveState, CampaignSaveStateV1, LevelProgressRecord, PersistenceError,
    SAVE_SCHEMA_VERSION, load_or_recover_save, migrate_save_v1_to_v2, save_state_atomic,
};
pub use practice::{PracticeKind, generate_practice_lane};
pub use practice_pack::{
    PracticeDifficultyTier, PracticeScenarioKind, PracticeSuiteReport, audit_practice_suite,
    generate_practice_scenario, generate_practice_suite,
};
pub use route_graph::{ChapterRouteProgress, summarize_chapter_routes};
pub use scoring::{LevelScoreBreakdown, compute_level_score};
pub use story_notes::{ChapterDossier, chapter_dossiers};
