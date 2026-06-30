Write-Host "🔨 Building File Inspector..." -ForegroundColor Cyan

# Build Rust crates
Write-Host "Building Rust workspace..."
cargo build --release

# Build SvelteKit frontend
Write-Host "Building SvelteKit frontend..."
cd apps/desktop
pnpm install
pnpm run build

Write-Host "✅ Phase 1 Foundation complete!" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:"
Write-Host "  1. Create WASM parsers crate (Phase 2)"
Write-Host "  2. Create analyzer crate (Phase 2)"
Write-Host "  3. Create AI crate (Phase 3)"
Write-Host "  4. Create database crate (Phase 2)"
Write-Host "  5. Build Tauri app: pnpm run tauri build"
Write-Host ""
