use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParseResult {
    pub language: String,
    pub line_count: u32,
    pub identifiers: Vec<String>,
    pub imports: Vec<String>,
    pub todo_count: u32,
    pub syntax_errors: u32,
    pub has_tests: bool,
}

pub fn parse_code(source: &str, ext: &str) -> Option<ParseResult> {
    // Simplified implementation for v0.24 tree-sitter
    // In production, integrate tree-sitter with proper error handling
    let language = get_language_name(ext)?;
    
    let todo_count = count_todos(source);
    let has_tests = detect_tests(source);
    let identifiers = extract_identifiers(source, ext);
    let imports = extract_imports(source, ext);

    Some(ParseResult {
        language: language.to_string(),
        line_count: source.lines().count() as u32,
        identifiers: identifiers.into_iter().take(50).collect(),
        imports: imports.into_iter().take(30).collect(),
        todo_count,
        syntax_errors: 0,
        has_tests,
    })
}

fn get_language_name(ext: &str) -> Option<&'static str> {
    match ext {
        ".ts" => Some("TypeScript"),
        ".tsx" => Some("TypeScript React"),
        ".js" | ".jsx" => Some("JavaScript"),
        ".py" => Some("Python"),
        ".rs" => Some("Rust"),
        ".go" => Some("Go"),
        ".java" => Some("Java"),
        ".c" => Some("C"),
        ".cpp" | ".cc" => Some("C++"),
        _ => None,
    }
}

fn count_todos(source: &str) -> u32 {
    let patterns = ["TODO", "FIXME", "HACK", "XXX", "BUG", "NOTE"];
    let mut count = 0u32;
    for pattern in &patterns {
        count += source
            .lines()
            .filter(|line| line.contains(pattern))
            .count() as u32;
    }
    count
}

fn detect_tests(source: &str) -> bool {
    let test_imports = [
        "jest",
        "vitest",
        "mocha",
        "chai",
        "testing-library",
        "pytest",
        "unittest",
        "testify",
        "gtest",
        "junit",
    ];
    test_imports
        .iter()
        .any(|import| source.contains(import))
}

fn extract_identifiers(source: &str, ext: &str) -> Vec<String> {
    // Simplified identifier extraction
    // In production, use tree-sitter for proper AST parsing
    let mut identifiers = Vec::new();
    
    for line in source.lines() {
        // Extract variable/function names (basic regex-like matching)
        let parts: Vec<&str> = line
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|s| !s.is_empty() && s.chars().next().unwrap().is_ascii_lowercase())
            .take(50)
            .collect();
        identifiers.extend(parts.iter().map(|s| s.to_string()));
    }
    
    identifiers.sort();
    identifiers.dedup();
    identifiers
}

fn extract_imports(source: &str, ext: &str) -> Vec<String> {
    // Simplified import extraction
    // In production, use tree-sitter for proper import parsing
    let mut imports = Vec::new();
    
    for line in source.lines() {
        let line_trimmed = line.trim();
        
        if ext == ".ts" || ext == ".tsx" || ext == ".js" || ext == ".jsx" {
            if let Some(import_pos) = line_trimmed.find("import") {
                let after_import = &line_trimmed[import_pos..];
                if let Some(quote_start) = after_import.find('\'') {
                    let after_quote = &after_import[quote_start + 1..];
                    if let Some(quote_end) = after_quote.find('\'') {
                        let imported = &after_import[quote_start + 1..quote_start + 1 + quote_end];
                        imports.push(imported.to_string());
                    }
                }
            }
        } else if ext == ".py" {
            if line_trimmed.starts_with("import ") || line_trimmed.starts_with("from ") {
                let parts: Vec<&str> = line_trimmed.split_whitespace().collect();
                if let Some(first) = parts.first() {
                    let import_str = if *first == "import" {
                        parts.get(1).map(|s| s.trim_end_matches(',')).map(|s| s.to_string()).unwrap_or_default()
                    } else if *first == "from" {
                        parts.get(1).map(|s| s.to_string()).unwrap_or_default()
                    } else {
                        "".to_string()
                    };
                    if !import_str.is_empty() {
                        imports.push(import_str);
                    }
                }
            }
        }
    }
    
    imports.sort();
    imports.dedup();
    imports
}

// WASM bindings (only compiled for wasm32)
#[cfg(target_arch = "wasm32")]
mod wasm_bindings {
    use super::*;
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn parse_source(source: &str, ext: &str) -> JsValue {
        let result = parse_code(source, ext);
        serde_wasm_bindgen::to_value(&result).unwrap_or(JsValue::NULL)
    }
}
