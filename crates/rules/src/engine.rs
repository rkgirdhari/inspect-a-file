use crate::types::{
    MetricField, Rule, RuleCondition, RuleSeverity, RuleViolation,
};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use uuid::Uuid;
use chrono::Utc;
use crate::report::{RuleReport, RuleAssessmentResult, RuleSummary, RuleViolationCount};

pub struct RuleEngine {
    pub rules: Vec<Rule>,
    pattern_cache: HashMap<String, Regex>,
}

impl Default for RuleEngine {
    fn default() -> Self {
        Self::load_default_rules()
    }
}

impl RuleEngine {
    pub fn new() -> Self {
        Self {
            rules: Vec::new(),
            pattern_cache: HashMap::new(),
        }
    }

    /// Load all default built-in rules.
    pub fn load_default_rules() -> Self {
        let mut engine = Self::new();
        for rule in crate::defaults::default_rules() {
            engine.add_rule(rule);
        }
        engine
    }

    /// Parse rules from a YAML string.
    pub fn from_yaml(yaml: &str) -> anyhow::Result<Self> {
        #[derive(Deserialize)]
        struct RuleFile {
            rules: Vec<Rule>,
        }

        let file: RuleFile = serde_yaml::from_str(yaml)
            .map_err(|e| anyhow::anyhow!("YAML parse error: {}", e))?;

        let mut engine = Self::new();
        for rule in file.rules {
            engine.add_rule(rule);
        }
        Ok(engine)
    }

    pub fn add_rule(&mut self, rule: Rule) {
        // Cache pattern if it's a Pattern condition
        self.cache_pattern(&rule.condition);
        self.rules.push(rule);
    }

    fn cache_pattern(&mut self, condition: &RuleCondition) {
        match condition {
            RuleCondition::Pattern { pattern } => {
                if !self.pattern_cache.contains_key(pattern.as_str()) {
                    if let Ok(re) = Regex::new(pattern) {
                        self.pattern_cache.insert(pattern.clone(), re);
                    }
                }
            }
            RuleCondition::Any { conditions } | RuleCondition::All { conditions } => {
                for c in conditions {
                    self.cache_pattern(c);
                }
            }
            RuleCondition::Not { condition } => {
                self.cache_pattern(condition);
            }
            _ => {}
        }
    }

    pub fn enable_rule(&mut self, id: &str) {
        if let Some(rule) = self.rules.iter_mut().find(|r| r.id == id) {
            rule.enabled = true;
        }
    }

    pub fn disable_rule(&mut self, id: &str) {
        if let Some(rule) = self.rules.iter_mut().find(|r| r.id == id) {
            rule.enabled = false;
        }
    }

    /// Evaluate a single file against all active rules.
    pub fn evaluate_file(
        &self,
        file_path: &str,
        file_type: Option<&str>,
        language: Option<&str>,
        content: Option<&str>,
        metrics: &FileMetrics,
    ) -> Vec<RuleViolation> {
        let mut violations = Vec::new();

        for rule in &self.rules {
            if !rule.enabled {
                continue;
            }

            // Language filter
            if !rule.languages.is_empty() && !rule.languages.contains(&"*".to_string()) {
                if let Some(lang) = language {
                    let lang_lower = lang.to_lowercase();
                    let matches = rule.languages.iter().any(|l| l.to_lowercase() == lang_lower);
                    if !matches {
                        continue;
                    }
                } else {
                    continue;
                }
            }

            // Path exclusion
            if let Some(excl) = &rule.exclude {
                if excl.paths.iter().any(|p| glob_match(p, file_path)) {
                    continue;
                }
                if let Some(lang) = language {
                    if excl.languages.iter().any(|l| l.to_lowercase() == lang.to_lowercase()) {
                        continue;
                    }
                }
            }

            // Evaluate condition
            match self.evaluate_condition(&rule.condition, content, metrics, file_path) {
                ConditionResult::Matched { line, text, metric } => {
                    violations.push(RuleViolation {
                        rule_id: rule.id.clone(),
                        rule_name: rule.name.clone(),
                        severity: rule.severity.clone(),
                        file_path: file_path.to_string(),
                        line_number: line,
                        message: rule.message.clone(),
                        recommendation: rule.recommendation.clone(),
                        matched_text: text,
                        metric_value: metric,
                    });
                }
                ConditionResult::NoMatch => {}
            }
        }

        violations
    }

