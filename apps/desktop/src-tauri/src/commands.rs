use crate::scan::Database;
use fi_core::AppConfig;
use std::sync::Arc;
use tauri::State;

#[tauri::command]
pub fn is_capture_active() -> bool {
    true // Placeholder - will be managed by a flag
}

#[tauri::command]
pub fn get_app_config(config: State<'_, AppConfig>) -> AppConfig {
    config.inner().clone()
}

#[tauri::command]
pub async fn show_overlay(app: tauri::AppHandle) -> Result<(), String> {
    // TODO: Implement overlay
    Ok(())
}

#[tauri::command]
pub async fn hide_overlay(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(overlay) = app.get_webview_window("overlay") {
        overlay.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn get_scan_history(
    db: State<'_, Arc<Database>>,
    limit: Option<i64>,
) -> Result<Vec<fi_db::ScanRecord>, String> {
    db.list_scans(limit.unwrap_or(50)).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_scan_details(
    db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<Vec<fi_db::FileRecord>, String> {
    let uuid = uuid::Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    db.get_files_for_scan(uuid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_scan_summary(
    db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<Option<fi_db::ScanSummaryRecord>, String> {
    let uuid = uuid::Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    db.get_summary(uuid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_scan(
    db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<(), String> {
    let uuid = uuid::Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    db.delete_scan(uuid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_statistics(
    db: State<'_, Arc<Database>>,
) -> Result<serde_json::Value, String> {
    let scan_count = db.get_scan_count().await.map_err(|e| e.to_string())?;
    let total_files = db.get_total_files_analyzed().await.map_err(|e| e.to_string())?;

    Ok(serde_json::json!({
        "total_scans": scan_count,
        "total_files_analyzed": total_files,
    }))
}

#[tauri::command]
pub async fn analyze_paths(
    app: tauri::AppHandle,
    db: State<'_, Arc<Database>>,
    paths: Vec<String>,
    deep: bool,
    goal: Option<String>,
) -> Result<String, String> {
    use fi_core::{AnalysisRequest, Depth};
    use fi_analyzer::{AnalysisEngine, Aggregator};

    let db = db.inner().clone();

    // Create a synthetic selection event for manual path analysis
    let root_path = paths.first().cloned().unwrap_or_default();
    let scan_id = db
        .create_scan(&root_path, (0.0, 0.0, 0.0, 0.0), deep)
        .await
        .map_err(|e| e.to_string())?;

    let scan_id_str = scan_id.to_string();

    let depth = if deep { Depth::Deep } else { Depth::Shallow };
    let request = AnalysisRequest {
        paths: paths.clone(),
        depth,
        include_hidden: false,
        goal: goal.clone(),
        context: None,
    };

    let app_clone = app.clone();
    let scan_id_clone = scan_id;
    tauri::async_runtime::spawn(async move {
        let start = std::time::Instant::now();

        let _ = app_clone.emit("scan-started", &serde_json::json!({
            "scan_id": scan_id_clone.to_string(),
            "deep": deep,
            "path_count": paths.len(),
        }));

        let engine = AnalysisEngine::default();
        let req = request.clone();
        let results = match tauri::async_runtime::spawn_blocking(move || {
            engine.analyze(&req)
        }).await {
            Ok(Ok(r)) => r,
            Ok(Err(e)) => {
                let _ = db.fail_scan(scan_id_clone, &e.to_string()).await;
                let _ = app_clone.emit("analysis-error", &serde_json::json!({
                    "error": e.to_string()
                }));
                return;
            }
            Err(e) => {
                let _ = db.fail_scan(scan_id_clone, &format!("Join error: {}", e)).await;
                return;
            }
        };

        let total_files = results.iter().filter(|r| r.file_type != fi_core::FileType::Folder).count();
        let total_folders = results.iter().filter(|r| r.file_type == fi_core::FileType::Folder).count();
        let total_size: u64 = results.iter().map(|r| r.size).sum();

        let _ = db.insert_files_batch(&results, scan_id_clone).await;

        let duration_ms = start.elapsed().as_millis() as u64;
        let report = Aggregator::aggregate(
            &results,
            goal.as_deref(),
            None,
            duration_ms,
        );

        let _ = db.save_summary(&report, scan_id_clone, duration_ms).await;
        let _ = db.complete_scan(scan_id_clone, total_files, total_folders, total_size).await;

        let _ = app_clone.emit("scan-complete", &serde_json::json!({
            "scan_id": scan_id_clone.to_string(),
            "total_files": total_files,
            "total_folders": total_folders,
            "total_size": total_size,
            "duration_ms": duration_ms,
            "synopsis": &report.synopsis,
        }));
    });

    Ok(scan_id_str)
}
