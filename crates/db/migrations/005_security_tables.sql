-- 005_security_tables.sql
-- Security findings from secret detection and vulnerability scanning

CREATE TABLE IF NOT EXISTS security_findings (
    id TEXT PRIMARY KEY,
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    file_path TEXT NOT NULL,
    finding_type TEXT NOT NULL,
    pattern_id TEXT NOT NULL,
    pattern_name TEXT NOT NULL,
    severity TEXT NOT NULL,
    confidence INTEGER NOT NULL DEFAULT 50,
    line_number INTEGER,
    column_start INTEGER,
    column_end INTEGER,
    matched_text_redacted TEXT,
    context_line TEXT,
    description TEXT,
    recommendation TEXT,
    cwe_id TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_security_findings_scan ON security_findings(scan_id);
CREATE INDEX IF NOT EXISTS idx_security_findings_severity ON security_findings(severity);
CREATE INDEX IF NOT EXISTS idx_security_findings_file ON security_findings(file_path);
CREATE INDEX IF NOT EXISTS idx_security_findings_type ON security_findings(finding_type);

CREATE TABLE IF NOT EXISTS security_reports (
    scan_id TEXT PRIMARY KEY REFERENCES scans(id) ON DELETE CASCADE,
    total_findings INTEGER NOT NULL DEFAULT 0,
    critical_count INTEGER NOT NULL DEFAULT 0,
    high_count INTEGER NOT NULL DEFAULT 0,
    medium_count INTEGER NOT NULL DEFAULT 0,
    low_count INTEGER NOT NULL DEFAULT 0,
    files_with_findings INTEGER NOT NULL DEFAULT 0,
    total_files_scanned INTEGER NOT NULL DEFAULT 0,
    security_score INTEGER NOT NULL DEFAULT 100,
    report_json TEXT NOT NULL,
    generated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
