use fi_core::{
    AnalysisRequest, Depth, FileType, FileAnalysisResult, Validator, ValidationResult,
};
use chrono::Utc;

#[test]
fn test_file_type_serde_roundtrip() {
    let ft = FileType::Code;
    let json = serde_json::to_string(&ft).unwrap();
    assert_eq!(json, "\"code\"");
    let back: FileType = serde_json::from_str(&json).unwrap();
    assert_eq!(ft, back);
}

#[test]
fn test_depth_default_is_deep() {
    let d = Depth::default();
    assert!(matches!(d, Depth::Deep));
}

#[test]
fn test_file_analysis_result_serialization() {
    let result = FileAnalysisResult {
        path: "src/main.rs".to_string(),
        file_type: FileType::Code,
        language: Some("Rust".into()),
        line_count: Some(100),
        word_count: Some(500),
        size: 4096,
        last_modified: Utc::now(),
        summary: Some("Main entry point".into()),
        keywords: vec!["main".into(), "entry".into()],
        dependencies: vec!["tokio".into()],
        has_tests: Some(false),
        has_documentation: Some(true),
        todo_count: Some(2),
        error_count: Some(0),
        relevance_score: Some(85),
        relevance_reason: Some("High relevance".into()),
        content_hash: Some("abc123".into()),
    };

    let json = serde_json::to_string(&result).unwrap();
    let back: FileAnalysisResult = serde_json::from_str(&json).unwrap();
    assert_eq!(result.path, back.path);
    assert_eq!(result.file_type, back.file_type);
    assert_eq!(result.language, back.language);
}

#[test]
fn test_validation_valid_request() {
    let req = AnalysisRequest {
        paths: vec!["C:\\Users\\test\\project".into()],
        goal: Some("find auth code".into()),
        context: None,
        depth: Depth::Deep,
        include_hidden: false,
    };
    let result = Validator::validate_request(&req);
    assert!(result.is_ok(), "Valid request should pass validation");
}

#[test]
fn test_validation_empty_paths() {
    let req = AnalysisRequest {
        paths: vec![],
        goal: None,
        context: None,
        depth: Depth::default(),
        include_hidden: false,
    };
    let result = Validator::validate_request(&req);
    assert!(!result.is_ok(), "Empty paths should fail validation");
    assert!(result.errors().iter().any(|e| e.code == "VAL_PATHS_EMPTY"));
}

#[test]
fn test_validation_path_traversal() {
    let result = Validator::validate_path("../etc/passwd", "path");
    assert!(!result.is_ok(), "Path traversal should be rejected");
    assert!(result.errors().iter().any(|e| e.code == "VAL_PATH_TRAVERSAL"));
}

#[test]
fn test_validation_null_byte_in_path() {
    let result = Validator::validate_path("safe\0malicious", "path");
    assert!(!result.is_ok(), "Null byte should be rejected");
    assert!(result.errors().iter().any(|e| e.code == "VAL_PATH_NULL_BYTE"));
}

#[test]
fn test_validation_empty_path() {
    let result = Validator::validate_path("", "path");
    assert!(!result.is_ok(), "Empty path should be rejected");
}

#[test]
fn test_validation_goal_too_long() {
    let req = AnalysisRequest {
        paths: vec!["/valid/path".into()],
        goal: Some("x".repeat(2001)),
        context: None,
        depth: Depth::default(),
        include_hidden: false,
    };
    let result = Validator::validate_request(&req);
    assert!(!result.is_ok(), "Overly long goal should fail");
    assert!(result.errors().iter().any(|e| e.code == "VAL_GOAL_TOO_LONG"));
}

#[test]
fn test_sanitize_for_prompt() {
    let input = "Hello {world}\0malicious";
    let sanitized = Validator::sanitize_for_prompt(input);
    assert!(!sanitized.contains('{'));
    assert!(!sanitized.contains('}'));
    assert!(!sanitized.contains('\0'));
    assert!(sanitized.contains("world"));
}

#[test]
fn test_validation_result_merge() {
    let mut result = ValidationResult::ok();
    let error = ValidationResult::error("field", "CODE", "msg");
    result.merge(error);
    assert!(!result.is_ok());
    assert_eq!(result.errors().len(), 1);
}

#[test]
fn test_debug_buffer_enable_disable() {
    let buffer = fi_core::debug_buffer();
    buffer.disable();
    assert!(!buffer.is_enabled());

    buffer.enable();
    assert!(buffer.is_enabled());

    buffer.disable();
}
