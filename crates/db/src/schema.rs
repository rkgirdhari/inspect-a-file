use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// Note: SQLx SQLite requires primitive types for #[derive(FromRow)].
// Uuid and DateTime are stored/fetched as String, then parsed.
// The raw DB rows are the _Row types; the exported types parse to proper Rust types.

/// Raw database row for a scan record.
#[allow(dead_code)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ScanRow {
    pub id: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub root_path: String,
    pub selection_x: f64,
    pub selection_y: f64,
    pub selection_w: f64,
    pub selection_h: f64,
    pub deep: bool,
    pub total_files: i64,
    pub total_folders: i64,
    pub total_size: i64,
    pub status: String,
    pub error_message: Option<String>,
}

/// A complete analysis scan session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanRecord {
    pub id: Uuid,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub root_path: String,
    pub selection_x: f64,
    pub selection_y: f64,
    pub selection_w: f64,
    pub selection_h: f64,
    pub deep: bool,
    pub total_files: i64,
    pub total_folders: i64,
    pub total_size: i64,
    pub status: String,
    pub error_message: Option<String>,
}

impl From<ScanRow> for ScanRecord {
    fn from(row: ScanRow) -> Self {
        Self {
            id: Uuid::parse_str(&row.id).unwrap_or_else(|_| Uuid::nil()),
            started_at: parse_datetime(&row.started_at),
            completed_at: row.completed_at.as_deref().map(parse_datetime),
            root_path: row.root_path,
            selection_x: row.selection_x,
            selection_y: row.selection_y,
            selection_w: row.selection_w,
            selection_h: row.selection_h,
            deep: row.deep,
            total_files: row.total_files,
            total_folders: row.total_folders,
            total_size: row.total_size,
            status: row.status,
            error_message: row.error_message,
        }
    }
}

/// Raw database row for a file record.
#[allow(dead_code)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct FileRow {
    pub id: String,
    pub scan_id: String,
    pub path: String,
    pub file_name: String,
    pub extension: Option<String>,
    pub file_type: Option<String>,
    pub size: i64,
    pub modified_at: Option<String>,
    pub created_at: Option<String>,
    pub content_hash: Option<String>,
    pub language: Option<String>,
    pub line_count: Option<i64>,
    pub word_count: Option<i64>,
    pub char_count: Option<i64>,
    pub todo_count: Option<i64>,
    pub error_count: Option<i64>,
    pub has_tests: Option<bool>,
    pub has_docs: Option<bool>,
    pub summary: Option<String>,
    pub keywords_json: Option<String>,
    pub dependencies_json: Option<String>,
    pub relevance_score: Option<i64>,
    pub relevance_reason: Option<String>,
    pub analyzed_at: String,
    // AST columns (added in migration 003)
    pub function_count: Option<i64>,
    pub class_count: Option<i64>,
    pub method_count: Option<i64>,
    pub import_count: Option<i64>,
    pub cyclomatic_complexity: Option<i64>,
    pub max_nesting_depth: Option<i64>,
    pub code_lines: Option<i64>,
    pub comment_lines: Option<i64>,
    pub blank_lines: Option<i64>,
    pub symbols_json: Option<String>,
    pub imports_json: Option<String>,
    pub ai_summary: Option<String>,
}

/// A single analyzed file within a scan.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: Uuid,
    pub scan_id: Uuid,
    pub path: String,
    pub file_name: String,
    pub extension: Option<String>,
    pub file_type: Option<String>,
    pub size: i64,
    pub modified_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub content_hash: Option<String>,
    pub language: Option<String>,
    pub line_count: Option<i64>,
    pub word_count: Option<i64>,
    pub char_count: Option<i64>,
    pub todo_count: Option<i64>,
    pub error_count: Option<i64>,
    pub has_tests: Option<bool>,
    pub has_docs: Option<bool>,
    pub summary: Option<String>,
    pub keywords_json: Option<String>,
    pub dependencies_json: Option<String>,
    pub keywords: Vec<String>,
    pub dependencies: Vec<String>,
    pub relevance_score: Option<i64>,
    pub relevance_reason: Option<String>,
    pub analyzed_at: DateTime<Utc>,
    pub function_count: Option<i64>,
    pub class_count: Option<i64>,
    pub method_count: Option<i64>,
    pub import_count: Option<i64>,
    pub cyclomatic_complexity: Option<i64>,
    pub max_nesting_depth: Option<i64>,
    pub code_lines: Option<i64>,
    pub comment_lines: Option<i64>,
    pub blank_lines: Option<i64>,
    pub symbols_json: Option<String>,
    pub imports_json: Option<String>,
    pub ai_summary: Option<String>,
}

