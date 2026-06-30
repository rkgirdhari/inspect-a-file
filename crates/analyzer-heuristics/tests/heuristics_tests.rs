use fi_analyzer_heuristics::HeuristicEngine;
use fi_core::{FileAnalysisResult, FileType};
use chrono::Utc;

fn make_item(path: &str, file_type: FileType, language: Option<&str>, has_tests: Option<bool>, todo_count: Option<u32>, error_count: Option<u32>) -> FileAnalysisResult {
    FileAnalysisResult {
        path: path.to_string(),
        file_type,
        language: language.map(|s| s.to_string()),
        line_count: Some(100),
        word_count: Some(500),
        size: 4096,
        last_modified: Utc::now(),
        summary: None,
        keywords: vec!["test".into(), "main".into()],
        dependencies: vec!["tokio".into()],
        has_tests,
        has_documentation: Some(true),
        todo_count,
        error_count,
        relevance_score: None,
        relevance_reason: None,
        content_hash: Some("abc123".into()),
    }
}

#[test]
fn test_assess_completion_basic() {
    let items = vec![
        make_item("src/main.rs", FileType::Code, Some("Rust"), Some(false), Some(3), Some(0)),
        make_item("src/lib.rs", FileType::Code, Some("Rust"), Some(false), Some(1), Some(0)),
        make_item("tests/test.rs", FileType::Code, Some("Rust"), Some(true), Some(0), Some(0)),
        make_item("README.md", FileType::Document, Some("Markdown"), Some(false), Some(0), Some(0)),
        make_item("Cargo.toml", FileType::Config, Some("TOML"), Some(false), Some(0), Some(0)),
        make_item("package.json", FileType::Config, Some("JSON"), Some(false), Some(0), Some(0)),
    ];

    let assessment = HeuristicEngine::assess_completion(&items);

    assert!(assessment.code_implementation > 0, "Code implementation should be positive with no errors");
    assert!(assessment.test_coverage > 0, "Test coverage should be positive with test files");
    assert!(assessment.documentation > 0, "Documentation should be positive with doc files");
    assert!(assessment.configuration >= 60, "Config should be at least 60 with 2+ config files");
    assert!(assessment.overall_maturity > 0, "Overall maturity should be positive");
    assert!(assessment.assessment.contains("TODO"), "Assessment text should mention TODOs");
}

#[test]
fn test_assess_completion_empty() {
    let items = vec![];
    let assessment = HeuristicEngine::assess_completion(&items);
    // With no items, all metrics should be zero or minimal
    assert_eq!(assessment.code_implementation, 100, "No errors = full code score");
}

#[test]
fn test_generate_synopsis_rust() {
    let items = vec![
        make_item("Cargo.toml", FileType::Config, Some("TOML"), Some(false), Some(0), Some(0)),
        make_item("src/main.rs", FileType::Code, Some("Rust"), Some(false), Some(0), Some(0)),
        make_item("README.md", FileType::Document, Some("Markdown"), Some(false), Some(0), Some(0)),
    ];

    let synopsis = HeuristicEngine::generate_synopsis(&items);
    assert!(synopsis.contains("Rust"), "Should detect Rust project type");
    assert!(synopsis.contains("Primary languages"), "Should mention languages");
}

#[test]
fn test_generate_synopsis_javascript() {
    let items = vec![
        make_item("package.json", FileType::Config, Some("JSON"), Some(false), Some(0), Some(0)),
        make_item("src/app.ts", FileType::Code, Some("TypeScript"), Some(false), Some(0), Some(0)),
    ];

    let synopsis = HeuristicEngine::generate_synopsis(&items);
    assert!(synopsis.contains("JavaScript/TypeScript"), "Should detect JS/TS project type");
}

#[test]
fn test_generate_synopsis_tauri() {
    let items = vec![
        make_item("tauri.conf.json", FileType::Config, Some("JSON"), Some(false), Some(0), Some(0)),
        make_item("src/main.rs", FileType::Code, Some("Rust"), Some(false), Some(0), Some(0)),
    ];

    let synopsis = HeuristicEngine::generate_synopsis(&items);
    assert!(synopsis.contains("Tauri"), "Should detect Tauri project type");
}

#[test]
fn test_score_relevance_match() {
    let items = vec![
        make_item("src/auth/login.rs", FileType::Code, Some("Rust"), Some(false), Some(0), Some(0)),
        make_item("src/utils/math.rs", FileType::Code, Some("Rust"), Some(false), Some(0), Some(0)),
    ];

    let report = HeuristicEngine::score_relevance(&items, "auth login");
    assert!(report.score > 0, "Should have non-zero score for matching items");
    assert!(!report.matched_items.is_empty(), "Should have matched items");
    // auth/login.rs should score higher than math.rs
    if report.matched_items.len() >= 1 {
        assert!(report.matched_items[0].path.contains("auth"), "Top match should be auth file");
    }
}

#[test]
fn test_score_relevance_no_match() {
    let items = vec![
        make_item("src/utils/math.rs", FileType::Code, Some("Rust"), Some(false), Some(0), Some(0)),
    ];

    let report = HeuristicEngine::score_relevance(&items, "quantum physics");
    // With no matches, score should be 0 and no matched items
    assert_eq!(report.score, 0, "Score should be 0 with no matches");
}

#[test]
fn test_score_relevance_empty_items() {
    let items: Vec<FileAnalysisResult> = vec![];
    let report = HeuristicEngine::score_relevance(&items, "find tests");
    assert_eq!(report.score, 0);
    assert!(report.matched_items.is_empty());
}

#[test]
fn test_synopsis_maturity_hint() {
    let items_with_tests = vec![
        make_item("src/main.rs", FileType::Code, Some("Rust"), Some(false), Some(0), Some(0)),
        make_item("tests/test.rs", FileType::Code, Some("Rust"), Some(true), Some(0), Some(0)),
        make_item("README.md", FileType::Document, Some("Markdown"), Some(false), Some(0), Some(0)),
        make_item("Cargo.toml", FileType::Config, Some("TOML"), Some(false), Some(0), Some(0)),
    ];
    let synopsis = HeuristicEngine::generate_synopsis(&items_with_tests);
    assert!(synopsis.contains("production-ready"), "Should detect production-ready maturity");
}
