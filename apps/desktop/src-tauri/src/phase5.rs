// Phase 5 Tauri command handlers — Security, Rules, Trends
use fi_core::AppConfig;
use fi_db::Database;
use std::sync::Arc;
use tauri::{State, Emitter};
use uuid::Uuid;

// ─── Core Commands ─────────────────────────────────────────────────────────

#[tauri::command]
pub async fn get_app_config(config: State<'_, AppConfig>) -> Result<AppConfig, String> {
    Ok(config.inner().clone())
}

#[tauri::command]
pub async fn get_scan_history(
    db: State<'_, Arc<Database>>,
    limit: Option<i64>,
) -> Result<serde_json::Value, String> {
    let scans = db.list_scans(limit.unwrap_or(50)).await.map_err(|e| e.to_string())?;
    serde_json::to_value(scans).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_scan_details(
    db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<serde_json::Value, String> {
    let uuid = Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    let files = db.get_files_for_scan(uuid).await.map_err(|e| e.to_string())?;
    serde_json::to_value(files).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_scan_summary(
    db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<serde_json::Value, String> {
    let uuid = Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    let summary = db.get_summary(uuid).await.map_err(|e| e.to_string())?;
    serde_json::to_value(summary).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_scan(
    db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<(), String> {
    let uuid = Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    db.delete_scan(uuid).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_statistics(db: State<'_, Arc<Database>>) -> Result<serde_json::Value, String> {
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
    use fi_analyzer::{AnalysisEngine, Aggregator};
    use fi_core::{AnalysisRequest, Depth};

    let db = db.inner().clone();
    let root_path = paths.first().cloned().unwrap_or_default();
    let scan_id = db
        .create_scan(&root_path, (0.0, 0.0, 0.0, 0.0), deep)
        .await
        .map_err(|e| e.to_string())?;
    let scan_id_str = scan_id.to_string();

    let depth = if deep { Depth::Deep } else { Depth::Shallow };
    let request = AnalysisRequest {
        paths,
        depth,
        include_hidden: false,
        goal: goal.clone(),
        context: None,
    };

    let app_clone = app.clone();
    let scan_id_clone = scan_id;

    tauri::async_runtime::spawn(async move {
        let _ = app_clone.emit("scan-started", &serde_json::json!({
            "scan_id": scan_id_clone.to_string(),
            "deep": deep,
        }));

        let engine = AnalysisEngine::default();
        let req = request.clone();

        match tauri::async_runtime::spawn_blocking(move || engine.analyze(&req)).await {
            Ok(Ok(results)) => {
                let total_files = results.iter().filter(|r| r.file_type != fi_core::FileType::Folder).count();
                let total_size: u32 = results.iter().map(|r| r.size).sum();
                let duration_ms = 0u64;

                let _ = db.insert_files_batch(&results, scan_id_clone).await;
                let report = Aggregator::aggregate(&results, goal.as_deref(), None, duration_ms);
                let _ = db.save_summary(&report, scan_id_clone, duration_ms).await;
                let _ = db.complete_scan(scan_id_clone, total_files, 0, total_size as u64).await;

                let _ = app_clone.emit("scan-complete", &serde_json::json!({
                    "scan_id": scan_id_clone.to_string(),
                    "total_files": total_files,
                    "total_size": total_size,
                    "duration_ms": duration_ms,
                    "synopsis": &report.synopsis,
                }));
            }
            Ok(Err(e)) => {
                let _ = db.fail_scan(scan_id_clone, &e.to_string()).await;
                let _ = app_clone.emit("analysis-error", &serde_json::json!({"error": e.to_string()}));
            }
            Err(e) => {
                let _ = db.fail_scan(scan_id_clone, &format!("Join error: {}", e)).await;
            }
        }
    });

    Ok(scan_id_str)
}

// ─── Security Commands ──────────────────────────────────────────────────────

#[tauri::command]
pub async fn run_security_scan(
    db: State<'_, Arc<Database>>,
    scan_id: String,
    detect_secrets: Option<bool>,
    detect_vulns: Option<bool>,
    min_confidence: Option<u8>,
) -> Result<serde_json::Value, String> {
    use fi_security::{SecurityAnalyzer, SecurityConfig, FileRecord};

    let uuid = Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    let db_files = db.get_files_for_scan(uuid).await.map_err(|e| e.to_string())?;

    let config = SecurityConfig {
        detect_secrets: detect_secrets.unwrap_or(true),
        detect_vulnerabilities: detect_vulns.unwrap_or(true),
        min_secret_confidence: min_confidence.unwrap_or(50),
        allowlist: Vec::new(),
        exclude_paths: Vec::new(),
    };

    // Convert DB file records to security FileRecord
    let security_files: Vec<FileRecord> = db_files
        .iter()
        .map(|f| FileRecord {
            path: f.path.clone(),
            file_type: f.file_type.clone(),
            language: f.language.clone(),
            size: f.size as u64,
        })
        .collect();

    let analyzer = SecurityAnalyzer::new(config);
    let report = analyzer.analyze_scan(&security_files, uuid).await;

    serde_json::to_value(&report).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_security_report(
    _db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<serde_json::Value, String> {
    // In the full implementation, this would load from fi_db security_reports table
    Ok(serde_json::json!({ "scan_id": scan_id, "message": "Security report not persisted yet - run security scan first" }))
}

#[tauri::command]
pub async fn get_security_findings(
    _db: State<'_, Arc<Database>>,
    scan_id: String,
    severity: Option<String>,
) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "scan_id": scan_id, "severity": severity, "findings": [] }))
}

#[tauri::command]
pub fn get_default_security_patterns() -> serde_json::Value {
    let patterns = fi_security::SecretDetector::default_patterns();
    let list: Vec<serde_json::Value> = patterns.iter().map(|p| serde_json::json!({
        "id": p.id,
        "name": p.name,
        "description": p.description,
        "confidence": p.confidence,
        "severity": p.severity,
    })).collect();
    serde_json::json!({ "patterns": list, "count": list.len() })
}

#[tauri::command]
pub fn get_default_vulnerability_rules() -> serde_json::Value {
    let rules = fi_security::VulnerabilityScanner::default_rules();
    let list: Vec<serde_json::Value> = rules.iter().map(|r| serde_json::json!({
        "id": r.id,
        "name": r.name,
        "severity": r.severity,
        "cwe_id": r.cwe_id,
        "description": r.description,
        "recommendation": r.recommendation,
        "languages": r.languages,
    })).collect();
    serde_json::json!({ "rules": list, "count": list.len() })
}

// ─── Rules Commands ─────────────────────────────────────────────────────────

#[tauri::command]
pub async fn run_rules_check(
    db: State<'_, Arc<Database>>,
    scan_id: String,
    rules_yaml: Option<String>,
) -> Result<serde_json::Value, String> {
    use fi_rules::{RuleEngine, ScanFile, FileMetrics};

    let uuid = Uuid::parse_str(&scan_id).map_err(|e| e.to_string())?;
    let db_files = db.get_files_for_scan(uuid).await.map_err(|e| e.to_string())?;

    let engine = if let Some(yaml) = rules_yaml {
        RuleEngine::from_yaml(&yaml).map_err(|e| e.to_string())?
    } else {
        RuleEngine::load_default_rules()
    };

    // Convert DB file records to ScanFile
    let scan_files: Vec<ScanFile> = db_files.iter().map(|f| {
        // Try to read file content
        let content = std::fs::read_to_string(&f.path).ok();

        ScanFile {
            path: f.path.clone(),
            file_type: f.file_type.clone(),
            language: f.language.clone(),
            content,
            metrics: FileMetrics {
                line_count: f.line_count.unwrap_or(0) as u32,
                function_count: f.function_count.unwrap_or(0) as u32,
                cyclomatic_complexity: f.cyclomatic_complexity.unwrap_or(0) as u32,
                max_nesting_depth: f.max_nesting_depth.unwrap_or(0) as u32,
                file_size: f.size as u64,
                import_count: f.import_count.unwrap_or(0) as u32,
                todo_count: f.todo_count.unwrap_or(0) as u32,
                error_count: f.error_count.unwrap_or(0) as u32,
                class_count: f.class_count.unwrap_or(0) as u32,
                method_count: f.method_count.unwrap_or(0) as u32,
                code_lines: f.code_lines.unwrap_or(0) as u32,
                comment_lines: f.comment_lines.unwrap_or(0) as u32,
            },
        }
    }).collect();

    let report = engine.evaluate_scan(uuid, &scan_files);
    serde_json::to_value(&report).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_rule_report(
    _db: State<'_, Arc<Database>>,
    scan_id: String,
) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "scan_id": scan_id, "message": "Rule reports not persisted yet" }))
}

#[tauri::command]
pub async fn get_rule_violations(
    _db: State<'_, Arc<Database>>,
    scan_id: String,
    severity: Option<String>,
) -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({ "scan_id": scan_id, "severity": severity, "violations": [] }))
}

