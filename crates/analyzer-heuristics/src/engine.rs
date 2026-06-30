//! Heuristic engine implementation — AI-free fallback analysis.

use fi_core::{
    CompletionAssessment, FileAnalysisResult, FileType, RelevanceMatch,
    RelevanceReport, SuggestedAction,
};

/// Heuristic engine — AI-free fallback analysis.
/// All methods are associated functions (no instance state needed).
pub struct HeuristicEngine;

impl HeuristicEngine {
    /// Generates AI-free completion assessments using file ratios and TODO counts.
    pub fn assess_completion(items: &[FileAnalysisResult]) -> CompletionAssessment {
        let code_count = items.iter().filter(|i| i.file_type == FileType::Code).count();
        let test_count = items.iter().filter(|i| i.has_tests == Some(true)).count();
        let doc_count = items.iter().filter(|i| i.file_type == FileType::Document).count();
        let config_count = items.iter().filter(|i| i.file_type == FileType::Config).count();
        let total_todos: u32 = items.iter().filter_map(|i| i.todo_count).sum();
        let total_errors: u32 = items.iter().filter_map(|i| i.error_count).sum();

        // Code implementation: based on syntax error ratio
        let error_ratio = if code_count > 0 { total_errors as f64 / code_count as f64 } else { 0.0 };
        let code_impl = ((1.0 - error_ratio.min(1.0)) * 100.0) as u8;

        // Test coverage: test files vs code files ratio
        let test_ratio = if code_count > 0 { test_count as f64 / code_count as f64 } else { 0.0 };
        let test_coverage = (test_ratio.min(1.0) * 100.0) as u8;

        // Documentation: doc files vs code files ratio
        let doc_ratio = if code_count > 0 { doc_count as f64 / code_count as f64 } else { 0.0 };
        let documentation = (doc_ratio.min(1.0) * 100.0) as u8;

        // Configuration: presence of config files
        let configuration = if config_count >= 3 { 90 } else if config_count >= 1 { 60 } else { 20 };

        // Overall: weighted average
        let overall = ((code_impl as f64 * 0.35)
            + (test_coverage as f64 * 0.30)
            + (documentation as f64 * 0.20)
            + (configuration as f64 * 0.15)) as u8;

        let assessment = format!(
            "Heuristic assessment: {}% code, {}% tests, {}% docs, {}% config. {} TODOs, {} syntax errors.",
            code_impl, test_coverage, documentation, configuration, total_todos, total_errors
        );

        CompletionAssessment {
            code_implementation: code_impl,
            test_coverage,
            documentation,
            configuration,
            overall_maturity: overall,
            assessment,
        }
    }

    /// Generates AI-free synopsis using structural patterns.
    pub fn generate_synopsis(items: &[FileAnalysisResult]) -> String {
        let doc_files = items.iter().filter(|i| i.file_type == FileType::Document).count();
        let config_files = items.iter().filter(|i| i.file_type == FileType::Config).count();

        let mut languages: Vec<&str> = items.iter()
            .filter_map(|i| i.language.as_deref())
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .collect();
        languages.sort();

        let mut parts = Vec::new();

        // Project type detection
        let project_type = detect_project_type(items);
        parts.push(format!("This appears to be a {} project.", project_type));

        // Language summary
        if !languages.is_empty() {
            parts.push(format!("Primary languages: {}.", languages.join(", ")));
        }

        // Maturity hint
        let has_tests = items.iter().any(|i| i.has_tests == Some(true));
        let has_docs = doc_files > 0;
        let has_config = config_files > 0;
        let maturity = match (has_tests, has_docs, has_config) {
            (true, true, true) => "appears production-ready with tests, docs, and config",
            (true, true, false) => "has tests and docs but lacks config files",
            (true, false, _) => "has tests but lacks documentation",
            (false, true, _) => "has documentation but lacks tests",
            (false, false, _) => "is in early stage without tests or docs",
        };
        parts.push(format!("The project {}.", maturity));

        parts.join(" ")
    }

