use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// A completed selection rectangle on screen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectionEvent {
    pub start_x: f64,
    pub start_y: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub modifiers: ModifierState,
    pub timestamp: DateTime<Utc>,
    pub screen_id: String,
    pub deep: bool, // Alt held → include nested contents
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub struct ModifierState {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

/// Request to analyze a set of paths.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisRequest {
    pub paths: Vec<String>,
    pub goal: Option<String>,
    pub context: Option<String>,
    #[serde(default)]
    pub depth: Depth,
    #[serde(default)]
    pub include_hidden: bool,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Depth {
    Shallow,
    #[default]
    Deep,
    Recursive,
}

/// Result of analyzing a single file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileAnalysisResult {
    pub path: String,
    pub file_type: FileType,
    pub language: Option<String>,
    pub line_count: Option<u32>,
    pub word_count: Option<u32>,
    pub size: u64,
    pub last_modified: DateTime<Utc>,
    pub summary: Option<String>,
    pub keywords: Vec<String>,
    pub dependencies: Vec<String>,
    pub has_tests: Option<bool>,
    pub has_documentation: Option<bool>,
    pub todo_count: Option<u32>,
    pub error_count: Option<u32>,
    pub relevance_score: Option<u8>,
    pub relevance_reason: Option<String>,
    pub content_hash: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum FileType {
    Code,
    Document,
    Config,
    Image,
    Data,
    Folder,
    Unknown,
}

/// Aggregated report across all selected items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AggregatedReport {
    pub id: Uuid,
    pub total_items: usize,
    pub folders: usize,
    pub files: usize,
    pub files_by_type: std::collections::HashMap<String, usize>,
    pub total_size: u64,
    pub max_depth: usize,
    pub synopsis: String,
    pub languages: Vec<String>,
    pub frameworks: Vec<String>,
    pub top_keywords: Vec<String>,
    pub completion: CompletionAssessment,
    pub relevance: Option<RelevanceReport>,
    pub items: Vec<FileAnalysisResult>,
    pub analyzed_at: DateTime<Utc>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletionAssessment {
    pub code_implementation: u8,
    pub test_coverage: u8,
    pub documentation: u8,
    pub configuration: u8,
    pub overall_maturity: u8,
    pub assessment: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelevanceReport {
    pub score: u8,
    pub matched_items: Vec<RelevanceMatch>,
    pub recommendation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelevanceMatch {
    pub path: String,
    pub score: u8,
    pub reason: String,
    pub suggested_action: SuggestedAction,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SuggestedAction {
    Inspect,
    Skip,
    HighPriority,
}
