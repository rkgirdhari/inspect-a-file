use regex::Regex;
use once_cell::sync::Lazy;

static TODO_REGEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(TODO|FIXME|HACK|XXX|BUG|WARN(?:ING)?)\b").unwrap()
});

static ERROR_REGEX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(panic!|unwrap\(\)|expect\(|throw |raise |assert\.|error\(|catch \(|except )").unwrap()
});

/// Basic code metrics computed from raw text content.
#[derive(Debug, Clone, Default)]
pub struct CodeMetrics {
    pub line_count: u32,
    pub word_count: u32,
    pub char_count: u32,
    pub blank_lines: u32,
    pub comment_lines: u32,
    pub code_lines: u32,
    pub todo_count: u32,
    pub error_count: u32,
}

/// Compute metrics from file content.
pub fn compute_metrics(content: &str, language: Option<&str>) -> CodeMetrics {
    let mut metrics = CodeMetrics::default();

    for line in content.lines() {
        metrics.line_count += 1;
        metrics.char_count += line.len() as u32 + 1; // +1 for newline

        let trimmed = line.trim();
        if trimmed.is_empty() {
            metrics.blank_lines += 1;
            continue;
        }

        // Count words (split on whitespace)
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        metrics.word_count += words.len() as u32;

        // Detect comments based on language
        let is_comment = is_comment_line(trimmed, language);
        if is_comment {
            metrics.comment_lines += 1;
        } else {
            metrics.code_lines += 1;
        }

        // Count TODOs and FIXMEs
        metrics.todo_count += TODO_REGEX.find_iter(line).count() as u32;

        // Count potential error-prone patterns
        metrics.error_count += ERROR_REGEX.find_iter(line).count() as u32;
    }

    metrics
}

fn is_comment_line(line: &str, language: Option<&str>) -> bool {
    let lang = language.unwrap_or("");
    match lang {
        "Rust" | "C" | "C++" | "C#" | "Java" | "JavaScript" | "TypeScript"
        | "Go" | "Swift" | "Kotlin" | "Scala" | "Dart" | "Rust" | "Zig"
        | "Objective-C" | "Objective-C++" | "CSS" | "SCSS" | "Sass" | "Less" => {
            line.starts_with("//") || line.starts_with("/*") || line.starts_with("*")
        }
        "Python" | "Ruby" | "Shell" | "Bash" | "YAML" | "TOML" | "R" | "Perl" | "Julia" => {
            line.starts_with('#')
        }
        "SQL" => {
            line.starts_with("--") || line.starts_with("/*")
        }
        "HTML" | "XML" | "Vue" | "Svelte" | "Astro" => {
            line.starts_with("<!--") || line.starts_with("<!")
        }
        "Lua" => {
            line.starts_with("--")
        }
        "Haskell" | "OCaml" => {
            line.starts_with("--") || line.starts_with("(*")
        }
        "Elixir" | "Erlang" => {
            line.starts_with('#')
        }
        "Clojure" | "ClojureScript" | "Lisp" => {
            line.starts_with(';')
        }
        _ => {
            line.starts_with("//") || line.starts_with('#')
        }
    }
}

/// Extract keywords from file content using frequency analysis.
pub fn extract_keywords(content: &str, max_keywords: usize) -> Vec<String> {
    use std::collections::HashMap;

    let mut word_freq: HashMap<String, u32> = HashMap::new();
    let stop_words = get_stop_words();

    for word in content.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let word = word.to_lowercase();
        if word.len() < 3 || word.len() > 30 {
            continue;
        }
        if stop_words.iter().any(|sw| *sw == word) {
            continue;
        }
        if word.chars().all(|c| c.is_numeric()) {
            continue;
        }
        *word_freq.entry(word).or_insert(0) += 1;
    }

    let mut keywords: Vec<(String, u32)> = word_freq.into_iter().collect();
    keywords.sort_by(|a, b| b.1.cmp(&a.1));
    keywords.truncate(max_keywords);
    keywords.into_iter().map(|(w, _)| w).collect()
}

