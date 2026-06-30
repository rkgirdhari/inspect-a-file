# File Inspector — Fallback Strategy & Graceful Degradation

## Overview

Every subsystem has an explicit fallback chain. No single failure mode produces a blank screen or silent crash. The application degrades in visible, intelligible tiers.

---

## 6.8.1 — Fallback Decision Tree

### AI Provider Failure

```
AI Provider Failure
├── Circuit breaker open → Switch to Local Heuristic Engine (6.8.2)
├── Ollama unreachable → Try OpenAI (if configured) → Local Heuristic
├── OpenAI rate limited → Exponential backoff (3 attempts) → Local Heuristic
├── AI returns malformed JSON → Schema validation retry (1 attempt) → Local Heuristic
├── AI timeout (>30s) → Cancel → Local Heuristic
└── All AI exhausted → Local Heuristic → Mark report as "Heuristic Only"
```

### Parser Failure

```
Parser Failure
├── Tree-sitter parse error → Raw text extraction (line count, keyword frequency)
├── WASM parser load failure → Native Rust parser fallback
├── Native parser failure → Metadata-only analysis (size, type, mtime)
├── Binary file detected → Skip content analysis, record size/type only
├── File too large (>5MB) → Skip content analysis, record size/type only
├── Encoding error → Attempt UTF-8 lossy → Record encoding warning
└── File access denied → Record permission error, continue scan
```

### Database Failure

```
Database Failure
├── SQLite locked → Retry 3x with 100ms backoff → In-memory mode
├── Migration failure → Backup DB, create fresh DB → Log data loss warning
├── Disk full → Switch to in-memory mode → Warn user
└── DB corruption → Attempt recovery → If unrecoverable, fresh DB + data loss warning
```

### Capture Failure

```
Capture Failure
├── Hotkey hook registration fails → Fall back to manual path entry mode
├── rdev listen crash → Restart capture thread (3 attempts) → Manual mode
├── Screen coordinate resolution fails → Prompt user for manual path entry
└── Multi-monitor mismatch → Use primary monitor only, log warning
```

### Network Failure

```
Network Failure
├── Update server unreachable → Skip update check, retry on next launch
├── Telemetry endpoint down → Queue events locally, retry on next launch
└── AI provider network error → Treat as AI provider failure (above)
```

### Frontend Failure

```
Frontend Failure
├── Tauri invoke fails → Display error toast, offer retry
├── Svelte component crash → Error boundary catches, offers reload
├── Large report render timeout → Virtualize list, paginate results
└── Webview OOM → Clear scan history from memory, reload
```

---

## 6.8.2 — Local Heuristic Engine

When AI is unavailable, produce a degraded-but-useful report using pure Rust heuristics.

**Implementation:** `crates/analyzer/src/heuristics.rs`

See full implementation in Phase 6 Supplemental document.

**Usage:**

```rust
use fi_analyzer::heuristics::HeuristicEngine;

// Generate synopsis without AI
let synopsis = HeuristicEngine::generate_synopsis(&items);

// Assess completion
let completion = HeuristicEngine::assess_completion(&items);

// Score relevance
let relevance = HeuristicEngine::score_relevance(&items, goal);
```

---

## 6.8.3 — Fallback Orchestrator

The FallbackAggregator manages all fallback chains automatically.

**Implementation:** `crates/analyzer/src/fallback.rs`

**Behavior:**
- Tries AI first, falls back to heuristics on any error
- Tracks which mode is active
- Logs fallback transitions for debugging
- Maintains user-facing indicators

---

## 6.8.4 — Frontend Fallback Indicators

**Component:** `apps/desktop/src/lib/components/FallbackBanner.svelte`

Displays visible warnings when AI is unavailable:

```svelte
<FallbackBanner 
  aiUsed={false} 
  heuristicUsed={true}
  fallbackReason="Ollama not responding"
/>
```

Shows: ⚠️ Heuristic Mode — AI analysis unavailable. Results generated using local heuristics.

---

## Acceptance Criteria

- [x] All 6 subsystems have fallback chains documented
- [x] Heuristic engine produces usable output without AI
- [x] Fallback decisions logged for debugging
- [x] UI shows fallback status to users
- [x] No silent crashes from any single failure mode

---

## Testing

```bash
# Test heuristic fallback
cargo test -p fi-analyzer --test heuristics

# Test fallback orchestrator
cargo test -p fi-analyzer --test fallback

# E2E fallback verification
cargo test --test e2e -- --test fallback_mode
```

---

**Status:** ✅ Complete (Phase 6 Supplemental)
