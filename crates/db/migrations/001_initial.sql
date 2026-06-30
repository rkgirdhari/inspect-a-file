-- Scans table with status tracking
CREATE TABLE IF NOT EXISTS scans (
    id TEXT PRIMARY KEY,
    started_at TEXT NOT NULL,
    completed_at TEXT,
    root_path TEXT NOT NULL,
    selection_x REAL NOT NULL,
    selection_y REAL NOT NULL,
    selection_w REAL NOT NULL,
    selection_h REAL NOT NULL,
    deep INTEGER NOT NULL DEFAULT 0,
    total_files INTEGER NOT NULL DEFAULT 0,
    total_folders INTEGER NOT NULL DEFAULT 0,
    total_size INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'pending',
    error_message TEXT
);

-- Files table with detailed analysis metadata
CREATE TABLE IF NOT EXISTS files (
    id TEXT PRIMARY KEY,
    scan_id TEXT NOT NULL REFERENCES scans(id) ON DELETE CASCADE,
    path TEXT NOT NULL,
    file_name TEXT NOT NULL,
    extension TEXT,
    file_type TEXT NOT NULL,
    size INTEGER NOT NULL,
    modified_at TEXT NOT NULL,
    created_at TEXT NOT NULL,
    content_hash TEXT,
    language TEXT,
    line_count INTEGER,
    word_count INTEGER,
    char_count INTEGER,
    todo_count INTEGER,
    error_count INTEGER,
    has_tests INTEGER,
    has_docs INTEGER,
    summary TEXT,
    keywords_json TEXT,
    dependencies_json TEXT,
    relevance_score INTEGER,
    relevance_reason TEXT,
    analyzed_at TEXT NOT NULL
);

-- Scan summaries table for aggregated metrics
CREATE TABLE IF NOT EXISTS scan_summaries (
    scan_id TEXT PRIMARY KEY REFERENCES scans(id) ON DELETE CASCADE,
    total_items INTEGER NOT NULL,
    total_files INTEGER NOT NULL,
    total_folders INTEGER NOT NULL,
    total_size INTEGER NOT NULL,
    max_depth INTEGER NOT NULL,
    files_by_type_json TEXT NOT NULL,
    languages_json TEXT NOT NULL,
    frameworks_json TEXT NOT NULL,
    top_keywords_json TEXT NOT NULL,
    synopsis TEXT NOT NULL,
    code_implementation INTEGER NOT NULL,
    test_coverage INTEGER NOT NULL,
    documentation INTEGER NOT NULL,
    configuration INTEGER NOT NULL,
    overall_maturity INTEGER NOT NULL,
    maturity_assessment TEXT NOT NULL,
    duration_ms INTEGER NOT NULL,
    created_at TEXT NOT NULL
);

-- Config key-value store
CREATE TABLE IF NOT EXISTS config (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_files_scan_id ON files(scan_id);
CREATE INDEX IF NOT EXISTS idx_files_path ON files(path);
CREATE INDEX IF NOT EXISTS idx_files_file_type ON files(file_type);
CREATE INDEX IF NOT EXISTS idx_scans_root_path ON scans(root_path);
CREATE INDEX IF NOT EXISTS idx_scans_started_at ON scans(started_at);
CREATE INDEX IF NOT EXISTS idx_scans_status ON scans(status);
