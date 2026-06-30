//! Type export binary — generates TypeScript bindings from Rust types using Specta.
//!
//! Run: `cargo run -p fi-core --bin export-types`
//! Output: packages/shared-types/bindings.ts

use specta::Types;
use specta_typescript::Typescript;
use fi_core::{
    AggregatedReport, AnalysisRequest, FileAnalysisResult,
    SelectionEvent, AppConfig,
};

fn main() {
    // Register all public types. Referenced types (e.g. FileType inside FileAnalysisResult)
    // are automatically included — we just need to register the root types.
    let types = Types::default()
        .register::<SelectionEvent>()
        .register::<AnalysisRequest>()
        .register::<FileAnalysisResult>()
        .register::<AggregatedReport>()
        .register::<AppConfig>();

    // Resolve output path relative to workspace root
    let out_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()              // crates/
        .unwrap()
        .parent()              // workspace root
        .unwrap()
        .join("packages")
        .join("shared-types")
        .join("bindings.ts");

    Typescript::default()
        .export_to(&out_path, &types, specta_serde::Format)
        .expect("Failed to export types to TypeScript");

    println!("✅ TypeScript bindings written to: {}", out_path.display());
}
