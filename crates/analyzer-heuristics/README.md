# File Inspector — Fallback Heuristics Crate

## Overview

`fi-analyzer-heuristics` provides AI-free analysis using pure Rust heuristics. Used when AI providers are unavailable.

## Features

- **Completion Assessment**: Code, test, docs, config scores based on file ratios
- **Synopsis Generation**: Project type detection and language summary
- **Relevance Scoring**: Keyword matching against search goals
- **Project Detection**: Identifies Tauri, Node.js, Rust, Python, Go projects

## Usage

```rust
use fi_analyzer_heuristics::HeuristicEngine;

let items = vec![/* FileAnalysisResult items */];
let goal = "test files";

// Generate synopsis
let synopsis = HeuristicEngine::generate_synopsis(&items);

// Assess completion
let completion = HeuristicEngine::assess_completion(&items);

// Score relevance
let relevance = HeuristicEngine::score_relevance(&items, goal);
```

## Algorithms

### Completion Assessment

- **Code Implementation**: `100% - (errors/code_files)`
- **Test Coverage**: `(test_files/code_files) * 100%`
- **Documentation**: `(doc_files/code_files) * 100%`
- **Configuration**: `20-90%` based on config file count
- **Overall**: Weighted average (35% code, 30% test, 20% docs, 15% config)

### Relevance Scoring

- Path component matches: +25%
- Keyword matches: +15%
- Language matches: +10%
- Dependency matches: +20%
- Thresholds: ≥80% (HighPriority), ≥40% (Inspect), <40% (Skip)

### Project Detection

Detects based on config file presence:
1. `tauri.conf.json` → Tauri desktop
2. `package.json` → JavaScript/TypeScript
3. `Cargo.toml` → Rust
4. `pyproject.toml`/`setup.py` → Python
5. `go.mod` → Go

## Test Coverage

- ✅ Completion assessment algorithms
- ✅ Synopsis generation
- ✅ Relevance scoring edge cases
- ✅ Project detection patterns

## Dependencies

- `fi-core`: Core types
- `serde`: Serialization
- `tracing`: Logging

---

**Status:** ✅ Complete (Phase 6 Supplemental)
