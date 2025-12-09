# 🚀 HANDSHAKECREDITS REVENUE ENGINE - DEPLOYMENT GUIDE

## ✅ WHAT'S BEEN BUILT (Phase 1 Complete)

### 🟣 L1 Credit Ledger System
**Location**: `system-modules/credit-ledger/`

**Features**:
- ✅ Credit purchase with bonus tiers (5-10% for $25K-$100K)
- ✅ Credit consumption tracking (per-service deduction)
- ✅ 18-month conversion lock with HSK token conversion
- ✅ Full transaction history
- ✅ Admin mint capability
- ✅ PostgreSQL persistence

**Database Tables**:
- `credit_balances` - User credit balances
- `credit_transactions` - Full transaction log
- `service_rates` - Configurable pricing

**RPC Endpoints** (port 3030):
```
POST   /credits/purchase             - Purchase credits (Stripe/USDC)
GET    /credits/balance/:owner_id    - Get credit balance
POST   /credits/consume              - Consume credits for services
POST   /credits/convert              - Convert to HSK token (after 18 months)
GET    /credits/transactions/:owner  - Get transaction history
POST   /credits/admin/mint           - Admin mint credits
```

### 💳 Stripe Token Sale Frontend
**Location**: `revenue-services/token-sale/`

**Pages**:
- ✅ `/` - Purchase page with tier selection
- ✅ `/success` - Payment confirmation
- ✅ `/dashboard?owner=vault_address` - Investor dashboard

**API Routes**:
- ✅ `/api/create-checkout-session` - Create Stripe payment
- ✅ `/api/stripe-webhook` - Handle payment confirmations

**Features**:
- 4 purchase tiers ($5K-$100K)
- Custom amount input
- Real-time credit calculation
- Conversion progress tracker
- Transaction history viewer

### 🐳 Docker Configuration
- ✅ Token sale service added to `docker-compose.yml`
- ✅ Production Dockerfile created
- ✅ Environment variable templates

---

## 🏃 QUICKSTART (Get Revenue Engine Running)

### Step 1: Run Database Migrations

```powershell
cd "C:\Users\Kevan\uny-L1 Rust"

# Run migrations
docker compose exec unykorn-postgres psql -U unykorn -d unykorn_indexer -f /migrations/004_credit_ledger.sql
```

### Step 2: Set Up Stripe Credentials

```powershell
# Create .env file for token sale
cd revenue-services\token-sale
Copy-Item .env.example .env
```

Edit `.env` and add your Stripe test keys from https://dashboard.stripe.com/test/apikeys

### Step 3: Install Token Sale Dependencies

```powershell
cd "C:\Users\Kevan\uny-L1 Rust\revenue-services\token-sale"
npm install
```

### Step 4: Start Services

```powershell
cd "C:\Users\Kevan\uny-L1 Rust"

# Start L1 + Token Sale
docker compose up -d unykorn-postgres unykorn-node token-sale
```

### Step 5: Test Purchase Flow

1. **Navigate to Token Sale**: http://localhost:3100
2. **Select Tier**: Click "Startup" ($5,000)
3. **Enter Wallet**: `investor_001.vault`
4. **Use Test Card**: `4242 4242 4242 4242`
5. **View Dashboard**: http://localhost:3100/dashboard?owner=investor_001.vault

---

## 📊 REVENUE PROJECTIONS

### Conservative (Month 1): $100K
- 10 investors × $10K = $100,000 raised

### Optimistic (Month 1): $500K
- 25 investors × $20K = $500,000 raised

### Target (90 Days): $1.5M
- 50 investors × $30K avg = $1,500,000 raised

---

## 🎯 NEXT: Phase 2 - PoF/Liquidity Engine

**Build**: Days 4-8
**Revenue**: $74K/month recurring
**Services**: PoF certificates, liquidity vaults, settlement contracts

---

**🟣 Target: $100K-$500K by Dec 25, 2025**
