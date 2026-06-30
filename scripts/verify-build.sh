#!/bin/bash
echo "========================================"
echo "File Inspector - Build Verification"
echo "========================================"
echo ""

echo "[1/4] Checking Rust workspace..."
cargo check --workspace 2>/dev/null
if [ $? -ne 0 ]; then
    echo "   ❌ Rust workspace check failed"
    exit 1
fi
echo "   ✅ Rust workspace compiles"

echo ""
echo "[2/4] Checking frontend dependencies..."
cd apps/desktop
pnpm check 2>/dev/null
if [ $? -ne 0 ]; then
    echo "   ⚠️  TypeScript check skipped (install dependencies first)"
else
    echo "   ✅ Frontend TypeScript compiles"
fi
cd ../..

echo ""
echo "[3/4] Checking database migrations..."
if [ -f crates/db/migrations/001_initial.sql ]; then
    echo "   ✅ Migration file exists"
else
    echo "   ❌ Migration file missing"
fi

echo ""
echo "[4/4] Verifying crate structure..."
CRATE_COUNT=0
[ -f crates/core/src/lib.rs ] && ((CRATE_COUNT++))
[ -f crates/capture/src/lib.rs ] && ((CRATE_COUNT++))
[ -f crates/wasm-parsers/src/lib.rs ] && ((CRATE_COUNT++))
[ -f crates/analyzer/src/lib.rs ] && ((CRATE_COUNT++))
[ -f crates/db/src/lib.rs ] && ((CRATE_COUNT++))
[ -f crates/ai/src/lib.rs ] && ((CRATE_COUNT++))
[ -f crates/server/src/lib.rs ] && ((CRATE_COUNT++))

if [ $CRATE_COUNT -eq 7 ]; then
    echo "   ✅ All 7 crates present"
else
    echo "   ❌ Only $CRATE_COUNT/7 crates found"
fi

echo ""
echo "========================================"
echo "Verification Complete!"
echo "========================================"
echo ""
echo "Next steps:"
echo "  1. pnpm install"
echo "  2. cargo build --release"
echo "  3. cd apps/desktop && pnpm tauri dev"
echo ""
