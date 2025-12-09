# 🔥 UNYKORN UNIFIED SOVEREIGN PLATFORM - BUILD & RUN GUIDE

Complete guide to build and deploy the full stack: Smart Contracts + L1 Node + Frontend.

---

## 📋 PREREQUISITES

### Required Software
- **Rust** (1.70+): `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- **Node.js** (18+): https://nodejs.org/
- **PostgreSQL** (14+): https://www.postgresql.org/download/
- **Docker** (optional): https://www.docker.com/get-started
- **Foundry** (for smart contracts): `curl -L https://foundry.paradigm.xyz | bash && foundryup`

### API Keys
- **OpenAI API Key**: From your message - `sk-proj-OMnNhFuCeJSf8bbVA61jGhG...`
- **Stripe Keys**: Get from https://dashboard.stripe.com/test/apikeys

---

## 🚀 QUICK START (5 Minutes)

### Step 1: Environment Setup

```bash
cd "C:\Users\Kevan\uny-L1 Rust"

# Copy environment template
cp .env.example .env

# The .env already has your OpenAI key, add Stripe keys:
# Edit .env and add:
STRIPE_SECRET_KEY=sk_test_your_stripe_secret_key
STRIPE_PUBLISHABLE_KEY=pk_test_your_stripe_publishable_key
STRIPE_WEBHOOK_SECRET=whsec_your_webhook_secret
```

### Step 2: Database Setup

```powershell
# Start PostgreSQL (if using Docker)
docker compose up -d unykorn-postgres

# Or use local PostgreSQL
# Create database
psql -U postgres -c "CREATE DATABASE unykorn_indexer;"

# Run migrations
psql -U postgres -d unykorn_indexer -f migrations/001_initial.sql
psql -U postgres -d unykorn_indexer -f migrations/002_integration.sql
psql -U postgres -d unykorn_indexer -f migrations/003_notary_ip.sql
psql -U postgres -d unykorn_indexer -f migrations/004_credit_ledger.sql
psql -U postgres -d unykorn_indexer -f migrations/005_tld_registry.sql
psql -U postgres -d unykorn_indexer -f migrations/006_affiliate_system.sql
psql -U postgres -d unykorn_indexer -f migrations/007_rwa_pof_vaults.sql
```

### Step 3: Build Smart Contracts

```bash
cd contracts

# Install dependencies
forge install OpenZeppelin/openzeppelin-contracts@v5.0.0

# Compile
forge build

# Test (optional)
forge test

# Deploy to local testnet (optional)
# Start Anvil: anvil
# Deploy: forge script script/Deploy.s.sol --rpc-url http://localhost:8545 --broadcast
```

### Step 4: Build L1 Node

```powershell
cd "C:\Users\Kevan\uny-L1 Rust"

# Build (this will take 5-10 minutes)
cargo build --release --bin node

# If build succeeds:
.\target\release\node.exe
```

### Step 5: Generate Frontend with bolt.new

1. Open https://bolt.new
2. Copy the **ENTIRE** master prompt from `UNIFIED_SOVEREIGN_SYSTEM.md` (Part 9: THE UNIFIED BOLT.NEW PROMPT)
3. Paste into bolt.new
4. Wait 5-10 minutes for generation
5. Download the generated project
6. Extract to `revenue-services/unified-frontend/`
7. Run:
   ```bash
   cd revenue-services/unified-frontend
   npm install
   npm run dev
   ```

---

## 🐳 DOCKER DEPLOYMENT (Production)

### Full Stack with Docker Compose

```powershell
# Build all services
docker compose build

# Start all services
docker compose up -d

# Check status
docker compose ps

# View logs
docker compose logs -f unykorn-node
docker compose logs -f token-sale
docker compose logs -f openai-mcp

# Stop all
docker compose down
```

### Service URLs
- **L1 Node RPC**: http://localhost:3030
- **Explorer**: http://localhost:3001
- **Frontend**: http://localhost:3100
- **OpenAI MCP**: http://localhost:3300
- **Prometheus**: http://localhost:9090
- **Grafana**: http://localhost:3002
- **PostgreSQL**: localhost:5432

