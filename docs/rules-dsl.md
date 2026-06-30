# File Inspector — Custom Rules DSL Reference

## Overview

The Rules Engine accepts YAML rule definitions. Rules can be placed in:
- `.fi-rules.yml` in your project root
- Any YAML file passed via `--config`
- Custom rules created in the desktop app settings

## File Structure

```yaml
rules:
  - id: rule-id              # Required, unique, kebab-case
    name: Rule Name          # Required, human-readable
    description: ...         # Optional description
    languages: [rust, js]    # Optional, ["*"] for all
    severity: warning        # Required: error|warning|info|style
    enabled: true            # Optional, default: true
    condition: ...           # Required, see Condition Types
    exclude:                 # Optional
      paths: ["**/test/**"]
      languages: [ruby]
    message: "Violation msg" # Required
    recommendation: "..."    # Optional
    tags: [maintainability]  # Optional
```

## Condition Types

### Pattern Condition
Match using a regular expression against each line.

```yaml
condition:
  type: pattern
  pattern: "console\\.log\\("
```

### Metric Condition
Compare a file metric against a threshold.

```yaml
condition:
  type: metric
  field: cyclomatic_complexity
  op: ">"
  value: 15
```

**Available metric fields:**
| Field | Description |
|-------|-------------|
| `line_count` | Total lines in file |
| `function_count` | Number of functions |
| `cyclomatic_complexity` | Cyclomatic complexity score |
| `max_nesting_depth` | Maximum nesting depth |
| `file_size` | File size in bytes |
| `import_count` | Number of imports |
| `todo_count` | TODO/FIXME count |
| `error_count` | Error pattern count |
| `class_count` | Number of classes |
| `method_count` | Number of methods |
| `code_lines` | Lines of actual code |
| `comment_lines` | Lines of comments |

**Available operators:**
| Op | Meaning |
|----|---------|
| `>` | Greater than |
| `>=` | Greater than or equal |
| `<` | Less than |
| `<=` | Less than or equal |
| `=` | Equal |
| `!=` | Not equal |

### Compound Conditions

```yaml
# All conditions must be true
condition:
  type: all
  conditions:
    - type: metric
      field: line_count
      op: ">"
      value: 100
    - type: pattern
      pattern: "TODO"

# Any condition triggers the rule
condition:
  type: any
  conditions:
    - type: pattern
      pattern: "console\\.log"
    - type: pattern
      pattern: "console\\.debug"

# Negate a condition
condition:
  type: not
  condition:
    type: pattern
    pattern: "// @generated"
```

## Severity Levels

| Severity | Use When | Score Impact |
|----------|----------|--------------|
| `error` | Must be fixed | -5 per violation |
| `warning` | Should be fixed | -2 per violation |
| `info` | Good to know | -0.5 per violation |
| `style` | Cosmetic | -0.1 per violation |

## Exclusion Patterns

Glob patterns supported: `*` (any chars in segment), `**` (any path depth)

```yaml
exclude:
  paths:
    - "**/test/**"      # Any test directory
    - "**/*.test.ts"    # Test files
    - "**/docs/**"      # Documentation
    - "vendor/**"       # Third-party code
  languages:
    - "python"          # Exclude Python files
```

## Complete Example

```yaml
rules:
  # No magic numbers
  - id: no-magic-numbers
    name: No Magic Numbers
    description: Use named constants instead of magic numbers
    languages: [rust, go, java]
    severity: info
    enabled: true
    condition:
      type: pattern
      pattern: "= [2-9][0-9]{2,}"  # 3+ digit numbers
    exclude:
      paths: ["**/test/**", "**/*.spec.*"]
    message: "Magic number found — use a named constant"
    tags: [readability]

  # Require error handling in Go
  - id: go-unchecked-error
    name: Unchecked Error Return
    description: Errors in Go should always be checked
    languages: [go]
    severity: warning
    condition:
      type: pattern
      pattern: "err != nil"   # Look for common error check patterns
    message: "Ensure errors are properly handled"
    recommendation: "Check and handle errors explicitly"

  # File too complex
  - id: complex-file
    name: Overly Complex File
    description: File exceeds complexity and size thresholds
    languages: ["*"]
    severity: error
    condition:
      type: all
      conditions:
        - type: metric
          field: cyclomatic_complexity
          op: ">"
          value: 25
        - type: metric
          field: line_count
          op: ">"
          value: 300
    message: "File is both large and complex"
    recommendation: "Refactor into smaller, focused modules"
    tags: [complexity, maintainability]
```

## Default Rules

The following rules are enabled by default:

| Rule ID | Name | Severity | Trigger |
|---------|------|----------|---------|
| `function-length-warning` | Function Too Long | Warning | >50 lines |
| `function-length-error` | Function Too Long | Error | >100 lines |
| `high-complexity-warning` | High Complexity | Warning | CC >10 |
| `high-complexity-error` | High Complexity | Error | CC >20 |
| `deep-nesting` | Deep Nesting | Warning | Depth >4 |
| `todo-in-code` | TODO/FIXME | Info | TODO/FIXME/HACK pattern |
| `console-log` | Console Log | Warning | `console.log(` in JS/TS |
| `print-statement` | Print Statement | Style | `print(` in Python |
| `large-file` | Large File | Warning | >500 lines |
| `too-many-functions` | Too Many Functions | Warning | >20 functions |
| `too-many-imports` | Too Many Imports | Info | >25 imports |
| `many-todos` | Many TODOs | Warning | >5 TODOs in file |

## Compliance Score

```
Score = max(0, 100 - total_penalty)

Where:
  total_penalty = (errors × 5.0) + (warnings × 2.0) + (infos × 0.5) + (styles × 0.1)
```

## CLI Usage

```bash
# Run with default rules
fi rules run ./my-project

# Run with custom rules file
fi rules run ./my-project --config .fi-rules.yml

# Validate a rules file
fi rules validate .fi-rules.yml

# List all available rules
fi rules list

# Show violations at error severity
fi rules violations <scan-id> --severity error
```
