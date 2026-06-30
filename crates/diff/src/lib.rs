//! fi-diff: Scan comparison engine.
//! Compares two scans to detect added, removed, modified, and moved files.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ChangeType {
    Added,
    Removed,
    Modified,
    Unchanged,
    Moved,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffSummary {
    pub total_changes: usize,
    pub added: usize,
    pub removed: usize,
    pub modified: usize,
    pub unchanged: usize,
    pub moved: usize,
    pub size_delta_bytes: i64,
    pub line_delta: i64,
    pub function_delta: i64,
    pub complexity_delta: i64,
    pub languages_added: Vec<String>,
    pub languages_removed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileChange {
    pub change_type: ChangeType,
    pub left_path: Option<String>,
    pub right_path: Option<String>,
    pub language: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffReport {
    pub id: Uuid,
    pub left_scan_id: Uuid,
    pub right_scan_id: Uuid,
    pub left_scan_at: DateTime<Utc>,
    pub right_scan_at: DateTime<Utc>,
    pub root_path: String,
    pub strategy: String,
    pub summary: DiffSummary,
    pub changes: Vec<FileChange>,
    pub generated_at: DateTime<Utc>,
}
