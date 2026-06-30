pub mod severity;
pub mod secret_detector;
pub mod vulnerability_scanner;
pub mod report;

pub use severity::Severity;
pub use secret_detector::{SecretDetector, SecretFinding, SecretPattern};
pub use vulnerability_scanner::{VulnerabilityScanner, VulnerabilityFinding, VulnerabilityRule};
pub use report::{SecurityReport, SecuritySummary, FileSecuritySummary};

use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub detect_secrets: bool,
    pub detect_vulnerabilities: bool,
    pub min_secret_confidence: u8,
    pub allowlist: Vec<String>,
    pub exclude_paths: Vec<String>,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            detect_secrets: true,
            detect_vulnerabilities: true,
            min_secret_confidence: 50,
            allowlist: Vec::new(),
            exclude_paths: vec![
                "**/test/**".into(),
                "**/tests/**".into(),
                "**/*.test.*".into(),
                "**/*.spec.*".into(),
                "**/node_modules/**".into(),
                "**/target/**".into(),
                "**/.git/**".into(),
            ],
        }
    }
}

pub struct SecurityAnalyzer {
    secret_detector: SecretDetector,
    vuln_scanner: VulnerabilityScanner,
    config: SecurityConfig,
}

impl SecurityAnalyzer {
    pub fn new(config: SecurityConfig) -> Self {
        let secret_detector = SecretDetector::new(
            config.min_secret_confidence,
            config.allowlist.clone(),
        );
        let vuln_scanner = VulnerabilityScanner::new();

        Self {
            secret_detector,
            vuln_scanner,
            config,
        }
    }

    /// Analyze a single file for security issues.
    pub fn analyze_file(
        &self,
        file_path: &str,
        content: &str,
        language: Option<&str>,
    ) -> FileSecurityResult {
        let mut secret_findings = Vec::new();
        let mut vuln_findings = Vec::new();

        if self.config.detect_secrets {
            secret_findings = self.secret_detector.scan_file(file_path, content);
        }

        if self.config.detect_vulnerabilities {
            vuln_findings = self.vuln_scanner.scan_file(file_path, content, language);
        }

        FileSecurityResult {
            file_path: file_path.to_string(),
            secret_findings,
            vulnerability_findings: vuln_findings,
        }
    }

    /// Analyze multiple files (from scan results) and produce a SecurityReport.
    pub async fn analyze_scan(
        &self,
        files: &[FileRecord],
        scan_id: Uuid,
    ) -> SecurityReport {
        let total_files = files.len() as u32;
        let mut all_secrets = Vec::new();
        let mut all_vulns = Vec::new();

        for file in files {
            // Skip folders, images, data files
            if file.file_type.as_deref() == Some("folder")
                || file.file_type.as_deref() == Some("image")
                || file.file_type.as_deref() == Some("data")
            {
                continue;
            }

            // Try to read file content
            let content = match std::fs::read_to_string(&file.path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            let result = self.analyze_file(
                &file.path,
                &content,
                file.language.as_deref(),
            );

            all_secrets.extend(result.secret_findings);
            all_vulns.extend(result.vulnerability_findings);
        }

        SecurityReport::build(scan_id, all_secrets, all_vulns, total_files)
    }
}

/// Result of analyzing a single file.
pub struct FileSecurityResult {
    pub file_path: String,
    pub secret_findings: Vec<SecretFinding>,
    pub vulnerability_findings: Vec<VulnerabilityFinding>,
}

/// A simplified file record type for use within this crate.
/// In the real app, use fi_db::FileRecord.
#[derive(Debug, Clone)]
pub struct FileRecord {
    pub path: String,
    pub file_type: Option<String>,
    pub language: Option<String>,
    pub size: u64,
}
