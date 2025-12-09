# ═══════════════════════════════════════════════════════════════════════════════
# UNYKORN SOVEREIGN STACK — ORCHESTRATED STARTUP
# ═══════════════════════════════════════════════════════════════════════════════
# 
# Purpose: Start the entire Unykorn L1 infrastructure in correct dependency order
# Author: Unykorn Sovereign Systems
# Date: December 9, 2025
# 
# This script:
#   1. Validates Docker is running
#   2. Starts core services (postgres, gateway, AI policy)
#   3. Starts the main blockchain node
#   4. Waits for node health
#   5. Starts all 6 validator subnets
#   6. Starts the indexer
#   7. Validates the entire stack
# 
# ═══════════════════════════════════════════════════════════════════════════════

param(
    [switch]$SkipValidation,
    [switch]$Verbose,
    [int]$NodeWaitSeconds = 60,
    [int]$ValidatorWaitSeconds = 30
)

$ErrorActionPreference = "Stop"
$WorkspaceRoot = "c:\Users\Kevan\uny-L1 Rust"

# ═══════════════════════════════════════════════════════════════════════════════
# ANSI COLOR CODES
# ═══════════════════════════════════════════════════════════════════════════════

function Write-Header { 
    param([string]$Text)
    Write-Host "`n╔═══════════════════════════════════════════════════════════════════════════════╗" -ForegroundColor Cyan
    Write-Host "║ $Text" -ForegroundColor Cyan
    Write-Host "╚═══════════════════════════════════════════════════════════════════════════════╝" -ForegroundColor Cyan
}

function Write-Success { 
    param([string]$Text)
    Write-Host "✅ $Text" -ForegroundColor Green 
}

function Write-Warning { 
    param([string]$Text)
    Write-Host "⚠️  $Text" -ForegroundColor Yellow 
}

function Write-Error { 
    param([string]$Text)
    Write-Host "❌ $Text" -ForegroundColor Red 
}

function Write-Info { 
    param([string]$Text)
    Write-Host "🔹 $Text" -ForegroundColor Blue 
}

function Write-Step { 
    param([string]$Text)
    Write-Host "`n→ $Text" -ForegroundColor Magenta 
}

# ═══════════════════════════════════════════════════════════════════════════════
# VALIDATION FUNCTIONS
# ═══════════════════════════════════════════════════════════════════════════════

function Test-DockerRunning {
    Write-Step "Checking Docker..."
    try {
        $dockerInfo = docker info 2>&1
        if ($LASTEXITCODE -ne 0) {
            Write-Error "Docker is not running. Please start Docker Desktop."
            exit 1
        }
        Write-Success "Docker is running"
        return $true
    } catch {
        Write-Error "Docker command not found. Please install Docker Desktop."
        exit 1
    }
}

function Test-ServiceHealth {
    param(
        [string]$ServiceName,
        [int]$MaxAttempts = 12,
        [int]$WaitSeconds = 5
    )
    
    Write-Step "Waiting for $ServiceName to become healthy..."
    
    for ($i = 1; $i -le $MaxAttempts; $i++) {
        $status = docker inspect --format='{{.State.Health.Status}}' $ServiceName 2>$null
        
        if ($status -eq "healthy") {
            Write-Success "$ServiceName is healthy"
            return $true
        }
        
        $running = docker inspect --format='{{.State.Running}}' $ServiceName 2>$null
        if ($running -ne "true") {
            Write-Warning "$ServiceName is not running (Attempt $i/$MaxAttempts)"
        } else {
            Write-Info "$ServiceName is running but not healthy yet (Attempt $i/$MaxAttempts)"
        }
        
        if ($i -lt $MaxAttempts) {
            Start-Sleep -Seconds $WaitSeconds
        }
    }
    
    Write-Warning "$ServiceName did not become healthy within $(($MaxAttempts * $WaitSeconds)) seconds"
    return $false
}

function Test-ServiceRunning {
    param(
        [string]$ServiceName,
        [int]$MaxAttempts = 6,
        [int]$WaitSeconds = 5
    )
    
    Write-Step "Waiting for $ServiceName to start..."
    
    for ($i = 1; $i -le $MaxAttempts; $i++) {
        $running = docker inspect --format='{{.State.Running}}' $ServiceName 2>$null
        
        if ($running -eq "true") {
            Write-Success "$ServiceName is running"
            return $true
        }
        
        Write-Info "$ServiceName not running yet (Attempt $i/$MaxAttempts)"
        
        if ($i -lt $MaxAttempts) {
            Start-Sleep -Seconds $WaitSeconds
        }
    }
    
    Write-Warning "$ServiceName did not start within $(($MaxAttempts * $WaitSeconds)) seconds"
    return $false
}

