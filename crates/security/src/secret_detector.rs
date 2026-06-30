use crate::severity::Severity;
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// A compiled secret detection pattern.
pub struct SecretPattern {
    pub id: String,
    pub name: String,
    pub description: String,
    pub regex: Regex,
    pub confidence: u8,
    pub severity: Severity,
    pub redact: bool,
}

/// A detected secret finding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretFinding {
    pub pattern_id: String,
    pub pattern_name: String,
    pub file_path: String,
    pub line_number: u32,
    pub column_start: u32,
    pub column_end: u32,
    pub matched_text_redacted: String,
    pub confidence: u8,
    pub severity: Severity,
    pub context_line: String,
}

/// Default allowlist values that are safe to ignore.
static DEFAULT_ALLOWLIST: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    HashSet::from([
        "example.com",
        "example.org",
        "test.com",
        "localhost",
        "127.0.0.1",
        "AKIAIOSFODNN7EXAMPLE",
        "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY",
        "sk_test_",
        "dummy",
        "placeholder",
        "your-api-key-here",
        "INSERT-YOUR-KEY-HERE",
        "changeme",
        "password123",
        "xxxxxxxxxxxx",
        "000000000000",
        "your-secret-key",
        "your_secret_here",
    ])
});

pub struct SecretDetector {
    pub patterns: Vec<SecretPattern>,
    pub allowlist: Vec<String>,
    pub min_confidence: u8,
}

impl Default for SecretDetector {
    fn default() -> Self {
        Self {
            patterns: build_default_patterns(),
            allowlist: Vec::new(),
            min_confidence: 50,
        }
    }
}

impl SecretDetector {
    pub fn new(min_confidence: u8, allowlist: Vec<String>) -> Self {
        Self {
            patterns: build_default_patterns(),
            allowlist,
            min_confidence,
        }
    }

    /// Scan a file's content for secrets.
    pub fn scan_file(&self, file_path: &str, content: &str) -> Vec<SecretFinding> {
        let mut findings = Vec::new();
        let lines: Vec<&str> = content.lines().collect();

        for (line_idx, line) in lines.iter().enumerate() {
            let line_num = line_idx as u32 + 1;

            // Check for inline suppression comment
            if line.contains("fi-ignore-secret") || line.contains("nosec") {
                continue;
            }

            for pattern in &self.patterns {
                if pattern.confidence < self.min_confidence {
                    continue;
                }

                for mat in pattern.regex.find_iter(line) {
                    let matched = mat.as_str();

                    // Check allowlist
                    if self.is_allowlisted(matched) {
                        continue;
                    }

                    let redacted = redact_secret(matched);

                    findings.push(SecretFinding {
                        pattern_id: pattern.id.clone(),
                        pattern_name: pattern.name.clone(),
                        file_path: file_path.to_string(),
                        line_number: line_num,
                        column_start: mat.start() as u32,
                        column_end: mat.end() as u32,
                        matched_text_redacted: redacted,
                        confidence: pattern.confidence,
                        severity: pattern.severity.clone(),
                        context_line: truncate_line(line, 150),
                    });
                }
            }
        }

        findings
    }

    /// Check if a value is in the allowlist.
    fn is_allowlisted(&self, value: &str) -> bool {
        let val_lower = value.to_lowercase();
        for entry in DEFAULT_ALLOWLIST.iter() {
            if val_lower.contains(&entry.to_lowercase()) {
                return true;
            }
        }
        for entry in &self.allowlist {
            if val_lower.contains(&entry.to_lowercase()) {
                return true;
            }
        }
        false
    }

    pub fn default_patterns() -> Vec<SecretPattern> {
        build_default_patterns()
    }
}

/// Redact a secret: show first 4 + last 4 characters, mask the rest.
pub fn redact_secret(value: &str) -> String {
    let len = value.len();
    if len <= 8 {
        return "*".repeat(len);
    }
    let prefix = &value[..4];
    let suffix = &value[len - 4..];
    let masked_len = len - 8;
    format!("{}{}...{}", prefix, "*".repeat(masked_len.min(8)), suffix)
}

/// Truncate a line to a maximum length.
fn truncate_line(line: &str, max_len: usize) -> String {
    if line.len() > max_len {
        format!("{}...", &line[..max_len])
    } else {
        line.to_string()
    }
}

/// Shannon entropy of a string.
pub fn shannon_entropy(s: &str) -> f64 {
    if s.is_empty() {
        return 0.0;
    }
    let mut freq = std::collections::HashMap::new();
    for c in s.chars() {
        *freq.entry(c).or_insert(0u32) += 1;
    }
    let len = s.len() as f64;
    freq.values().fold(0.0, |acc, &count| {
        let p = count as f64 / len;
        acc - p * p.log2()
    })
}

