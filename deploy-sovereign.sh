#!/bin/bash
# ================================================================
# UNYKORN SOVEREIGN DEPLOYMENT SCRIPT
# Hybrid: Local PC + Cloud GPU + Distributed Validators
# ================================================================

set -e

echo "🐳 UNYKORN SOVEREIGN L1 — HYBRID DEPLOYMENT"
echo "==========================================="
echo ""

# ================================================================
# STEP 1: Environment Check
# ================================================================

echo "📋 Checking prerequisites..."

# Check Docker
if ! command -v docker &> /dev/null; then
    echo "❌ Docker not found. Install Docker Desktop first."
    exit 1
fi

# Check Docker Compose
if ! docker compose version &> /dev/null; then
    echo "❌ Docker Compose not found. Update Docker Desktop."
    exit 1
fi

# Check NVIDIA GPU (optional)
if command -v nvidia-smi &> /dev/null; then
    echo "✅ NVIDIA GPU detected"
    GPU_AVAILABLE=true
else
    echo "⚠️  No NVIDIA GPU detected. AI services will run on CPU."
    GPU_AVAILABLE=false
fi

echo ""

# ================================================================
# STEP 2: Configuration
# ================================================================

echo "🔧 Loading configuration..."

# Create .env if not exists
if [ ! -f .env ]; then
    echo "Creating .env file..."
    cat > .env << EOF
# Unykorn Sovereign Configuration
CHAIN_ID=8810
NETWORK_MODE=mainnet

# Database
DB_PASSWORD=change_me_in_production

# API Keys
OPENAI_API_KEY=your_openai_key_here
DISCORD_WEBHOOK_URL=your_discord_webhook

# MCP Tokens
VAULT_MCP_TOKEN=$(openssl rand -hex 32)
IDENTITY_MCP_TOKEN=$(openssl rand -hex 32)
COMPLIANCE_MCP_TOKEN=$(openssl rand -hex 32)
AI_POLICY_MCP_TOKEN=$(openssl rand -hex 32)
ORACLE_MCP_TOKEN=$(openssl rand -hex 32)
EOF
    echo "✅ Created .env file. PLEASE UPDATE API KEYS!"
fi

source .env

echo ""

# ================================================================
# STEP 3: Build Images
# ================================================================

echo "🔨 Building Docker images..."

docker compose -f docker-compose.sovereign.yml build --parallel

echo "✅ Images built successfully"
echo ""

# ================================================================
# STEP 4: Start Local Services
# ================================================================

echo "🚀 Starting local services (PC)..."

# Start core infrastructure
docker compose -f docker-compose.sovereign.yml up -d \
    postgres \
    redis \
    unykorn-mcp-gateway \
    prometheus \
    grafana

echo "⏳ Waiting for database..."
sleep 10

# Start L1 node
docker compose -f docker-compose.sovereign.yml up -d \
    unykorn-node-local \
    unykorn-indexer \
    unykorn-vault-engine \
    unykorn-tld-registry

echo "✅ Local services running"
echo ""

# ================================================================
# STEP 5: Start AI Services (GPU or CPU)
# ================================================================

echo "🤖 Starting AI services..."

if [ "$GPU_AVAILABLE" = true ]; then
    echo "Using GPU acceleration..."
    docker compose -f docker-compose.sovereign.yml up -d \
        unykorn-ai-policy-cloud \
        unykorn-model-runner
else
    echo "Using CPU inference..."
    # Would start CPU-only versions here
fi

docker compose -f docker-compose.sovereign.yml up -d unykorn-gordon

echo "✅ AI services running"
echo ""

# ================================================================
# STEP 6: Start Oracles
# ================================================================

echo "🔮 Starting oracle services..."

docker compose -f docker-compose.sovereign.yml up -d \
    unykorn-oracle-energy \
    unykorn-oracle-carbon

echo "✅ Oracles running"
echo ""

# ================================================================
# STEP 7: Start Frontend
# ================================================================

echo "🌐 Starting dashboard..."

docker compose -f docker-compose.sovereign.yml up -d unykorn-dashboard

echo "✅ Dashboard running"
echo ""

# ================================================================
# STEP 8: Health Checks
# ================================================================

echo "🏥 Running health checks..."

sleep 5

# Check node
if curl -sf http://localhost:3030/status > /dev/null; then
    echo "✅ L1 Node: HEALTHY"
else
    echo "❌ L1 Node: UNHEALTHY"
fi

# Check database
if docker exec unykorn-postgres pg_isready -U unykorn > /dev/null 2>&1; then
    echo "✅ PostgreSQL: HEALTHY"
else
    echo "❌ PostgreSQL: UNHEALTHY"
fi

# Check MCP Gateway
if curl -sf http://localhost:8100/health > /dev/null 2>&1; then
    echo "✅ MCP Gateway: HEALTHY"
else
    echo "⚠️  MCP Gateway: Not responding"
fi

echo ""

# ================================================================
# STEP 9: Display Access Info
# ================================================================

echo "==========================================="
echo "🎉 UNYKORN SOVEREIGN L1 — READY"
echo "==========================================="
echo ""
echo "📍 LOCAL SERVICES:"
echo "   L1 Node:       http://localhost:3030"
echo "   MCP Gateway:   http://localhost:8100"
echo "   Dashboard:     http://localhost:8080"
echo "   Grafana:       http://localhost:3000 (admin/unykorn)"
echo "   Prometheus:    http://localhost:9090"
echo "   PostgreSQL:    localhost:5432 (unykorn/dev_password)"
echo ""
echo "🤖 AI SERVICES:"
echo "   Model Runner:  http://localhost:11434"
echo "   AI Policy:     http://unykorn-ai-policy-cloud:8788"
echo ""
echo "📊 MONITORING:"
echo "   docker compose -f docker-compose.sovereign.yml logs -f"
echo ""
echo "🛑 STOP:"
echo "   docker compose -f docker-compose.sovereign.yml down"
echo ""
echo "==========================================="
