//! Replay mode for analysis pipeline debugging

use crate::debug::DebugEvent;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A recorded analysis session that can be replayed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplaySession {
    pub id: String,
    pub timestamp: chrono::DateTime<Utc>,
    pub request: crate::AnalysisRequest,
    pub raw_items: Vec<RawFileSnapshot>,
    pub debug_events: Vec<DebugEvent>,
    pub final_report: Option<crate::AggregatedReport>,
}

/// A snapshot of a file at analysis time (for reproducible replay).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawFileSnapshot {
    pub path: String,
    pub content: String,
    pub metadata: FileSnapshotMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSnapshotMetadata {
    pub size: u64,
    pub last_modified: chrono::DateTime<Utc>,
    pub is_dir: bool,
}

/// Records analysis sessions for later replay.
pub struct ReplayRecorder {
    session: Option<ReplaySession>,
    enabled: bool,
}

impl ReplayRecorder {
    pub fn new(enabled: bool) -> Self {
        Self {
            session: if enabled { Some(ReplaySession {
                id: uuid::Uuid::new_v4().to_string(),
                timestamp: Utc::now(),
                request: crate::AnalysisRequest {
                    paths: vec![],
                    goal: None,
                    context: None,
                    depth: crate::Depth::default(),
                    include_hidden: false,
                },
                raw_items: vec![],
                debug_events: vec![],
                final_report: None,
            }) } else { None },
            enabled,
        }
    }

    pub fn record_request(&mut self, request: &crate::AnalysisRequest) {
        if !self.enabled { return; }
        if let Some(session) = &mut self.session {
            session.request = request.clone();
        }
    }

    pub fn record_debug_events(&mut self, events: Vec<DebugEvent>) {
        if !self.enabled { return; }
        if let Some(session) = &mut self.session {
            session.debug_events = events;
        }
    }

    pub fn record_report(&mut self, report: crate::AggregatedReport) {
        if !self.enabled { return; }
        if let Some(session) = &mut self.session {
            session.final_report = Some(report);
        }
    }

    pub fn save(&self, dir: &str) -> anyhow::Result<String> {
        if !self.enabled { return Ok(String::new()); }
        if let Some(session) = &self.session {
            let path = Path::new(dir).join(format!("replay-{}.json", session.id));
            let json = serde_json::to_string_pretty(session)?;
            std::fs::write(&path, json)?;
            return Ok(path.to_string_lossy().into_owned());
        }
        Ok(String::new())
    }
}

/// Replays a recorded session, re-running the analysis with the same inputs.
pub struct ReplayPlayer {
    session: ReplaySession,
}

impl ReplayPlayer {
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let json = std::fs::read_to_string(path)?;
        let session: ReplaySession = serde_json::from_str(&json)?;
        Ok(Self { session })
    }

    pub fn original_report(&self) -> Option<&crate::AggregatedReport> {
        self.session.final_report.as_ref()
    }

    pub fn debug_events(&self) -> &[DebugEvent] {
        &self.session.debug_events
    }

    pub fn session_id(&self) -> &str {
        &self.session.id
    }

    pub fn request(&self) -> &crate::AnalysisRequest {
        &self.session.request
    }

    pub fn raw_items(&self) -> &[RawFileSnapshot] {
        &self.session.raw_items
    }
}
