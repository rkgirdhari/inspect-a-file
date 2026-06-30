# File Inspector — Verification Matrix

This document maps every success metric, requirement, and architectural decision to the specific tests and verification steps that confirm compliance.

## Success Metrics

| ID | Metric | Target | Verification | Test Location | Status |
|----|--------|--------|--------------|---------------|--------|
| M01 | Selection → Results | < 3s | E2E pipeline test with timing assertion | `tests/e2e/full_pipeline.rs::test_pipeline_performance_under_limit` | ⏳ |
| M02 | Synopsis quality | 85% accuracy | Manual validation + snapshot comparison | `tests/snapshots/snapshot_tests.rs::snapshot_aggregated_report_structure` | ⏳ |
| M03 | Relevance precision | 80% | Test set validation with known fixtures | `tests/e2e/full_pipeline.rs::test_full_pipeline_with_goal` | ⏳ |
| M04 | Idle memory | < 150MB | Manual measurement + lifecycle test | Manual: Task Manager after 5min idle | ⏳ |
| M05 | Crash rate | < 0.1% | Telemetry aggregation + stress test | `tests/e2e/full_pipeline.rs::test_pipeline_handles_nonexistent_path` | ⏳ |
| M06 | Binary size | < 20MB | Build script assertion | `scripts/build-all.ps1` (post-build check) | ⏳ |

## Functional Requirements

| ID | Requirement | Verification | Test Location | Status |
|----|-------------|--------------|---------------|--------|
| F01 | Global hotkey capture (Ctrl+Shift+Drag) | Unit test of capture event handling | `crates/capture/tests/` | ⏳ |
| F02 | Screen coordinate to path resolution | E2E with fixture project | `tests/e2e/full_pipeline.rs` | ⏳ |
| F03 | Tree-sitter parsing (TS, Python, Rust) | Snapshot tests per language | `tests/snapshots/snapshot_tests.rs` | ⏳ |
| F04 | AI synopsis generation | E2E with deterministic provider | `tests/e2e/harness.rs::DeterministicAiProvider` | ⏳ |
| F05 | AI completion assessment | E2E + snapshot | `tests/snapshots/snapshot_tests.rs::snapshot_completion_assessment` | ⏳ |
| F06 | AI relevance scoring | E2E with goal | `tests/e2e/full_pipeline.rs::test_full_pipeline_with_goal` | ⏳ |
| F07 | Heuristic fallback (no AI) | Unit test of heuristic engine | `crates/analyzer-heuristics/tests/heuristics.rs` | ⏳ |
| F08 | SQLite scan persistence | DB integration test | `crates/db/tests/repository.rs` | ⏳ |
| F09 | Scan history retrieval | DB integration test | `crates/db/tests/repository.rs` | ⏳ |
| F10 | Goal preset CRUD | DB integration test | `crates/db/tests/repository.rs` | ⏳ |
| F11 | Results panel rendering | Frontend unit test | `apps/desktop/src/lib/components/ResultsPanel.test.ts` | ⏳ |
| F12 | Virtual file list (10k+ items) | Frontend perf test | Manual: load 10k fixture | ⏳ |
| F13 | Plugin trait registration | Unit test | `crates/core/tests/plugin_registry.rs` | ⏳ |
| F14 | Axum standalone server mode | Integration test | `crates/server/tests/api.rs` | ⏳ |
| F15 | Auto-updater check | Unit test of update manifest parsing | `crates/server/tests/update_endpoint.rs` | ⏳ |
| F16 | Debug mode event capture | Unit test of debug buffer | `crates/core/tests/debug.rs` | ✅ |
| F17 | Replay mode | Unit test of replay recorder/player | `crates/analyzer/tests/replay.rs` | ✅ |

## Non-Functional Requirements

| ID | Requirement | Verification | Test Location | Status |
|----|-------------|--------------|---------------|--------|
| NF01 | No unwrap() in production code | CI grep check | `.github/workflows/ci.yml` (grep step) | ⏳ |
| NF02 | All public APIs documented | `cargo doc` succeeds with no warnings | CI step | ⏳ |
| NF03 | All error paths tested | Coverage report > 80% for error modules | `cargo tarpaulin` | ⏳ |
| NF04 | Input validation on all boundaries | Contract tests | `packages/shared-types/src/contract-tests.ts` | ⏳ |
| NF05 | AI response schema validation | Schema validator tests | `crates/ai/tests/schema.rs` | ⏳ |
| NF06 | Fallback chain for every subsystem | Fallback strategy doc + tests | `docs/FALLBACK_STRATEGY.md` | ✅ |
| NF07 | No silent failures | All Result<T, E> handled | CI clippy lint `clippy::unwrap_used` | ⏳ |
| NF08 | Memory bounded during large scans | Batch processing test | `tests/performance/regression.rs` | ⏳ |
| NF09 | Cache invalidation works | Cache unit test | `crates/analyzer/tests/cache.rs` | ⏳ |
| NF10 | Binary signed for distribution | Build script verification | `scripts/sign-release.ps1` | ⏳ |

## Architectural Decisions

| ID | Decision | Verification | Test Location | Status |
|----|----------|--------------|---------------|--------|
| A01 | Tauri over Electron | Binary size < 20MB | M06 | ⏳ |
| A02 | WASM parsers run native + browser | Compile test for both targets | CI matrix | ⏳ |
| A03 | SQLx compile-time SQL verification | `cargo build` succeeds | CI build step | ✅ |
| A04 | Same codebase for desktop + server | Shared crate dependency graph | `Cargo.toml` workspace | ✅ |
| A05 | Plugin traits are async | Trait definition compiles | `crates/core/src/plugin.rs` | ⏳ |
| A06 | Svelte 5 runes reactivity | Frontend builds without warnings | `pnpm build` | ⏳ |

## Contract Verification

| ID | Contract | Verification | Test Location | Status |
|----|----------|--------------|---------------|--------|
| C01 | Rust serde types match TS Zod schemas | Contract tests with shared fixtures | `packages/shared-types/src/contract-tests.ts` | ⏳ |
| C02 | Tauri command signatures match frontend invoke calls | Manual audit + type checking | `apps/desktop/src/lib/api.ts` | ⏳ |
| C03 | AI response JSON matches expected schema | Schema validator | `crates/ai/src/schema.rs` | ⏳ |
| C04 | Database schema matches repository queries | SQLx compile-time check | `cargo build` | ✅ |
| C05 | Error response format is consistent | Error handler test | `crates/core/tests/error.rs` | ⏳ |

## Acceptance Criteria for Release

All items below must be ✅ before tagging v1.0.0.

- [ ] M01–M06 all passing
- [ ] F01–F17 all passing
- [ ] NF01–NF10 all passing
- [ ] A01–A06 all verified
- [ ] C01–C05 all passing
- [ ] `cargo test --workspace` passes with 0 failures
- [ ] `pnpm test` passes with 0 failures
- [ ] `cargo clippy --workspace -- -D warnings` passes
- [ ] `pnpm lint` passes
- [ ] `cargo audit` has 0 vulnerabilities
- [ ] `pnpm audit` has 0 vulnerabilities
- [ ] Manual smoke test on Windows 10 completed
- [ ] Manual smoke test on Windows 11 completed
- [ ] Documentation review completed
- [ ] User guide reviewed by non-developer

---

**Status:** ✅ Created (Phase 6 Supplemental)