---

## 🔧 DEVELOPMENT WORKFLOW

### 1. Smart Contract Development

```bash
cd contracts

# Edit contracts in src/
# - TLDRegistry.sol
# - AffiliateEngine.sol
# - CreditLedger.sol
# - etc.

# Compile
forge build

# Test
forge test -vvv

# Deploy to testnet
forge script script/Deploy.s.sol \
  --rpc-url $SEPOLIA_RPC_URL \
  --broadcast \
  --verify

# Copy deployed addresses to .env
# TLD_REGISTRY_ADDRESS=0x...
```

### 2. Backend API Development

```bash
# Edit handlers in node/src/
# - unified_handlers.rs (TLD, Affiliate, RWA, PoF)
# - main.rs (add routes)

# Build
cargo build --release --bin node

# Run with logging
RUST_LOG=debug ./target/release/node

# Test endpoints
curl http://localhost:3030/status
curl http://localhost:3030/tld/available
```

### 3. Frontend Development

```bash
cd revenue-services/unified-frontend

# Start dev server
npm run dev

# Build for production
npm run build

# Preview production build
npm run preview
```

---

## 📊 TESTING

### Unit Tests

```bash
# Rust tests
cargo test

# Smart contract tests
cd contracts && forge test
```

### Integration Tests

```bash
# Test credit purchase
curl -X POST http://localhost:3030/credits/purchase \
  -H "Content-Type: application/json" \
  -d '{
    "owner": "0x1234567890123456789012345678901234567890",
    "amount_usd": 5000,
    "payment_ref": "test_payment",
    "referrer": null
  }'

# Test TLD minting
curl -X POST http://localhost:3030/tld/mint \
  -H "Content-Type: application/json" \
  -d '{
    "tld_name": "agent",
    "owner_address": "0x1234567890123456789012345678901234567890",
    "tier": 1,
    "payment_method": "credits",
    "referrer_address": null
  }'
```

### OpenAI Integration Tests

```bash
# Test TLD suggestions
curl -X POST http://localhost:3030/ai/suggest-tlds \
  -H "Content-Type: application/json" \
  -d '{
    "industry": "AI",
    "keywords": "automation, robots, agents",
    "count": 5
  }'

# Test voice transcription
curl -X POST http://localhost:3030/ai/transcribe \
  -F "audio=@voice_sample.mp3"
```

---

## 🌐 DEPLOYMENT TO PRODUCTION

### 1. Deploy Smart Contracts to Mainnet

```bash
cd contracts

# Set production keys in .env
MAINNET_RPC_URL=https://ethereum.publicnode.com
PRIVATE_KEY=your_production_deployer_key

# Deploy
forge script script/Deploy.s.sol \
  --rpc-url $MAINNET_RPC_URL \
  --broadcast \
  --verify

# Update .env with mainnet addresses
```

### 2. Deploy Backend to Cloud

**Option A: AWS EC2**
```bash
# SSH into EC2
ssh -i your-key.pem ubuntu@your-ec2-ip

# Install dependencies
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
sudo apt install postgresql-client

# Clone repo
git clone your-repo-url
cd uny-L1-Rust

# Build
cargo build --release --bin node

# Run with systemd
sudo cp node.service /etc/systemd/system/
sudo systemctl enable node
sudo systemctl start node
```

**Option B: Docker + AWS ECS**
```bash
# Build image
docker build -t unykorn-node -f docker/Dockerfile.node .

# Push to ECR
aws ecr get-login-password --region us-east-1 | docker login --username AWS --password-stdin your-ecr-url
docker tag unykorn-node:latest your-ecr-url/unykorn-node:latest
docker push your-ecr-url/unykorn-node:latest

# Deploy to ECS (use ECS console or CLI)
```

### 3. Deploy Frontend to Vercel/Cloudflare

