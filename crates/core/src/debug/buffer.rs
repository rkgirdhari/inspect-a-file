//! Debug event buffer for capturing pipeline events

use parking_lot::RwLock;
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::debug::stages::AnalysisStage;

/// A single debug event from the analysis pipeline.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DebugEvent {
    pub stage: AnalysisStage,
    pub timestamp_ms: u64,
    pub message: String,
    pub data: serde_json::Value,
    pub duration_ms: Option<u64>,
}

/// Thread-safe buffer for debug events.
pub struct DebugBuffer {
    events: RwLock<Vec<DebugEvent>>,
    enabled: RwLock<bool>,
    max_events: usize,
}

static DEBUG_BUFFER: OnceLock<DebugBuffer> = OnceLock::new();

/// Get the global debug buffer instance.
pub fn debug_buffer() -> &'static DebugBuffer {
    DEBUG_BUFFER.get_or_init(|| DebugBuffer {
        events: RwLock::new(Vec::with_capacity(1000)),
        enabled: RwLock::new(false),
        max_events: 5000,
    })
}

impl DebugBuffer {
    /// Enable debug event capture.
    pub fn enable(&self) {
        *self.enabled.write() = true;
    }

    /// Disable debug event capture and clear buffer.
    pub fn disable(&self) {
        *self.enabled.write() = false;
        self.events.write().clear();
    }

    /// Check if debug mode is enabled.
    pub fn is_enabled(&self) -> bool {
        *self.enabled.read()
    }

    /// Log a debug event without timing.
    pub fn log(&self, stage: AnalysisStage, message: impl Into<String>, data: serde_json::Value) {
        if !self.is_enabled() {
            return;
        }
        let event = DebugEvent {
            stage,
            timestamp_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            message: message.into(),
            data,
            duration_ms: None,
        };
        let mut events = self.events.write();
        events.push(event);
        if events.len() > self.max_events {
            events.drain(0..1000);
        }
    }

    /// Log a debug event with timing information.
    pub fn log_timed(
        &self,
        stage: AnalysisStage,
        message: impl Into<String>,
        data: serde_json::Value,
        duration_ms: u64,
    ) {
        if !self.is_enabled() {
            return;
        }
        let event = DebugEvent {
            stage,
            timestamp_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            message: message.into(),
            data,
            duration_ms: Some(duration_ms),
        };
        let mut events = self.events.write();
        events.push(event);
        if events.len() > self.max_events {
            events.drain(0..1000);
        }
    }

    /// Get all debug events.
    pub fn events(&self) -> Vec<DebugEvent> {
        self.events.read().clone()
    }

    /// Get events filtered by stage.
    pub fn events_by_stage(&self, stage: AnalysisStage) -> Vec<DebugEvent> {
        self.events.read().iter().filter(|e| e.stage == stage).cloned().collect()
    }

    /// Get events filtered by time range.
    pub fn events_in_range(
        &self,
        start_ms: u64,
        end_ms: u64,
    ) -> Vec<DebugEvent> {
        let start = if start_ms == 0 { 0 } else { start_ms };
        self.events.read().iter().filter(|e| e.timestamp_ms >= start && e.timestamp_ms <= end_ms).cloned().collect()
    }

    /// Get events for a specific path.
    pub fn events_for_path(&self, path: &str) -> Vec<DebugEvent> {
        let path_lower = path.to_lowercase();
        self.events.read().iter().filter(|e| {
            e.data.as_object()
                .map(|o| {
                    o.get("path")
                        .and_then(|p| p.as_str())
                        .map(|p| p.to_lowercase().contains(&path_lower))
                        .unwrap_or(false)
                })
                .unwrap_or(false)
        }).cloned().collect()
    }

    /// Clear all events.
    pub fn clear(&self) {
        self.events.write().clear();
    }

    /// Export all events as JSON.
    pub fn export_json(&self) -> serde_json::Value {
        serde_json::to_value(self.events.read().as_slice()).unwrap_or_else(|_| serde_json::json!({}))
    }

    /// Export events as pretty-printed JSON string.
    pub fn export_json_pretty(&self) -> String {
        self.export_json().to_string()
    }
}

/// Convenience macro for logging debug events.
#[macro_export]
macro_rules! debug_log {
    ($stage:expr, $msg:expr) => {
        $crate::debug::debug_buffer().log($stage, $msg, serde_json::json!({}))
    };
    ($stage:expr, $msg:expr, $data:expr) => {
        $crate::debug::debug_buffer().log($stage, $msg, $data)
    };
}
