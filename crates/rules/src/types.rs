use serde::{Deserialize, Serialize};

/// Severity of a rule violation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleSeverity {
    Error,
    Warning,
    Info,
    Style,
}

impl RuleSeverity {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "error" => RuleSeverity::Error,
            "info" => RuleSeverity::Info,
            "style" => RuleSeverity::Style,
            _ => RuleSeverity::Warning,
        }
    }

    pub fn penalty_points(&self) -> f64 {
        match self {
            RuleSeverity::Error => 5.0,
            RuleSeverity::Warning => 2.0,
            RuleSeverity::Info => 0.5,
            RuleSeverity::Style => 0.1,
        }
    }
}

impl std::fmt::Display for RuleSeverity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuleSeverity::Error => write!(f, "error"),
            RuleSeverity::Warning => write!(f, "warning"),
            RuleSeverity::Info => write!(f, "info"),
            RuleSeverity::Style => write!(f, "style"),
        }
    }
}

/// Comparison operators for metric-based conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ComparisonOp {
    #[serde(rename = ">")]
    Gt,
    #[serde(rename = ">=")]
    Gte,
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Lte,
    #[serde(rename = "=")]
    Eq,
    #[serde(rename = "!=")]
    Neq,
}

/// Metric fields available for rule conditions.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricField {
    LineCount,
    FunctionCount,
    CyclomaticComplexity,
    MaxNestingDepth,
    FileSize,
    ImportCount,
    TodoCount,
    ErrorCount,
    ClassCount,
    MethodCount,
    CodeLines,
    CommentLines,
}

/// A rule violation detected in a file.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleViolation {
    pub rule_id: String,
    pub rule_name: String,
    pub severity: RuleSeverity,
    pub file_path: String,
    pub line_number: Option<u32>,
    pub message: String,
    pub recommendation: Option<String>,
    pub matched_text: Option<String>,
    pub metric_value: Option<f64>,
}

/// Exclude specification for paths and languages.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuleExclude {
    pub paths: Vec<String>,
    pub languages: Vec<String>,
}

/// A rule definition loaded from YAML or defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub description: String,
    pub languages: Vec<String>, // ["*"] for all
    pub severity: RuleSeverity,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub condition: RuleCondition,
    pub exclude: Option<RuleExclude>,
    pub message: String,
    pub recommendation: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_true() -> bool {
    true
}

/// Condition types for rules.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RuleCondition {
    Pattern { pattern: String },
    Metric { field: MetricField, op: String, value: f64 },
    Any { conditions: Vec<RuleCondition> },
    All { conditions: Vec<RuleCondition> },
    Not { condition: Box<RuleCondition> },
}

/// Serializable rule definition for database storage.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleDefinition {
    pub id: String,
    pub name: String,
    pub description: String,
    pub definition_yaml: String,
    pub is_builtin: bool,
    pub is_enabled: bool,
}

/// Result of running rules against a file or project.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleResult {
    pub file_path: String,
    pub violations: Vec<RuleViolation>,
    pub rule_count: usize,
    pub total_score: f64,
}
