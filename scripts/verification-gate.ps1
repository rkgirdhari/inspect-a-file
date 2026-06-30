#!/usr/bin/env powershell
<#
.SYNOPSIS
    Pre-release verification gate for File Inspector.
.DESCRIPTION
    Runs all automated checks and generates a verification report.
    Exits with code 1 if any check fails, preventing release.
.PARAMETER SkipFrontend
    Skip frontend checks (Rust-only verification).
.PARAMETER SkipE2E
    Skip end-to-end tests (faster CI feedback).
.PARAMETER GenerateReport
    Generate a markdown verification report.
.EXAMPLE
    .\scripts\verification-gate.ps1 -GenerateReport
#>

param(
    [switch]$SkipFrontend,
    [switch]$SkipE2E,
    [switch]$GenerateReport
)

$ErrorActionPreference = "Stop"
$results = @()
$overallPass = $true

function Invoke-Check {
    param(
        [string]$Name,
        [string]$Category,
        [scriptblock]$Script
    )
    
    Write-Host "`n▶ Running: $Name" -ForegroundColor Cyan
    $start = Get-Date
    
    try {
        & $Script
        $duration = (Get-Date) - $start
        $results += [PSCustomObject]@{
            Name = $Name
            Category = $Category
            Status = "PASS"
            Duration = $duration.TotalSeconds
            Error = ""
        }
        Write-Host "  ✅ PASS ($($duration.TotalSeconds)s)" -ForegroundColor Green
    }
    catch {
        $duration = (Get-Date) - $start
        $results += [PSCustomObject]@{
            Name = $Name
            Category = $Category
            Status = "FAIL"
            Duration = $duration.TotalSeconds
            Error = $_.Exception.Message
        }
        Write-Host "  ❌ FAIL: $($_.Exception.Message)" -ForegroundColor Red
        $script:overallPass = $false
    }
}

Write-Host "==========================================" -ForegroundColor Yellow
Write-Host " File Inspector — Verification Gate" -ForegroundColor Yellow
Write-Host "==========================================" -ForegroundColor Yellow

# --- Rust Checks ---
Invoke-Check "Cargo fmt" "Rust" { cargo fmt --all -- --check }
Invoke-Check "Cargo clippy" "Rust" { cargo clippy --workspace --all-targets -- -D warnings 2>&1 | Out-Null }
Invoke-Check "Cargo test" "Rust" { cargo test --workspace --all-features 2>&1 | Out-Null }
Invoke-Check "Cargo doc" "Rust" { $env:RUSTDOCFLAGS="-D warnings"; cargo doc --no-deps --workspace 2>&1 | Out-Null }
Invoke-Check "Cargo audit" "Security" { cargo audit 2>&1 | Out-Null }

# --- Frontend Checks ---
if (-not $SkipFrontend) {
    Invoke-Check "pnpm lint" "Frontend" { pnpm lint 2>&1 | Out-Null }
    Invoke-Check "pnpm test" "Frontend" { pnpm test 2>&1 | Out-Null }
    Invoke-Check "pnpm build" "Frontend" { pnpm build 2>&1 | Out-Null }
    Invoke-Check "Contract tests" "Contract" { pnpm test --filter shared-types 2>&1 | Out-Null }
}

# --- E2E Checks ---
if (-not $SkipE2E) {
    Invoke-Check "E2E pipeline" "E2E" { cargo test --test e2e -- --nocapture 2>&1 | Out-Null }
    Invoke-Check "Snapshot tests" "E2E" { cargo test --test snapshots -- --nocapture 2>&1 | Out-Null }
    Invoke-Check "Performance tests" "E2E" { cargo test --test performance -- --nocapture --ignored 2>&1 | Out-Null }
}

# --- Structural Checks ---
Invoke-Check "No unwrap() in prod" "Structure" {
    $matches = Get-ChildItem -Path crates -Recurse -Filter *.rs | 
        Select-String -Pattern '\.unwrap\(\)' |
        Where-Object { $_.Path -notmatch 'test' -and $_.Line -notmatch 'unwrap_or' }
    if ($matches) { throw "Found $($matches.Count) unwrap() calls in production code" }
}

# --- Report ---
Write-Host "`n==========================================" -ForegroundColor Yellow
Write-Host " Verification Summary" -ForegroundColor Yellow
Write-Host "==========================================" -ForegroundColor Yellow

$results | Format-Table -AutoSize

$passed = ($results | Where-Object Status -eq "PASS").Count
$failed = ($results | Where-Object Status -eq "FAIL").Count
$total = $results.Count

Write-Host "`nTotal: $total | Passed: $passed | Failed: $failed" -ForegroundColor $(if ($failed -eq 0) { "Green" } else { "Red" })

if ($GenerateReport) {
    $reportPath = "verification-report.md"
    $report = @"
# Verification Report

**Date:** $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')
**Result:** $(if ($overallPass) { "✅ PASS" } else { "❌ FAIL" })

## Summary

| Metric | Value |
|--------|-------|
| Total Checks | $total |
| Passed | $passed |
| Failed | $failed |
| Pass Rate | $([math]::Round(($passed / $total) * 100, 1))% |

## Results

| Name | Category | Status | Duration (s) |
|------|----------|--------|--------------|
"@
    foreach ($r in $results) {
        $status = if ($r.Status -eq "PASS") { "✅" } else { "❌" }
        $report += "`n| $($r.Name) | $($r.Category) | $status $($r.Status) | $([math]::Round($r.Duration, 2)) |"
    }
    
    if ($failed -gt 0) {
        $report += "`n`n## Failures`n"
        $failures = $results | Where-Object Status -eq "FAIL"
        foreach ($f in $failures) {
            $report += "`n### $($f.Name)`n`````n$($f.Error)`n`````n"
        }
    }
    
    $report | Out-File -FilePath $reportPath -Encoding UTF8
    Write-Host "`nReport saved to: $reportPath" -ForegroundColor Cyan
}

if ($overallPass) {
    Write-Host "`n✅ All verification checks passed. Ready for release.`n" -ForegroundColor Green
    exit 0
} else {
    Write-Host "`n❌ Verification failed. $failed check(s) did not pass.`n" -ForegroundColor Red
    exit 1
}
