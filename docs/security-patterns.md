# File Inspector — Security Patterns Reference

## Built-in Secret Detection Patterns

| Pattern ID | Name | Severity | Confidence | Example Pattern |
|------------|------|----------|------------|-----------------|
| `aws_access_key` | AWS Access Key ID | Critical | 95% | `AKIA[0-9A-Z]{16}` |
| `aws_secret_key` | AWS Secret Access Key | Critical | 90% | Near `AWS_SECRET` with 40-char string |
| `github_token` | GitHub Token | Critical | 95% | `gh[pousr]_[A-Za-z0-9]{36+}` |
| `github_classic_token` | GitHub Classic Token | Critical | 95% | `ghp_[A-Za-z0-9]{36}` |
| `google_api_key` | Google API Key | High | 90% | `AIza[0-9A-Za-z\-_]{35}` |
| `google_oauth` | Google OAuth Secret | High | 85% | Near `google_client_secret=` |
| `stripe_live_key` | Stripe Live Secret Key | Critical | 95% | `sk_live_[0-9a-zA-Z]{24+}` |
| `stripe_test_key` | Stripe Test Secret Key | Medium | 80% | `sk_test_[0-9a-zA-Z]{24+}` |
| `stripe_publishable` | Stripe Publishable Key | Medium | 70% | `pk_live_[0-9a-zA-Z]{24+}` |
| `private_key_block` | Private Key Block | Critical | 99% | `-----BEGIN RSA PRIVATE KEY-----` |
| `jwt_token` | JWT Token | High | 85% | `eyJ...eyJ...signature` |
| `db_connection` | Database Connection String | Critical | 90% | `postgres://user:pass@host` |
| `slack_token` | Slack Token | High | 90% | `xox[baprs]-[A-Za-z0-9-]+` |
| `slack_webhook` | Slack Webhook URL | High | 95% | `hooks.slack.com/services/...` |
| `twilio_sid` | Twilio Account SID | High | 85% | `AC[0-9a-fA-F]{32}` |
| `twilio_auth` | Twilio Auth Token | High | 85% | Near `twilio_auth_token=` |
| `sendgrid_key` | SendGrid API Key | High | 95% | `SG.[A-Za-z0-9_-]{22}.[A-Za-z0-9_-]{43}` |
| `generic_api_key` | Generic API Key | Medium | 60% | `api_key = "..."` |
| `generic_secret` | Generic Secret Assignment | Medium | 55% | `secret = "..."` |
| `bearer_token` | Bearer Token | High | 70% | `Authorization: Bearer ...` |
| `basic_auth_url` | Basic Auth URL | High | 75% | `https://user:pass@host` |
| `private_key_assignment` | Private Key Variable | Critical | 85% | `private_key = "MII..."` |
| `npm_token` | NPM Access Token | High | 90% | `npm_[A-Za-z0-9]{36}` |
| `docker_hub_token` | Docker Hub Token | High | 90% | `dckr_pat_[A-Za-z0-9_-]{27}` |
| `heroku_api_key` | Heroku API Key | High | 85% | Near `heroku_api_key=` with UUID |

## Built-in Vulnerability Rules

| Rule ID | Name | CWE | Severity | Languages |
|---------|------|-----|----------|-----------|
| `sql_injection` | Potential SQL Injection | CWE-89 | High | JS, TS, Python, Java, PHP, C# |
| `command_injection` | Potential Command Injection | CWE-78 | Critical | JS, TS, Python, Ruby, PHP |
| `path_traversal` | Potential Path Traversal | CWE-22 | High | JS, TS, Python, Java, PHP |
| `hardcoded_password` | Hardcoded Password | CWE-259 | High | All |
| `insecure_random` | Insecure Random Number Generation | CWE-338 | Medium | JS, TS, Python, Java |
| `eval_usage` | Use of eval() | CWE-95 | High | JS, TS, Python, PHP, Ruby |
| `ssl_verify_disabled` | SSL Certificate Verification Disabled | CWE-295 | High | Multiple |
| `cors_wildcard` | CORS Wildcard Policy | CWE-346 | Medium | JS, TS, Python, Java, Go |
| `debug_code` | Debug Code in Production | — | Low | All |
| `insecure_hash` | Insecure Hash Algorithm | CWE-327 | Medium | Python, JS, TS, Java, C# |
| `open_redirect` | Potential Open Redirect | CWE-601 | Medium | JS, TS, Python, PHP, Java |
| `xxe_injection` | Potential XXE Injection | CWE-611 | High | Java, C#, Python, PHP |

## Suppression Syntax

### Inline suppression (single line):
```javascript
const key = "AKIAIOSFODNN7NOTREAL"; // fi-ignore-secret
```

### nosec (compatible with other tools):
```python
password = "example"  # nosec
```

## Confidence Levels

| Level | Range | Meaning |
|-------|-------|---------|
| **Critical Confidence** | 90-100% | Very high certainty, few false positives |
| **High Confidence** | 75-89% | High certainty, occasional false positives |
| **Medium Confidence** | 50-74% | Moderate certainty, review recommended |
| **Low Confidence** | <50% | Exploratory, expect false positives |

## Security Score Calculation

```
Starting Score: 100

Deductions:
  - Critical finding: -15 points each
  - High finding:     -8 points each
  - Medium finding:   -3 points each
  - Low finding:      -1 point each

Normalization:
  penalty = (raw_penalty / total_files) × 10
  
Final Score = max(0, 100 - normalized_penalty)
```

## Default Allowlist

The following values are automatically excluded as known-safe:

- `example.com`, `example.org`, `test.com`, `localhost`
- `AKIAIOSFODNN7EXAMPLE` (AWS example key)
- `wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY` (AWS example secret)
- `sk_test_` prefix (Stripe test key prefix)
- Common placeholder values: `dummy`, `placeholder`, `changeme`, `your-api-key-here`

## CLI Usage

```bash
# Run security scan on a directory
fi security run ./my-project

# Run with minimum 80% confidence
fi security run ./my-project --min-confidence 80

# Disable secret detection
fi security run ./my-project --no-secrets

# List all built-in patterns
fi security patterns

# List all vulnerability rules
fi security rules
```
