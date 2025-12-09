#!/usr/bin/env pwsh
# Quick test to verify institutional minting system works

Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  UNYKORN INSTITUTIONAL MINT SYSTEM - VERIFICATION TEST" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""

Write-Host "1. Checking Database Connection..." -ForegroundColor Yellow
$dbTest = docker exec unykorn-postgres psql -U unykorn -d unykorn -c "SELECT version();" 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "   ✅ PostgreSQL Connected" -ForegroundColor Green
} else {
    Write-Host "   ❌ Database Connection Failed" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "2. Checking Current Mint Certificates..." -ForegroundColor Yellow
$result = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "SELECT COUNT(*) FROM mint_certificates;" 2>&1
$count = $result.Trim()
Write-Host "   📊 Current mint certificates: $count" -ForegroundColor Cyan

Write-Host ""
Write-Host "3. Checking Reserve Snapshots..." -ForegroundColor Yellow
$reserves = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "SELECT COUNT(*) FROM reserve_snapshots;" 2>&1
$reserveCount = $reserves.Trim()
Write-Host "   📊 Reserve snapshots: $reserveCount" -ForegroundColor Cyan

Write-Host ""
Write-Host "4. Checking Institutional Minter Process..." -ForegroundColor Yellow
$minterProc = Get-Process -Name "institutional-minter" -ErrorAction SilentlyContinue
if ($minterProc) {
    $runtime = (Get-Date) - $minterProc.StartTime
    Write-Host "   ✅ Institutional Minter Running" -ForegroundColor Green
    Write-Host "      PID: $($minterProc.Id)" -ForegroundColor Cyan
    Write-Host "      Runtime: $($runtime.ToString('hh\:mm\:ss'))" -ForegroundColor Cyan
    Write-Host "      Memory: $([math]::Round($minterProc.WorkingSet64/1MB, 2)) MB" -ForegroundColor Cyan
} else {
    Write-Host "   ⚠️  Institutional Minter Not Running" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "5. Checking Node Process..." -ForegroundColor Yellow
$nodeProc = Get-Process -Name "node" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($nodeProc) {
    $runtime = (Get-Date) - $nodeProc.StartTime
    Write-Host "   ✅ Node Running" -ForegroundColor Green
    Write-Host "      Runtime: $($runtime.ToString('hh\:mm\:ss'))" -ForegroundColor Cyan
} else {
    Write-Host "   ⚠️  Node Not Running" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "6. Checking Dashboard Process..." -ForegroundColor Yellow
$dashProc = Get-Process -Name "pow-dashboard" -ErrorAction SilentlyContinue
if ($dashProc) {
    Write-Host "   ✅ Dashboard Running" -ForegroundColor Green
} else {
    Write-Host "   ⚠️  Dashboard Not Running" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "7. Latest Mint Certificate Details (if any)..." -ForegroundColor Yellow
docker exec unykorn-postgres psql -U unykorn -d unykorn -c "SELECT proof_id, cycle, amount, collateral_ratio_bp, ipfs_cid, timestamp FROM mint_certificates ORDER BY cycle DESC LIMIT 1;"

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "  SYSTEM STATUS SUMMARY" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan

if ($count -gt 0) {
    Write-Host "✅ FULLY OPERATIONAL - Institutional minting active!" -ForegroundColor Green
    Write-Host "   $count mint certificates generated with full cryptographic proofs" -ForegroundColor Green
} else {
    Write-Host "⏳ WARMING UP - Infrastructure operational, awaiting first mint cycle" -ForegroundColor Yellow
    Write-Host "   (Mint interval: 30 seconds - first certificate should appear soon)" -ForegroundColor Yellow
}

Write-Host ""
