use crate::state::AppState;
use axum::{
    Json,
    extract::{Path as AxumPath, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use pr_campaign::{
    PracticeDifficultyTier, audit_practice_suite, chapter_dossiers, export_journal_csv,
    generate_district_skyline,
};
use pr_editor::{audit_campaign_coverage, lint_level_manifest, validate_level_routes};
use pr_pulse::BallisticLookupTable;
use pr_replay::{audit_replay_forensics, render_trajectory_svg};
use pr_world::LocomotionEnvelope;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct BallisticsQueryResponse {
    pub range_u: f64,
    pub crosswind_x: f64,
    pub flight_ticks: f64,
    pub gravity_drop_u: f64,
    pub wind_deflection_u: f64,
    pub elevation_hold_mrad: f64,
    pub windage_hold_mrad: f64,
    pub recommended_zero_mrad: f64,
    pub range_card_text: String,
}

#[derive(Debug, Serialize)]
pub struct StageInspectorBundle {
    pub level_id: String,
    pub route_report: pr_editor::RouteReachabilityReport,
    pub skyline_audit: pr_campaign::DistrictSkylineAudit,
    pub lint_findings: Vec<pr_editor::EditorLintFinding>,
}

/// Returns campaign coverage & reuse audits across all 36 elevated city levels.
pub async fn api_inspector_coverage(State(state): State<AppState>) -> impl IntoResponse {
    let rt = state.lock().unwrap();
    let report = audit_campaign_coverage(&rt.catalog);
    Json(report)
}

/// Returns authored chapter field notes & lore dossiers across Chapters 1..=6.
pub async fn api_inspector_dossiers() -> impl IntoResponse {
    Json(chapter_dossiers())
}

/// Exports the current campaign play journal as downloadable CSV.
pub async fn api_inspector_journal_csv(State(state): State<AppState>) -> Response {
    let rt = state.lock().unwrap();
    let csv = export_journal_csv(&rt.journal);
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (header::CONTENT_DISPOSITION, "attachment; filename=\"parallax_range_journal.csv\""),
        ],
        csv,
    )
        .into_response()
}

/// Audits physical plausibility of recorded pulse traces in the active replay bundle.
pub async fn api_inspector_forensics(State(state): State<AppState>) -> Response {
    let rt = state.lock().unwrap();
    let Some(player) = &rt.replay_player else {
        return (
            StatusCode::NOT_FOUND,
            "no active replay loaded; POST /api/replay/load first",
        )
            .into_response();
    };
    let report = audit_replay_forensics(&player.bundle);
    Json(report).into_response()
}

/// Renders an SVG top/side schematic of all recorded pulse paths for the active replay.
pub async fn api_inspector_trajectory_svg(State(state): State<AppState>) -> Response {
    let rt = state.lock().unwrap();
    let svg = if let Some(player) = &rt.replay_player {
        render_trajectory_svg(&player.bundle, 920, 420)
    } else {
        let Ok(b) = pr_replay::record_replay_bundle(
            rt.world.level.clone(),
            rt.physics_config.clone(),
            rt.settings.clone(),
            rt.recorded_inputs.clone(),
        ) else {
            return (StatusCode::INTERNAL_SERVER_ERROR, "failed to record active trace").into_response();
        };
        render_trajectory_svg(&b, 920, 420)
    };
    ([(header::CONTENT_TYPE, "image/svg+xml")], svg).into_response()
}

/// Queries bilinear scope holdover and range card at `(range_u, wind_x)`.
pub async fn api_inspector_ballistics(
    State(state): State<AppState>,
    AxumPath((range_u, wind_x)): AxumPath<(f64, f64)>,
) -> impl IntoResponse {
    let rt = state.lock().unwrap();
    let table = BallisticLookupTable::build_standard(&rt.physics_config);
    let sol = table.query(range_u.clamp(5.0, 200.0), wind_x.clamp(-25.0, 25.0), &rt.settings);
    let card = table.format_range_card(wind_x.clamp(-25.0, 25.0));
    Json(BallisticsQueryResponse {
        range_u: sol.range_u,
        crosswind_x: sol.crosswind_u_per_t,
        flight_ticks: sol.flight_ticks,
        gravity_drop_u: sol.gravity_drop_u,
        wind_deflection_u: sol.wind_deflection_u,
        elevation_hold_mrad: sol.elevation_hold_mrad,
        windage_hold_mrad: sol.windage_hold_mrad,
        recommended_zero_mrad: sol.recommended_zero_mrad,
        range_card_text: card,
    })
}

/// Runs and reports route reachability, skyline clearance, and static lints for `level_id`.
pub async fn api_inspector_stage(
    State(state): State<AppState>,
    AxumPath(level_id): AxumPath<String>,
) -> Response {
    let rt = state.lock().unwrap();
    let Some(stage) = rt.catalog.find(&level_id) else {
        return (StatusCode::NOT_FOUND, "unknown level id").into_response();
    };
    let route_report = validate_level_routes(&stage.level, LocomotionEnvelope::default());
    let (_, skyline_audit) = generate_district_skyline(
        stage.level.difficulty.chapter as u64 * 101 + 17,
        stage.level.theme,
        stage.level.world_bounds,
    );
    let lint_findings = lint_level_manifest(&stage.level);
    Json(StageInspectorBundle {
        level_id,
        route_report,
        skyline_audit,
        lint_findings,
    })
    .into_response()
}

/// Runs live self-verification over all 8 parametric drill scenarios for `tier` (`t1|t2|t3`) and `seed`.
pub async fn api_inspector_practice_suite(
    AxumPath((tier, seed)): AxumPath<(String, u64)>,
) -> impl IntoResponse {
    let parsed_tier = match tier.to_ascii_lowercase().as_str() {
        "t2" | "tier2" => PracticeDifficultyTier::Tier2,
        "t3" | "tier3" => PracticeDifficultyTier::Tier3,
        _ => PracticeDifficultyTier::Tier1,
    };
    Json(audit_practice_suite(seed, parsed_tier))
}
