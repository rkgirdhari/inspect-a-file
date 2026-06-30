//! Local heuristic engine — AI-free analysis fallback
//!
//! When AI providers are unavailable, produces degraded-but-useful reports
//! using pure Rust heuristics. No external dependencies.

pub mod engine;

pub use engine::HeuristicEngine;
