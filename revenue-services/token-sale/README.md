# 🟣 HandshakeCredits Token Sale

**Prepaid utility credit system with 18-month HSK token conversion**

## 💰 Revenue Model

- **1 credit = $0.01 USD**
- **Min Purchase**: $5,000 (500K credits)
- **Max Purchase**: $100,000 (10M credits)
- **Bonus Tiers**:
  - $25K-$49K: +5% bonus credits
  - $50K-$100K: +10% bonus credits
- **Conversion**: User-initiated after 18 months to HSK token at oracle price

## 🚀 Quick Start

### 1. Install Dependencies

```bash
cd revenue-services/token-sale
npm install
```

### 2. Configure Environment

```bash
cp .env.example .env
```

Edit `.env` and add your Stripe keys:
- Get keys from https://dashboard.stripe.com/test/apikeys
- Create webhook endpoint at https://dashboard.stripe.com/webhooks
- Use webhook secret in `STRIPE_WEBHOOK_SECRET`

### 3. Start Development Server

```bash
npm run dev
```

Navigate to: http://localhost:3100

### 4. Test Stripe Checkout

Use Stripe test card:
- Card: `4242 4242 4242 4242`
- Exp: Any future date
- CVC: Any 3 digits
- ZIP: Any 5 digits

## 🔗 API Endpoints

**Frontend Routes:**
- `/` - Purchase credits (Stripe checkout)
- `/success` - Payment confirmation
- `/dashboard?owner=vault_address` - Investor dashboard

**Backend API:**
- `/api/create-checkout-session` - Create Stripe session
- `/api/stripe-webhook` - Handle payment confirmations

**L1 RPC Endpoints** (port 3030):
- `POST /credits/purchase` - Mint credits after payment
- `GET /credits/balance/:owner_id` - Get credit balance
- `POST /credits/consume` - Consume credits for services
- `POST /credits/convert` - Convert to HSK token (after 18 months)
- `GET /credits/transactions/:owner_id` - Get transaction history
- `POST /credits/admin/mint` - Admin mint credits

## 🧪 Testing Flow

### Step 1: Purchase Credits

```bash
curl -X POST http://localhost:3100/api/create-checkout-session \
  -H "Content-Type: application/json" \
  -d '{
    "amount_usd": 10000,
    "owner": "investor_001.vault"
  }'
```

### Step 2: Complete Stripe Payment

Navigate to returned `sessionId` URL and complete test payment.

### Step 3: Check Balance

```bash
curl http://localhost:3030/credits/balance/investor_001.vault
```

Response:
```json
{
  "success": true,
  "owner": "investor_001.vault",
  "total_credits": "1000000",
  "available_credits": "1000000",
  "consumed_credits": "0",
  "conversion_eligible_at": 1767326400,
  "days_until_conversion": 548
}
```

### Step 4: Consume Credits

```bash
curl -X POST http://localhost:3030/credits/consume \
  -H "Content-Type: application/json" \
  -d '{
    "owner": "investor_001.vault",
    "amount": "4900",
    "service": "pof_basic",
    "reference_id": "pof_cert_123",
    "metadata": "{\"amount_usd\": 1000000}"
  }'
```

### Step 5: View Dashboard

Navigate to: http://localhost:3100/dashboard?owner=investor_001.vault

## 📊 Credit Pricing

| Service | Credits | USD Equivalent |
|---------|---------|----------------|
| Notary Basic | 900 | $9 |
| Notary Enterprise | 9,900 | $99 |
| IP Registration Basic | 999 | $9.99 |
| IP Registration Standard | 4,900 | $49 |
| IP Registration Premium | 19,900 | $199 |
| Proof-of-Funds Basic | 4,900 | $49 |
| Proof-of-Funds Enterprise | 29,900 | $299 |
| Liquidity Window | 49,900 | $499 |
| Settlement Vault (Monthly) | 49,900 | $499 |

## 🎯 Revenue Projections

**Conservative (Month 1)**:
- 10 investors × $10K = $100K raised
- 10M credits minted

**Optimistic (Month 1)**:
- 25 investors × $20K = $500K raised
- 50M credits minted

**Target (90 days)**:
- 50 investors × $30K avg = $1.5M raised
- 150M credits in circulation

## 🔐 Security

- **Non-transferable** during 18-month lock period
- **Non-security** classification (prepaid utility, not profit-sharing)
- **Refund policy**: No refunds (prepaid credits)
- **Compliance**: SAFT-free, no legal opinions required
- **Audit trail**: All purchases logged on L1 with Stripe references

## 🛠️ Production Deployment

### Build for Production

```bash
npm run build
npm start
```

### Environment Variables (Production)

```
STRIPE_SECRET_KEY=sk_live_your_live_key
STRIPE_PUBLISHABLE_KEY=pk_live_your_live_key
STRIPE_WEBHOOK_SECRET=whsec_live_webhook_secret
L1_RPC_URL=https://rpc.handshake.ai
```

### Stripe Webhook Setup

1. Go to https://dashboard.stripe.com/webhooks
2. Add endpoint: `https://yourdomain.com/api/stripe-webhook`
3. Select events: `checkout.session.completed`
4. Copy webhook secret to `.env`

## 📈 Next Steps

1. ✅ **Phase 1 Complete**: HandshakeCredits token sale system
2. ⏳ **Phase 2**: Build PoF/Liquidity Engine (B2B revenue)
3. ⏳ **Phase 3**: Mobile IPChain app (consumer revenue)
4. ⏳ **Phase 4**: Deploy to production + Arweave backup

## 💡 Support

Questions? Contact: support@handshake.ai

---

**Built with ❤️ by the Handshake AI team**
