use crate::types::{RuleSeverity, RuleViolation, RuleResult};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleReport {
    pub scan_id: Uuid,
    pub generated_at: DateTime<Utc>,
    pub summary: RuleSummary,
    pub violations: Vec<RuleViolation>,
    pub rule_results: Vec<RuleAssessmentResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuleSummary {
    pub total_violations: u32,
    pub error_count: u32,
    pub warning_count: u32,
    pub info_count: u32,
    pub style_count: u32,
    pub rules_evaluated: u32,
    pub rules_passed: u32,
    pub rules_failed: u32,
    pub compliance_score: u8,
    pub files_with_violations: u32,
    pub top_violated_rules: Vec<RuleViolationCount>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleAssessmentResult {
    pub rule_id: String,
    pub rule_name: String,
    pub severity: RuleSeverity,
    pub violation_count: u32,
    pub files_affected: u32,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleViolationCount {
    pub rule_id: String,
    pub rule_name: String,
    pub count: u32,
}
