pub const SYNOPSIS_PROMPT: &str = r#"You are an expert code analyst. Analyze the following file/folder structure and content samples.

## File Structure:
{FILE_TREE}

## Content Samples (truncated):
{CONTENT_SAMPLES}

## Metrics:
- Total Files: {TOTAL_FILES}
- Code Files: {CODE_FILES}
- Document Files: {DOC_FILES}
- Languages: {LANGUAGES}

Provide a concise synopsis (2-3 sentences) describing:
1. What this project/selection appears to be
2. Primary technologies used
3. Current state of development

Synopsis:"#;

pub const RELEVANCE_PROMPT: &str = r#"You are a search relevance expert. Given a user's search goal and a file/folder, determine relevance.

## User's Goal:
"{GOAL}"

## Additional Context:
"{CONTEXT}"

## File/Folder Being Evaluated:
Path: {PATH}
Type: {TYPE}
Content Summary: {SUMMARY}

Rate the relevance from 0-100 and explain briefly.

Respond ONLY with valid JSON:
{{"score": <number 0-100>, "reason": "<brief explanation>", "matchedKeywords": ["<term>"]}}"#;

pub const COMPLETION_PROMPT: &str = r#"Analyze the following project metrics and determine completion status.

## Project Structure:
{FILE_TREE}

## Indicators Found:
- Total Files: {TOTAL_FILES}
- Code Files: {CODE_FILES}
- Test Files: {TEST_FILES}
- Documentation Files: {DOC_FILES}
- Config Files: {CONFIG_FILES}
- TODO/FIXME count: {TODO_COUNT}
- Syntax errors: {ERROR_COUNT}

Estimate completion percentages (0-100) for:
1. code_implementation
2. test_coverage
3. documentation
4. configuration
5. overall_maturity

Respond ONLY with valid JSON:
{{"code_implementation": <0-100>, "test_coverage": <0-100>, "documentation": <0-100>, "configuration": <0-100>, "overall_maturity": <0-100>, "assessment": "<brief summary>"}}"#;
