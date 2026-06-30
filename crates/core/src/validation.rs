//! Input validation for File Inspector

/// Validation result for an operation.
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<ValidationError>,
}

/// A single validation error.
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub code: &'static str,
    pub message: String,
}

impl ValidationResult {
    pub fn ok() -> Self {
        Self { valid: true, errors: vec![] }
    }

    pub fn error(field: impl Into<String>, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            valid: false,
            errors: vec![ValidationError {
                field: field.into(),
                code,
                message: message.into(),
            }],
        }
    }

    pub fn merge(&mut self, other: ValidationResult) {
        if !other.valid {
            self.valid = false;
        }
        self.errors.extend(other.errors);
    }

    pub fn is_ok(&self) -> bool {
        self.valid
    }

    pub fn errors(&self) -> &[ValidationError] {
        &self.errors
    }
}

/// Validator for input validation.
pub struct Validator;

impl Validator {
    /// Validate an analysis request before processing.
    pub fn validate_request(req: &crate::AnalysisRequest) -> ValidationResult {
        let mut result = ValidationResult::ok();

        // Paths validation
        if req.paths.is_empty() {
            result.merge(ValidationResult::error(
                "paths",
                "VAL_PATHS_EMPTY",
                "At least one path must be provided",
            ));
            return result;
        }

        if req.paths.len() > 1000 {
            result.merge(ValidationResult::error(
                "paths",
                "VAL_PATHS_TOO_MANY",
                "Cannot analyze more than 1000 root paths at once",
            ));
        }

        for (i, path) in req.paths.iter().enumerate() {
            let path_result = Self::validate_path(path, &format!("paths[{}]", i));
            result.merge(path_result);
        }

        // Goal validation
        if let Some(goal) = &req.goal {
            if goal.len() > 2000 {
                result.merge(ValidationResult::error(
                    "goal",
                    "VAL_GOAL_TOO_LONG",
                    "Goal must be 2000 characters or less",
                ));
            }
            if goal.trim().is_empty() {
                result.merge(ValidationResult::error(
                    "goal",
                    "VAL_GOAL_EMPTY",
                    "Goal cannot be empty if provided",
                ));
            }
        }

        // Context validation
        if let Some(context) = &req.context {
            if context.len() > 5000 {
                result.merge(ValidationResult::error(
                    "context",
                    "VAL_CONTEXT_TOO_LONG",
                    "Context must be 5000 characters or less",
                ));
            }
        }

        result
    }

    /// Validate a file path for safety.
    pub fn validate_path(path: &str, field: &str) -> ValidationResult {
        if path.is_empty() {
            return ValidationResult::error(field, "VAL_PATH_EMPTY", "Path cannot be empty");
        }

        if path.len() > 4096 {
            return ValidationResult::error(field, "VAL_PATH_TOO_LONG", "Path exceeds maximum length");
        }

        // Check for path traversal attempts
        if path.contains("..") {
            return ValidationResult::error(
                field,
                "VAL_PATH_TRAVERSAL",
                "Path traversal sequences are not allowed",
            );
        }

        // Check for null bytes
        if path.contains('\0') {
            return ValidationResult::error(
                field,
                "VAL_PATH_NULL_BYTE",
                "Path contains null bytes",
            );
        }

        ValidationResult::ok()
    }

    /// Sanitize a string for safe AI prompt inclusion.
    pub fn sanitize_for_prompt(input: &str) -> String {
        input
            .replace('{', "(")
            .replace('}', ")")
            .replace('\0', "")
            .chars()
            .take(10000) // Hard limit
            .collect()
    }
}
