use axum::{
    extract::State,
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use fi_ai::OllamaProvider;
use fi_analyzer::Aggregator;
use fi_core::AnalysisRequest;
use fi_db::Database;
use std::sync::Arc;

pub struct AppState {
    pub db: Database,
    pub ollama_url: String,
    pub ollama_model: String,
}

pub async fn run(state: Arc<AppState>, port: u16) -> anyhow::Result<()> {
    let app = Router::new()
        .route("/api/analyze", post(analyze))
        .route("/api/scans", get(list_scans))
        .route("/api/scans/:id", get(get_scan))
        .route("/api/goals", get(list_goals).post(create_goal))
        .route("/health", get(|| async { "ok" }))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .layer(tower_http::cors::CorsLayer::permissive())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{}", port)).await?;
    tracing::info!("File Inspector API listening on :{}", port);
    axum::serve(listener, app).await?;
    Ok(())
}

async fn analyze(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AnalysisRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let _provider = Box::new(OllamaProvider::new(
        &state.ollama_url,
        &state.ollama_model,
        0.3,
    ));

    // In a real implementation, we'd analyze all paths
    // For now, return a success response
    Ok(Json(serde_json::json!({"success": true, "paths": req.paths})))
}

async fn collect_items(_path: &str, _req: &AnalysisRequest, _items: &mut Vec<fi_core::FileAnalysisResult>) {
    // Simplified — real impl uses walkdir with depth/hidden filters
}

async fn list_scans(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<fi_db::ScanRecord>>, (StatusCode, String)> {
    state
        .db
        .list_scans(50)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

async fn get_scan(
    State(_state): State<Arc<AppState>>,
    axum::extract::Path(_id): axum::extract::Path<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::json!({"success": true})))
}

async fn list_goals(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<fi_db::ScanRecord>>, (StatusCode, String)> {
    state
        .db
        .list_scans(50)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}

#[derive(serde::Deserialize)]
struct CreateGoalBody {
    name: String,
    query: String,
    context: Option<String>,
}

async fn create_goal(
    State(_state): State<Arc<AppState>>,
    Json(_body): Json<CreateGoalBody>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::json!({"success": true})))
}
