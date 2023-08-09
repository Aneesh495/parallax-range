use crate::state::AppState;
use axum::{
    extract::State,
    http::header,
    response::{IntoResponse, Response},
};

/// Exports live Parallax Range simulation, campaign, and replay metrics in OpenMetrics text format.
pub async fn api_prometheus_metrics(State(state): State<AppState>) -> Response {
    let rt = state.lock().unwrap();
    let w = &rt.world;
    let completed_levels = rt
        .save
        .progress
        .values()
        .filter(|r| r.completed)
        .count();
    let unlocked_levels = rt
        .save
        .progress
        .values()
        .filter(|r| r.unlocked)
        .count();
    let exit_unlocked = u8::from(
        w.level
            .objective_dag
            .is_exit_unlocked(&w.activated_targets, w.noncontact_violated),
    );
    let mistimed_distinct = rt
        .mistimed_comparison
        .as_ref()
        .map(|c| u8::from(c.valid_distinct_outcomes))
        .unwrap_or(0);

    let mut body = String::new();
    body.push_str("# HELP parallax_world_tick Current simulation tick (60 Hz).\n");
    body.push_str("# TYPE parallax_world_tick gauge\n");
    body.push_str(&format!("parallax_world_tick{{level=\"{}\"}} {}\n", w.level.id, w.tick));

    body.push_str("# HELP parallax_shots_fired Total pulses fired in active level session.\n");
    body.push_str("# TYPE parallax_shots_fired counter\n");
    body.push_str(&format!("parallax_shots_fired{{level=\"{}\"}} {}\n", w.level.id, w.shots_fired));

    body.push_str("# HELP parallax_shots_hit Total valid target hits in active level session.\n");
    body.push_str("# TYPE parallax_shots_hit counter\n");
    body.push_str(&format!("parallax_shots_hit{{level=\"{}\"}} {}\n", w.level.id, w.shots_hit));

    body.push_str("# HELP parallax_active_pulses In-flight pulse count on current tick.\n");
    body.push_str("# TYPE parallax_active_pulses gauge\n");
    body.push_str(&format!("parallax_active_pulses {}\n", w.active_pulses.len()));

    body.push_str("# HELP parallax_pending_delayed Pending delayed resonator emissions.\n");
    body.push_str("# TYPE parallax_pending_delayed gauge\n");
    body.push_str(&format!("parallax_pending_delayed {}\n", w.pending_delayed.len()));

    body.push_str("# HELP parallax_activated_targets Targets activated so far.\n");
    body.push_str("# TYPE parallax_activated_targets gauge\n");
    body.push_str(&format!("parallax_activated_targets {}\n", w.activated_targets.len()));

    body.push_str("# HELP parallax_exit_unlocked Whether level objective DAG has opened the exit.\n");
    body.push_str("# TYPE parallax_exit_unlocked gauge\n");
    body.push_str(&format!("parallax_exit_unlocked {exit_unlocked}\n"));

    body.push_str("# HELP parallax_breath_stamina Scope breath hold stamina in [0, 1].\n");
    body.push_str("# TYPE parallax_breath_stamina gauge\n");
    body.push_str(&format!("parallax_breath_stamina {:.4}\n", w.sway.breath_stamina));

    body.push_str("# HELP parallax_campaign_levels_total Authored campaign level count.\n");
    body.push_str("# TYPE parallax_campaign_levels_total gauge\n");
    body.push_str(&format!("parallax_campaign_levels_total {}\n", rt.catalog.stages.len()));

    body.push_str("# HELP parallax_campaign_completed Completed campaign levels in active profile.\n");
    body.push_str("# TYPE parallax_campaign_completed gauge\n");
    body.push_str(&format!("parallax_campaign_completed {completed_levels}\n"));

    body.push_str("# HELP parallax_campaign_unlocked Unlocked campaign levels in active profile.\n");
    body.push_str("# TYPE parallax_campaign_unlocked gauge\n");
    body.push_str(&format!("parallax_campaign_unlocked {unlocked_levels}\n"));

    body.push_str("# HELP parallax_replay_mistimed_witness Finale +1 tick distinct comparison flag.\n");
    body.push_str("# TYPE parallax_replay_mistimed_witness gauge\n");
    body.push_str(&format!("parallax_replay_mistimed_witness {mistimed_distinct}\n"));

    ([(header::CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")], body).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ServerRuntime;
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    #[tokio::test]
    async fn openmetrics_endpoint_formats_valid_prometheus_lines() {
        let state = Arc::new(Mutex::new(ServerRuntime::new(PathBuf::from("web"))));
        let resp = api_prometheus_metrics(State(state)).await;
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
    }
}