**Vercel:**
```bash
cd revenue-services/unified-frontend

# Install Vercel CLI
npm install -g vercel

# Deploy
vercel --prod

# Set environment variables in Vercel dashboard:
# - NEXT_PUBLIC_RPC_URL=https://your-node-url.com
# - NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=pk_live_...
```

**Cloudflare Pages:**
```bash
# Build
npm run build

# Deploy
npx wrangler pages publish .next
```

---

## 🔍 MONITORING

### Prometheus Metrics
- Visit http://localhost:9090
- Query examples:
  - `transactions_submitted_total`
  - `credits_minted_total`
  - `tlds_minted_total`

### Grafana Dashboards
- Visit http://localhost:3002
- Login: admin/admin
- Import dashboard from `monitoring/grafana/dashboards/`

### Application Logs
```bash
# Docker logs
docker compose logs -f unykorn-node

# Local logs
tail -f logs/node.log
```

---

## 🐛 TROUBLESHOOTING

### Build Errors

**Error: `no matching package found: credit_ledger`**
```bash
# Check Cargo.toml has correct path
credit-ledger = { path = "../system-modules/credit-ledger" }
```

**Error: `sqlx version mismatch`**
```bash
# Update all sqlx dependencies to 0.8
cargo update -p sqlx
```

### Runtime Errors

**Error: `OPENAI_API_KEY not set`**
```bash
# Check .env file exists and has key
echo $OPENAI_API_KEY
```

**Error: `Connection refused (database)`**
```bash
# Check PostgreSQL is running
docker compose ps unykorn-postgres
# Or: sudo systemctl status postgresql
```

**Error: `Port 3030 already in use`**
```bash
# Kill existing process
Get-Process | Where-Object {$_.ProcessName -like "*node*"} | Stop-Process
```

---

## 📈 REVENUE TRACKING

### Check System Stats
```bash
# Get credit balance
curl http://localhost:3030/credits/balance/0xYourAddress

# Get affiliate stats
curl http://localhost:3030/affiliate/stats/0xYourAddress

# Get TLD info
curl http://localhost:3030/tld/config/agent
```

### Database Queries
```sql
-- Total credits sold
SELECT SUM(total_credits) FROM credit_balances;

-- Total TLDs minted
SELECT COUNT(*) FROM tlds;

-- Affiliate earnings
SELECT address, total_earnings, rank FROM affiliates ORDER BY total_earnings DESC LIMIT 10;

-- Revenue by product type
SELECT product_type, SUM(amount_usd) FROM affiliate_purchases GROUP BY product_type;
```

---

## 🎯 NEXT STEPS

1. ✅ **Generate Frontend**: Paste bolt.new prompt and get complete UI
2. ✅ **Deploy Contracts**: Deploy to Sepolia testnet first
3. ✅ **Test E2E Flow**: Buy credits → Mint TLD → Verify affiliate payout
4. ✅ **Launch Marketing**: Share affiliate links, onboard TLD buyers
5. ✅ **Monitor Revenue**: Track sales in Grafana dashboard
6. ✅ **Scale Up**: Deploy to mainnet when ready

---

## 💰 REVENUE GOALS

- **Week 1**: $10K-$50K (Early adopters, TLD rush)
- **Week 2**: $50K-$100K (Affiliate momentum)
- **Dec 25**: $100K-$500K target
- **Year 1**: $1.6M+ combined revenue

---

## 📚 DOCUMENTATION

- **Smart Contracts**: See `contracts/README.md`
- **API Reference**: See `API_REFERENCE.md`
- **Unified System Spec**: See `UNIFIED_SOVEREIGN_SYSTEM.md`
- **bolt.new Prompt**: See `UNIFIED_SOVEREIGN_SYSTEM.md` Part 9

---

## 🆘 SUPPORT

- **Issues**: GitHub Issues
- **Discord**: Join Unykorn Discord
- **Docs**: https://docs.unykorn.network
- **Email**: support@unykorn.network

---

**LET'S BUILD AND LAUNCH! 🚀**