# ═══════════════════════════════════════════════════════════════════════════════
# MAIN STARTUP SEQUENCE
# ═══════════════════════════════════════════════════════════════════════════════

Write-Header "UNYKORN SOVEREIGN STACK — STARTUP SEQUENCE"

# Change to workspace directory
Set-Location $WorkspaceRoot

# ───────────────────────────────────────────────────────────────────────────────
# PHASE 1: PREREQUISITES
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "PHASE 1: PREREQUISITES"

Test-DockerRunning

if (-not $SkipValidation) {
    Write-Step "Checking workspace structure..."
    if (-not (Test-Path "docker-compose.yml")) {
        Write-Error "docker-compose.yml not found in workspace root"
        exit 1
    }
    Write-Success "Workspace structure validated"
}

# ───────────────────────────────────────────────────────────────────────────────
# PHASE 2: CORE INFRASTRUCTURE
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "PHASE 2: CORE INFRASTRUCTURE"

Write-Step "Starting PostgreSQL database..."
docker compose up -d unykorn-postgres
Start-Sleep -Seconds 3
Test-ServiceHealth "unykorn-postgres" -MaxAttempts 20 -WaitSeconds 3

Write-Step "Starting API Gateway..."
docker compose up -d unykorn-gateway
Start-Sleep -Seconds 2
Test-ServiceHealth "unykorn-gateway" -MaxAttempts 10 -WaitSeconds 3

Write-Step "Starting AI Policy Engine..."
docker compose up -d unykorn-ai-policy
Start-Sleep -Seconds 2
Test-ServiceHealth "unykorn-ai-policy" -MaxAttempts 10 -WaitSeconds 3

Write-Success "Core infrastructure online"

# ───────────────────────────────────────────────────────────────────────────────
# PHASE 3: BLOCKCHAIN NODE
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "PHASE 3: BLOCKCHAIN NODE"

Write-Step "Starting Unykorn blockchain node..."
docker compose up -d unykorn-node

Write-Info "Node typically takes 60-90 seconds to initialize..."
Write-Info "Waiting $NodeWaitSeconds seconds before health check..."

# Give the node time to initialize before checking health
Start-Sleep -Seconds 10

# Check if node is running (not necessarily healthy yet)
$nodeRunning = docker inspect --format='{{.State.Running}}' unykorn-node 2>$null
if ($nodeRunning -ne "true") {
    Write-Error "Node container failed to start"
    docker logs unykorn-node --tail 50
    exit 1
}

Write-Success "Node container is running"

# Wait for node to become healthy
Write-Info "Waiting for node to become healthy (this may take a minute)..."
$nodeHealthy = Test-ServiceHealth "unykorn-node" -MaxAttempts 20 -WaitSeconds 5

if (-not $nodeHealthy) {
    Write-Warning "Node did not report healthy status, but may still be functional"
    Write-Info "Checking node logs..."
    docker logs unykorn-node --tail 20
    
    Write-Host "`nContinue anyway? (Y/N): " -NoNewline -ForegroundColor Yellow
    $response = Read-Host
    if ($response -ne "Y" -and $response -ne "y") {
        Write-Error "Startup aborted by user"
        exit 1
    }
}

# ───────────────────────────────────────────────────────────────────────────────
# PHASE 4: VALIDATOR SUBNETS
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "PHASE 4: VALIDATOR SUBNETS"

$validators = @(
    "unykorn-validator-1",
    "unykorn-validator-2",
    "unykorn-validator-3",
    "unykorn-validator-4",
    "unykorn-validator-5",
    "unykorn-validator-6"
)

Write-Info "Starting 6 validator nodes for subnet consensus..."

foreach ($validator in $validators) {
    Write-Step "Starting $validator..."
    docker compose up -d $validator
    Start-Sleep -Seconds 2
}

Write-Info "Waiting for validators to initialize..."
Start-Sleep -Seconds 10

