# ==============================================================================
# QUICK VALIDATOR & SERVICES STARTUP
# ==============================================================================
#
# Run this after every reboot to bring up the full stack
#
# ==============================================================================

$ErrorActionPreference = "Stop"

Write-Host "`n===============================================" -ForegroundColor Cyan
Write-Host " UNYKORN SOVEREIGN STACK - QUICK START" -ForegroundColor Cyan
Write-Host "===============================================`n" -ForegroundColor Cyan

cd "c:\Users\Kevan\uny-L1 Rust"

Write-Host "[1/4] Starting core services..." -ForegroundColor Yellow
docker compose up -d unykorn-postgres unykorn-gateway unykorn-ai-policy unykorn-node
Start-Sleep -Seconds 10

Write-Host "[2/4] Starting indexer..." -ForegroundColor Yellow
docker compose up -d unykorn-indexer
Start-Sleep -Seconds 5

Write-Host "[3/4] Starting oracles..." -ForegroundColor Yellow
docker compose up -d unykorn-oracle-carbon unykorn-oracle-energy 2>$null
Start-Sleep -Seconds 3

Write-Host "[4/4] Checking status...`n" -ForegroundColor Yellow
docker compose ps

Write-Host "`n===============================================" -ForegroundColor Green
Write-Host " STACK ONLINE" -ForegroundColor Green
Write-Host "===============================================" -ForegroundColor Green
Write-Host "`nAPI Gateway: http://localhost:3030" -ForegroundColor White
Write-Host "AI Policy:   http://localhost:8788" -ForegroundColor White
Write-Host "PostgreSQL:  localhost:5432`n" -ForegroundColor White
