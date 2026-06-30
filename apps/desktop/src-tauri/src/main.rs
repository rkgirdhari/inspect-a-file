use fi_core::AppConfig;
use fi_db::Database;
use std::sync::Arc;
use tauri::Manager;

// Re-export command modules
mod phase5;

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let config = AppConfig::default();
    let db_path = config.database.path.clone();

    let db = tauri::async_runtime::block_on(async {
        Database::open(&db_path).await
    }).expect("Failed to open database");

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .manage(config.clone())
        .manage(Arc::new(db))
        .setup(move |app| {
            tracing::info!("File Inspector starting up (Phase 5 — Delta)...");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Core scan commands
            phase5::get_app_config,
            phase5::get_scan_history,
            phase5::get_scan_details,
            phase5::get_scan_summary,
            phase5::delete_scan,
            phase5::get_statistics,
            phase5::analyze_paths,
            // Security commands
            phase5::run_security_scan,
            phase5::get_security_report,
            phase5::get_security_findings,
            phase5::get_default_security_patterns,
            phase5::get_default_vulnerability_rules,
            // Rules commands
            phase5::run_rules_check,
            phase5::get_rule_report,
            phase5::get_rule_violations,
            phase5::list_rule_definitions,
            phase5::validate_rule_yaml,
            // Trends commands
            phase5::get_trend_report,
            phase5::get_trend_time_series,
            phase5::predict_metric,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
