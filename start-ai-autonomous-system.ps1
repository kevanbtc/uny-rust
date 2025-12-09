# DOCKER QUICK START - AI AUTONOMOUS SYSTEM
# ==============================================================================
# Full AI-powered Unykorn Sovereign L1 deployment
# ==============================================================================

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "   🚀 UNYKORN AI AUTONOMOUS SYSTEM - DOCKER DEPLOYMENT" -ForegroundColor Cyan
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""

$ErrorActionPreference = "Stop"

# Check Docker is running
try {
    docker ps | Out-Null
    Write-Host "[✓] Docker is running" -ForegroundColor Green
} catch {
    Write-Host "[❌] Docker is not running. Please start Docker Desktop." -ForegroundColor Red
    exit 1
}

# Apply AI persistence SQL migration
Write-Host ""
Write-Host "[📋] Applying AI persistence SQL migration..." -ForegroundColor Yellow

$migrationsExist = Test-Path ".\migrations\ai_persistence.sql"
if (-not $migrationsExist) {
    Write-Host "[❌] migrations/ai_persistence.sql not found" -ForegroundColor Red
    exit 1
}

# Copy migration to init directory for auto-execution
if (-not (Test-Path ".\init")) {
    New-Item -ItemType Directory -Path ".\init" -Force | Out-Null
}

Copy-Item ".\migrations\ai_persistence.sql" -Destination ".\init\02-ai-persistence.sql" -Force
Write-Host "[✓] Migration copied to init directory" -ForegroundColor Green

# Build AI Orchestrator
Write-Host ""
Write-Host "[🔨] Building AI Orchestrator..." -ForegroundColor Yellow
docker build -t unykorn-ai-orchestrator:latest -f ai-orchestrator/Dockerfile .
if ($LASTEXITCODE -ne 0) {
    Write-Host "[❌] Failed to build AI Orchestrator" -ForegroundColor Red
    exit 1
}
Write-Host "[✓] AI Orchestrator built successfully" -ForegroundColor Green

# Build AI Fee Optimizer
Write-Host ""
Write-Host "[🔨] Building AI Fee Optimizer..." -ForegroundColor Yellow
docker build -t unykorn-ai-fee-optimizer:latest -f ai-fee-optimizer/Dockerfile .
if ($LASTEXITCODE -ne 0) {
    Write-Host "[❌] Failed to build AI Fee Optimizer" -ForegroundColor Red
    exit 1
}
Write-Host "[✓] AI Fee Optimizer built successfully" -ForegroundColor Green

# Build Autonomous Minter
Write-Host ""
Write-Host "[🔨] Building Autonomous USS Minter..." -ForegroundColor Yellow
docker build -t unykorn-autonomous-minter:latest -f autonomous-minter/Dockerfile ./autonomous-minter
if ($LASTEXITCODE -ne 0) {
    Write-Host "[❌] Failed to build Autonomous Minter" -ForegroundColor Red
    exit 1
}
Write-Host "[✓] Autonomous Minter built successfully" -ForegroundColor Green

# Create output directories
Write-Host ""
Write-Host "[📁] Creating output directories..." -ForegroundColor Yellow
if (-not (Test-Path ".\ipfs-mints")) {
    New-Item -ItemType Directory -Path ".\ipfs-mints" -Force | Out-Null
}
Write-Host "[✓] Output directories created" -ForegroundColor Green

# Start full AI stack
Write-Host ""
Write-Host "[🚀] Starting full AI autonomous system..." -ForegroundColor Yellow
Write-Host ""

docker-compose -f docker-compose.ai-full.yml up -d

if ($LASTEXITCODE -ne 0) {
    Write-Host ""
    Write-Host "[❌] Failed to start Docker Compose stack" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Green
Write-Host "   ✅ UNYKORN AI AUTONOMOUS SYSTEM STARTED" -ForegroundColor Green
Write-Host "═══════════════════════════════════════════════════════════" -ForegroundColor Green
Write-Host ""
Write-Host "🔗 Service Endpoints:" -ForegroundColor Cyan
Write-Host "   • PostgreSQL:        http://localhost:5432" -ForegroundColor White
Write-Host "   • Redis:             http://localhost:6379" -ForegroundColor White
Write-Host "   • Node API:          http://localhost:3030/status" -ForegroundColor White
Write-Host "   • DB Proxy:          http://localhost:8787" -ForegroundColor White
Write-Host "   • AI Policy RL:      http://localhost:8788/health" -ForegroundColor White
Write-Host "   • AI Fee Optimizer:  http://localhost:8789/health" -ForegroundColor White
Write-Host "   • AI Orchestrator:   http://localhost:8790/health" -ForegroundColor White
Write-Host "   • Prometheus:        http://localhost:9090" -ForegroundColor White
Write-Host "   • Grafana:           http://localhost:3000 (admin/unykorn)" -ForegroundColor White
Write-Host "   • Explorer:          http://localhost:3001" -ForegroundColor White
Write-Host "   • IPFS Gateway:      http://localhost:8081" -ForegroundColor White
Write-Host ""
Write-Host "🧠 AI Systems:" -ForegroundColor Cyan
Write-Host "   • AI Policy RL:       Q-Learning reinforcement learning" -ForegroundColor White
Write-Host "   • AI Fee Optimizer:   Correlation & elasticity analysis" -ForegroundColor White
Write-Host "   • AI Orchestrator:    Central coordinator & session state" -ForegroundColor White
Write-Host "   • Autonomous Minter:  Continuous USS NFT generation" -ForegroundColor White
Write-Host ""
Write-Host "📊 Copilot Context:" -ForegroundColor Cyan
Write-Host "   • GET http://localhost:8790/ai/context/copilot" -ForegroundColor White
Write-Host "   • Session State: AI_SESSION_STATE.json" -ForegroundColor White
Write-Host ""
Write-Host "🎯 Next Steps:" -ForegroundColor Yellow
Write-Host "   1. Wait 30 seconds for services to start" -ForegroundColor White
Write-Host "   2. Check health: docker-compose -f docker-compose.ai-full.yml ps" -ForegroundColor White
Write-Host "   3. View logs: docker-compose -f docker-compose.ai-full.yml logs -f" -ForegroundColor White
Write-Host "   4. Test AI: Invoke-RestMethod http://localhost:8790/health" -ForegroundColor White
Write-Host "   5. Monitor mints: Get-Content .\ipfs-mints\blockchain-log.jsonl -Wait" -ForegroundColor White
Write-Host ""
} catch {
    Write-Host "[❌] Deployment failed: $_" -ForegroundColor Red
    exit 1
}
