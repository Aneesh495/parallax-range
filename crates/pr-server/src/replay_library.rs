use crate::state::AppState;
use axum::{
    Json,
    extract::{Path as AxumPath, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use pr_campaign::{
    CampaignParAuditReport, ChallengeExecutionSummary, DailyChallengeContract,
    StageOpticalFieldCard, audit_campaign_par_calibration, build_weekly_gauntlet,
    execute_challenge_contract, generate_stage_field_card,
};
use pr_replay::{
    ReplayDiffReport, build_one_tick_mistimed_variant, diff_replays, extract_replay_kinematics,
    record_replay_bundle,
};
use pr_world::{LevelAtmosphereReport, LevelSpatialIndex, SpatialSightlineAudit, analyze_level_atmosphere};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ReplayCatalogItem {
    pub level_id: String,
    pub chapter: u8,
    pub title: String,
    pub par_shots: u32,
    pub par_ticks: u32,
    pub has_delayed_resonator: bool,
    pub reflector_hops: u32,
}

#[derive(Debug, Serialize)]
pub struct FinaleDiffWitnessResponse {
    pub level_id: String,
    pub exact_fire_tick: u32,
    pub mistimed_fire_tick: u32,
    pub exact_peak_speed: f64,
    pub diff: ReplayDiffReport,
}

#[derive(Debug, Serialize)]
pub struct WeeklyGauntletBundleResponse {
    pub week_label: String,
    pub contracts: Vec<DailyChallengeContract>,
    pub outcomes: Vec<ChallengeExecutionSummary>,
    pub all_completed: bool,
}

#[derive(Debug, Serialize)]
pub struct LevelDiagnosticsBundle {
    pub field_card: StageOpticalFieldCard,
    pub atmosphere: LevelAtmosphereReport,
    pub sightlines: SpatialSightlineAudit,
}

/// Lists campaign replay metadata sorted in progression order.
pub async fn api_inspector_replay_catalog(State(state): State<AppState>) -> impl IntoResponse {
    let rt = state.lock().unwrap();
    let items: Vec<ReplayCatalogItem> = rt
        .catalog
        .stages
        .iter()
        .map(|s| {
            let l = &s.level;
            ReplayCatalogItem {
                level_id: l.id.clone(),
                chapter: l.difficulty.chapter,
                title: l.title.clone(),
                par_shots: l.difficulty.par_shots,
                par_ticks: l.difficulty.par_ticks,
                has_delayed_resonator: l
                    .targets
                    .iter()
                    .any(|t| t.delayed_emitter.is_some()),
                reflector_hops: l.difficulty.reflector_hops,
            }
        })
        .collect();
    Json(items)
}

/// Returns optical field card, Koschmieder visibility profile, and BVH sightlines for `level_id`.
pub async fn api_inspector_field_card(
    State(state): State<AppState>,
    AxumPath(level_id): AxumPath<String>,
) -> Response {
    let rt = state.lock().unwrap();
    let Some(stage) = rt.catalog.find(&level_id) else {
        return (StatusCode::NOT_FOUND, "unknown level id").into_response();
    };
    let field_card = generate_stage_field_card(stage);
    let atmosphere = analyze_level_atmosphere(&stage.level);
    let sightlines = LevelSpatialIndex::build(&stage.level).audit_sightlines(&stage.level);
    Json(LevelDiagnosticsBundle {
        field_card,
        atmosphere,
        sightlines,
    })
    .into_response()
}

/// Runs par vs simulated shot/tick calibration audit across all 36 campaign stages.
pub async fn api_inspector_par_audit(State(state): State<AppState>) -> Response {
    let rt = state.lock().unwrap();
    let rep: Result<CampaignParAuditReport, String> = audit_campaign_par_calibration(&rt.catalog);
    match rep {
        Ok(r) => Json(r).into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e).into_response(),
    }
}

/// Computes exact vs +1 tick mistimed structural lockstep diff on Finale `ch06_06`.
pub async fn api_inspector_finale_diff(State(state): State<AppState>) -> Response {
    let rt = state.lock().unwrap();
    let Some(stage) = rt.catalog.find("ch06_06") else {
        return (StatusCode::NOT_FOUND, "missing ch06_06").into_response();
    };
    let inputs = pr_campaign::synthesize_reference_inputs(
        &stage.level,
        &stage.plan,
        &rt.physics_config,
        &rt.settings,
    );
    let Ok(exact) = record_replay_bundle(
        stage.level.clone(),
        rt.physics_config.clone(),
        rt.settings.clone(),
        inputs,
    ) else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "failed to record ch06_06").into_response();
    };
    let Ok((mistimed, exact_fire_tick, mistimed_fire_tick)) =
        build_one_tick_mistimed_variant(&exact, 2, 1)
    else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "failed mistimed build").into_response();
    };
    let Ok(diff) = diff_replays(&exact, &mistimed) else {
        return (StatusCode::INTERNAL_SERVER_ERROR, "failed replay diff").into_response();
    };
    let kin = extract_replay_kinematics(&exact);

    Json(FinaleDiffWitnessResponse {
        level_id: "ch06_06".into(),
        exact_fire_tick,
        mistimed_fire_tick,
        exact_peak_speed: kin.peak_speed_u_per_t,
        diff,
    })
    .into_response()
}

/// Generates and executes the 6-chapter seeded weekly gauntlet for `week_label`.
pub async fn api_inspector_weekly_gauntlet(
    State(state): State<AppState>,
    AxumPath(week_label): AxumPath<String>,
) -> impl IntoResponse {
    let rt = state.lock().unwrap();
    let contracts = build_weekly_gauntlet(&rt.catalog, &week_label);
    let mut outcomes = Vec::with_capacity(contracts.len());
    for c in &contracts {
        if let Ok(sum) = execute_challenge_contract(&rt.catalog, c) {
            outcomes.push(sum);
        }
    }
    let all_completed = !outcomes.is_empty() && outcomes.iter().all(|o| o.completed);
    Json(WeeklyGauntletBundleResponse {
        week_label,
        contracts,
        outcomes,
        all_completed,
    })
}
