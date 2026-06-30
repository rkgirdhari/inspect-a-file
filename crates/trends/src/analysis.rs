use crate::types::{
    Anomaly, MetricsDelta, Milestone, MilestoneType, Prediction, PredictionMethod,
    ProjectMetrics, TimeRange, TimeSeriesPoint, TrendAnalysis, TrendDirection, TrendReport,
    TrendVelocity,
};
use chrono::Utc;
use uuid::Uuid;

pub struct TrendAnalyzer;

impl TrendAnalyzer {
    pub fn new() -> Self {
        Self
    }

    /// Compute the trend report from a time series.
    pub fn analyze(&self, project_path: &str, points: Vec<TimeSeriesPoint>) -> TrendReport {
        if points.is_empty() {
            return TrendReport {
                project_path: project_path.to_string(),
                time_range: TimeRange {
                    start: Utc::now(),
                    end: Utc::now(),
                    scan_count: 0,
                },
                data_points: vec![],
                analysis: TrendAnalysis {
                    direction: TrendDirection::Stable,
                    velocity: TrendVelocity::default(),
                    metrics_delta: MetricsDelta::default(),
                    predictions: vec![],
                    anomalies: vec![],
                    milestones: vec![],
                },
            };
        }

        let start = points.first().unwrap().timestamp;
        let end = points.last().unwrap().timestamp;
        let scan_count = points.len() as u32;

        let direction = self.determine_direction(&points);
        let velocity = self.calculate_velocity(&points);
        let metrics_delta = self.calculate_delta(&points);
        let anomalies = self.detect_anomalies(&points);
        let milestones = self.detect_milestones(&points);

        // Predictions for key metrics
        let mut predictions = Vec::new();
        for metric in &["total_files", "total_lines", "avg_complexity", "maturity_score"] {
            let pred = self.predict(&points, metric, 30);
            predictions.push(pred);
        }

        TrendReport {
            project_path: project_path.to_string(),
            time_range: TimeRange {
                start,
                end,
                scan_count,
            },
            data_points: points,
            analysis: TrendAnalysis {
                direction,
                velocity,
                metrics_delta,
                predictions,
                anomalies,
                milestones,
            },
        }
    }