#[tauri::command]
pub async fn list_rule_definitions() -> Result<serde_json::Value, String> {
    let engine = fi_rules::RuleEngine::load_default_rules();
    let rules: Vec<serde_json::Value> = engine.rules.iter().map(|r| serde_json::json!({
        "id": r.id,
        "name": r.name,
        "description": r.description,
        "severity": r.severity,
        "enabled": r.enabled,
        "languages": r.languages,
        "tags": r.tags,
    })).collect();
    Ok(serde_json::json!({ "rules": rules, "count": rules.len() }))
}

#[tauri::command]
pub fn validate_rule_yaml(yaml: String) -> Result<serde_json::Value, String> {
    match fi_rules::RuleEngine::from_yaml(&yaml) {
        Ok(engine) => {
            let mut all_valid = true;
            let mut errors: Vec<String> = Vec::new();
            for rule in &engine.rules {
                if let Err(e) = fi_rules::RuleEngine::validate_rule(rule) {
                    all_valid = false;
                    errors.push(format!("{}: {}", rule.id, e));
                }
            }
            Ok(serde_json::json!({
                "valid": all_valid,
                "rule_count": engine.rules.len(),
                "errors": errors,
            }))
        }
        Err(e) => Err(format!("YAML parse error: {}", e)),
    }
}