impl From<FileRow> for FileRecord {
    fn from(row: FileRow) -> Self {
        let keywords: Vec<String> = row.keywords_json.as_deref()
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();
        let dependencies: Vec<String> = row.dependencies_json.as_deref()
            .and_then(|j| serde_json::from_str(j).ok())
            .unwrap_or_default();

        Self {
            id: Uuid::parse_str(&row.id).unwrap_or_else(|_| Uuid::nil()),
            scan_id: Uuid::parse_str(&row.scan_id).unwrap_or_else(|_| Uuid::nil()),
            path: row.path,
            file_name: row.file_name,
            extension: row.extension,
            file_type: row.file_type,
            size: row.size,
            modified_at: row.modified_at.as_deref().map(parse_datetime),
            created_at: row.created_at.as_deref().map(parse_datetime),
            content_hash: row.content_hash,
            language: row.language,
            line_count: row.line_count,
            word_count: row.word_count,
            char_count: row.char_count,
            todo_count: row.todo_count,
            error_count: row.error_count,
            has_tests: row.has_tests,
            has_docs: row.has_docs,
            summary: row.summary,
            keywords_json: row.keywords_json,
            dependencies_json: row.dependencies_json,
            keywords,
            dependencies,
            relevance_score: row.relevance_score,
            relevance_reason: row.relevance_reason,
            analyzed_at: parse_datetime(&row.analyzed_at),
            function_count: row.function_count,
            class_count: row.class_count,
            method_count: row.method_count,
            import_count: row.import_count,
            cyclomatic_complexity: row.cyclomatic_complexity,
            max_nesting_depth: row.max_nesting_depth,
            code_lines: row.code_lines,
            comment_lines: row.comment_lines,
            blank_lines: row.blank_lines,
            symbols_json: row.symbols_json,
            imports_json: row.imports_json,
            ai_summary: row.ai_summary,
        }
    }
}

/// Raw database row for a scan summary.
#[allow(dead_code)]
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ScanSummaryRow {
    pub scan_id: String,
    pub total_items: i64,
    pub total_files: i64,
    pub total_folders: i64,
    pub total_size: i64,
    pub max_depth: i64,
    pub files_by_type_json: String,
    pub languages_json: String,
    pub frameworks_json: String,
    pub top_keywords_json: String,
    pub synopsis: String,
    pub code_implementation: i64,
    pub test_coverage: i64,
    pub documentation: i64,
    pub configuration: i64,
    pub overall_maturity: i64,
    pub maturity_assessment: String,
    pub duration_ms: i64,
    pub created_at: String,
}

/// Aggregated scan summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummaryRecord {
    pub scan_id: Uuid,
    pub total_items: i64,
    pub total_files: i64,
    pub total_folders: i64,
    pub total_size: i64,
    pub max_depth: i64,
    pub files_by_type_json: String,
    pub languages_json: String,
    pub frameworks_json: String,
    pub top_keywords_json: String,
    pub languages: Vec<String>,
    pub frameworks: Vec<String>,
    pub synopsis: String,
    pub code_implementation: i64,
    pub test_coverage: i64,
    pub documentation: i64,
    pub configuration: i64,
    pub overall_maturity: u8,
    pub maturity_assessment: String,
    pub duration_ms: i64,
    pub created_at: DateTime<Utc>,
    pub root_path: String,
    pub scanned_at: DateTime<Utc>,
}

impl From<ScanSummaryRow> for ScanSummaryRecord {
    fn from(row: ScanSummaryRow) -> Self {
        let languages: Vec<String> = serde_json::from_str(&row.languages_json).unwrap_or_default();
        let frameworks: Vec<String> = serde_json::from_str(&row.frameworks_json).unwrap_or_default();

        Self {
            scan_id: Uuid::parse_str(&row.scan_id).unwrap_or_else(|_| Uuid::nil()),
            total_items: row.total_items,
            total_files: row.total_files,
            total_folders: row.total_folders,
            total_size: row.total_size,
            max_depth: row.max_depth,
            files_by_type_json: row.files_by_type_json,
            languages_json: row.languages_json,
            frameworks_json: row.frameworks_json,
            top_keywords_json: row.top_keywords_json,
            languages,
            frameworks,
            synopsis: row.synopsis,
            code_implementation: row.code_implementation,
            test_coverage: row.test_coverage,
            documentation: row.documentation,
            configuration: row.configuration,
            overall_maturity: row.overall_maturity as u8,
            maturity_assessment: row.maturity_assessment,
            duration_ms: row.duration_ms,
            created_at: parse_datetime(&row.created_at),
            root_path: String::new(),
            scanned_at: parse_datetime(&row.created_at),
        }
    }
}

fn parse_datetime(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(|_| Utc::now())
}
