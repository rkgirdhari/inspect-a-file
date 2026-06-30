//! fi-watch: File system monitoring crate.
//! Monitors a directory for live changes and incrementally re-analyzes modified files.

use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WatchEventType {
    Created,
    Modified,
    Removed,
    Renamed { from: PathBuf },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchEvent {
    pub event_type: WatchEventType,
    pub path: PathBuf,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WatchSummary {
    pub total_files: usize,
    pub total_size: u64,
    pub processed_events: usize,
    pub errors: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchUpdate {
    pub scan_id: Uuid,
    pub events: Vec<WatchEvent>,
    pub added_paths: Vec<String>,
    pub modified_paths: Vec<String>,
    pub removed_paths: Vec<String>,
    pub summary: WatchSummary,
}