// ─── Trends Commands ────────────────────────────────────────────────────────

#[tauri::command]
pub async fn get_trend_report(
    db: State<'_, Arc<Database>>,
    project_path: String,
) -> Result<serde_json::Value, String> {
    use fi_trends::{TrendAnalyzer, TimeSeriesPoint, ProjectMetrics};
    use chrono::Utc;

    // Get scan history for this project path
    let scans = db.list_scans(100).await.map_err(|e| e.to_string())?;

    // Build time series from scan history
    let mut points: Vec<TimeSeriesPoint> = Vec::new();

    for scan in &scans {
        // Filter by project path (loose matching)
        let scan_path = &scan.root_path;
        if !scan_path.contains(&project_path) && !project_path.contains(scan_path.as_str()) {
            continue;
        }

        if let Ok(Some(summary)) = db.get_summary(scan.id).await {
            let metrics = ProjectMetrics {
                total_files: summary.total_files as u32,
                total_lines: 0, // Would need total_lines in summary
                total_size: summary.total_size as u64,
                code_files: 0,
                test_files: 0,
                doc_files: 0,
                avg_complexity: 0.0,
                max_complexity: 0,
                total_functions: 0,
                total_classes: 0,
                total_todos: 0,
                total_errors: 0,
                language_count: summary.languages.len() as u32,
                maturity_score: summary.overall_maturity,
                security_score: None,
                compliance_score: None,
            };

            points.push(TimeSeriesPoint {
                timestamp: scan.started_at,
                scan_id: scan.id,
                scan_label: scan.root_path.clone(),
                metrics,
            });
        }
    }

    // Sort by timestamp
    points.sort_by_key(|p| p.timestamp);

    let analyzer = TrendAnalyzer::new();
    let report = analyzer.analyze(&project_path, points);

    serde_json::to_value(&report).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_trend_time_series(
    db: State<'_, Arc<Database>>,
    project_path: String,
    limit: Option<usize>,
) -> Result<serde_json::Value, String> {
    use fi_trends::{TimeSeriesPoint, ProjectMetrics};

    let scans = db.list_scans(limit.unwrap_or(50) as i64).await.map_err(|e| e.to_string())?;

    let mut points: Vec<serde_json::Value> = Vec::new();

    for scan in &scans {
        let scan_path = &scan.root_path;
        if !scan_path.contains(&project_path) && !project_path.contains(scan_path.as_str()) {
            continue;
        }

        if let Ok(Some(summary)) = db.get_summary(scan.id).await {
            points.push(serde_json::json!({
                "timestamp": scan.started_at,
                "scan_id": scan.id,
                "scan_label": scan.root_path,
                "total_files": summary.total_files,
                "total_size": summary.total_size,
                "language_count": summary.languages.len(),
                "maturity_score": summary.overall_maturity,
            }));
        }
    }

    Ok(serde_json::json!({ "points": points, "count": points.len() }))
}

#[tauri::command]
pub async fn predict_metric(
    db: State<'_, Arc<Database>>,
    project_path: String,
    metric: String,
    days: u32,
) -> Result<serde_json::Value, String> {
    use fi_trends::{TrendAnalyzer, TimeSeriesPoint, ProjectMetrics};

    let scans = db.list_scans(50).await.map_err(|e| e.to_string())?;
    let mut points: Vec<TimeSeriesPoint> = Vec::new();

    for scan in &scans {
        if let Ok(Some(summary)) = db.get_summary(scan.id).await {
            let metrics = ProjectMetrics {
                total_files: summary.total_files as u32,
                maturity_score: summary.overall_maturity,
                ..Default::default()
            };
            points.push(TimeSeriesPoint {
                timestamp: scan.started_at,
                scan_id: scan.id,
                scan_label: scan.root_path.clone(),
                metrics,
            });
        }
    }

    points.sort_by_key(|p| p.timestamp);

    let analyzer = TrendAnalyzer::new();
    let prediction = analyzer.predict(&points, &metric, days);

    serde_json::to_value(&prediction).map_err(|e| e.to_string())
}