# Check validator status
$validatorStatus = @{}
foreach ($validator in $validators) {
    $running = docker inspect --format='{{.State.Running}}' $validator 2>$null
    $validatorStatus[$validator] = ($running -eq "true")
    
    if ($validatorStatus[$validator]) {
        Write-Success "$validator is running"
    } else {
        Write-Warning "$validator is not running"
    }
}

$runningCount = ($validatorStatus.Values | Where-Object { $_ -eq $true }).Count
Write-Info "Validators online: $runningCount/6"

# ───────────────────────────────────────────────────────────────────────────────
# PHASE 5: INDEXER
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "PHASE 5: INDEXER"

Write-Step "Starting blockchain indexer..."
docker compose up -d unykorn-indexer
Start-Sleep -Seconds 3

$indexerRunning = Test-ServiceRunning "unykorn-indexer" -MaxAttempts 6 -WaitSeconds 5

if ($indexerRunning) {
    Write-Success "Indexer started successfully"
} else {
    Write-Warning "Indexer did not start — may require manual investigation"
}

# ───────────────────────────────────────────────────────────────────────────────
# PHASE 6: VALIDATION & SUMMARY
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "PHASE 6: STACK VALIDATION"

Write-Step "Running full stack health check..."

$services = @(
    "unykorn-postgres",
    "unykorn-gateway",
    "unykorn-ai-policy",
    "unykorn-node",
    "unykorn-indexer",
    "unykorn-validator-1",
    "unykorn-validator-2",
    "unykorn-validator-3",
    "unykorn-validator-4",
    "unykorn-validator-5",
    "unykorn-validator-6"
)

$healthReport = @()

foreach ($service in $services) {
    $status = docker inspect --format='{{.State.Status}}' $service 2>$null
    $running = docker inspect --format='{{.State.Running}}' $service 2>$null
    $health = docker inspect --format='{{.State.Health.Status}}' $service 2>$null
    
    if ($running -eq "true") {
        if ($health -eq "healthy") {
            $healthReport += [PSCustomObject]@{
                Service = $service
                Status = "🟢 Healthy"
            }
        } elseif ($health -eq "starting") {
            $healthReport += [PSCustomObject]@{
                Service = $service
                Status = "🟡 Starting"
            }
        } elseif ($health -eq "") {
            $healthReport += [PSCustomObject]@{
                Service = $service
                Status = "🔵 Running (no health check)"
            }
        } else {
            $healthReport += [PSCustomObject]@{
                Service = $service
                Status = "⚠️  Running but unhealthy"
            }
        }
    } else {
        $healthReport += [PSCustomObject]@{
            Service = $service
            Status = "❌ Not running"
        }
    }
}

Write-Host "`n"
$healthReport | Format-Table -AutoSize

# ───────────────────────────────────────────────────────────────────────────────
# FINAL SUMMARY
# ───────────────────────────────────────────────────────────────────────────────

Write-Header "STARTUP COMPLETE"

Write-Host ""
Write-Success "Unykorn Sovereign Stack is online"
Write-Host ""
Write-Info "Core Services:"
Write-Host "  • PostgreSQL:    http://localhost:5432" -ForegroundColor White
Write-Host "  • API Gateway:   http://localhost:3030" -ForegroundColor White
Write-Host "  • AI Policy:     http://localhost:8788" -ForegroundColor White
Write-Host "  • Blockchain:    RPC on port 3030" -ForegroundColor White
Write-Host ""
Write-Info "Validator Network: $runningCount/6 active"
Write-Host ""

Write-Host "═══════════════════════════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "NEXT STEPS:" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""
Write-Host "1. Test block production:" -ForegroundColor Yellow
Write-Host "   curl http://localhost:3030/block/latest" -ForegroundColor White
Write-Host ""
Write-Host "2. Check AI policy engine:" -ForegroundColor Yellow
Write-Host "   curl http://localhost:8788/health" -ForegroundColor White
Write-Host ""
Write-Host "3. View service logs:" -ForegroundColor Yellow
Write-Host "   docker logs unykorn-node --tail 50" -ForegroundColor White
Write-Host ""
Write-Host "4. Install IPFS for IP anchoring:" -ForegroundColor Yellow
Write-Host "   winget install IPFS.IPFS" -ForegroundColor White
Write-Host ""
Write-Host "5. Install OpenTimestamps:" -ForegroundColor Yellow
Write-Host "   pip install opentimestamps-client" -ForegroundColor White
Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════════════════════════" -ForegroundColor Cyan