    /// Determine the overall trend direction.
    pub fn determine_direction(&self, points: &[TimeSeriesPoint]) -> TrendDirection {
        if points.len() < 2 {
            return TrendDirection::Stable;
        }

        let maturity_values: Vec<f64> = points
            .iter()
            .map(|p| p.metrics.maturity_score as f64)
            .collect();

        let (slope, intercept) = self.linear_regression(
            &maturity_values
                .iter()
                .enumerate()
                .map(|(i, &v)| (i as f64, v))
                .collect::<Vec<_>>(),
        );

        // Check volatility: high variance relative to mean
        let mean = maturity_values.iter().sum::<f64>() / maturity_values.len() as f64;
        let variance = maturity_values
            .iter()
            .map(|v| (v - mean).powi(2))
            .sum::<f64>()
            / maturity_values.len() as f64;
        let std_dev = variance.sqrt();
        let cv = if mean > 0.0 { std_dev / mean } else { 0.0 };

        // Calculate R² to check if data fits a linear trend
        let xy: Vec<(f64, f64)> = maturity_values
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, v))
            .collect::<Vec<_>>();
        let ss_tot: f64 = maturity_values.iter().map(|v| (v - mean).powi(2)).sum();
        let ss_res: f64 = xy
            .iter()
            .map(|(x, y)| (y - (slope * x + intercept)).powi(2))
            .sum();
        let r_squared = if ss_tot > 0.0 { 1.0 - ss_res / ss_tot } else { 0.0 };

        // Only classify as volatile if variance is high AND data doesn't fit a line
        if cv > 0.15 && r_squared < 0.85 {
            return TrendDirection::Volatile;
        }

        match slope {
            s if s > 0.5 => TrendDirection::Improving,
            s if s < -0.5 => TrendDirection::Declining,
            _ => TrendDirection::Stable,
        }
    }

    /// Calculate velocity from the time series.
    pub fn calculate_velocity(&self, points: &[TimeSeriesPoint]) -> TrendVelocity {
        if points.len() < 2 {
            return TrendVelocity::default();
        }

        let first = &points.first().unwrap();
        let last = &points.last().unwrap();

        let days = (last.timestamp - first.timestamp).num_seconds() as f64 / 86400.0;
        if days <= 0.0 {
            return TrendVelocity::default();
        }

        TrendVelocity {
            files_per_day: (last.metrics.total_files as f64 - first.metrics.total_files as f64) / days,
            lines_per_day: (last.metrics.total_lines as f64 - first.metrics.total_lines as f64) / days,
            complexity_change_per_day: (last.metrics.avg_complexity - first.metrics.avg_complexity) / days,
            maturity_change_per_day: (last.metrics.maturity_score as f64 - first.metrics.maturity_score as f64) / days,
        }
    }

    /// Compute metric delta between first and last scan.
    pub fn calculate_delta(&self, points: &[TimeSeriesPoint]) -> MetricsDelta {
        if points.len() < 2 {
            return MetricsDelta::default();
        }
        let first = &points.first().unwrap().metrics;
        let last = &points.last().unwrap().metrics;

        let security_delta = match (first.security_score, last.security_score) {
            (Some(f), Some(l)) => Some(l as i16 - f as i16),
            _ => None,
        };

        MetricsDelta {
            files_delta: last.total_files as i64 - first.total_files as i64,
            lines_delta: last.total_lines as i64 - first.total_lines as i64,
            complexity_delta: last.avg_complexity - first.avg_complexity,
            maturity_delta: last.maturity_score as i16 - first.maturity_score as i16,
            security_score_delta: security_delta,
        }
    }

    /// Detect anomalies using Z-score method.
    pub fn detect_anomalies(&self, points: &[TimeSeriesPoint]) -> Vec<Anomaly> {
        if points.len() < 4 {
            return Vec::new();
        }

        let mut anomalies = Vec::new();

        // Check maturity score for anomalies
        let values: Vec<f64> = points
            .iter()
            .map(|p| p.metrics.maturity_score as f64)
            .collect();

        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let variance = values
            .iter()
            .map(|v| (v - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64;
        let std_dev = variance.sqrt();

        if std_dev < 0.01 {
            return anomalies;
        }

        for (i, point) in points.iter().enumerate() {
            let value = values[i];
            let z_score = (value - mean) / std_dev;

            if z_score.abs() > 2.0 {
                anomalies.push(Anomaly {
                    scan_id: point.scan_id,
                    timestamp: point.timestamp,
                    metric: "maturity_score".to_string(),
                    expected_value: mean,
                    actual_value: value,
                    deviation_score: z_score.abs(),
                    description: format!(
                        "Maturity score of {} deviates significantly from average of {:.1} (z={:.2})",
                        value as u32,
                        mean,
                        z_score
                    ),
                });
            }
        }

        // Also check total_files rate of change
        if points.len() >= 3 {
            for i in 1..points.len() {
                let prev_files = points[i - 1].metrics.total_files as f64;
                let curr_files = points[i].metrics.total_files as f64;
                let change_pct = if prev_files > 0.0 {
                    ((curr_files - prev_files) / prev_files).abs()
                } else {
                    0.0
                };

                if change_pct > 0.5 && curr_files > 10.0 {
                    anomalies.push(Anomaly {
                        scan_id: points[i].scan_id,
                        timestamp: points[i].timestamp,
                        metric: "total_files".to_string(),
                        expected_value: prev_files,
                        actual_value: curr_files,
                        deviation_score: change_pct,
                        description: format!(
                            "File count changed by {:.0}% between scans ({} → {})",
                            change_pct * 100.0,
                            prev_files as u32,
                            curr_files as u32
                        ),
                    });
                }
            }
        }

        anomalies
    }

    /// Detect milestones in the time series.
    pub fn detect_milestones(&self, points: &[TimeSeriesPoint]) -> Vec<Milestone> {
        let mut milestones = Vec::new();

        if points.is_empty() {
            return milestones;
        }

        // First scan milestone
        let first = &points[0];
        milestones.push(Milestone {
            scan_id: first.scan_id,
            timestamp: first.timestamp,
            milestone_type: MilestoneType::FirstScan,
            description: "First project scan recorded".to_string(),
            metrics_snapshot: first.metrics.clone(),
        });

        // Iterate through points for milestone detection
        let mut prev_metrics: Option<&ProjectMetrics> = None;

        for point in points {
            let m = &point.metrics;

            // 100 files milestone
            if m.total_files >= 100 {
                if prev_metrics.map(|p| p.total_files < 100).unwrap_or(true) {
                    milestones.push(Milestone {
                        scan_id: point.scan_id,
                        timestamp: point.timestamp,
                        milestone_type: MilestoneType::HundredFiles,
                        description: format!("Reached 100 files ({} total)", m.total_files),
                        metrics_snapshot: m.clone(),
                    });
                }
            }

            // 1000 files
            if m.total_files >= 1000 {
                if prev_metrics.map(|p| p.total_files < 1000).unwrap_or(true) {
                    milestones.push(Milestone {
                        scan_id: point.scan_id,
                        timestamp: point.timestamp,
                        milestone_type: MilestoneType::ThousandFiles,
                        description: format!("Reached 1000 files ({} total)", m.total_files),
                        metrics_snapshot: m.clone(),
                    });
                }
            }

            // 10k lines
            if m.total_lines >= 10_000 {
                if prev_metrics.map(|p| p.total_lines < 10_000).unwrap_or(true) {
                    milestones.push(Milestone {
                        scan_id: point.scan_id,
                        timestamp: point.timestamp,
                        milestone_type: MilestoneType::TenThousandLines,
                        description: format!("Reached 10,000 lines ({} total)", m.total_lines),
                        metrics_snapshot: m.clone(),
                    });
                }
            }

            // 100k lines
            if m.total_lines >= 100_000 {
                if prev_metrics.map(|p| p.total_lines < 100_000).unwrap_or(true) {
                    milestones.push(Milestone {
                        scan_id: point.scan_id,
                        timestamp: point.timestamp,
                        milestone_type: MilestoneType::HundredThousandLines,
                        description: format!("Reached 100,000 lines ({} total)", m.total_lines),
                        metrics_snapshot: m.clone(),
                    });
                }
            }

            // Maturity thresholds: 25, 50, 75, 90
            for threshold in &[25u8, 50, 75, 90] {
                if m.maturity_score >= *threshold {
                    if prev_metrics
                        .map(|p| p.maturity_score < *threshold)
                        .unwrap_or(true)
                    {
                        milestones.push(Milestone {
                            scan_id: point.scan_id,
                            timestamp: point.timestamp,
                            milestone_type: MilestoneType::MaturityThreshold { level: *threshold },
                            description: format!(
                                "Maturity score reached {}% ({} now)",
                                threshold, m.maturity_score
                            ),
                            metrics_snapshot: m.clone(),
                        });
                    }
                }
            }

            prev_metrics = Some(m);
        }

        milestones
    }

    /// Predict a future metric value using linear regression.
    pub fn predict(
        &self,
        points: &[TimeSeriesPoint],
        metric: &str,
        days: u32,
    ) -> Prediction {
        let values: Vec<f64> = points
            .iter()
            .map(|p| match metric {
                "total_files" => p.metrics.total_files as f64,
                "total_lines" => p.metrics.total_lines as f64,
                "avg_complexity" => p.metrics.avg_complexity,
                "maturity_score" => p.metrics.maturity_score as f64,
                "security_score" => p.metrics.security_score.unwrap_or(50) as f64,
                "compliance_score" => p.metrics.compliance_score.unwrap_or(50) as f64,
                _ => 0.0,
            })
            .collect();

        let current = values.last().copied().unwrap_or(0.0);

        if values.len() < 2 {
            return Prediction {
                metric: metric.to_string(),
                current_value: current,
                predicted_value: current,
                timeframe_days: days,
                confidence: 0.0,
                method: PredictionMethod::LinearRegression,
            };
        }

        // Use linear regression over index
        let xy: Vec<(f64, f64)> = values
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, v))
            .collect();
        let (slope, intercept) = self.linear_regression(&xy);

        // Extrapolate: next data point is approximately current index + (days/interval)
        let avg_interval_days = if points.len() >= 2 {
            let total_days = (points.last().unwrap().timestamp - points.first().unwrap().timestamp)
                .num_days() as f64;
            total_days / (points.len() as f64 - 1.0)
        } else {
            1.0
        };

        let future_index = points.len() as f64 + days as f64 / avg_interval_days.max(1.0);
        let predicted = slope * future_index + intercept;

        // Confidence based on R² (coefficient of determination)
        let mean = values.iter().sum::<f64>() / values.len() as f64;
        let ss_tot: f64 = values.iter().map(|v| (v - mean).powi(2)).sum();
        let ss_res: f64 = xy
            .iter()
            .map(|(x, y)| (y - (slope * x + intercept)).powi(2))
            .sum();
        let r_squared = if ss_tot > 0.0 {
            1.0 - ss_res / ss_tot
        } else {
            0.0
        };
        let confidence = (r_squared * 100.0).max(0.0).min(100.0);

        Prediction {
            metric: metric.to_string(),
            current_value: current,
            predicted_value: predicted.max(0.0),
            timeframe_days: days,
            confidence,
            method: PredictionMethod::LinearRegression,
        }
    }

    /// Compute moving average of a value slice.
    pub fn calculate_moving_average(&self, values: &[f64], window: usize) -> Vec<f64> {
        if window == 0 || values.is_empty() {
            return Vec::new();
        }
        let window = window.min(values.len());
        values
            .windows(window)
            .map(|w| w.iter().sum::<f64>() / w.len() as f64)
            .collect()
    }

    /// Simple linear regression. Returns (slope, intercept).
    pub fn linear_regression(&self, points: &[(f64, f64)]) -> (f64, f64) {
        let n = points.len() as f64;
        if n < 2.0 {
            return (0.0, points.first().map(|p| p.1).unwrap_or(0.0));
        }

        let sum_x: f64 = points.iter().map(|p| p.0).sum();
        let sum_y: f64 = points.iter().map(|p| p.1).sum();
        let sum_xy: f64 = points.iter().map(|p| p.0 * p.1).sum();
        let sum_x2: f64 = points.iter().map(|p| p.0 * p.0).sum();

        let denominator = n * sum_x2 - sum_x * sum_x;
        if denominator.abs() < f64::EPSILON {
            return (0.0, sum_y / n);
        }

        let slope = (n * sum_xy - sum_x * sum_y) / denominator;
        let intercept = (sum_y - slope * sum_x) / n;

        (slope, intercept)
    }

    /// Exponential smoothing.
    pub fn exponential_smoothing(&self, values: &[f64], alpha: f64) -> Vec<f64> {
        if values.is_empty() {
            return Vec::new();
        }
        let mut result = Vec::with_capacity(values.len());
        let mut s = values[0];
        result.push(s);
        for &v in &values[1..] {
            s = alpha * v + (1.0 - alpha) * s;
            result.push(s);
        }
        result
    }
}