fn get_stop_words() -> &'static [&'static str] {
    &[
        "the", "and", "for", "are", "but", "not", "you", "all", "can", "her",
        "was", "one", "our", "out", "day", "get", "has", "him", "his", "how",
        "its", "let", "may", "new", "now", "old", "see", "way", "who", "did",
        "yes", "yet", "she", "use", "via", "want", "way", "well", "were", "what",
        "when", "where", "which", "while", "will", "with", "would", "your",
        "this", "that", "from", "they", "have", "been", "more", "than", "some",
        "such", "only", "also", "into", "them", "then", "there", "these", "those",
        "very", "make", "just", "like", "long", "look", "made", "many",
        "must", "over", "said", "same", "should", "show", "since",
        "take", "than", "that", "their", "them", "then", "there", "these",
        "they", "this", "those", "through", "time", "under", "until", "very",
        "was", "were", "what", "when", "where", "which", "while", "will", "with",
        "would", "your", "true", "false", "null", "none", "void", "return",
        "function", "class", "struct", "enum", "interface", "type", "const",
        "static", "public", "private", "protected", "internal", "extern",
        "async", "await", "yield", "break", "continue", "else", "elif", "if",
        "for", "while", "loop", "match", "switch", "case", "default", "try",
        "catch", "finally", "throw", "raise", "import", "export", "include",
        "require", "use", "mod", "package", "namespace", "module", "crate",
        "self", "this", "super", "parent", "base", "new", "delete", "alloc",
        "free", "malloc", "calloc", "realloc", "sizeof", "typeof", "instanceof",
        "in", "of", "is", "as", "by", "to", "do", "go", "no", "so", "or", "be",
        "an", "at", "on", "it", "we", "he", "me", "my", "up", "us", "am", "if",
        "ok", "nil", "def", "var", "let", "set", "get", "put", "add", "run",
        "end", "and", "but", "for", "not", "you", "all", "any", "can", "had",
        "her", "was", "one", "our", "out", "day", "get", "has", "him", "his",
        "how", "its", "let", "may", "new", "now", "old", "see", "way", "who",
    ]
}

/// Extract dependency declarations from file content.
pub fn extract_dependencies(content: &str, language: Option<&str>, path: &str) -> Vec<String> {
    use regex::Regex;
    let mut deps = Vec::new();
    let lang = language.unwrap_or("");

    match lang {
        "Rust" => {
            let use_re = Regex::new(r"use\s+([\w:]+)").unwrap();
            for cap in use_re.captures_iter(content) {
                if let Some(m) = cap.get(1) {
                    let dep = m.as_str().split("::").next().unwrap_or("");
                    if !dep.is_empty() && dep != "std" && dep != "crate" && dep != "self" && dep != "super" {
                        deps.push(dep.to_string());
                    }
                }
            }
        }
        "JavaScript" | "TypeScript" => {
            let import_re = Regex::new(r#"(?:import|require)\s*\(?\s*['"]([^'"]+)['"]"#).unwrap();
            for cap in import_re.captures_iter(content) {
                if let Some(m) = cap.get(1) {
                    deps.push(m.as_str().to_string());
                }
            }
        }
        "Python" => {
            let import_re = Regex::new(r"(?:from\s+(\S+)\s+)?import\s+(\S+)").unwrap();
            for cap in import_re.captures_iter(content) {
                if let Some(m) = cap.get(1).or_else(|| cap.get(2)) {
                    deps.push(m.as_str().to_string());
                }
            }
        }
        _ => {}
    }

    // Also check config files for dependencies
    let path_lower = path.to_lowercase();
    if path_lower.ends_with("cargo.toml") {
        let dep_re = Regex::new(r"(\w+)\s*=\s*[\{]").unwrap();
        for cap in dep_re.captures_iter(content) {
            if let Some(m) = cap.get(1) {
                let dep = m.as_str();
                if !matches!(dep, "package" | "dependencies" | "dev-dependencies" | "build-dependencies" | "workspace" | "features" | "profile" | "bin" | "lib" | "example" | "test" | "bench") {
                    deps.push(dep.to_string());
                }
            }
        }
    } else if path_lower.ends_with("package.json") {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(content) {
            if let Some(deps_obj) = json.get("dependencies").and_then(|d| d.as_object()) {
                for key in deps_obj.keys() {
                    deps.push(key.clone());
                }
            }
            if let Some(deps_obj) = json.get("devDependencies").and_then(|d| d.as_object()) {
                for key in deps_obj.keys() {
                    deps.push(key.clone());
                }
            }
        }
    }

    deps.sort();
    deps.dedup();
    deps
}
