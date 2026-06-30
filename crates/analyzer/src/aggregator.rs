use fi_core::{
    AggregatedReport, CompletionAssessment, FileAnalysisResult, FileType, RelevanceReport,
    RelevanceMatch, SuggestedAction,
};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;

/// Aggregates individual file analysis results into a comprehensive report.
pub struct Aggregator;

impl Aggregator {
    /// Create an aggregated report from a list of file analysis results.
    pub fn aggregate(
        results: &[FileAnalysisResult],
        goal: Option<&str>,
        context: Option<&str>,
        duration_ms: u64,
    ) -> AggregatedReport {
        let total_items = results.len();
        let files = results.iter().filter(|r| r.file_type != FileType::Folder).count();
        let folders = results.iter().filter(|r| r.file_type == FileType::Folder).count();

        // Total size
        let total_size: u32 = results.iter().map(|r| r.size).sum();

        // Files by type
        let mut files_by_type: HashMap<String, u32> = HashMap::new();
        for result in results {
            let type_str = match result.file_type {
                FileType::Code => "code",
                FileType::Document => "document",
                FileType::Config => "config",
                FileType::Image => "image",
                FileType::Data => "data",
                FileType::Folder => "folder",
                FileType::Unknown => "unknown",
            };
            *files_by_type.entry(type_str.to_string()).or_insert(0) += 1;
        }

        // Languages
        let mut language_set: std::collections::HashSet<String> = std::collections::HashSet::new();
        for result in results {
            if let Some(lang) = &result.language {
                language_set.insert(lang.clone());
            }
        }
        let languages: Vec<String> = language_set.into_iter().collect();

        // Frameworks (extracted from dependencies)
        let mut framework_set: std::collections::HashSet<String> = std::collections::HashSet::new();
        let known_frameworks = [
            "react", "svelte", "vue", "angular", "next", "express", "fastify",
            "nestjs", "django", "flask", "fastapi", "tokio", "axum", "actix",
            "rocket", "tauri", "gin", "echo", "fiber", "tailwindcss", "vite",
            "webpack", "rollup", "esbuild", "serde", "sqlx", "diesel",
        ];
        for result in results {
            for dep in &result.dependencies {
                let dep_lower = dep.to_lowercase();
                if known_frameworks.contains(&dep_lower.as_str()) {
                    framework_set.insert(dep_lower);
                }
            }
        }
        let frameworks: Vec<String> = framework_set
            .into_iter()
            .map(|s| {
                s.split(|c: char| c.is_whitespace())
                    .next()
                    .unwrap_or(&s)
                    .to_string()
            })
            .collect();

        // Top keywords (aggregate across all files)
        let mut keyword_freq: HashMap<String, u32> = HashMap::new();
        for result in results {
            for keyword in &result.keywords {
                *keyword_freq.entry(keyword.clone()).or_insert(0) += 1;
            }
        }
        let mut top_keywords: Vec<(String, u32)> = keyword_freq.into_iter().collect();
        top_keywords.sort_by(|a, b| b.1.cmp(&a.1));
        top_keywords.truncate(15);
        let top_keywords: Vec<String> = top_keywords.into_iter().map(|(k, _)| k).collect();

        // Max depth (approximate from path analysis)
        let max_depth = results
            .iter()
            .map(|r| r.path.matches('\\').count().max(r.path.matches('/').count()))
            .max()
            .unwrap_or(0);

        // Generate synopsis
        let synopsis = Self::generate_synopsis(results, &languages, &frameworks, total_size);

        // Completion assessment
        let completion = Self::assess_completion(results);

        // Relevance (if goal provided)
        let relevance = if goal.is_some() {
            Some(Self::assess_relevance(results, goal.unwrap(), context))
        } else {
            None
        };

        AggregatedReport {
            id: Uuid::new_v4(),
            total_items: total_items as u32,
            files: files as u32,
            folders: folders as u32,
            files_by_type,
            total_size,
            max_depth: max_depth as u32,
            synopsis,
            languages,
            frameworks,
            top_keywords,
            completion,
            relevance,
            items: results.to_vec(),
            analyzed_at: Utc::now(),
            duration_ms: duration_ms as u32,
        }
    }

    fn generate_synopsis(
        results: &[FileAnalysisResult],
        languages: &[String],
        frameworks: &[String],
        total_size: u32,
    ) -> String {
        let mut parts = Vec::new();

        // File count and types
        let code_count = results.iter().filter(|r| r.file_type == FileType::Code).count();
        let doc_count = results.iter().filter(|r| r.file_type == FileType::Document).count();
        let config_count = results.iter().filter(|r| r.file_type == FileType::Config).count();

        parts.push(format!(
            "Analyzed {} files ({} code, {} docs, {} config)",
            results.len(),
            format_count(code_count, "code file"),
            format_count(doc_count, "document"),
            format_count(config_count, "config"),
        ));

        // Languages
        if !languages.is_empty() {
            parts.push(format!("Languages: {}", languages.join(", ")));
        }

        // Frameworks
        if !frameworks.is_empty() {
            parts.push(format!("Frameworks: {}", frameworks.join(", ")));
        }

        // Size
        parts.push(format!("Total size: {}", format_size(total_size)));

        // TODOs and errors
        let total_todos: u32 = results.iter().filter_map(|r| r.todo_count).sum();
        let total_errors: u32 = results.iter().filter_map(|r| r.error_count).sum();
        if total_todos > 0 {
            parts.push(format!("{} TODOs/FIXMEs found", total_todos));
        }
        if total_errors > 0 {
            parts.push(format!("{} potential error patterns", total_errors));
        }

        parts.join(". ")
    }

