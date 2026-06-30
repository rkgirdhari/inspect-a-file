use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Snapshot of project metrics at a point in time.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectMetrics {
    pub total_files: u32,
    pub total_lines: u64,
    pub total_size: u64,
    pub code_files: u32,
    pub test_files: u32,
    pub doc_files: u32,
    pub avg_complexity: f64,
    pub max_complexity: u32,
    pub total_functions: u32,
    pub total_classes: u32,
    pub total_todos: u32,
    pub total_errors: u32,
    pub language_count: u32,
    pub maturity_score: u8,
    pub security_score: Option<u8>,
    pub compliance_score: Option<u8>,
}

/// A single point in the time series.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub timestamp: DateTime<Utc>,
    pub scan_id: Uuid,
    pub scan_label: String,
    pub metrics: ProjectMetrics,
}

/// Overall trend direction.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TrendDirection {
    Improving,
    Declining,
    Stable,
    Volatile,
}

/// Rate of change metrics.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrendVelocity {
    pub files_per_day: f64,
    pub lines_per_day: f64,
    pub complexity_change_per_day: f64,
    pub maturity_change_per_day: f64,
}

/// Delta between first and latest scan.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricsDelta {
    pub files_delta: i64,
    pub lines_delta: i64,
    pub complexity_delta: f64,
    pub maturity_delta: i16,
    pub security_score_delta: Option<i16>,
}

/// Prediction for a future metric value.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prediction {
    pub metric: String,
    pub current_value: f64,
    pub predicted_value: f64,
    pub timeframe_days: u32,
    pub confidence: f64,
    pub method: PredictionMethod,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PredictionMethod {
    LinearRegression,
    MovingAverage,
    ExponentialSmoothing,
}

/// An anomaly detected in the time series.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub scan_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub metric: String,
    pub expected_value: f64,
    pub actual_value: f64,
    pub deviation_score: f64,
    pub description: String,
}

/// A project milestone.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Milestone {
    pub scan_id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub milestone_type: MilestoneType,
    pub description: String,
    pub metrics_snapshot: ProjectMetrics,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MilestoneType {
    FirstScan,
    HundredFiles,
    ThousandFiles,
    TenThousandLines,
    HundredThousandLines,
    MaturityThreshold { level: u8 },
    LanguageAdded { language: String },
    LanguageRemoved { language: String },
}

/// A complete trend analysis report.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendReport {
    pub project_path: String,
    pub time_range: TimeRange,
    pub data_points: Vec<TimeSeriesPoint>,
    pub analysis: TrendAnalysis,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeRange {
    pub start: DateTime<Utc>,
    pub end: DateTime<Utc>,
    pub scan_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendAnalysis {
    pub direction: TrendDirection,
    pub velocity: TrendVelocity,
    pub metrics_delta: MetricsDelta,
    pub predictions: Vec<Prediction>,
    pub anomalies: Vec<Anomaly>,
    pub milestones: Vec<Milestone>,
}
