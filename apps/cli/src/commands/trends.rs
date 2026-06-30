use clap::Subcommand;

#[derive(Subcommand)]
pub enum TrendsCommands {
    /// Analyze trends for a directory (demo with synthetic data)
    Report {
        /// Project path
        path: String,
    },
    /// Show prediction for a metric
    Predict {
        /// Project path
        path: String,
        /// Metric name (total_files, total_lines, maturity_score, avg_complexity)
        #[arg(default_value = "total_lines")]
        metric: String,
        /// Days to predict ahead
        #[arg(long, default_value = "30")]
        days: u32,
    },
}

pub async fn run(cmd: TrendsCommands) -> anyhow::Result<()> {
    use fi_trends::{TrendAnalyzer, TimeSeriesPoint, ProjectMetrics};
    use chrono::{Utc, Duration};
    use uuid::Uuid;

    match cmd {
        TrendsCommands::Report { path } => {
            println!("Trend Analysis for: {}", path);
            println!("\nNote: In the desktop app, trends are computed from actual scan history.");
            println!("The CLI analyzes the current state of the directory.\n");

            // Compute current stats
            let (files, lines, size) = scan_directory_stats(&path);

            println!("Current State:");
            println!("  Files: {}", files);
            println!("  Lines (approx): {}", lines);
            println!("  Total Size: {}", format_size(size));

            let analyzer = TrendAnalyzer::new();

            // Demo: create two synthetic data points to show diff
            let now = Utc::now();
            let points = vec![
                TimeSeriesPoint {
                    timestamp: now - Duration::days(7),
                    scan_id: Uuid::new_v4(),
                    scan_label: "1 week ago (estimated)".to_string(),
                    metrics: ProjectMetrics {
                        total_files: (files as f64 * 0.9) as u32,
                        total_lines: (lines as f64 * 0.9) as u64,
                        total_size: (size as f64 * 0.9) as u64,
                        maturity_score: 45,
                        avg_complexity: 6.5,
                        ..Default::default()
                    },
                },
                TimeSeriesPoint {
                    timestamp: now,
                    scan_id: Uuid::new_v4(),
                    scan_label: "Current".to_string(),
                    metrics: ProjectMetrics {
                        total_files: files,
                        total_lines: lines,
                        total_size: size,
                        maturity_score: 50,
                        avg_complexity: 7.0,
                        ..Default::default()
                    },
                },
            ];

            let report = analyzer.analyze(&path, points);

            println!("\nTrend Direction: {:?}", report.analysis.direction);
            println!("Files/day: {:.1}", report.analysis.velocity.files_per_day);
            println!("Lines/day: {:.0}", report.analysis.velocity.lines_per_day);
            println!("Milestones detected: {}", report.analysis.milestones.len());
            for m in &report.analysis.milestones {
                println!("  - {}", m.description);
            }
        }
        TrendsCommands::Predict { path, metric, days } => {
            use fi_trends::TimeSeriesPoint;
            let analyzer = TrendAnalyzer::new();

            let (files, lines, size) = scan_directory_stats(&path);
            let now = Utc::now();
            let points: Vec<TimeSeriesPoint> = (0..5)
                .map(|i| {
                    let offset = 4 - i;
                    TimeSeriesPoint {
                        timestamp: now - chrono::Duration::days(offset * 7),
                        scan_id: Uuid::new_v4(),
                        scan_label: format!("{} weeks ago", offset),
                        metrics: ProjectMetrics {
                            total_files: ((files as f64) * (0.8 + 0.05 * i as f64)) as u32,
                            total_lines: ((lines as f64) * (0.8 + 0.05 * i as f64)) as u64,
                            avg_complexity: 6.0 + 0.2 * i as f64,
                            maturity_score: (40 + i * 3) as u8,
                            ..Default::default()
                        },
                    }
                })
                .collect();

            let pred = analyzer.predict(&points, &metric, days);

            println!("Prediction for '{}' in {} days:", metric, days);
            println!("  Current value: {:.1}", pred.current_value);
            println!("  Predicted value: {:.1}", pred.predicted_value);
            println!("  Confidence: {:.1}%", pred.confidence);
            println!("  Method: {:?}", pred.method);

            let change = pred.predicted_value - pred.current_value;
            let change_pct = if pred.current_value > 0.0 {
                (change / pred.current_value) * 100.0
            } else {
                0.0
            };
            println!(
                "  Change: {}{:.1} ({}{:.1}%)",
                if change >= 0.0 { "+" } else { "" },
                change,
                if change_pct >= 0.0 { "+" } else { "" },
                change_pct
            );
        }
    }
    Ok(())
}

fn scan_directory_stats(path: &str) -> (u32, u64, u64) {
    let mut files = 0u32;
    let mut lines = 0u64;
    let mut size = 0u64;

    fn walk(dir: &std::path::Path, files: &mut u32, lines: &mut u64, size: &mut u64) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue; }
            if matches!(name.as_str(), "node_modules" | "target" | ".git") { continue; }

            if path.is_dir() {
                walk(&path, files, lines, size);
            } else if path.is_file() {
                *files += 1;
                if let Ok(meta) = entry.metadata() {
                    *size += meta.len();
                }
                if let Ok(content) = std::fs::read_to_string(&path) {
                    *lines += content.lines().count() as u64;
                }
            }
        }
    }

    walk(std::path::Path::new(path), &mut files, &mut lines, &mut size);
    (files, lines, size)
}

fn format_size(bytes: u64) -> String {
    if bytes < 1024 { return format!("{} B", bytes); }
    if bytes < 1024 * 1024 { return format!("{:.1} KB", bytes as f64 / 1024.0); }
    if bytes < 1024 * 1024 * 1024 { return format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0)); }
    format!("{:.1} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
}