fn build_default_patterns() -> Vec<SecretPattern> {
    let raw: &[(&str, &str, &str, &str, u8, Severity)] = &[
        (
            "aws_access_key",
            "AWS Access Key ID",
            "Amazon Web Services Access Key ID",
            r"AKIA[0-9A-Z]{16}",
            95, Severity::Critical,
        ),
        (
            "aws_secret_key",
            "AWS Secret Access Key",
            "Amazon Web Services Secret Access Key (high-entropy near AWS key)",
            r#"(?i)(aws[_\-\.]?(secret|access)[_\-\.]?key|AWS_SECRET)\s*[:=]\s*["']?([A-Za-z0-9/+=]{40})["']?"#,
            90, Severity::Critical,
        ),
        (
            "github_token",
            "GitHub Token",
            "GitHub personal access token or OAuth token",
            r"gh[pousr]_[A-Za-z0-9]{36,}",
            95, Severity::Critical,
        ),
        (
            "github_classic_token",
            "GitHub Classic Token",
            "GitHub classic personal access token",
            r"ghp_[A-Za-z0-9]{36}",
            95, Severity::Critical,
        ),
        (
            "google_api_key",
            "Google API Key",
            "Google Cloud API Key",
            r"AIza[0-9A-Za-z\-_]{35}",
            90, Severity::High,
        ),
        (
            "google_oauth",
            "Google OAuth Client Secret",
            "Google OAuth 2.0 client secret",
            r#"(?i)google[_\-\.]?(client[_\-\.]?secret|oauth[_\-\.]?secret)\s*[:=]\s*["']?([A-Za-z0-9\-_]{24,})["']?"#,
            85, Severity::High,
        ),
        (
            "stripe_live_key",
            "Stripe Live Secret Key",
            "Stripe live mode secret key",
            r"sk_live_[0-9a-zA-Z]{24,}",
            95, Severity::Critical,
        ),
        (
            "stripe_test_key",
            "Stripe Test Secret Key",
            "Stripe test mode secret key",
            r"sk_test_[0-9a-zA-Z]{24,}",
            80, Severity::Medium,
        ),
        (
            "stripe_publishable",
            "Stripe Publishable Key",
            "Stripe publishable key (less sensitive)",
            r"pk_live_[0-9a-zA-Z]{24,}",
            70, Severity::Medium,
        ),
        (
            "private_key_block",
            "Private Key Block",
            "PEM-encoded private key",
            r"-----BEGIN (RSA|EC|DSA|OPENSSH|PGP|ENCRYPTED) PRIVATE KEY",
            99, Severity::Critical,
        ),
        (
            "jwt_token",
            "JWT Token",
            "JSON Web Token",
            r"eyJ[A-Za-z0-9_-]+\.eyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+",
            85, Severity::High,
        ),
        (
            "db_connection",
            "Database Connection String",
            "Database URL with credentials",
            r"(postgres|mysql|mongodb|redis|mssql)://[^:\s]+:[^@\s]+@[^\s/]+",
            90, Severity::Critical,
        ),
        (
            "slack_token",
            "Slack Token",
            "Slack bot or user token",
            r"xox[baprs]-[0-9A-Za-z-]{10,}",
            90, Severity::High,
        ),
        (
            "slack_webhook",
            "Slack Webhook URL",
            "Slack incoming webhook URL",
            r"https://hooks\.slack\.com/services/T[A-Z0-9]+/B[A-Z0-9]+/[A-Za-z0-9]+",
            95, Severity::High,
        ),
        (
            "twilio_sid",
            "Twilio Account SID",
            "Twilio Account SID",
            r"AC[0-9a-fA-F]{32}",
            85, Severity::High,
        ),
        (
            "twilio_auth",
            "Twilio Auth Token",
            "Twilio authentication token",
            r#"(?i)twilio[_\-\.]?auth[_\-\.]?token\s*[:=]\s*["']?([0-9a-fA-F]{32})["']?"#,
            85, Severity::High,
        ),
        (
            "sendgrid_key",
            "SendGrid API Key",
            "SendGrid API key",
            r"SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43}",
            95, Severity::High,
        ),
        (
            "generic_api_key",
            "Generic API Key Assignment",
            "Generic API key or secret assignment pattern",
            r#"(?i)(api[_\-\.]?key|apikey|api[_\-\.]?secret)\s*[:=]\s*['"][A-Za-z0-9_\-./+]{16,}['"]"#,
            60, Severity::Medium,
        ),
        (
            "generic_secret",
            "Generic Secret Assignment",
            "Generic secret, password, or token assignment",
            r#"(?i)(secret|password|passwd|token|auth[_\-\.]?key)\s*[:=]\s*['"][^'"]{8,64}['"]"#,
            55, Severity::Medium,
        ),
        (
            "bearer_token",
            "Bearer Token",
            "HTTP Authorization Bearer token",
            r"(?i)bearer\s+[A-Za-z0-9\-._~+/]+=*",
            70, Severity::High,
        ),
        (
            "basic_auth_url",
            "Basic Auth URL",
            "URL with embedded username and password",
            r"https?://[A-Za-z0-9_]+:[A-Za-z0-9_!@#$%^&*]+@[A-Za-z0-9._-]+",
            75, Severity::High,
        ),
        (
            "private_key_assignment",
            "Private Key Variable Assignment",
            "Variable assigned what looks like a private key",
            r#"(?i)(private[_\-\.]?key|rsa[_\-\.]?key|secret[_\-\.]?key)\s*[:=]\s*['"](MII|LS0)[A-Za-z0-9+/=]{32,}"#,
            85, Severity::Critical,
        ),
        (
            "npm_token",
            "NPM Access Token",
            "NPM registry access token",
            r"npm_[A-Za-z0-9]{36}",
            90, Severity::High,
        ),
        (
            "docker_hub_token",
            "Docker Hub Token",
            "Docker Hub personal access token",
            r"dckr_pat_[A-Za-z0-9_-]{27}",
            90, Severity::High,
        ),
        (
            "heroku_api_key",
            "Heroku API Key",
            "Heroku Platform API key",
            r#"(?i)heroku[_\-\.]?api[_\-\.]?key\s*[:=]\s*["']?[0-9a-fA-F-]{36}["']?"#,
            85, Severity::High,
        ),
    ];

    raw.iter()
        .filter_map(|(id, name, desc, pattern, confidence, severity)| {
            Regex::new(pattern).ok().map(|regex| SecretPattern {
                id: id.to_string(),
                name: name.to_string(),
                description: desc.to_string(),
                regex,
                confidence: *confidence,
                severity: severity.clone(),
                redact: true,
            })
        })
        .collect()
}
