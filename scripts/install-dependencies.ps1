# Install all dependencies (including workspaces)
pnpm install

# Build all Rust crates
cargo build --release

# Build Tauri app
cd apps/desktop
pnpm tauri build

# The binary will be at:
# - Windows: target/release/file-inspector-desktop.exe
# - macOS: target/release/bundle/dmg/File Inspector.dmg
# - Linux: target/release/bundle/appimage/File Inspector.AppImage

echo "✅ File Inspector build complete!"