    /// Evaluate a condition against a file.
    fn evaluate_condition(
        &self,
        condition: &RuleCondition,
        content: Option<&str>,
        metrics: &FileMetrics,
        file_path: &str,
    ) -> ConditionResult {
        match condition {
            RuleCondition::Pattern { pattern } => {
                let content_str = match content {
                    Some(c) => c,
                    None => return ConditionResult::NoMatch,
                };
                if let Some(re) = self.pattern_cache.get(pattern.as_str()) {
                    for (line_idx, line) in content_str.lines().enumerate() {
                        if re.is_match(line) {
                            return ConditionResult::Matched {
                                line: Some(line_idx as u32 + 1),
                                text: Some(line.trim().chars().take(150).collect()),
                                metric: None,
                            };
                        }
                    }
                }
                ConditionResult::NoMatch
            }
            RuleCondition::Metric { field, op, value } => {
                let actual = match field {
                    MetricField::LineCount => metrics.line_count as f64,
                    MetricField::FunctionCount => metrics.function_count as f64,
                    MetricField::CyclomaticComplexity => metrics.cyclomatic_complexity as f64,
                    MetricField::MaxNestingDepth => metrics.max_nesting_depth as f64,
                    MetricField::FileSize => metrics.file_size as f64,
                    MetricField::ImportCount => metrics.import_count as f64,
                    MetricField::TodoCount => metrics.todo_count as f64,
                    MetricField::ErrorCount => metrics.error_count as f64,
                    MetricField::ClassCount => metrics.class_count as f64,
                    MetricField::MethodCount => metrics.method_count as f64,
                    MetricField::CodeLines => metrics.code_lines as f64,
                    MetricField::CommentLines => metrics.comment_lines as f64,
                };

                let triggered = match op.as_str() {
                    ">" => actual > *value,
                    ">=" => actual >= *value,
                    "<" => actual < *value,
                    "<=" => actual <= *value,
                    "!=" => (actual - value).abs() > f64::EPSILON,
                    _ => (actual - value).abs() <= f64::EPSILON, // "="
                };

                if triggered {
                    ConditionResult::Matched {
                        line: None,
                        text: None,
                        metric: Some(actual),
                    }
                } else {
                    ConditionResult::NoMatch
                }
            }
            RuleCondition::Any { conditions } => {
                for cond in conditions {
                    let result = self.evaluate_condition(cond, content, metrics, file_path);
                    if matches!(result, ConditionResult::Matched { .. }) {
                        return result;
                    }
                }
                ConditionResult::NoMatch
            }
            RuleCondition::All { conditions } => {
                let mut last_match = None;
                for cond in conditions {
                    match self.evaluate_condition(cond, content, metrics, file_path) {
                        ConditionResult::NoMatch => return ConditionResult::NoMatch,
                        r => last_match = Some(r),
                    }
                }
                last_match.unwrap_or(ConditionResult::NoMatch)
            }
            RuleCondition::Not { condition } => {
                match self.evaluate_condition(condition, content, metrics, file_path) {
                    ConditionResult::NoMatch => ConditionResult::Matched {
                        line: None,
                        text: None,
                        metric: None,
                    },
                    ConditionResult::Matched { .. } => ConditionResult::NoMatch,
                }
            }
        }
    }

    /// Evaluate all files in a scan. Files is a slice of (path, type, language, content, metrics).
    pub fn evaluate_scan(&self, scan_id: Uuid, files: &[ScanFile]) -> RuleReport {
        let mut all_violations = Vec::new();
        let mut rule_violation_map: HashMap<String, u32> = HashMap::new();
        let mut rule_files_map: HashMap<String, std::collections::HashSet<String>> = HashMap::new();

        for file in files {
            let violations = self.evaluate_file(
                &file.path,
                file.file_type.as_deref(),
                file.language.as_deref(),
                file.content.as_deref(),
                &file.metrics,
            );
            for v in &violations {
                *rule_violation_map.entry(v.rule_id.clone()).or_insert(0) += 1;
                rule_files_map
                    .entry(v.rule_id.clone())
                    .or_default()
                    .insert(v.file_path.clone());
            }
            all_violations.extend(violations);
        }

        let total_violations = all_violations.len() as u32;
        let error_count = all_violations.iter().filter(|v| v.severity == RuleSeverity::Error).count() as u32;
        let warning_count = all_violations.iter().filter(|v| v.severity == RuleSeverity::Warning).count() as u32;
        let info_count = all_violations.iter().filter(|v| v.severity == RuleSeverity::Info).count() as u32;
        let style_count = all_violations.iter().filter(|v| v.severity == RuleSeverity::Style).count() as u32;

        let rules_evaluated = self.rules.iter().filter(|r| r.enabled).count() as u32;
        let rules_failed = rule_violation_map.len() as u32;
        let rules_passed = rules_evaluated.saturating_sub(rules_failed);

        // Compliance score
        let penalty = error_count as f64 * 5.0
            + warning_count as f64 * 2.0
            + info_count as f64 * 0.5
            + style_count as f64 * 0.1;
        let compliance_score = ((100.0 - penalty).max(0.0) as u8).min(100);

        let files_with_violations: std::collections::HashSet<&str> = all_violations
            .iter()
            .map(|v| v.file_path.as_str())
            .collect();

        let mut top_violated: Vec<RuleViolationCount> = rule_violation_map
            .iter()
            .map(|(id, &count)| {
                let rule = self.rules.iter().find(|r| &r.id == id);
                RuleViolationCount {
                    rule_id: id.clone(),
                    rule_name: rule.map(|r| r.name.clone()).unwrap_or_default(),
                    count,
                }
            })
            .collect();
        top_violated.sort_by(|a, b| b.count.cmp(&a.count));
        top_violated.truncate(10);

        let rule_results: Vec<RuleAssessmentResult> = Vec::new();
        
        // TODO: In production, this would create RuleAssessmentResult items
        // based on actual rule violations found

        RuleReport {
            scan_id,
            generated_at: Utc::now(),
            summary: RuleSummary {
                total_violations,
                error_count,
                warning_count,
                info_count,
                style_count,
                rules_evaluated,
                rules_passed,
                rules_failed,
                compliance_score,
                files_with_violations: files_with_violations.len() as u32,
                top_violated_rules: top_violated,
            },
            violations: all_violations,
            rule_results,
        }
    }