    /// Scores relevance using keyword matching against the goal.
    pub fn score_relevance(items: &[FileAnalysisResult], goal: &str) -> RelevanceReport {
        // Note: to_lowercase() returns owned String, so we collect Vec<String>
        let goal_terms: Vec<String> = goal.split_whitespace()
            .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
            .filter(|w| w.len() > 2)
            .collect();

        let mut matches = Vec::new();

        for item in items {
            let mut score = 0u8;
            let mut reasons = Vec::new();

            // Check path components
            let path_lower = item.path.to_lowercase();
            for term in &goal_terms {
                if path_lower.contains(term.as_str()) {
                    score = score.saturating_add(25);
                    reasons.push(format!("path contains '{}'", term));
                }
            }

            // Check keywords
            for kw in &item.keywords {
                let kw_lower = kw.to_lowercase();
                for term in &goal_terms {
                    if kw_lower.contains(term.as_str()) || term.contains(&kw_lower) {
                        score = score.saturating_add(15);
                        reasons.push(format!("keyword match: '{}'", kw));
                    }
                }
            }

            // Check language
            if let Some(lang) = &item.language {
                for term in &goal_terms {
                    if lang.to_lowercase().contains(term.as_str()) {
                        score = score.saturating_add(10);
                        reasons.push(format!("language: {}", lang));
                    }
                }
            }

            // Check dependencies
            for dep in &item.dependencies {
                let dep_lower = dep.to_lowercase();
                for term in &goal_terms {
                    if dep_lower.contains(term.as_str()) {
                        score = score.saturating_add(20);
                        reasons.push(format!("dependency: {}", dep));
                    }
                }
            }

            score = score.min(100);

            if score >= 30 {
                let action = if score >= 80 {
                    SuggestedAction::HighPriority
                } else if score >= 40 {
                    SuggestedAction::Inspect
                } else {
                    SuggestedAction::Skip
                };

                matches.push(RelevanceMatch {
                    path: item.path.clone(),
                    score,
                    reason: if reasons.is_empty() {
                        "Low confidence match".into()
                    } else {
                        reasons.join("; ")
                    },
                    suggested_action: action,
                });
            }
        }

        matches.sort_by(|a, b| b.score.cmp(&a.score));
        let avg = if matches.is_empty() {
            0
        } else {
            (matches.iter().map(|m| m.score as u32).sum::<u32>() / matches.len() as u32) as u8
        };

        let recommendation = if matches.iter().any(|m| m.score >= 70) {
            "Heuristic match found. AI unavailable — results may be less precise.".into()
        } else {
            "No strong heuristic matches. Refine your goal or enable AI for better results.".into()
        };

        RelevanceReport {
            score: avg,
            matched_items: matches.into_iter().filter(|m| m.score >= 40).collect(),
            recommendation,
        }
    }
}

/// Detects project type from file inventory.
fn detect_project_type(items: &[FileAnalysisResult]) -> String {
    let has_package_json = items.iter().any(|i| i.path.ends_with("package.json"));
    let has_cargo_toml = items.iter().any(|i| i.path.ends_with("Cargo.toml"));
    let has_pyproject = items.iter().any(|i| i.path.ends_with("pyproject.toml") || i.path.ends_with("setup.py"));
    let has_go_mod = items.iter().any(|i| i.path.ends_with("go.mod"));
    let has_tauri_conf = items.iter().any(|i| i.path.ends_with("tauri.conf.json"));

    if has_tauri_conf { return "Tauri desktop".into(); }
    if has_package_json { return "JavaScript/TypeScript".into(); }
    if has_cargo_toml { return "Rust".into(); }
    if has_pyproject { return "Python".into(); }
    if has_go_mod { return "Go".into(); }
    "unknown type".into()
}
