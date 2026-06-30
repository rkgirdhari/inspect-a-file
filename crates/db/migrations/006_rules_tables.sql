-- 006_rules_tables.sql
-- Custom rules engine violations and rule definitions

CREATE TABLE IF NOT EXISTS rule_violations (
    id TEXT PRIMARY KEY,
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    file_path TEXT NOT NULL,
    rule_id TEXT NOT NULL,
    rule_name TEXT NOT NULL,
    severity TEXT NOT NULL,
    line_number INTEGER,
    message TEXT NOT NULL,
    recommendation TEXT,
    matched_text TEXT,
    metric_value REAL,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_rule_violations_scan ON rule_violations(scan_id);
CREATE INDEX IF NOT EXISTS idx_rule_violations_rule ON rule_violations(rule_id);
CREATE INDEX IF NOT EXISTS idx_rule_violations_severity ON rule_violations(severity);
CREATE INDEX IF NOT EXISTS idx_rule_violations_file ON rule_violations(file_path);

CREATE TABLE IF NOT EXISTS rule_reports (
    scan_id TEXT PRIMARY KEY REFERENCES scans(id) ON DELETE CASCADE,
    total_violations INTEGER NOT NULL DEFAULT 0,
    error_count INTEGER NOT NULL DEFAULT 0,
    warning_count INTEGER NOT NULL DEFAULT 0,
    info_count INTEGER NOT NULL DEFAULT 0,
    style_count INTEGER NOT NULL DEFAULT 0,
    rules_evaluated INTEGER NOT NULL DEFAULT 0,
    rules_passed INTEGER NOT NULL DEFAULT 0,
    rules_failed INTEGER NOT NULL DEFAULT 0,
    compliance_score INTEGER NOT NULL DEFAULT 100,
    report_json TEXT NOT NULL,
    generated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS rule_definitions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    definition_yaml TEXT NOT NULL,
    is_builtin INTEGER NOT NULL DEFAULT 0,
    is_enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_rule_definitions_builtin ON rule_definitions(is_builtin);
CREATE INDEX IF NOT EXISTS idx_rule_definitions_enabled ON rule_definitions(is_enabled);
