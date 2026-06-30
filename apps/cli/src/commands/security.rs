use clap::Subcommand;

#[derive(Subcommand)]
pub enum SecurityCommands {
    /// Run security scan on files in a directory
    Run {
        /// Path to scan
        path: String,
        #[arg(long)]
        no_secrets: bool,
        #[arg(long)]
        no_vulns: bool,
        #[arg(long, default_value = "50")]
        min_confidence: u8,
    },
    /// List built-in secret detection patterns
    Patterns,
    /// List built-in vulnerability rules
    Rules,
}

pub async fn run(cmd: SecurityCommands) -> anyhow::Result<()> {
    match cmd {
        SecurityCommands::Run { path, no_secrets, no_vulns, min_confidence } => {
            use fi_security::{SecurityAnalyzer, SecurityConfig, FileRecord};

            let config = SecurityConfig {
                detect_secrets: !no_secrets,
                detect_vulnerabilities: !no_vulns,
                min_secret_confidence: min_confidence,
                allowlist: Vec::new(),
                exclude_paths: Vec::new(),
            };
            let analyzer = SecurityAnalyzer::new(config);

            // Collect files from path
            let mut files = Vec::new();
            collect_files(&path, &mut files);

            println!("Scanning {} files in {}...", files.len(), path);

            let scan_id = uuid::Uuid::new_v4();
            let report = analyzer.analyze_scan(&files, scan_id).await;

            println!("\nSecurity Report:");
            println!("  Security Score: {}/100", report.summary.security_score);
            println!("  Total Findings: {}", report.summary.total_findings);
            println!("  Critical: {}", report.summary.critical_count);
            println!("  High: {}", report.summary.high_count);
            println!("  Medium: {}", report.summary.medium_count);
            println!("  Low: {}", report.summary.low_count);
            println!("  Files with Findings: {}", report.summary.files_with_findings);

            if !report.secret_findings.is_empty() {
                println!("\nSecret Findings ({}):", report.secret_findings.len());
                for f in &report.secret_findings {
                    println!("  [{}] {} @ {}:{} — {}",
                        f.severity, f.pattern_name, f.file_path, f.line_number, f.matched_text_redacted);
                }
            }

            if !report.vulnerability_findings.is_empty() {
                println!("\nVulnerability Findings ({}):", report.vulnerability_findings.len());
                for f in &report.vulnerability_findings {
                    let cwe = f.cwe_id.as_deref().unwrap_or("N/A");
                    println!("  [{}][{}] {} @ {}:{} — {}",
                        f.severity, cwe, f.rule_name, f.file_path, f.line_number, f.description);
                }
            }

            if report.summary.total_findings == 0 {
                println!("\n✅ No security findings!");
            }
        }
        SecurityCommands::Patterns => {
            let patterns = fi_security::SecretDetector::default_patterns();
            println!("Built-in Secret Detection Patterns ({}):", patterns.len());
            println!("{:<30} {:<10} {}", "Pattern ID", "Confidence", "Name");
            println!("{}", "-".repeat(70));
            for p in &patterns {
                println!("{:<30} {:<10} {}", p.id, p.confidence, p.name);
            }
        }
        SecurityCommands::Rules => {
            let rules = fi_security::VulnerabilityScanner::default_rules();
            println!("Built-in Vulnerability Rules ({}):", rules.len());
            println!("{:<25} {:<10} {:<12} {}", "Rule ID", "Severity", "CWE", "Name");
            println!("{}", "-".repeat(80));
            for r in &rules {
                let cwe = r.cwe_id.as_deref().unwrap_or("N/A");
                println!("{:<25} {:<10} {:<12} {}", r.id, r.severity, cwe, r.name);
            }
        }
    }
    Ok(())
}

fn collect_files(path: &str, files: &mut Vec<fi_security::FileRecord>) {
    let p = std::path::Path::new(path);
    if p.is_file() {
        let ext = p.extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default();
        let ft = classify_file_type(&ext);
        files.push(fi_security::FileRecord {
            path: path.to_string(),
            file_type: Some(ft),
            language: map_ext_to_language(&ext),
            size: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        });
        return;
    }

    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let entry_path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if name.starts_with('.') { continue; }
            if matches!(name.as_str(), "node_modules" | "target" | ".git") { continue; }

            if entry_path.is_dir() {
                collect_files(&entry_path.to_string_lossy(), files);
            } else if entry_path.is_file() {
                let ext = entry_path.extension()
                    .map(|e| e.to_string_lossy().to_string())
                    .unwrap_or_default();
                let ft = classify_file_type(&ext);
                files.push(fi_security::FileRecord {
                    path: entry_path.to_string_lossy().to_string(),
                    file_type: Some(ft),
                    language: map_ext_to_language(&ext),
                    size: entry.metadata().map(|m| m.len()).unwrap_or(0),
                });
            }
        }
    }
}

fn classify_file_type(ext: &str) -> String {
    match ext {
        "rs" | "go" | "py" | "js" | "jsx" | "ts" | "tsx" | "java" |
        "c" | "cpp" | "cs" | "rb" | "php" | "swift" => "code",
        "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp" => "image",
        "csv" | "sql" | "db" => "data",
        _ => "unknown",
    }.to_string()
}

fn map_ext_to_language(ext: &str) -> Option<String> {
    let lang = match ext {
        "rs" => "rust",
        "go" => "go",
        "py" => "python",
        "js" | "jsx" => "javascript",
        "ts" | "tsx" => "typescript",
        "java" => "java",
        "c" => "c",
        "cpp" | "cc" | "cxx" => "cpp",
        "cs" => "csharp",
        "rb" => "ruby",
        "php" => "php",
        _ => return None,
    };
    Some(lang.to_string())
}
