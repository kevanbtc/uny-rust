# ================================================================
# UNYKORN SOVEREIGN DEPLOYMENT (PowerShell)
# Hybrid: Local PC + Cloud GPU + Distributed Validators
# ================================================================

Write-Host "🐳 UNYKORN SOVEREIGN L1 — HYBRID DEPLOYMENT" -ForegroundColor Cyan
Write-Host "===========================================" -ForegroundColor Cyan
Write-Host ""

# ================================================================
# STEP 1: Environment Check
# ================================================================

Write-Host "📋 Checking prerequisites..." -ForegroundColor Yellow

# Check Docker
if (-not (Get-Command docker -ErrorAction SilentlyContinue)) {
    Write-Host "❌ Docker not found. Install Docker Desktop first." -ForegroundColor Red
    exit 1
}

# Check Docker Compose
try {
    docker compose version | Out-Null
} catch {
    Write-Host "❌ Docker Compose not found. Update Docker Desktop." -ForegroundColor Red
    exit 1
}

Write-Host "✅ Docker and Docker Compose found" -ForegroundColor Green
Write-Host ""

# ================================================================
# STEP 2: Configuration
# ================================================================

Write-Host "🔧 Loading configuration..." -ForegroundColor Yellow

# Create .env if not exists
if (-not (Test-Path .env)) {
    Write-Host "Creating .env file..." -ForegroundColor Yellow
    @"
# Unykorn Sovereign Configuration
CHAIN_ID=8810
NETWORK_MODE=mainnet

# Database
DB_PASSWORD=change_me_in_production

# API Keys
OPENAI_API_KEY=your_openai_key_here
DISCORD_WEBHOOK_URL=your_discord_webhook

# MCP Tokens (auto-generated)
VAULT_MCP_TOKEN=$([System.Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes((New-Guid).ToString())))
IDENTITY_MCP_TOKEN=$([System.Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes((New-Guid).ToString())))
COMPLIANCE_MCP_TOKEN=$([System.Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes((New-Guid).ToString())))
AI_POLICY_MCP_TOKEN=$([System.Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes((New-Guid).ToString())))
ORACLE_MCP_TOKEN=$([System.Convert]::ToBase64String([System.Text.Encoding]::UTF8.GetBytes((New-Guid).ToString())))
"@ | Out-File -FilePath .env -Encoding utf8
    Write-Host "✅ Created .env file. PLEASE UPDATE API KEYS!" -ForegroundColor Green
}

Write-Host ""

# ================================================================
# STEP 3: Build Images
# ================================================================

Write-Host "🔨 Building Docker images..." -ForegroundColor Yellow

docker compose -f docker-compose.sovereign.yml build --parallel

if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Build failed" -ForegroundColor Red
    exit 1
}

Write-Host "✅ Images built successfully" -ForegroundColor Green
Write-Host ""

# ================================================================
# STEP 4: Start Local Services
# ================================================================

Write-Host "🚀 Starting local services (PC)..." -ForegroundColor Yellow

# Start core infrastructure
docker compose -f docker-compose.sovereign.yml up -d `
    postgres `
    redis `
    unykorn-mcp-gateway `
    prometheus `
    grafana

Write-Host "⏳ Waiting for database..." -ForegroundColor Yellow
Start-Sleep -Seconds 10

# Start L1 node
docker compose -f docker-compose.sovereign.yml up -d `
    unykorn-node-local `
    unykorn-indexer `
    unykorn-vault-engine `
    unykorn-tld-registry

Write-Host "✅ Local services running" -ForegroundColor Green
Write-Host ""

# ================================================================
# STEP 5: Start AI Services
# ================================================================

Write-Host "🤖 Starting AI services..." -ForegroundColor Yellow

docker compose -f docker-compose.sovereign.yml up -d `
    unykorn-ai-policy-cloud `
    unykorn-model-runner `
    unykorn-gordon

Write-Host "✅ AI services running" -ForegroundColor Green
Write-Host ""

# ================================================================
# STEP 6: Start Oracles
# ================================================================

Write-Host "🔮 Starting oracle services..." -ForegroundColor Yellow

docker compose -f docker-compose.sovereign.yml up -d `
    unykorn-oracle-energy `
    unykorn-oracle-carbon

Write-Host "✅ Oracles running" -ForegroundColor Green
Write-Host ""

# ================================================================
# STEP 7: Start Frontend
# ================================================================

Write-Host "🌐 Starting dashboard..." -ForegroundColor Yellow

docker compose -f docker-compose.sovereign.yml up -d unykorn-dashboard

Write-Host "✅ Dashboard running" -ForegroundColor Green
Write-Host ""

# ================================================================
# STEP 8: Health Checks
# ================================================================

Write-Host "🏥 Running health checks..." -ForegroundColor Yellow

Start-Sleep -Seconds 5

# Check node
try {
    $response = Invoke-WebRequest -Uri "http://localhost:3030/status" -Method GET -TimeoutSec 5
    if ($response.StatusCode -eq 200) {
        Write-Host "✅ L1 Node: HEALTHY" -ForegroundColor Green
    }
} catch {
    Write-Host "❌ L1 Node: UNHEALTHY" -ForegroundColor Red
}

# Check database
try {
    docker exec unykorn-postgres pg_isready -U unykorn | Out-Null
    Write-Host "✅ PostgreSQL: HEALTHY" -ForegroundColor Green
} catch {
    Write-Host "❌ PostgreSQL: UNHEALTHY" -ForegroundColor Red
}

# Check MCP Gateway
try {
    $response = Invoke-WebRequest -Uri "http://localhost:8100/health" -Method GET -TimeoutSec 5
    Write-Host "✅ MCP Gateway: HEALTHY" -ForegroundColor Green
} catch {
    Write-Host "⚠️  MCP Gateway: Not responding" -ForegroundColor Yellow
}

Write-Host ""

# ================================================================
# STEP 9: Display Access Info
# ================================================================

Write-Host "===========================================" -ForegroundColor Cyan
Write-Host "🎉 UNYKORN SOVEREIGN L1 — READY" -ForegroundColor Cyan
Write-Host "===========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "📍 LOCAL SERVICES:" -ForegroundColor White
Write-Host "   L1 Node:       http://localhost:3030" -ForegroundColor Gray
Write-Host "   MCP Gateway:   http://localhost:8100" -ForegroundColor Gray
Write-Host "   Dashboard:     http://localhost:8080" -ForegroundColor Gray
Write-Host "   Grafana:       http://localhost:3000 (admin/unykorn)" -ForegroundColor Gray
Write-Host "   Prometheus:    http://localhost:9090" -ForegroundColor Gray
Write-Host "   PostgreSQL:    localhost:5432 (unykorn/dev_password)" -ForegroundColor Gray
Write-Host ""
Write-Host "🤖 AI SERVICES:" -ForegroundColor White
Write-Host "   Model Runner:  http://localhost:11434" -ForegroundColor Gray
Write-Host "   AI Policy:     (internal)" -ForegroundColor Gray
Write-Host ""
Write-Host "📊 MONITORING:" -ForegroundColor White
Write-Host "   docker compose -f docker-compose.sovereign.yml logs -f" -ForegroundColor Gray
Write-Host ""
Write-Host "🛑 STOP:" -ForegroundColor White
Write-Host "   docker compose -f docker-compose.sovereign.yml down" -ForegroundColor Gray
Write-Host ""
Write-Host "===========================================" -ForegroundColor Cyan
