use fi_rules::{RuleEngine, ScanFile, FileMetrics, RuleSeverity};
use uuid::Uuid;

fn make_scan_file(path: &str, language: &str, content: &str, metrics: FileMetrics) -> ScanFile {
    ScanFile {
        path: path.to_string(),
        file_type: Some("code".to_string()),
        language: Some(language.to_string()),
        content: Some(content.to_string()),
        metrics,
    }
}

#[test]
fn test_default_rules_load() {
    let engine = RuleEngine::load_default_rules();
    assert!(!engine.rules.is_empty(), "Default rules should not be empty");
    assert!(engine.rules.len() >= 10, "Should have at least 10 default rules");
}

#[test]
fn test_pattern_rule_fires_for_console_log() {
    let engine = RuleEngine::load_default_rules();
    let file = make_scan_file(
        "src/app.ts",
        "typescript",
        "console.log('debug message');",
        FileMetrics::default(),
    );

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let console_v: Vec<_> = violations.iter().filter(|v| v.rule_id == "console-log").collect();
    assert!(!console_v.is_empty(), "Should detect console.log");
}

#[test]
fn test_pattern_rule_skips_excluded_path() {
    let engine = RuleEngine::load_default_rules();
    let file = make_scan_file(
        "src/test/app.test.ts",
        "typescript",
        "console.log('debug in test');",
        FileMetrics::default(),
    );

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let console_v: Vec<_> = violations.iter().filter(|v| v.rule_id == "console-log").collect();
    assert!(console_v.is_empty(), "Should not fire in test paths");
}

#[test]
fn test_metric_rule_fires_for_large_file() {
    let engine = RuleEngine::load_default_rules();
    let file = make_scan_file(
        "src/bigfile.rs",
        "rust",
        "fn foo() {}",
        FileMetrics { line_count: 600, ..Default::default() },
    );

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let large_v: Vec<_> = violations.iter().filter(|v| v.rule_id == "large-file").collect();
    assert!(!large_v.is_empty(), "Should detect file with >500 lines");
    assert_eq!(large_v[0].metric_value, Some(600.0));
}

#[test]
fn test_metric_rule_not_fires_for_small_file() {
    let engine = RuleEngine::load_default_rules();
    let file = make_scan_file(
        "src/small.rs",
        "rust",
        "fn foo() {}",
        FileMetrics { line_count: 50, ..Default::default() },
    );

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let large_v: Vec<_> = violations.iter().filter(|v| v.rule_id == "large-file").collect();
    assert!(large_v.is_empty(), "Should not fire for small files");
}

#[test]
fn test_todo_rule_fires() {
    let engine = RuleEngine::load_default_rules();
    let file = make_scan_file(
        "src/auth.rs",
        "rust",
        "// TODO: implement authentication\nfn auth() {}",
        FileMetrics::default(),
    );

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let todo_v: Vec<_> = violations.iter().filter(|v| v.rule_id == "todo-in-code").collect();
    assert!(!todo_v.is_empty(), "Should detect TODO comment");
}

#[test]
fn test_enable_disable_rule() {
    let mut engine = RuleEngine::load_default_rules();
    engine.disable_rule("todo-in-code");

    let file = make_scan_file(
        "src/auth.rs",
        "rust",
        "// TODO: fix this",
        FileMetrics::default(),
    );

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let todo_v: Vec<_> = violations.iter().filter(|v| v.rule_id == "todo-in-code").collect();
    assert!(todo_v.is_empty(), "Should not fire when rule is disabled");

    engine.enable_rule("todo-in-code");
    let violations2 = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    let todo_v2: Vec<_> = violations2.iter().filter(|v| v.rule_id == "todo-in-code").collect();
    assert!(!todo_v2.is_empty(), "Should fire when rule is re-enabled");
}

#[test]
fn test_compliance_score_calculation() {
    let engine = RuleEngine::load_default_rules();

    // File with many TODOs
    let files: Vec<ScanFile> = vec![
        ScanFile {
            path: "src/main.rs".to_string(),
            file_type: Some("code".to_string()),
            language: Some("rust".to_string()),
            content: Some("// TODO: fix 1\n// TODO: fix 2\n// TODO: fix 3\n// TODO: fix 4\n// TODO: fix 5\n// TODO: fix 6".to_string()),
            metrics: FileMetrics { line_count: 10, todo_count: 6, ..Default::default() },
        }
    ];

    let report = engine.evaluate_scan(Uuid::new_v4(), &files);
    assert!(report.summary.compliance_score < 100, "Should have reduced compliance score");
    assert!(report.summary.total_violations > 0, "Should have violations");
}

#[test]
fn test_yaml_rule_loading() {
    let yaml = r#"
rules:
  - id: test-rule
    name: Test Rule
    description: Test description
    languages: ["*"]
    severity: warning
    enabled: true
    condition:
      type: pattern
      pattern: "FORBIDDEN"
    message: "Forbidden pattern found"
"#;

    let engine = RuleEngine::from_yaml(yaml).expect("Should parse YAML rules");
    assert_eq!(engine.rules.len(), 1);
    assert_eq!(engine.rules[0].id, "test-rule");
    assert_eq!(engine.rules[0].severity, RuleSeverity::Warning);
}

#[test]
fn test_yaml_rule_fires() {
    let yaml = r#"
rules:
  - id: forbidden-word
    name: Forbidden Word
    description: Detect FORBIDDEN
    languages: ["*"]
    severity: error
    enabled: true
    condition:
      type: pattern
      pattern: "FORBIDDEN"
    message: "Forbidden pattern found"
"#;

    let engine = RuleEngine::from_yaml(yaml).expect("Should parse");
    let file = make_scan_file("test.txt", "rust", "This contains FORBIDDEN text", FileMetrics::default());

    let violations = engine.evaluate_file(
        &file.path,
        file.file_type.as_deref(),
        file.language.as_deref(),
        file.content.as_deref(),
        &file.metrics,
    );

    assert!(!violations.is_empty(), "Custom YAML rule should fire");
    assert_eq!(violations[0].rule_id, "forbidden-word");
}

#[test]
fn test_rule_validation() {
    use fi_rules::Rule;

    let valid_rule = Rule {
        id: "test".to_string(),
        name: "Test Rule".to_string(),
        description: "test".to_string(),
        languages: vec!["*".to_string()],
        severity: RuleSeverity::Warning,
        enabled: true,
        condition: fi_rules::RuleCondition::Pattern { pattern: r"\btest\b".to_string() },
        exclude: None,
        message: "Test violation".to_string(),
        recommendation: None,
        tags: vec![],
    };

    assert!(RuleEngine::validate_rule(&valid_rule).is_ok(), "Valid rule should pass validation");

    let invalid_rule = Rule {
        id: "".to_string(), // empty id
        ..valid_rule.clone()
    };
    assert!(RuleEngine::validate_rule(&invalid_rule).is_err(), "Empty id should fail validation");
}
