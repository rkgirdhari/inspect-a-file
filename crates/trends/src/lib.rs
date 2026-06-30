pub mod types;
pub mod analysis;

pub use types::{
    Anomaly, MetricsDelta, Milestone, MilestoneType, Prediction, PredictionMethod,
    ProjectMetrics, TimeRange, TimeSeriesPoint, TrendAnalysis, TrendDirection,
    TrendReport, TrendVelocity,
};
pub use analysis::TrendAnalyzer;
