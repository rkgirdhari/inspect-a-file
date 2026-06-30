use chrono::{DateTime, Utc};
use fi_core::{FileAnalysisResult, FileType};
use fi_wasm_parsers::parse_code;
use sha2::{Digest, Sha256};
use std::path::Path;
use tokio::fs;

pub struct FileParser;

impl FileParser {
    pub async fn parse(path: &str) -> anyhow::Result<FileAnalysisResult> {
        let metadata = fs::metadata(path).await?;
        let last_modified: DateTime<Utc> = metadata
            .modified()
            .map(|t| t.into())
            .unwrap_or_else(|_| Utc::now());

        if metadata.is_dir() {
            return Ok(FileAnalysisResult {
                path: path.to_string(),
                file_type: FileType::Folder,
                language: None,
                line_count: None,
                word_count: None,
                size: 0,
                last_modified,
                summary: None,
                keywords: vec![],
                dependencies: vec![],
                has_tests: None,
                has_documentation: None,
                todo_count: None,
                error_count: None,
                relevance_score: None,
                relevance_reason: None,
                content_hash: None,
            });
        }

        let ext = Path::new(path)
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| format!(".{}", e.to_lowercase()))
            .unwrap_or_default();

        let file_type = classify_file(&ext);
        let bytes = fs::read(path).await?;
        let size = bytes.len() as u64;
        let content_hash = hash_content(&bytes);

        let (language, line_count, keywords, dependencies, todo_count, error_count, has_tests) =
            match file_type {
                FileType::Code => {
                    let source = String::from_utf8_lossy(&bytes);
                    if let Some(result) = parse_code(&source, &ext) {
                        (
                            Some(result.language),
                            Some(result.line_count),
                            result.identifiers,
                            result.imports,
                            Some(result.todo_count),
                            Some(result.syntax_errors),
                            Some(result.has_tests),
                        )
                    } else {
                        (None, None, vec![], vec![], None, None, None)
                    }
                }
                FileType::Document => {
                    let source = String::from_utf8_lossy(&bytes);
                    let words: Vec<String> = source.split_whitespace().collect();
                    (
                        None,
                        Some(source.lines().count() as u32),
                        extract_keywords(&source),
                        vec![],
                        Some(count_todos(&source)),
                        None,
                        None,
                    )
                }
                FileType::Config => {
                    let source = String::from_utf8_lossy(&bytes);
                    (None, Some(source.lines().count() as u32), vec![], vec![], None, None, None)
                }
                _ => (None, None, vec![], vec![], None, None, None),
            };

        Ok(FileAnalysisResult {
            path: path.to_string(),
            file_type,
            language,
            line_count,
            word_count: None,
            size,
            last_modified,
            summary: None,
            keywords,
            dependencies,
            has_tests,
            has_documentation: Some(matches!(ext.as_str(), ".md" | ".txt" | ".rst")),
            todo_count,
            error_count,
            relevance_score: None,
            relevance_reason: None,
            content_hash: Some(content_hash),
        })
    }
}

fn classify_file(ext: &str) -> FileType {
    match ext {
        ".ts" | ".tsx" | ".js" | ".jsx" | ".py" | ".rs" | ".go" | ".java" | ".cs" | ".c" | ".cpp" | ".cc" => FileType::Code,
        ".md" | ".txt" | ".rst" | ".pdf" | ".docx" | ".doc" => FileType::Document,
        ".json" | ".yaml" | ".yml" | ".toml" | ".env" | ".ini" | ".cfg" | ".xml" | ".html" | ".css" | ".scss" => FileType::Config,
        ".png" | ".jpg" | ".jpeg" | ".gif" | ".svg" | ".webp" | ".ico" => FileType::Image,
        ".csv" | ".tsv" | ".sql" | ".db" | ".sqlite" => FileType::Data,
        _ => FileType::Unknown,
    }
}

fn hash_content(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

fn extract_keywords(text: &str) -> Vec<String> {
    let stop_words: std::collections::HashSet<&str> = std::collections::HashSet::from([
        "the", "a", "an", "and", "or", "but", "in", "on", "at", "to", "for", "of", "with", "by",
        "from", "is", "are", "was", "were", "be", "been", "have", "has", "had", "do", "does",
        "did", "will", "would", "could", "should", "may", "might", "must", "this", "that",
        "these", "those", "it", "its", "as", "if", "then", "than", "so", "not", "no", "yes",
    ]);

    let mut counts: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();

    for word in text.split_whitespace() {
        let w = word.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
        if w.len() > 3 && !stop_words.contains(w.as_str()) {
            *counts.entry(Box::leak(w.into_boxed_str())).or_insert(0) += 1;
        }
    }

    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));
    sorted.into_iter().take(15).map(|(w, _)| w.to_string()).collect()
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
