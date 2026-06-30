Write-Host "🚀 Starting dev mode..." -ForegroundColor Cyan
Write-Host ""
Write-Host "This will start:"
Write-Host "  1. Tauri dev server (Rust + SvelteKit)"
Write-Host "  2. Global hotkey capture (Ctrl+Shift+Drag)"
Write-Host ""
Write-Host "Press Ctrl+C to stop"
Write-Host ""

cd apps/desktop
pnpm tauri dev
