use crate::schema::{FileRow, ScanRow, ScanSummaryRow, ScanRecord, FileRecord, ScanSummaryRecord};
use crate::migrations;
use chrono::Utc;
use fi_core::AggregatedReport;
use fi_core::FileAnalysisResult;
use fi_core::FileType;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool};
use std::str::FromStr;
use uuid::Uuid;

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Open or create the database at the given path.
    pub async fn open(path: &str) -> anyhow::Result<Self> {
        tracing::info!("Opening database at: {}", path);

        // Ensure parent directory exists
        if let Some(parent) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(parent)?;
        }

        let options = SqliteConnectOptions::from_str(&format!("sqlite:{}", path))?
            .create_if_missing(true)
            .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
            .busy_timeout(std::time::Duration::from_secs(5));

        let pool = SqlitePool::connect_with(options).await?;
        migrations::run_migrations(&pool).await?;

        Ok(Self { pool })
    }

    /// Create an in-memory database (for testing).
    pub async fn in_memory() -> anyhow::Result<Self> {
        let pool = SqlitePool::connect("sqlite::memory:").await?;
        migrations::run_migrations(&pool).await?;
        Ok(Self { pool })
    }

    // ─── Scan Operations ───────────────────────────────────────────

    pub async fn create_scan(
        &self,
        root_path: &str,
        selection: (f64, f64, f64, f64),
        deep: bool,
    ) -> anyhow::Result<Uuid> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"INSERT INTO scans (id, started_at, root_path, selection_x, selection_y, selection_w, selection_h, deep, status)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'running')"#,
        )
        .bind(id.to_string())
        .bind(now.to_rfc3339())
        .bind(root_path)
        .bind(selection.0)
        .bind(selection.1)
        .bind(selection.2)
        .bind(selection.3)
        .bind(deep as i32)
        .execute(&self.pool)
        .await?;

        tracing::info!("Created scan {} for path: {}", id, root_path);
        Ok(id)
    }

    pub async fn complete_scan(
        &self,
        scan_id: Uuid,
        total_files: usize,
        total_folders: usize,
        total_size: u64,
    ) -> anyhow::Result<()> {
        let now = Utc::now();
        sqlx::query(
            r#"UPDATE scans SET completed_at = ?, total_files = ?, total_folders = ?, total_size = ?, status = 'completed'
               WHERE id = ?"#,
        )
        .bind(now.to_rfc3339())
        .bind(total_files as i64)
        .bind(total_folders as i64)
        .bind(total_size as i64)
        .bind(scan_id.to_string())
        .execute(&self.pool)
        .await?;

        tracing::info!("Completed scan {}", scan_id);
        Ok(())
    }

    pub async fn fail_scan(&self, scan_id: Uuid, error: &str) -> anyhow::Result<()> {
        let now = Utc::now();
        sqlx::query(
            r#"UPDATE scans SET completed_at = ?, status = 'failed', error_message = ?
               WHERE id = ?"#,
        )
        .bind(now.to_rfc3339())
        .bind(error)
        .bind(scan_id.to_string())
        .execute(&self.pool)
        .await?;

        tracing::error!("Scan {} failed: {}", scan_id, error);
        Ok(())
    }

    pub async fn get_scan(&self, scan_id: Uuid) -> anyhow::Result<Option<ScanRecord>> {
        let record = sqlx::query_as::<_, ScanRow>(
            "SELECT * FROM scans WHERE id = ?",
        )
        .bind(scan_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(ScanRecord::from))
    }

    pub async fn list_scans(&self, limit: i64) -> anyhow::Result<Vec<ScanRecord>> {
        let records = sqlx::query_as::<_, ScanRow>(
            "SELECT * FROM scans ORDER BY started_at DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;

        Ok(records.into_iter().map(ScanRecord::from).collect())
    }

    pub async fn delete_scan(&self, scan_id: Uuid) -> anyhow::Result<()> {
        sqlx::query("DELETE FROM scan_summaries WHERE scan_id = ?")
            .bind(scan_id.to_string())
            .execute(&self.pool)
            .await?;
        
        sqlx::query("DELETE FROM files WHERE scan_id = ?")
            .bind(scan_id.to_string())
            .execute(&self.pool)
            .await?;
        
        sqlx::query("DELETE FROM scans WHERE id = ?")
            .bind(scan_id.to_string())
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    // ─── File Operations ───────────────────────────────────────────

    pub async fn insert_file(&self, file: &FileAnalysisResult, scan_id: Uuid) -> anyhow::Result<()> {
        let id = Uuid::new_v4();
        let now = Utc::now();
        let file_type_str = match file.file_type {
            FileType::Code => "code",
            FileType::Document => "document",
            FileType::Config => "config",
            FileType::Image => "image",
            FileType::Data => "data",
            FileType::Folder => "folder",
            FileType::Unknown => "unknown",
        };

        let file_name = std::path::Path::new(&file.path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        let extension = std::path::Path::new(&file.path)
            .extension()
            .map(|e| e.to_string_lossy().into_owned());

        // Get filesystem metadata for created_at and modified_at
        let (created, modified) = match std::fs::metadata(&file.path) {
            Ok(meta) => {
                let mod_time = meta.modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| {
                        chrono::DateTime::from_timestamp(d.as_secs() as i64, 0)
                            .unwrap_or_else(Utc::now)
                    })
                    .unwrap_or_else(Utc::now);
                let created_time = meta.created()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| {
                        chrono::DateTime::from_timestamp(d.as_secs() as i64, 0)
                            .unwrap_or_else(Utc::now)
                    })
                    .unwrap_or_else(Utc::now);
                (created_time, mod_time)
            }
            Err(_) => (now, now),
        };

        sqlx::query(
            r#"INSERT INTO files (
                id, scan_id, path, file_name, extension, file_type, size,
                modified_at, created_at, content_hash, language,
                line_count, word_count, char_count, todo_count, error_count,
                has_tests, has_docs, summary, keywords_json, dependencies_json,
                relevance_score, relevance_reason, analyzed_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(id.to_string())
        .bind(scan_id.to_string())
        .bind(&file.path)
        .bind(&file_name)
        .bind(&extension)
        .bind(file_type_str)
        .bind(file.size as i64)
        .bind(modified.to_rfc3339())
        .bind(created.to_rfc3339())
        .bind(&file.content_hash)
        .bind(&file.language)
        .bind(file.line_count.map(|v| v as i64))
        .bind(file.word_count.map(|v| v as i64))
        .bind(file.word_count.map(|v| v as i64))
        .bind(file.line_count.map(|v| v as i64))
        .bind(file.todo_count.map(|v| v as i64))
        .bind(file.error_count.map(|v| v as i64))
        .bind(file.has_tests)
        .bind(file.has_documentation)
        .bind(&file.summary)
        .bind(serde_json::to_string(&file.keywords)?)
        .bind(serde_json::to_string(&file.dependencies)?)
        .bind(file.relevance_score.map(|v| v as i64))
        .bind(&file.relevance_reason)
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn insert_files_batch(
        &self,
        files: &[FileAnalysisResult],
        scan_id: Uuid,
    ) -> anyhow::Result<()> {
        let mut tx = self.pool.begin().await?;
        
        for file in files {
            let id = Uuid::new_v4();
            let now = Utc::now();
            let file_type_str = match file.file_type {
                FileType::Code => "code",
                FileType::Document => "document",
                FileType::Config => "config",
                FileType::Image => "image",
                FileType::Data => "data",
                FileType::Folder => "folder",
                FileType::Unknown => "unknown",
            };

            let file_name = std::path::Path::new(&file.path)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();

            let extension = std::path::Path::new(&file.path)
                .extension()
                .map(|e| e.to_string_lossy().into_owned());

            let (created, modified) = match std::fs::metadata(&file.path) {
                Ok(meta) => {
                    let mod_time = meta.modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0).unwrap_or_else(Utc::now))
                        .unwrap_or_else(Utc::now);
                    let created_time = meta.created()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| chrono::DateTime::from_timestamp(d.as_secs() as i64, 0).unwrap_or_else(Utc::now))
                        .unwrap_or_else(Utc::now);
                    (created_time, mod_time)
                }
                Err(_) => (now, now),
            };

            sqlx::query(
                r#"INSERT INTO files (
                    id, scan_id, path, file_name, extension, file_type, size,
                    modified_at, created_at, content_hash, language,
                    line_count, word_count, char_count, todo_count, error_count,
                    has_tests, has_docs, summary, keywords_json, dependencies_json,
                    relevance_score, relevance_reason, analyzed_at
                ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
            )
            .bind(id.to_string())
            .bind(scan_id.to_string())
            .bind(&file.path)
            .bind(&file_name)
            .bind(&extension)
            .bind(file_type_str)
            .bind(file.size as i64)
            .bind(modified.to_rfc3339())
            .bind(created.to_rfc3339())
            .bind(&file.content_hash)
            .bind(&file.language)
            .bind(file.line_count.map(|v| v as i64))
            .bind(file.word_count.map(|v| v as i64))
            .bind(file.word_count.map(|v| v as i64))
            .bind(file.line_count.map(|v| v as i64))
            .bind(file.todo_count.map(|v| v as i64))
            .bind(file.error_count.map(|v| v as i64))
            .bind(file.has_tests)
            .bind(file.has_documentation)
            .bind(&file.summary)
            .bind(serde_json::to_string(&file.keywords)?)
            .bind(serde_json::to_string(&file.dependencies)?)
            .bind(file.relevance_score.map(|v| v as i64))
            .bind(&file.relevance_reason)
            .bind(now.to_rfc3339())
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn get_files_for_scan(&self, scan_id: Uuid) -> anyhow::Result<Vec<FileRecord>> {
        let records = sqlx::query_as::<_, FileRow>(
            "SELECT *, NULL as ai_summary FROM files WHERE scan_id = ? ORDER BY path",
        )
        .bind(scan_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        Ok(records.into_iter().map(FileRecord::from).collect())
    }

    pub async fn get_file_count(&self, scan_id: Uuid) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM files WHERE scan_id = ?")
            .bind(scan_id.to_string())
            .fetch_one(&self.pool)
            .await?;
        Ok(count.0)
    }

    // ─── Summary Operations ────────────────────────────────────────

    pub async fn save_summary(&self, report: &AggregatedReport, scan_id: Uuid, duration_ms: u64) -> anyhow::Result<()> {
        let now = Utc::now();

        let files_by_type: std::collections::HashMap<String, usize> = report.files_by_type.clone();
        let languages: Vec<String> = report.languages.clone();
        let frameworks: Vec<String> = report.frameworks.clone();
        let top_keywords: Vec<String> = report.top_keywords.clone();

        sqlx::query(
            r#"INSERT OR REPLACE INTO scan_summaries (
                scan_id, total_items, total_files, total_folders, total_size,
                max_depth, files_by_type_json, languages_json, frameworks_json,
                top_keywords_json, synopsis, code_implementation, test_coverage,
                documentation, configuration, overall_maturity, maturity_assessment,
                duration_ms, created_at
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        )
        .bind(scan_id.to_string())
        .bind(report.total_items as i64)
        .bind(report.files as i64)
        .bind(report.folders as i64)
        .bind(report.total_size as i64)
        .bind(report.max_depth as i64)
        .bind(serde_json::to_string(&files_by_type)?)
        .bind(serde_json::to_string(&languages)?)
        .bind(serde_json::to_string(&frameworks)?)
        .bind(serde_json::to_string(&top_keywords)?)
        .bind(&report.synopsis)
        .bind(report.completion.code_implementation as i64)
        .bind(report.completion.test_coverage as i64)
        .bind(report.completion.documentation as i64)
        .bind(report.completion.configuration as i64)
        .bind(report.completion.overall_maturity as i64)
        .bind(&report.completion.assessment)
        .bind(duration_ms as i64)
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn get_summary(&self, scan_id: Uuid) -> anyhow::Result<Option<ScanSummaryRecord>> {
        let record = sqlx::query_as::<_, ScanSummaryRow>(
            "SELECT * FROM scan_summaries WHERE scan_id = ?",
        )
        .bind(scan_id.to_string())
        .fetch_optional(&self.pool)
        .await?;

        Ok(record.map(ScanSummaryRecord::from))
    }

    // ─── Config Operations ─────────────────────────────────────────

    pub async fn get_config(&self, key: &str) -> anyhow::Result<Option<String>> {
        let record: Option<(String,)> = sqlx::query_as("SELECT value FROM config WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(record.map(|r| r.0))
    }

    pub async fn set_config(&self, key: &str, value: &str) -> anyhow::Result<()> {
        let now = Utc::now();
        sqlx::query(
            "INSERT OR REPLACE INTO config (key, value, updated_at) VALUES (?, ?, ?)"
        )
        .bind(key)
        .bind(value)
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ─── Statistics ────────────────────────────────────────────────

    pub async fn get_scan_count(&self) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM scans")
            .fetch_one(&self.pool)
            .await?;
        Ok(count.0)
    }

    pub async fn get_total_files_analyzed(&self) -> anyhow::Result<i64> {
        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM files")
            .fetch_one(&self.pool)
            .await?;
        Ok(count.0)
    }

    pub async fn cleanup_old_scans(&self, keep_count: i64) -> anyhow::Result<i64> {
        // Get IDs of scans to delete (everything beyond keep_count, oldest first)
        let old_scans: Vec<(String,)> = sqlx::query_as(
            "SELECT id FROM scans ORDER BY started_at DESC LIMIT -1 OFFSET ?",
        )
        .bind(keep_count)
        .fetch_all(&self.pool)
        .await?;

        let count = old_scans.len() as i64;

        for (scan_id,) in old_scans {
            sqlx::query("DELETE FROM scan_summaries WHERE scan_id = ?")
                .bind(&scan_id)
                .execute(&self.pool)
                .await?;
            sqlx::query("DELETE FROM files WHERE scan_id = ?")
                .bind(&scan_id)
                .execute(&self.pool)
                .await?;
            sqlx::query("DELETE FROM scans WHERE id = ?")
                .bind(&scan_id)
                .execute(&self.pool)
                .await?;
        }

        tracing::info!("Cleaned up {} old scans", count);
        Ok(count)
    }
}
