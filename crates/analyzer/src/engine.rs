use crate::language::{EXTENSION_MAP, FILE_TYPE_MAP, detect_frameworks, is_test_file, is_doc_file};
use crate::metrics::{compute_metrics, extract_keywords, extract_dependencies};
use crate::hashing::hash_file;
use fi_core::{AnalysisRequest, FileAnalysisResult, FileType, Depth};
use rayon::prelude::*;
use std::path::{Path, PathBuf};
use std::time::Instant;
use encoding_rs::Encoding;

/// The main analysis engine. Traverses file systems and analyzes files in parallel.
pub struct AnalysisEngine {
    max_file_size: u32,
    max_files: usize,
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self {
            max_file_size: 10 * 1024 * 1024, // 10 MB
            max_files: 10000,
        }
    }
}

impl AnalysisEngine {
    pub fn new(max_file_size: u32, max_files: usize) -> Self {
        Self { max_file_size, max_files }
    }

    /// Analyze a set of paths. Returns individual file results.
    pub fn analyze(&self, request: &AnalysisRequest) -> anyhow::Result<Vec<FileAnalysisResult>> {
        let start = Instant::now();
        tracing::info!(
            "Starting analysis of {} paths (depth: {:?}, hidden: {})",
            request.paths.len(),
            request.depth,
            request.include_hidden
        );

        // Collect all files to analyze
        let files = self.collect_files(&request.paths, request.depth, request.include_hidden)?;

        tracing::info!("Collected {} files to analyze", files.len());

        if files.is_empty() {
            return Ok(Vec::new());
        }

        // Analyze files in parallel
        let results: Vec<FileAnalysisResult> = files
            .par_iter()
            .map(|path| self.analyze_file(path))
            .collect();

        let duration = start.elapsed();
        tracing::info!(
            "Analysis complete: {} files in {:.2}s ({:.0} files/sec)",
            results.len(),
            duration.as_secs_f64(),
            results.len() as f64 / duration.as_secs_f64()
        );

        Ok(results)
    }

    /// Collect all files to analyze from the given paths.
    fn collect_files(
        &self,
        paths: &[String],
        depth: Depth,
        include_hidden: bool,
    ) -> anyhow::Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for path_str in paths {
            let path = Path::new(path_str);

            if !path.exists() {
                tracing::warn!("Path does not exist: {}", path_str);
                continue;
            }

            if path.is_file() {
                if !seen.contains(path) {
                    seen.insert(path.to_path_buf());
                    files.push(path.to_path_buf());
                }
            } else if path.is_dir() {
                let max_depth = match depth {
                    Depth::Shallow => 1,
                    Depth::Deep => 5,
                    Depth::Recursive => usize::MAX,
                };

                for entry in walkdir::WalkDir::new(path)
                    .max_depth(max_depth)
                    .follow_links(false)
                    .into_iter()
                    .filter_map(|e| e.ok())
                {
                    if files.len() >= self.max_files {
                        tracing::warn!(
                            "Reached max file limit ({}). Stopping traversal.",
                            self.max_files
                        );
                        break;
                    }

                    let entry_path = entry.path();

                    // Skip hidden files/directories if not included
                    if !include_hidden {
                        if let Some(name) = entry_path.file_name() {
                            if name.to_string_lossy().starts_with('.') {
                                continue;
                            }
                        }
                    }

                    // Skip common ignore patterns
                    if self.should_ignore(entry_path) {
                        continue;
                    }

                    if entry_path.is_file() {
                        if !seen.contains(entry_path) {
                            seen.insert(entry_path.to_path_buf());
                            files.push(entry_path.to_path_buf());
                        }
                    }
                }
            }
        }