    pub fn validate_rule(rule: &Rule) -> anyhow::Result<()> {
        if rule.id.is_empty() {
            return Err(anyhow::anyhow!("Rule id cannot be empty"));
        }
        if rule.name.is_empty() {
            return Err(anyhow::anyhow!("Rule name cannot be empty"));
        }
        if rule.message.is_empty() {
            return Err(anyhow::anyhow!("Rule message cannot be empty"));
        }
        // Validate pattern if applicable
        validate_condition(&rule.condition)?;
        Ok(())
    }
}

fn validate_condition(condition: &RuleCondition) -> anyhow::Result<()> {
    match condition {
        RuleCondition::Pattern { pattern } => {
            Regex::new(pattern)
                .map_err(|e| anyhow::anyhow!("Invalid regex pattern '{}': {}", pattern, e))?;
            Ok(())
        }
        RuleCondition::Any { conditions } | RuleCondition::All { conditions } => {
            for c in conditions {
                validate_condition(c)?;
            }
            Ok(())
        }
        RuleCondition::Not { condition } => validate_condition(condition),
        RuleCondition::Metric { .. } => Ok(()),
    }
}

fn glob_match(pattern: &str, path: &str) -> bool {
    let path_lower = path.to_lowercase().replace('\\', "/");
    let pattern_lower = pattern.to_lowercase().replace('\\', "/");

    if pattern_lower.contains("**") {
        let parts: Vec<&str> = pattern_lower.split("**").collect();
        if parts.len() == 2 {
            let prefix = parts[0].trim_end_matches('/');
            let suffix = parts[1].trim_start_matches('/');

            // Check prefix match
            let prefix_ok = prefix.is_empty() || path_lower.contains(prefix);

            // Check suffix match
            let suffix_ok = if suffix.is_empty() {
                true
            } else if suffix.contains('*') {
                // Suffix has wildcards (e.g., "*.test.*") — match against filename
                let filename = path_lower.rsplit('/').next().unwrap_or(&path_lower);
                glob_wildcard_match(suffix, filename)
            } else {
                // Literal suffix — **/something means path contains it as a component
                path_lower.contains(&format!("/{suffix}"))
                    || path_lower.starts_with(&format!("{suffix}/"))
                    || path_lower == suffix
            };

            return prefix_ok && suffix_ok;
        }
    }

    // Simple wildcard (e.g., *.ext)
    if pattern_lower.starts_with("*") {
        let stripped = pattern_lower.trim_start_matches('*');
        return path_lower.ends_with(stripped);
    }

    path_lower.contains(&pattern_lower)
}

/// Match a simple wildcard pattern (containing * for any chars) against a string.
fn glob_wildcard_match(pattern: &str, text: &str) -> bool {
    let parts: Vec<&str> = pattern.split('*').filter(|p| !p.is_empty()).collect();
    if parts.is_empty() {
        return true; // Pattern is all wildcards
    }
    let mut search_start = 0;
    for part in &parts {
        match text[search_start..].find(part) {
            Some(pos) => search_start += pos + part.len(),
            None => return false,
        }
    }
    // If pattern ends with *, we don't need to match the end of text
    pattern.ends_with('*') || search_start == text.len()
}

enum ConditionResult {
    Matched {
        line: Option<u32>,
        text: Option<String>,
        metric: Option<f64>,
    },
    NoMatch,
}

/// Metrics snapshot for a single file.
#[derive(Debug, Clone, Default)]
pub struct FileMetrics {
    pub line_count: u32,
    pub function_count: u32,
    pub cyclomatic_complexity: u32,
    pub max_nesting_depth: u32,
    pub file_size: u64,
    pub import_count: u32,
    pub todo_count: u32,
    pub error_count: u32,
    pub class_count: u32,
    pub method_count: u32,
    pub code_lines: u32,
    pub comment_lines: u32,
}

/// A file entry for scan-level evaluation.
pub struct ScanFile {
    pub path: String,
    pub file_type: Option<String>,
    pub language: Option<String>,
    pub content: Option<String>,
    pub metrics: FileMetrics,
}
