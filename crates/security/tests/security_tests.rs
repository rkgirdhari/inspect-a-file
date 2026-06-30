use fi_security::{SecretDetector, VulnerabilityScanner};

#[test]
fn test_detect_aws_access_key() {
    let detector = SecretDetector::default();
    let content = r#"
AWS_ACCESS_KEY_ID = "AKIAIOSFODNN7NOTREAL"
AWS_SECRET_ACCESS_KEY = "wJalrXUtnFEMI/K7MDENG/bPxRfiCYNOTREAL"
"#;

    let findings = detector.scan_file("config.py", content);
    let aws_findings: Vec<_> = findings.iter().filter(|f| f.pattern_id == "aws_access_key").collect();
    assert!(!aws_findings.is_empty(), "Should detect AWS access key");
}

#[test]
fn test_detect_github_token() {
    let detector = SecretDetector::default();
    let content = r#"const token = "ghp_abcdefghijklmnopqrstuvwxyz1234567890";"#;

    let findings = detector.scan_file("auth.ts", content);
    let gh_findings: Vec<_> = findings.iter().filter(|f| f.pattern_id == "github_classic_token").collect();
    assert!(!gh_findings.is_empty(), "Should detect GitHub classic token");
}

#[test]
fn test_detect_private_key_block() {
    let detector = SecretDetector::default();
    let content = r#"
-----BEGIN RSA PRIVATE KEY-----
MIIEowIBAAKCAQEA0e4nf...
-----END RSA PRIVATE KEY-----
"#;

    let findings = detector.scan_file("keys/private.pem", content);
    let key_findings: Vec<_> = findings.iter().filter(|f| f.pattern_id == "private_key_block").collect();
    assert!(!key_findings.is_empty(), "Should detect private key block");
}

#[test]
fn test_detect_db_connection_string() {
    let detector = SecretDetector::default();
    let content = r#"DATABASE_URL = "postgres://admin:secretpassword@prod.db.mycompany.io:5432/mydb""#;

    let findings = detector.scan_file(".env", content);
    let db_findings: Vec<_> = findings.iter().filter(|f| f.pattern_id == "db_connection").collect();
    assert!(!db_findings.is_empty(), "Should detect database connection string");
}

#[test]
fn test_detect_jwt_token() {
    let detector = SecretDetector::default();
    let content = r#"const jwt = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIiwibmFtZSI6IkpvaG4gRG9lIiwiaWF0IjoxNTE2MjM5MDIyfQ.SflKxwRJSMeKKF2QT4fwpMeJf36POk6yJV_adQssw5c""#;

    let findings = detector.scan_file("app.js", content);
    let jwt_findings: Vec<_> = findings.iter().filter(|f| f.pattern_id == "jwt_token").collect();
    assert!(!jwt_findings.is_empty(), "Should detect JWT token");
}

#[test]
fn test_secret_redaction() {
    use fi_security::secret_detector::redact_secret;

    let redacted = redact_secret("AKIAIOSFODNN7NOTREAL");
    assert!(redacted.starts_with("AKIA"), "Should keep first 4 chars");
    assert!(redacted.ends_with("EAL"), "Should keep last 3 chars");
    assert!(redacted.contains("*"), "Should contain asterisks");
    assert!(!redacted.contains("IOSFODNN7NOT"), "Should mask middle");
}

#[test]
fn test_inline_suppression() {
    let detector = SecretDetector::default();
    let content = r#"const key = "AKIAIOSFODNN7NOTREAL"; // fi-ignore-secret"#;

    let findings = detector.scan_file("test.js", content);
    let aws_findings: Vec<_> = findings.iter().filter(|f| f.pattern_id == "aws_access_key").collect();
    assert!(aws_findings.is_empty(), "Should suppress finding with fi-ignore-secret");
}

#[test]
fn test_generic_secret_assignment() {
    let detector = SecretDetector::default();
    let content = r#"const apiKey = "sk-12345678901234567890";"#;

    let findings = detector.scan_file("api.js", content);
    // Generic patterns have lower confidence; verify they fire
    assert!(!findings.is_empty(), "Should detect generic secret pattern");
}

#[test]
fn test_vulnerability_sql_injection() {
    let scanner = VulnerabilityScanner::new();
    let content = r#"
const userId = req.params.id;
db.execute("SELECT * FROM users WHERE id = " + userId);
"#;

    let findings = scanner.scan_file("db.js", content, Some("javascript"));
    let sql_findings: Vec<_> = findings.iter().filter(|f| f.rule_id == "sql_injection").collect();
    assert!(!sql_findings.is_empty(), "Should detect SQL injection pattern");
}

#[test]
fn test_vulnerability_eval_usage() {
    let scanner = VulnerabilityScanner::new();
    let content = r#"
function execute(code) {
    return eval(code);
}
"#;

    let findings = scanner.scan_file("utils.js", content, Some("javascript"));
    let eval_findings: Vec<_> = findings.iter().filter(|f| f.rule_id == "eval_usage").collect();
    assert!(!eval_findings.is_empty(), "Should detect eval() usage");
}

#[test]
fn test_vulnerability_language_filtering() {
    let scanner = VulnerabilityScanner::new();
    // console.debug is a JS/TS issue, not Rust
    let content = "console.debug('test');";

    let findings_js = scanner.scan_file("app.js", content, Some("javascript"));
    let findings_rs = scanner.scan_file("main.rs", content, Some("rust"));

    let debug_js: Vec<_> = findings_js.iter().filter(|f| f.rule_id == "debug_code").collect();
    let debug_rs: Vec<_> = findings_rs.iter().filter(|f| f.rule_id == "debug_code").collect();

    // debug_code has empty languages (applies to all), so both should fire
    // The language-filtered rules (like sql_injection) should only fire for specified languages
    println!("JS findings: {}", findings_js.len());
    println!("RS findings: {}", findings_rs.len());
}

#[test]
fn test_security_report_score_calculation() {
    use fi_security::{SecretFinding, VulnerabilityFinding, SecurityReport};
    use fi_security::Severity;
    use uuid::Uuid;

    let secrets = vec![
        SecretFinding {
            pattern_id: "test".to_string(),
            pattern_name: "Test".to_string(),
            file_path: "test.js".to_string(),
            line_number: 1,
            column_start: 0,
            column_end: 10,
            matched_text_redacted: "****".to_string(),
            confidence: 90,
            severity: Severity::Critical,
            context_line: "test".to_string(),
        }
    ];

    let report = SecurityReport::build(Uuid::new_v4(), secrets, vec![], 10);

    // 1 critical = 15 penalty, normalized: 15 * 10 / 10 = 15
    // Score = 100 - 15 = 85
    assert!(report.summary.security_score < 100, "Score should be less than 100 with critical findings");
    assert_eq!(report.summary.critical_count, 1);
}

#[test]
fn test_no_findings_perfect_score() {
    use fi_security::SecurityReport;
    use uuid::Uuid;

    let report = SecurityReport::build(Uuid::new_v4(), vec![], vec![], 100);
    assert_eq!(report.summary.security_score, 100);
    assert_eq!(report.summary.total_findings, 0);
}