        Ok(files)
    }

    /// Check if a path should be ignored (node_modules, .git, target, etc.)
    fn should_ignore(&self, path: &Path) -> bool {
        let ignore_dirs = [
            "node_modules", ".git", ".svn", ".hg", "target", "build", "dist",
            "__pycache__", ".venv", "venv", "env", ".tox", ".cache", ".idea",
            ".vscode", "coverage", ".next", ".nuxt", ".output", ".gradle",
            ".terraform", "vendor", "deps", "_build", "elm-stuff", "bin",
            "obj", "packages", ".dart_tool",
        ];

        for component in path.components() {
            if let std::path::Component::Normal(name) = component {
                let name_str = name.to_string_lossy();
                if ignore_dirs.contains(&name_str.as_ref()) {
                    return true;
                }
            }
        }

        false
    }

    /// Analyze a single file.
    fn analyze_file(&self, path: &Path) -> FileAnalysisResult {
        let path_str = path.to_string_lossy().into_owned();

        // Get file metadata
        let metadata = match std::fs::metadata(path) {
            Ok(m) => m,
            Err(e) => {
                tracing::warn!("Failed to read metadata for {}: {}", path_str, e);
                return FileAnalysisResult {
                    path: path_str,
                    file_type: FileType::Unknown,
                    language: None,
                    line_count: None,
                    word_count: None,
                    size: 0,
                    last_modified: chrono::Utc::now(),
                    summary: Some(format!("Error reading file: {}", e)),
                    keywords: Vec::new(),
                    dependencies: Vec::new(),
                    has_tests: None,
                    has_documentation: None,
                    todo_count: None,
                    error_count: None,
                    relevance_score: None,
                    relevance_reason: None,
                    content_hash: None,
                };
            }
        };

        let size = metadata.len() as u32;
        let last_modified = metadata.modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0).unwrap_or_else(chrono::Utc::now))
            .unwrap_or_else(chrono::Utc::now);

        // Determine file type and language
        let extension = path.extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        let file_name = path.file_name()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();

        // Special filename checks
        let (file_type, language) = if file_name == "dockerfile" {
            (FileType::Config, Some("Docker".to_string()))
        } else if file_name == "makefile" {
            (FileType::Config, Some("Makefile".to_string()))
        } else if file_name == "license" || file_name == "license.md" {
            (FileType::Document, None)
        } else {
            let ft = FILE_TYPE_MAP.get(extension.as_str())
                .copied()
                .unwrap_or(FileType::Unknown);
            let lang = EXTENSION_MAP.get(extension.as_str())
                .map(|s| s.to_string());
            (ft, lang)
        };

        // For large files, skip content analysis
        if size > self.max_file_size {
            tracing::debug!("Skipping content analysis for large file: {} ({} bytes)", path_str, size);
            return FileAnalysisResult {
                path: path_str.clone(),
                file_type,
                language,
                line_count: None,
                word_count: None,
                size,
                last_modified,
                summary: Some(format!("Large file ({} bytes), content analysis skipped", size)),
                keywords: Vec::new(),
                dependencies: Vec::new(),
                has_tests: Some(is_test_file(&path_str)),
                has_documentation: Some(is_doc_file(&path_str)),
                todo_count: None,
                error_count: None,
                relevance_score: None,
                relevance_reason: None,
                content_hash: None,
            };
        }

        // Read file content
        let content = match self.read_file_content(path) {
            Ok(c) => c,
            Err(e) => {
                tracing::warn!("Failed to read file {}: {}", path_str, e);
                return FileAnalysisResult {
                    path: path_str.clone(),
                    file_type,
                    language,
                    line_count: None,
                    word_count: None,
                    size,
                    last_modified,
                    summary: Some(format!("Error reading file: {}", e)),
                    keywords: Vec::new(),
                    dependencies: Vec::new(),
                    has_tests: Some(is_test_file(&path_str)),
                    has_documentation: Some(is_doc_file(&path_str)),
                    todo_count: None,
                    error_count: None,
                    relevance_score: None,
                    relevance_reason: None,
                    content_hash: None,
                };
            }
        };

        // Compute content hash
        let content_hash = hash_file(&path_str);

        // Compute metrics
        let metrics = compute_metrics(&content, language.as_deref());

        // Extract keywords
        let keywords = extract_keywords(&content, 20);

        // Extract dependencies
        let dependencies = extract_dependencies(&content, language.as_deref(), &path_str);

        // Generate summary
        let summary = self.generate_summary(&path_str, &content, file_type, language.as_deref(), &metrics);

        FileAnalysisResult {
            path: path_str.clone(),
            file_type,
            language,
            line_count: Some(metrics.line_count),
            word_count: Some(metrics.word_count),
            size,
            last_modified,
            summary,
            keywords,
            dependencies,
            has_tests: Some(is_test_file(&path_str)),
            has_documentation: Some(is_doc_file(&path_str)),
            todo_count: Some(metrics.todo_count),
            error_count: Some(metrics.error_count),
            relevance_score: None,
            relevance_reason: None,
            content_hash,
        }
    }

    /// Read file content with encoding detection.
    fn read_file_content(&self, path: &Path) -> anyhow::Result<String> {
        let bytes = std::fs::read(path)?;

        // Try UTF-8 first
        if let Ok(s) = std::str::from_utf8(&bytes) {
            return Ok(s.to_string());
        }

        // Try common encodings
        let encodings = [
            encoding_rs::UTF_8,
            encoding_rs::WINDOWS_1252,
            encoding_rs::ISO_8859_10,
            encoding_rs::UTF_16LE,
            encoding_rs::UTF_16BE,
        ];

        for encoding in &encodings {
            let (result, _, had_errors) = encoding.decode(&bytes);
            if !had_errors {
                return Ok(result.into_owned());
            }
        }

        // Fallback: lossy UTF-8
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Generate a brief summary of the file.
    fn generate_summary(
        &self,
        path: &str,
        content: &str,
        file_type: FileType,
        language: Option<&str>,
        metrics: &crate::metrics::CodeMetrics,
    ) -> Option<String> {
        let file_name = Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string());

        let mut summary = String::new();

        match file_type {
            FileType::Code => {
                summary.push_str(&format!(
                    "{} file with {} lines ({} code, {} comments, {} blank)",
                    language.unwrap_or("Code"),
                    metrics.line_count,
                    metrics.code_lines,
                    metrics.comment_lines,
                    metrics.blank_lines
                ));
                if metrics.todo_count > 0 {
                    summary.push_str(&format!(", {} TODOs/FIXMEs", metrics.todo_count));
                }
                if metrics.error_count > 0 {
                    summary.push_str(&format!(", {} potential error patterns", metrics.error_count));
                }
            }
            FileType::Document => {
                summary.push_str(&format!(
                    "Document with {} words across {} lines",
                    metrics.word_count,
                    metrics.line_count
                ));
            }
            FileType::Config => {
                summary.push_str(&format!(
                    "Configuration file ({} lines)",
                    metrics.line_count
                ));
            }
            FileType::Data => {
                summary.push_str(&format!(
                    "Data file ({} lines, {} bytes)",
                    metrics.line_count,
                    metrics.char_count
                ));
            }
            FileType::Image => {
                summary.push_str("Image file");
            }
            FileType::Folder => {
                summary.push_str("Directory");
            }
            FileType::Unknown => {
                summary.push_str(&format!(
                    "File ({} bytes, {} lines)",
                    metrics.char_count,
                    metrics.line_count
                ));
            }
        }

        Some(summary)
    }
}
