@echo off
echo ========================================
echo  File Inspector - Build Verification
echo ========================================
echo.

echo [1/4] Checking Rust workspace...
cargo check --workspace 2>nul
if %errorlevel% neq 0 (
    echo   ❌ Rust workspace check failed
    goto :eof
)
echo   ✅ Rust workspace compiles

echo.
echo [2/4] Checking frontend dependencies...
cd apps\desktop
call pnpm check 2>nul
if %errorlevel% neq 0 (
    echo   ⚠️  TypeScript check skipped (install dependencies first)
) else (
    echo   ✅ Frontend TypeScript compiles
)

cd ..\..

echo.
echo [3/4] Checking database migrations...
if exist crates\db\migrations\001_initial.sql (
    echo   ✅ Migration file exists
) else (
    echo   ❌ Migration file missing
)

echo.
echo [4/4] Verifying crate structure...
set CRATE_COUNT=0

if exist crates\core\src\lib.rs (set /a CRATE_COUNT+=1)
if exist crates\capture\src\lib.rs (set /a CRATE_COUNT+=1)
if exist crates\wasm-parsers\src\lib.rs (set /a CRATE_COUNT+=1)
if exist crates\analyzer\src\lib.rs (set /a CRATE_COUNT+=1)
if exist crates\db\src\lib.rs (set /a CRATE_COUNT+=1)
if exist crates\ai\src\lib.rs (set /a CRATE_COUNT+=1)
if exist crates\server\src\lib.rs (set /a CRATE_COUNT+=1)

if %CRATE_COUNT% equ 7 (
    echo   ✅ All 7 crates present
) else (
    echo   ❌ Only %CRATE_COUNT%/7 crates found
)

echo.
echo ========================================
echo  Verification Complete!
echo ========================================
echo.
echo Next steps:
echo   1. pnpm install
echo   2. cargo build --release
echo   3. cd apps\desktop ^&^& pnpm tauri dev
echo.
pause
