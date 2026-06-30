-- 007_trends_tables.sql
-- Time-series trend snapshots, anomalies, and milestones

CREATE TABLE IF NOT EXISTS trend_snapshots (
    id TEXT PRIMARY KEY,
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    project_path TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    metrics_json TEXT NOT NULL,
    UNIQUE(scan_id)
);

CREATE INDEX IF NOT EXISTS idx_trend_snapshots_project ON trend_snapshots(project_path);
CREATE INDEX IF NOT EXISTS idx_trend_snapshots_time ON trend_snapshots(timestamp);

CREATE TABLE IF NOT EXISTS trend_anomalies (
    id TEXT PRIMARY KEY,
    project_path TEXT NOT NULL,
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    timestamp TEXT NOT NULL,
    metric TEXT NOT NULL,
    expected_value REAL NOT NULL,
    actual_value REAL NOT NULL,
    deviation_score REAL NOT NULL,
    description TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_trend_anomalies_project ON trend_anomalies(project_path);
CREATE INDEX IF NOT EXISTS idx_trend_anomalies_metric ON trend_anomalies(metric);

CREATE TABLE IF NOT EXISTS trend_milestones (
    id TEXT PRIMARY KEY,
    project_path TEXT NOT NULL,
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    timestamp TEXT NOT NULL,
    milestone_type TEXT NOT NULL,
    description TEXT NOT NULL,
    metrics_json TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_trend_milestones_project ON trend_milestones(project_path);
CREATE INDEX IF NOT EXISTS idx_trend_milestones_type ON trend_milestones(milestone_type);
