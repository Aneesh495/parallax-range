use crate::state::AppState;
use axum::{Json, extract::State, response::IntoResponse};
use pr_pulse::sample_scope_rangefinder;
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ServerMetricsResponse {
    pub active_level_id: String,
    pub tick: u32,
    pub recorded_inputs_len: usize,
    pub pulse_traces_len: usize,
    pub shots_fired: u32,
    pub shots_hit: u32,
    pub completed: bool,
    pub rangefinder: pr_pulse::RangefinderReading,
}

pub async fn api_session_metrics(State(state): State<AppState>) -> impl IntoResponse {
    let rt = state.lock().unwrap();
    let rangefinder = sample_scope_rangefinder(&rt.world);
    Json(ServerMetricsResponse {
        active_level_id: rt.world.level.id.clone(),
        tick: rt.world.tick,
        recorded_inputs_len: rt.recorded_inputs.len(),
        pulse_traces_len: rt.world.pulse_traces.len(),
        shots_fired: rt.world.shots_fired,
        shots_hit: rt.world.shots_hit,
        completed: rt.world.completed,
        rangefinder,
    })
}
