//! Local HTTP + WebSocket server wiring the Parallax Range WebGL2 client directly
//! to the Rust simulation, campaign progression, replay verifier, editor, glTF, and render core.

pub mod inspector_api;
pub mod metrics;
pub mod metrics_exporter;
pub mod replay_library;
pub mod routes;
pub mod state;

pub use metrics::{ServerMetricsResponse, api_session_metrics};
pub use routes::{build_router, serve_app};
pub use state::{AppState, WorldSnapshot};
