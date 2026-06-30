use fi_analyzer::language::{EXTENSION_MAP, FILE_TYPE_MAP, detect_frameworks, is_test_file, is_doc_file};

#[test]
fn test_extension_map_has_common_languages() {
    assert_eq!(EXTENSION_MAP.get("rs"), Some(&"Rust"));
    assert_eq!(EXTENSION_MAP.get("py"), Some(&"Python"));
    assert_eq!(EXTENSION_MAP.get("ts"), Some(&"TypeScript"));
    assert_eq!(EXTENSION_MAP.get("js"), Some(&"JavaScript"));
    assert_eq!(EXTENSION_MAP.get("go"), Some(&"Go"));
    assert_eq!(EXTENSION_MAP.get("java"), Some(&"Java"));
}

#[test]
fn test_file_type_map_classifies_correctly() {
    assert_eq!(FILE_TYPE_MAP.get("rs"), Some(&fi_core::FileType::Code));
    assert_eq!(FILE_TYPE_MAP.get("md"), Some(&fi_core::FileType::Document));
    assert_eq!(FILE_TYPE_MAP.get("json"), Some(&fi_core::FileType::Config));
    assert_eq!(FILE_TYPE_MAP.get("png"), Some(&fi_core::FileType::Image));
    assert_eq!(FILE_TYPE_MAP.get("csv"), Some(&fi_core::FileType::Data));
}

#[test]
fn test_detect_frameworks_react() {
    let content = r#"{"dependencies": {"react": "^18.0.0", "svelte": "^4.0.0"}}"#;
    let frameworks = detect_frameworks("package.json", content);
    assert!(frameworks.contains(&"React".to_string()), "Should detect React");
    assert!(frameworks.contains(&"SvelteKit".to_string()), "Should detect SvelteKit");
}

#[test]
fn test_detect_frameworks_rust() {
    let content = r#"[dependencies]
tokio = "1"
axum = "0.7"
serde = "1""#;
    let frameworks = detect_frameworks("Cargo.toml", content);
    assert!(frameworks.contains(&"Tokio".to_string()));
    assert!(frameworks.contains(&"Axum".to_string()));
    assert!(frameworks.contains(&"Serde".to_string()));
}

#[test]
fn test_detect_frameworks_empty_for_unknown() {
    let frameworks = detect_frameworks("main.rs", "fn main() {}");
    assert!(frameworks.is_empty(), "Should not detect frameworks from non-manifest files");
}

#[test]
fn test_is_test_file_python() {
    assert!(is_test_file("tests/test_app.py"));
    assert!(is_test_file("src/test_app.py"));
    assert!(is_test_file("src/app_test.py"));
}

#[test]
fn test_is_test_file_js() {
    assert!(is_test_file("src/app.test.ts"));
    assert!(is_test_file("src/app.spec.ts"));
}

#[test]
fn test_is_test_file_negative() {
    assert!(!is_test_file("src/main.rs"));
    assert!(!is_test_file("src/app.ts"));
    assert!(!is_test_file("package.json"));
}

#[test]
fn test_is_doc_file() {
    assert!(is_doc_file("README.md"));
    assert!(is_doc_file("CONTRIBUTING.md"));
    assert!(is_doc_file("CHANGELOG.md"));
    assert!(is_doc_file("LICENSE"));
    assert!(!is_doc_file("src/main.rs"));
}
