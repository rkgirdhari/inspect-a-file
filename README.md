# 🔍 Inspect-A-File

**Codebase analysis tool with tree-sitter parsing, AI-powered synopses, and heuristic fallbacks.**

Built with **Rust + Tauri + SvelteKit + SQLite**. Available as a desktop app and a CLI (`fi`).

---

## Quick Start

```bash
# Install dependencies
pnpm install
cargo build --workspace

# Run desktop app (dev mode)
cd apps/desktop
pnpm tauri dev

# Run CLI
cargo run --bin fi -- --help

# Run tests
cargo test --workspace
```

---

## Architecture

### Rust Crates (14)

| Crate | Purpose |
|-------|---------|
| `fi-core` | Core types, config, errors, debug instrumentation, input validation |
| `fi-capture` | Global hotkey + mouse capture (rdev) |
| `fi-wasm-parsers` | Tree-sitter parsers for 10+ languages |
| `fi-analyzer` | File parsing, aggregation, metrics, framework detection |
| `fi-analyzer-heuristics` | AI-free fallback analysis engine |
| `fi-db` | SQLx + SQLite with migrations |
| `fi-ai` | Ollama AI provider with prompt templates |
| `fi-server` | Axum REST API (optional standalone mode) |
| `fi-ui-automation` | Screen-to-file coordinate mapping |
| `fi-diff` | Diff tracking between scans |
| `fi-watch` | File system watching |
| `fi-security` | Secret detection + vulnerability scanning |
| `fi-rules` | Configurable rule engine with DSL |
| `fi-trends` | Trend analysis across scan history |

### Apps

- **Desktop** (`apps/desktop/`) — Tauri + SvelteKit frontend with dark theme UI
- **CLI** (`apps/cli/`) — Command-line tool (`fi`) for batch analysis

### Packages

- `packages/shared-types/` — TypeScript/Zod schemas shared between Rust and frontend

## Features

- **File parsing** — Tree-sitter for Rust, JS/TS, Python, Go, C/C++, Java
- **Framework detection** — React, Vue, Angular, Express, and more
- **AI analysis** — Synopsis generation, completion assessment, relevance scoring via Ollama
- **Heuristic fallback** — Full AI-free analysis when Ollama is unavailable
- **Security scanning** — Secret detection (API keys, tokens, passwords) + vulnerability patterns
- **Rule engine** — Custom DSL for project-specific compliance rules
- **Trend tracking** — Scan-to-scan diffing and trend analysis
- **Debug mode** — 14-stage pipeline instrumentation with session replay
- **Input validation** — Path traversal prevention, null byte detection, length limits
- **Database** — SQLite persistence for scan history, goals, settings
- **Dark theme UI** — Completion rings, relevance scoring, file lists, debug panel

## Project Structure

```
Inspect-A-File/
├── Cargo.toml              # Rust workspace (14 crates + desktop + CLI)
├── pnpm-workspace.yaml     # pnpm workspace
├── turbo.json              # Build pipeline config
├── crates/                 # 14 Rust crates
├── apps/
│   ├── desktop/            # Tauri + SvelteKit desktop app
│   └── cli/                # CLI tool (`fi`)
├── packages/
│   └── shared-types/       # Shared TS/Zod schemas
├── scripts/                # Build, dev, verification scripts
├── docs/                   # Documentation
│   ├── archive/            # Historical phase/build reports
│   ├── FALLBACK_STRATEGY.md
│   ├── VERIFICATION_MATRIX.md
│   ├── SMOKE_TEST.md
│   ├── rules-dsl.md
│   └── security-patterns.md
└── .github/workflows/      # CI/CD (build, test, security, release)
```

## Database Schema

| Table | Purpose |
|-------|---------|
| `scans` | Scan history with JSON reports |
| `file_index` | Cached file metadata |
| `goals` | Saved search presets |
| `settings` | Key-value configuration |

## AI Integration

Uses a local Ollama instance for:
- **Synopsis** — Project identification and summary
- **Completion** — Code, test, docs, config maturity scores
- **Relevance** — Goal-based file scoring with JSON output

When Ollama is unavailable, `fi-analyzer-heuristics` provides degraded-but-useful results.

## CI/CD

GitHub Actions workflows for:
- Rust build + clippy + tests
- Frontend lint + build
- Security audit (cargo audit + npm audit)
- Verification gate
- Release (on tag push)

## License

MIT
