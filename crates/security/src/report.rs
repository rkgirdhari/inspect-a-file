use crate::secret_detector::SecretFinding;
use crate::severity::Severity;
use crate::vulnerability_scanner::VulnerabilityFinding;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityReport {
    pub scan_id: Uuid,
    pub generated_at: DateTime<Utc>,
    pub summary: SecuritySummary,
    pub secret_findings: Vec<SecretFinding>,
    pub vulnerability_findings: Vec<VulnerabilityFinding>,
    pub file_summaries: Vec<FileSecuritySummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SecuritySummary {
    pub total_findings: u32,
    pub critical_count: u32,
    pub high_count: u32,
    pub medium_count: u32,
    pub low_count: u32,
    pub files_with_findings: u32,
    pub total_files_scanned: u32,
    pub security_score: u8,
    pub top_findings: Vec<FindingSummary>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingSummary {
    pub pattern_name: String,
    pub severity: Severity,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileSecuritySummary {
    pub file_path: String,
    pub finding_count: u32,
    pub critical_count: u32,
    pub high_count: u32,
    pub secret_count: u32,
    pub vulnerability_count: u32,
}

impl SecurityReport {
    pub fn build(
        scan_id: Uuid,
        secret_findings: Vec<SecretFinding>,
        vulnerability_findings: Vec<VulnerabilityFinding>,
        total_files: u32,
    ) -> Self {
        let mut critical = 0u32;
        let mut high = 0u32;
        let mut medium = 0u32;
        let mut low = 0u32;
        let mut files_with_findings = std::collections::HashSet::new();

        // Count severities for secrets
        for f in &secret_findings {
            files_with_findings.insert(f.file_path.clone());
            match f.severity {
                Severity::Critical => critical += 1,
                Severity::High => high += 1,
                Severity::Medium => medium += 1,
                Severity::Low => low += 1,
            }
        }

        // Count severities for vulnerabilities
        for f in &vulnerability_findings {
            files_with_findings.insert(f.file_path.clone());
            match f.severity {
                Severity::Critical => critical += 1,
                Severity::High => high += 1,
                Severity::Medium => medium += 1,
                Severity::Low => low += 1,
            }
        }

        let total_findings = critical + high + medium + low;
        let files_count = files_with_findings.len() as u32;

        // Security score calculation
        let penalty = critical * 15 + high * 8 + medium * 3 + low * 1;
        let normalized_penalty = if total_files > 0 {
            (penalty * 10) / total_files.max(1)
        } else {
            penalty
        };
        let security_score = (100u32).saturating_sub(normalized_penalty).min(100) as u8;

        // Build file summaries
        let mut file_map: std::collections::HashMap<String, FileSecuritySummary> =
            std::collections::HashMap::new();

        for f in &secret_findings {
            let entry = file_map
                .entry(f.file_path.clone())
                .or_insert_with(|| FileSecuritySummary {
                    file_path: f.file_path.clone(),
                    finding_count: 0,
                    critical_count: 0,
                    high_count: 0,
                    secret_count: 0,
                    vulnerability_count: 0,
                });
            entry.finding_count += 1;
            entry.secret_count += 1;
            if matches!(f.severity, Severity::Critical) {
                entry.critical_count += 1;
            } else if matches!(f.severity, Severity::High) {
                entry.high_count += 1;
            }
        }

        for f in &vulnerability_findings {
            let entry = file_map
                .entry(f.file_path.clone())
                .or_insert_with(|| FileSecuritySummary {
                    file_path: f.file_path.clone(),
                    finding_count: 0,
                    critical_count: 0,
                    high_count: 0,
                    secret_count: 0,
                    vulnerability_count: 0,
                });
            entry.finding_count += 1;
            entry.vulnerability_count += 1;
            if matches!(f.severity, Severity::Critical) {
                entry.critical_count += 1;
            } else if matches!(f.severity, Severity::High) {
                entry.high_count += 1;
            }
        }

        let mut file_summaries: Vec<FileSecuritySummary> = file_map.into_values().collect();
        file_summaries.sort_by(|a, b| b.finding_count.cmp(&a.finding_count));

        // Build top findings aggregation
        let mut pattern_counts: std::collections::HashMap<(String, Severity), u32> =
            std::collections::HashMap::new();
        for f in &secret_findings {
            *pattern_counts
                .entry((f.pattern_name.clone(), f.severity.clone()))
                .or_insert(0) += 1;
        }
        for f in &vulnerability_findings {
            *pattern_counts
                .entry((f.rule_name.clone(), f.severity.clone()))
                .or_insert(0) += 1;
        }
        let mut top_findings: Vec<FindingSummary> = pattern_counts
            .into_iter()
            .map(|((name, sev), count)| FindingSummary {
                pattern_name: name,
                severity: sev,
                count,
            })
            .collect();
        top_findings.sort_by(|a, b| b.count.cmp(&a.count));
        top_findings.truncate(10);

        SecurityReport {
            scan_id,
            generated_at: Utc::now(),
            summary: SecuritySummary {
                total_findings,
                critical_count: critical,
                high_count: high,
                medium_count: medium,
                low_count: low,
                files_with_findings: files_count,
                total_files_scanned: total_files,
                security_score,
                top_findings,
            },
            secret_findings,
            vulnerability_findings,
            file_summaries,
        }
    }
}
