use fi_trends::{TrendAnalyzer, TimeSeriesPoint, ProjectMetrics, TrendDirection};
use chrono::{Utc, Duration};
use uuid::Uuid;

fn make_point(days_ago: i64, files: u32, lines: u64, maturity: u8, complexity: f64) -> TimeSeriesPoint {
    TimeSeriesPoint {
        timestamp: Utc::now() - Duration::days(days_ago),
        scan_id: Uuid::new_v4(),
        scan_label: format!("{} days ago", days_ago),
        metrics: ProjectMetrics {
            total_files: files,
            total_lines: lines,
            maturity_score: maturity,
            avg_complexity: complexity,
            ..Default::default()
        },
    }
}

#[test]
fn test_trend_direction_improving() {
    let analyzer = TrendAnalyzer::new();
    let points = vec![
        make_point(30, 50, 5000, 20, 5.0),
        make_point(20, 80, 8000, 35, 6.0),
        make_point(10, 100, 10000, 50, 6.5),
        make_point(0, 120, 12000, 65, 7.0),
    ];

    let direction = analyzer.determine_direction(&points);
    assert_eq!(direction, TrendDirection::Improving, "Should detect improving trend");
}

#[test]
fn test_trend_direction_declining() {
    let analyzer = TrendAnalyzer::new();
    let points = vec![
        make_point(30, 100, 10000, 70, 8.0),
        make_point(20, 90, 9000, 55, 7.5),
        make_point(10, 80, 8000, 40, 7.0),
        make_point(0, 70, 7000, 30, 6.5),
    ];

    let direction = analyzer.determine_direction(&points);
    assert_eq!(direction, TrendDirection::Declining, "Should detect declining trend");
}

#[test]
fn test_trend_direction_stable() {
    let analyzer = TrendAnalyzer::new();
    let points = vec![
        make_point(30, 100, 10000, 50, 7.0),
        make_point(20, 102, 10200, 51, 7.1),
        make_point(10, 98, 9800, 49, 6.9),
        make_point(0, 101, 10100, 50, 7.0),
    ];

    let direction = analyzer.determine_direction(&points);
    assert_eq!(direction, TrendDirection::Stable, "Should detect stable trend");
}

#[test]
fn test_velocity_calculation() {
    let analyzer = TrendAnalyzer::new();
    let points = vec![
        make_point(10, 100, 10000, 50, 7.0),
        make_point(0, 110, 11000, 52, 7.1),
    ];

    let velocity = analyzer.calculate_velocity(&points);
    assert!(velocity.files_per_day > 0.0, "Files/day should be positive with growing codebase");
    assert!(velocity.lines_per_day > 0.0, "Lines/day should be positive");
}

#[test]
fn test_anomaly_detection() {
    let analyzer = TrendAnalyzer::new();
    let mut points = vec![
        make_point(50, 100, 10000, 50, 7.0),
        make_point(40, 102, 10200, 51, 7.1),
        make_point(30, 103, 10300, 50, 7.0),
        make_point(20, 104, 10400, 51, 7.1),
        make_point(10, 105, 10500, 10, 7.0), // anomaly — maturity crashed
        make_point(0, 106, 10600, 50, 7.1),
    ];

    let anomalies = analyzer.detect_anomalies(&mut points);
    // Should detect the maturity crash at day 10
    assert!(!anomalies.is_empty(), "Should detect anomaly in maturity score");
}

#[test]
fn test_milestone_detection() {
    let analyzer = TrendAnalyzer::new();
    let points = vec![
        make_point(100, 10, 1000, 10, 5.0),
        make_point(50, 95, 9500, 30, 6.0),
        make_point(20, 105, 11000, 50, 6.5), // crosses 100 files + 10k lines
        make_point(0, 150, 15000, 75, 7.0),  // crosses 75% maturity
    ];

    let milestones = analyzer.detect_milestones(&points);
    assert!(!milestones.is_empty(), "Should detect milestones");

    // Should detect first scan
    let first_scan: Vec<_> = milestones.iter().filter(|m| {
        matches!(m.milestone_type, fi_trends::MilestoneType::FirstScan)
    }).collect();
    assert_eq!(first_scan.len(), 1, "Should have one FirstScan milestone");

    // Should detect 100 files milestone
    let hundred_files: Vec<_> = milestones.iter().filter(|m| {
        matches!(m.milestone_type, fi_trends::MilestoneType::HundredFiles)
    }).collect();
    assert!(!hundred_files.is_empty(), "Should detect 100 files milestone");
}

#[test]
fn test_linear_regression() {
    let analyzer = TrendAnalyzer::new();
    let points: Vec<(f64, f64)> = vec![
        (0.0, 10.0),
        (1.0, 12.0),
        (2.0, 14.0),
        (3.0, 16.0),
        (4.0, 18.0),
    ];

    let (slope, intercept) = analyzer.linear_regression(&points);
    assert!((slope - 2.0).abs() < 0.001, "Slope should be ~2.0");
    assert!((intercept - 10.0).abs() < 0.001, "Intercept should be ~10.0");
}

#[test]
fn test_moving_average() {
    let analyzer = TrendAnalyzer::new();
    let values = vec![1.0, 2.0, 3.0, 4.0, 5.0];

    let ma = analyzer.calculate_moving_average(&values, 3);
    assert_eq!(ma.len(), 3, "Moving average of 5 values with window 3 = 3 values");
    assert!((ma[0] - 2.0).abs() < 0.001, "First MA should be (1+2+3)/3 = 2.0");
    assert!((ma[1] - 3.0).abs() < 0.001, "Second MA should be (2+3+4)/3 = 3.0");
    assert!((ma[2] - 4.0).abs() < 0.001, "Third MA should be (3+4+5)/3 = 4.0");
}

#[test]
fn test_exponential_smoothing() {
    let analyzer = TrendAnalyzer::new();
    let values = vec![10.0, 12.0, 11.0, 13.0, 15.0];

    let smoothed = analyzer.exponential_smoothing(&values, 0.5);
    assert_eq!(smoothed.len(), values.len(), "Smoothed series same length as input");
    assert_eq!(smoothed[0], 10.0, "First value should be the same");
    // S[1] = 0.5 * 12 + 0.5 * 10 = 11
    assert!((smoothed[1] - 11.0).abs() < 0.001, "Second smoothed value should be 11.0");
}

#[test]
fn test_prediction_growing_project() {
    let analyzer = TrendAnalyzer::new();
    let points = vec![
        make_point(40, 50, 5000, 30, 5.0),
        make_point(30, 70, 7000, 40, 6.0),
        make_point(20, 90, 9000, 50, 7.0),
        make_point(10, 110, 11000, 60, 8.0),
        make_point(0, 130, 13000, 70, 9.0),
    ];

    let pred = analyzer.predict(&points, "total_files", 30);
    assert!(pred.predicted_value > pred.current_value, "Growing project should predict more files");
    assert!(pred.confidence > 0.0, "Should have non-zero confidence");
}

#[test]
fn test_analyze_empty_series() {
    let analyzer = TrendAnalyzer::new();
    let report = analyzer.analyze("/test/project", vec![]);
    assert_eq!(report.data_points.len(), 0);
    assert_eq!(report.analysis.milestones.len(), 0);
}
