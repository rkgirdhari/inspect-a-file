pub fn generate_file_tree(items: &[fi_core::FileAnalysisResult]) -> String {
    let mut lines = Vec::new();
    lines.push("## File Structure".to_string());
    lines.push("".to_string());

    let folders: Vec<_> = items
        .iter()
        .filter(|i| i.file_type == fi_core::FileType::Folder)
        .collect();

    for folder in folders {
        lines.push(format!("📁 {}", folder.path));
        let files: Vec<_> = items
            .iter()
            .filter(|i| {
                i.path.starts_with(&folder.path)
                    && i.file_type != fi_core::FileType::Folder
            })
            .take(10)
            .collect();

        for file in files {
            let indent = file.path.trim_start_matches(&folder.path).trim_start_matches('/');
            if !indent.is_empty() {
                lines.push(format!("   └── {} {}", indent, file.file_type));
            }
        }
        lines.push("".to_string());
    }

    lines.join("\n")
}

pub fn generate_content_samples(
    items: &[fi_core::FileAnalysisResult],
    max_samples: usize,
    max_length: usize,
) -> String {
    let mut lines = Vec::new();
    lines.push("## Content Samples".to_string());
    lines.push("".to_string());

    let code_files: Vec<_> = items
        .iter()
        .filter(|i| i.file_type == fi_core::FileType::Code)
        .take(max_samples)
        .collect();

    for (i, file) in code_files.iter().enumerate() {
        lines.push(format!("### File {} ({} bytes)", i + 1, file.size));
        lines.push(format!("Path: {}", file.path));
        lines.push("".to_string());

        // Placeholder - in production, read actual file content
        lines.push("```".to_string());
        lines.push("// Code content would be extracted here".to_string());
        lines.push(format!("// File has {} lines, {} keywords", file.line_count.unwrap_or(0), file.keywords.len()));
        if let Some(todo) = file.todo_count {
            lines.push(format!("// TODOs: {}", todo));
        }
        if let Some(errs) = file.error_count {
            lines.push(format!("// Syntax errors: {}", errs));
        }
        lines.push("```".to_string());
        lines.push("".to_string());
    }

    lines.join("\n")
}

pub struct SynopsisMetrics {
    pub total_files: usize,
    pub code_files: usize,
    pub doc_files: usize,
    pub languages: Vec<String>,
    pub file_tree: String,
    pub content_samples: String,
}

impl SynopsisMetrics {
    pub fn from_items(items: &[fi_core::FileAnalysisResult]) -> Self {
        let mut code_count = 0;
        let mut doc_count = 0;

        for item in items {
            match item.file_type {
                fi_core::FileType::Code => code_count += 1,
                fi_core::FileType::Document => doc_count += 1,
                _ => {}
            }
        }

        Self {
            total_files: items.len(),
            code_files: code_count,
            doc_files: doc_count,
            languages: items
                .iter()
                .filter_map(|i| i.language.clone())
                .collect(),
            file_tree: generate_file_tree(items),
            content_samples: generate_content_samples(items, 5, 200),
        }
    }
}
