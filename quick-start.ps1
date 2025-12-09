# Quick Start Script for Unykorn L1 Sovereign Stack
# Run this after Docker Desktop is ready

param(
    [switch]$Build,
    [switch]$Stop,
    [switch]$Logs,
    [switch]$Status,
    [switch]$Bootstrap
)

$ErrorActionPreference = "Continue"

function Show-Help {
    Write-Host "`nUnykorn L1 - Quick Start Commands" -ForegroundColor Cyan
    Write-Host "=================================" -ForegroundColor Cyan
    Write-Host ""
    Write-Host "Usage: .\quick-start.ps1 [options]`n" -ForegroundColor Yellow
    Write-Host "Options:" -ForegroundColor Green
    Write-Host "  -Build       Build and start all services" -ForegroundColor White
    Write-Host "  -Stop        Stop all services" -ForegroundColor White
    Write-Host "  -Logs        Show logs from all services" -ForegroundColor White
    Write-Host "  -Status      Show status of all services" -ForegroundColor White
    Write-Host "  -Bootstrap   Run sector bootstrap script" -ForegroundColor White
    Write-Host ""
    Write-Host "Examples:" -ForegroundColor Green
    Write-Host "  .\quick-start.ps1 -Build      # Build and start everything" -ForegroundColor Gray
    Write-Host "  .\quick-start.ps1 -Status     # Check service health" -ForegroundColor Gray
    Write-Host "  .\quick-start.ps1 -Logs       # View logs" -ForegroundColor Gray
    Write-Host ""
}

function Test-Docker {
    Write-Host "Checking Docker..." -ForegroundColor Cyan
    try {
        docker version | Out-Null
        if ($LASTEXITCODE -eq 0) {
            Write-Host "✓ Docker is running" -ForegroundColor Green
            return $true
        }
    } catch {
        Write-Host "✗ Docker is not running" -ForegroundColor Red
        Write-Host "Run: .\start-docker.ps1" -ForegroundColor Yellow
        return $false
    }
    return $false
}

if (-not $Build -and -not $Stop -and -not $Logs -and -not $Status -and -not $Bootstrap) {
    Show-Help
    exit 0
}

if (-not (Test-Docker)) {
    exit 1
}

if ($Build) {
    Write-Host "`nBuilding and starting Unykorn L1 sovereign stack..." -ForegroundColor Cyan
    Write-Host "This may take 5-15 minutes on first run (building Rust services)...`n" -ForegroundColor Yellow
    
    # Use PowerShell's semicolon separator instead of &&
    docker compose build
    if ($LASTEXITCODE -eq 0) {
        Write-Host "`n✓ Build successful!" -ForegroundColor Green
        Write-Host "Starting services..." -ForegroundColor Cyan
        docker compose up -d
        
        if ($LASTEXITCODE -eq 0) {
            Write-Host "`n✓ Services started!" -ForegroundColor Green
            Write-Host "`nWaiting for services to be healthy..." -ForegroundColor Cyan
            Start-Sleep -Seconds 10
            
            Write-Host "`nService Status:" -ForegroundColor Cyan
            docker compose ps
            
            Write-Host "`nAccess Points:" -ForegroundColor Green
            Write-Host "  L1 Node:    http://localhost:3030/status" -ForegroundColor White
            Write-Host "  Dashboard:  http://localhost:8080" -ForegroundColor White
            Write-Host "  Grafana:    http://localhost:3000 (admin/unykorn)" -ForegroundColor White
            Write-Host "  Prometheus: http://localhost:9090" -ForegroundColor White
            
            Write-Host "`nNext Steps:" -ForegroundColor Yellow
            Write-Host "  1. Wait 30 seconds for node to initialize" -ForegroundColor White
            Write-Host "  2. Run: .\quick-start.ps1 -Bootstrap" -ForegroundColor White
            Write-Host "  3. View logs: .\quick-start.ps1 -Logs" -ForegroundColor White
        }
    } else {
        Write-Host "`n✗ Build failed" -ForegroundColor Red
        Write-Host "Check errors above" -ForegroundColor Yellow
    }
}

if ($Stop) {
    Write-Host "`nStopping all services..." -ForegroundColor Cyan
    docker compose down
    Write-Host "✓ Services stopped" -ForegroundColor Green
}

if ($Logs) {
    Write-Host "`nShowing logs (Ctrl+C to exit)..." -ForegroundColor Cyan
    docker compose logs -f
}

if ($Status) {
    Write-Host "`nService Status:" -ForegroundColor Cyan
    docker compose ps
    
    Write-Host "`nChecking L1 Node..." -ForegroundColor Cyan
    try {
        $response = Invoke-WebRequest -Uri "http://localhost:3030/status" -UseBasicParsing -TimeoutSec 5
        Write-Host "✓ L1 Node is responding" -ForegroundColor Green
        $response.Content
    } catch {
        Write-Host "✗ L1 Node not ready yet (this is normal if just started)" -ForegroundColor Yellow
    }
}

if ($Bootstrap) {
    Write-Host "`nRunning sector bootstrap..." -ForegroundColor Cyan
    Write-Host "Installing curl and bash in node container..." -ForegroundColor Gray
    
    docker exec unykorn-node sh -c "apk add --no-cache curl bash"
    
    Write-Host "Registering sector identities..." -ForegroundColor Cyan
    docker exec unykorn-node bash /app/init/sector-bootstrap.sh
    
    Write-Host "`n✓ Bootstrap complete!" -ForegroundColor Green
    Write-Host "Identities registered for Energy, Carbon, Education, and Governance sectors" -ForegroundColor White
}
