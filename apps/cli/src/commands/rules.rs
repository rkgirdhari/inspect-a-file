use clap::Subcommand;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum RulesCommands {
    /// Run rules check on a directory
    Run {
        /// Path to scan
        path: String,
        /// Custom rules YAML file
        #[arg(long)]
        config: Option<PathBuf>,
    },
    /// List all rule definitions
    List,
    /// Validate a rule YAML file
    Validate {
        yaml_file: PathBuf,
    },
}

pub async fn run(cmd: RulesCommands) -> anyhow::Result<()> {
    match cmd {
        RulesCommands::Run { path, config } => {
            let engine = if let Some(config_path) = config {
                let yaml = std::fs::read_to_string(&config_path)?;
                fi_rules::RuleEngine::from_yaml(&yaml)?
            } else {
                fi_rules::RuleEngine::load_default_rules()
            };

            println!("Running rules check on {}...", path);
            println!("Loaded {} rules", engine.rules.len());

            // Collect files
            let mut files = Vec::new();
            collect_files_for_rules(&path, &mut files);

            let scan_id = uuid::Uuid::new_v4();
            let report = engine.evaluate_scan(scan_id, &files);

            println!("\nRules Report:");
            println!("  Compliance Score: {}/100", report.summary.compliance_score);
            println!("  Total Violations: {}", report.summary.total_violations);
            println!("  Errors: {}", report.summary.error_count);
            println!("  Warnings: {}", report.summary.warning_count);
            println!("  Info: {}", report.summary.info_count);
            println!("  Style: {}", report.summary.style_count);
            println!("  Rules Passed: {}/{}", report.summary.rules_passed, report.summary.rules_evaluated);

            if !report.violations.is_empty() {
                println!("\nViolations:");
                for v in &report.violations {
                    let line = v.line_number.map(|n| format!(":{}", n)).unwrap_or_default();
                    println!("  [{}] {} @ {}{} — {}", v.severity, v.rule_name, v.file_path, line, v.message);
                }
            } else {
                println!("\n✅ All rules passed!");
            }
        }
        RulesCommands::List => {
            let engine = fi_rules::RuleEngine::load_default_rules();
            println!("Available Rules ({}):", engine.rules.len());
            println!("{:<35} {:<10} {}", "Rule ID", "Severity", "Name");
            println!("{}", "-".repeat(80));
            for rule in &engine.rules {
                println!("{:<35} {:<10} {}", rule.id, rule.severity, rule.name);
            }
        }
        RulesCommands::Validate { yaml_file } => {
            let yaml = std::fs::read_to_string(&yaml_file)?;
            match fi_rules::RuleEngine::from_yaml(&yaml) {
                Ok(engine) => {
                    println!("✅ Valid rules file ({} rules loaded)", engine.rules.len());
                    for rule in &engine.rules {
                        match fi_rules::RuleEngine::validate_rule(rule) {
                            Ok(()) => println!("  ✅ {}: OK", rule.id),
                            Err(e) => println!("  ❌ {}: {}", rule.id, e),
                        }
                    }
                }
                Err(e) => {
                    eprintln!("❌ Invalid rules file: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
    Ok(())
}

fn collect_files_for_rules(path: &str, files: &mut Vec<fi_rules::ScanFile>) {
    let p = std::path::Path::new(path);
    if p.is_file() {
        let ext = p.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
        let content = std::fs::read_to_string(path).ok();
        let metrics = compute_metrics_from_content(content.as_deref().unwrap_or(""));
        files.push(fi_rules::ScanFile {
            path: path.to_string(),
            file_type: None,
            language: map_ext_to_language(&ext),
            content,
            metrics,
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
                collect_files_for_rules(&entry_path.to_string_lossy(), files);
            } else if entry_path.is_file() {
                let ext = entry_path.extension().map(|e| e.to_string_lossy().to_string()).unwrap_or_default();
                let content = std::fs::read_to_string(&entry_path).ok();
                let metrics = compute_metrics_from_content(content.as_deref().unwrap_or(""));
                files.push(fi_rules::ScanFile {
                    path: entry_path.to_string_lossy().to_string(),
                    file_type: None,
                    language: map_ext_to_language(&ext),
                    content,
                    metrics,
                });
            }
        }
    }
}

fn compute_metrics_from_content(content: &str) -> fi_rules::FileMetrics {
    let line_count = content.lines().count() as u32;
    let todo_count = content.lines()
        .filter(|l| l.contains("TODO") || l.contains("FIXME") || l.contains("HACK"))
        .count() as u32;

    fi_rules::FileMetrics {
        line_count,
        todo_count,
        file_size: content.len() as u64,
        ..Default::default()
    }
}

fn map_ext_to_language(ext: &str) -> Option<String> {
    let lang = match ext {
        "rs" => "rust", "go" => "go", "py" => "python",
        "js" | "jsx" => "javascript", "ts" | "tsx" => "typescript",
        "java" => "java", "c" => "c", "cpp" | "cc" | "cxx" => "cpp",
        "cs" => "csharp", "rb" => "ruby", "php" => "php",
        _ => return None,
    };
    Some(lang.to_string())
}