    fn assess_completion(results: &[FileAnalysisResult]) -> CompletionAssessment {
        let total_files = results.len().max(1);

        // Code implementation: based on code files with actual content
        let code_files = results.iter().filter(|r| r.file_type == FileType::Code).count();
        let code_with_content = results
            .iter()
            .filter(|r| r.file_type == FileType::Code && r.line_count.unwrap_or(0) > 10)
            .count();
        let code_implementation = if code_files > 0 {
            ((code_with_content as f64 / code_files as f64) * 100.0) as u8
        } else {
            0
        };

        // Test coverage: based on test files
        let test_files = results
            .iter()
            .filter(|r| r.has_tests == Some(true))
            .count();
        let test_coverage = if code_files > 0 {
            ((test_files as f64 / code_files as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };

        // Documentation: based on doc files
        let doc_files = results
            .iter()
            .filter(|r| r.has_documentation == Some(true) || r.file_type == FileType::Document)
            .count();
        let documentation = if total_files > 0 {
            ((doc_files as f64 / total_files as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };

        // Configuration: based on config files
        let config_files = results
            .iter()
            .filter(|r| r.file_type == FileType::Config)
            .count();
        let configuration = if total_files > 0 {
            ((config_files as f64 / total_files as f64) * 100.0).min(100.0) as u8
        } else {
            0
        };

        // Overall maturity: weighted average
        let overall_maturity = ((code_implementation as u32 * 40
            + test_coverage as u32 * 25
            + documentation as u32 * 20
            + configuration as u32 * 15)
            / 100) as u8;

        let assessment = match overall_maturity {
            80..=100 => "High maturity — well-structured project with tests, docs, and configuration".to_string(),
            60..=79 => "Moderate maturity — functional project with some gaps in testing or documentation".to_string(),
            40..=59 => "Developing — early-stage project with significant areas to improve".to_string(),
            20..=39 => "Minimal — sparse implementation, likely a prototype or experiment".to_string(),
            0..=19 => "Incomplete — very little substantive content found".to_string(),
            _ => "Unknown maturity".to_string(),
        };

        CompletionAssessment {
            code_implementation,
            test_coverage,
            documentation,
            configuration,
            overall_maturity,
            assessment,
        }
    }

    fn assess_relevance(
        results: &[FileAnalysisResult],
        goal: &str,
        _context: Option<&str>,
    ) -> RelevanceReport {
        let goal_lower = goal.to_lowercase();
        let goal_words: Vec<&str> = goal_lower.split_whitespace().collect();

        let mut matches: Vec<RelevanceMatch> = Vec::new();

        for result in results {
            let mut score: u32 = 0;
            let mut reasons = Vec::new();

            // Check if goal words appear in file name
            let file_name = std::path::Path::new(&result.path)
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();

            for word in &goal_words {
                if file_name.contains(word) {
                    score += 20;
                    reasons.push(format!("filename contains '{}'", word));
                }
            }

            // Check keywords
            for keyword in &result.keywords {
                let kw_lower = keyword.to_lowercase();
                if goal_words.iter().any(|gw| kw_lower.contains(gw) || gw.contains(&kw_lower)) {
                    score += 10;
                    reasons.push(format!("keyword match: '{}'", keyword));
                }
            }

            // Check language relevance
            if let Some(lang) = &result.language {
                let lang_lower = lang.to_lowercase();
                if goal_words.iter().any(|gw| lang_lower.contains(gw) || gw.contains(&lang_lower)) {
                    score += 15;
                    reasons.push(format!("language: {}", lang));
                }
            }

            // Check dependencies
            for dep in &result.dependencies {
                let dep_lower = dep.to_lowercase();
                if goal_words.iter().any(|gw| dep_lower.contains(gw) || gw.contains(&dep_lower)) {
                    score += 10;
                    reasons.push(format!("dependency: {}", dep));
                }
            }

            if score > 0 {
                let score = score.min(100) as u8;
                let action = if score >= 60 {
                    SuggestedAction::HighPriority
                } else if score >= 30 {
                    SuggestedAction::Inspect
                } else {
                    SuggestedAction::Skip
                };

                matches.push(RelevanceMatch {
                    path: result.path.clone(),
                    score,
                    reason: reasons.join("; "),
                    suggested_action: action,
                });
            }
        }

        matches.sort_by(|a, b| b.score.cmp(&a.score));
        matches.truncate(50);

        let overall_score = if matches.is_empty() {
            0
        } else {
            let total: u32 = matches.iter().map(|m| m.score as u32).sum();
            (total / matches.len() as u32).min(100) as u8
        };

        let recommendation = match overall_score {
            70..=100 => "Highly relevant to the stated goal. Prioritize these files for review.".to_string(),
            40..=69 => "Moderately relevant. Some files directly address the goal.".to_string(),
            10..=39 => "Low relevance. Few files relate to the stated goal.".to_string(),
            0..=9 => "No significant relevance to the stated goal detected.".to_string(),
            _ => "Unable to determine relevance.".to_string(),
        };

        RelevanceReport {
            score: overall_score,
            matched_items: matches,
            recommendation,
        }
    }
}

fn format_count(count: usize, singular: &str) -> String {
    if count == 1 {
        format!("1 {}", singular)
    } else {
        format!("{} {}s", count, singular)
    }
}

fn format_size(bytes: u32) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{} {}", bytes, UNITS[0])
    } else {
        format!("{:.1} {}", size, UNITS[unit_idx])
    }
}
