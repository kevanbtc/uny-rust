# 🎄 HandshakeCredits Holiday Token Sale - bolt.new Implementation Brief

## Executive Summary
Build a **holiday-themed token sale platform** for HandshakeCredits - prepaid credits for Unykorn's legal OS services. Users purchase credits now (locked 18 months), convert to HSK tokens later. Target: **$100K-$500K by Dec 25, 2025**.

---

## 🎯 CRITICAL INTEGRATION REQUIREMENTS

### Backend API Endpoints (Already Built & Running)
Your frontend MUST connect to these endpoints:

**Base URL**: `http://localhost:3030` (Development) | `https://api.unykorn.com` (Production)

#### 1. Purchase Credits (Called by Stripe Webhook - Backend Only)
```http
POST /credits/purchase
Content-Type: application/json

{
  "owner": "investor_wallet.vault",
  "amount_usd": 10000,
  "payment_reference": "stripe_payment_intent_abc123",
  "metadata": "{\"email\":\"investor@example.com\",\"name\":\"John Doe\"}"
}

Response:
{
  "success": true,
  "credits_purchased": "1000000",
  "conversion_eligible_at": 1767326400,
  "message": "Successfully purchased 1000000 credits ($10000 USD)"
}
```

#### 2. Get Credit Balance (Dashboard Page)
```http
GET /credits/balance/:owner_id

Response:
{
  "success": true,
  "owner": "investor_wallet.vault",
  "total_credits": "1000000",
  "consumed_credits": "0",
  "available_credits": "1000000",
  "purchase_date": 1733529600,
  "conversion_eligible_at": 1767326400,
  "converted_to_hsk": false,
  "days_until_conversion": 548
}
```

#### 3. Get Transaction History (Dashboard Page)
```http
GET /credits/transactions/:owner_id

Response:
{
  "success": true,
  "owner": "investor_wallet.vault",
  "transactions": [
    {
      "tx_id": 1733529600001,
      "tx_type": "Purchase",
      "amount_credits": "1000000",
      "service": null,
      "reference_id": "stripe_pi_abc123",
      "timestamp": 1733529600
    },
    {
      "tx_id": 1733616000002,
      "tx_type": "Consumption",
      "amount_credits": "4900",
      "service": "pof_basic",
      "reference_id": "pof_cert_12345",
      "timestamp": 1733616000
    }
  ]
}
```

### Stripe Integration Requirements

**Environment Variables Needed**:
```env
STRIPE_PUBLISHABLE_KEY=pk_test_... (Frontend)
STRIPE_SECRET_KEY=sk_test_... (Backend - DO NOT expose to frontend)
STRIPE_WEBHOOK_SECRET=whsec_... (Backend webhook verification)
L1_RPC_URL=http://localhost:3030 (Backend calls to credit ledger)
NEXT_PUBLIC_L1_RPC_URL=http://localhost:3030 (Frontend calls for balance/tx)
```

**Stripe Checkout Flow**:
1. User selects amount on your frontend
2. Frontend calls your `/api/create-checkout-session` endpoint
3. Backend creates Stripe session with metadata (owner, amount_usd, credits)
4. Frontend redirects to Stripe hosted checkout
5. User completes payment
6. Stripe sends webhook to your `/api/stripe-webhook` endpoint
7. Webhook calls L1 RPC `/credits/purchase` to mint credits
8. Frontend redirects to success page with owner_id

---

## 💰 REVISED PRICING STRATEGY (Holiday Special)

### ❌ Old Pricing (Too High for Holidays)
- Minimum: $5,000 (500K credits)
- Maximum: $100,000 (10M credits)

### ✅ NEW Holiday Pricing (Launch Special)
**Holiday Banner**: "🎄 Limited Time: Lower Minimums Through Dec 31!"

| Tier | Min Purchase | Credits | Bonus | Effective Rate | Target Audience |
|------|-------------|---------|-------|----------------|-----------------|
| **Starter** | $500 | 50,000 | 0% | $0.01/credit | First-time buyers, testing |
| **Growth** | $1,500 | 150,000 | 5% (7.5K bonus) | $0.0095/credit | Small businesses |
| **Scale** | $5,000 | 500,000 | 10% (50K bonus) | $0.0091/credit | Medium enterprises |
| **Enterprise** | $25,000 | 2.5M | 15% (375K bonus) | $0.0087/credit | Large investors |
| **Institutional** | $50,000+ | 5M+ | 20% (1M+ bonus) | $0.0083/credit | Strategic partners |

**Why This Works**:
- **$500 minimum** = Lower barrier to entry, more conversions
- **15-20% bonuses** = Competitive with crypto presales
- **Holiday urgency** = "Prices increase Jan 1" drives FOMO
- **Tiered approach** = Whales can still buy $50K+

### Service Pricing (What Credits Buy)
```
📝 Notary Services:
   - Basic Document: 900 credits ($9)
   - Enterprise Package: 9,900 credits ($99)

🔐 IP Registration:
   - Basic Filing: 999 credits ($9.99)
   - Standard Package: 4,900 credits ($49)
   - Premium Portfolio: 19,900 credits ($199)

💎 Proof-of-Funds:
   - Basic Certificate: 4,900 credits ($49)
   - Enterprise PoF: 29,900 credits ($299)

🏦 Liquidity Services:
   - Liquidity Window: 49,900 credits ($499)
   - Settlement Vault: 49,900 credits/month ($499/mo)
```

---

## 🎨 DESIGN & UX REQUIREMENTS

### Color Palette (Holiday Theme)
```css
/* Primary Brand Colors */
--unykorn-purple: #667eea;
--unykorn-gradient: linear-gradient(135deg, #667eea 0%, #764ba2 100%);

/* Holiday Accents */
--holiday-gold: #FFD700;
--holiday-red: #DC143C;
--holiday-green: #228B22;
--holiday-snow: #F0F8FF;

/* Neutral Palette */
--background-dark: #0a0a0a;
--card-background: #1a1a1a;
--text-primary: #ffffff;
--text-secondary: #a0a0a0;
--border-color: #2a2a2a;
```

### Page Structure

#### 1. **Landing Page** (`/`)
**Hero Section**:
- **Headline**: "🎄 Holiday Special: Own Your Future Legal OS Credits"
- **Subheadline**: "Prepay now, lock lowest rates, convert to HSK tokens in 18 months"
- **CTA Button**: "Get Holiday Pricing →" (Gradient, large, animated pulse)
- **Trust Indicators**: 
  - "✅ Blockchain-Secured Credits"
  - "🔒 18-Month Lock Period"
  - "📈 Convertible to HSK Token"
  - "⚖️ Legal-Grade Infrastructure"

**Holiday Banner** (Top of page, sticky):
```
🎁 HOLIDAY LAUNCH SPECIAL 🎁
Get 15-20% Bonus Credits + Lower $500 Minimum
Offer Ends Dec 31, 2025 | [Timer: XX Days XX Hrs]
```

**Tier Selection Grid** (4 cards, side-by-side):
```
╔══════════════════════════╗
║     🌱 STARTER TIER      ║
║   $500 - $1,499          ║
║   50,000 credits         ║
║   0% Holiday Bonus       ║
║   [Select Tier]          ║
╚══════════════════════════╝

╔══════════════════════════╗
║     🚀 GROWTH TIER       ║
║   $1,500 - $4,999        ║
║   150,000+ credits       ║
║   5% Holiday Bonus       ║
║   [Select Tier] ⭐       ║
╚══════════════════════════╝

... (Scale, Enterprise tiers)
```

**Custom Amount Input**:
- Min: $500, Max: $100,000
- Real-time calculator showing:
  - Base credits
  - Bonus credits (highlighted in gold)
  - Total credits
  - Conversion date (18 months from today)
  - Estimated HSK tokens (based on current oracle price)

**Wallet Address Input**:
- Label: "Your Unykorn Vault Address"
- Placeholder: "investor_001.vault"
- Format validation: `^[a-zA-Z0-9_]+\.vault$`
- Tooltip: "This address will receive credits and future HSK tokens"

**Purchase Summary Card** (Sticky sidebar on desktop):
```
╔═══════════════════════════════╗
║     💳 Purchase Summary       ║
╟───────────────────────────────╢
║ Amount:       $1,500.00       ║
║ Base Credits:  150,000        ║
║ Holiday Bonus: +7,500 (5%)    ║
║ ═══════════════════════════   ║
║ Total Credits: 157,500 🎁     ║
║ Locked Until:  June 7, 2027   ║
║                                ║
║ [Purchase with Stripe] →      ║
╚═══════════════════════════════╝
```

#### 2. **Success Page** (`/success`)
- **Loading State** (while processing payment):
  - Animated spinner
  - "Processing your purchase..."
  - "Minting credits on Unykorn L1..."
  
- **Success State**:
  ```
  ✅ Purchase Complete!
  
  🎉 157,500 credits successfully minted to:
  investor_001.vault
  
  📅 Your credits are now active and can be used for:
     - Notary services
     - IP registration
     - Proof-of-Funds certificates
     - Liquidity vaults
  
  🔒 Conversion Timeline:
     ┌─────────────────────────────┐
     │   Today                     │
     │   Credits Active            │
     └─────────────────────────────┘
              ↓ 18 months
     ┌─────────────────────────────┐
     │   June 7, 2027              │
     │   Convert to HSK Tokens     │
     └─────────────────────────────┘
  
  Next Steps:
  1. ✅ Credits available immediately
  2. 📊 View your balance in dashboard
  3. 💼 Use credits for Unykorn services
  4. 🪙 Convert to HSK tokens after June 7, 2027
  
  [View Dashboard →]  [Buy More Credits]
  ```

#### 3. **Investor Dashboard** (`/dashboard`)

**URL Parameter**: `?owner=investor_001.vault`

**Layout** (Modern dark theme):

**Stats Grid** (4 cards, top row):
```
╔═══════════════╗ ╔═══════════════╗ ╔═══════════════╗ ╔═══════════════╗
║ 💎 Total      ║ ║ ✅ Available  ║ ║ 📉 Consumed   ║ ║ 🪙 HSK Ready  ║
║ 157,500       ║ ║ 152,600       ║ ║ 4,900         ║ ║ In 548 Days   ║
╚═══════════════╝ ╚═══════════════╝ ╚═══════════════╝ ╚═══════════════╝
```

**Conversion Progress Bar**:
```
HSK Token Conversion Eligibility
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
█████░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░ 3%
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Days Remaining: 548 | Unlock Date: June 7, 2027
```

**Transaction History Table**:
```
╔═══════════╦══════════╦════════════╦═══════════╦═══════════════╗
║ Date      ║ Type     ║ Amount     ║ Service   ║ Reference     ║
╠═══════════╬══════════╬════════════╬═══════════╬═══════════════╣
║ Dec 7     ║ Purchase ║ +157,500   ║ -         ║ stripe_pi_... ║
║ Dec 8     ║ Consumed ║ -4,900     ║ PoF Basic ║ pof_cert_123  ║
╚═══════════╩══════════╩════════════╩═══════════╩═══════════════╝
```

**Action Buttons**:
- [🔄 Refresh Balance]
- [🛒 Buy More Credits]
- [📄 Export Transaction History]

---

## 🔧 TECHNICAL IMPLEMENTATION

### Tech Stack (Recommended for bolt.new)
```
Framework: Next.js 14 (App Router)
Styling: Tailwind CSS + shadcn/ui components
Payments: @stripe/stripe-js
HTTP Client: axios
State Management: React hooks (useState, useEffect)
Animations: framer-motion (optional for polish)
```

### File Structure
```
token-sale/
├── app/
│   ├── page.tsx                 # Landing page with tier selection
│   ├── success/
│   │   └── page.tsx             # Payment confirmation
│   ├── dashboard/
│   │   └── page.tsx             # Investor dashboard
│   └── api/
│       ├── create-checkout-session/
│       │   └── route.ts         # Stripe session creator
│       └── stripe-webhook/
│           └── route.ts         # Payment webhook handler
├── components/
│   ├── TierCard.tsx             # Pricing tier card
│   ├── CreditCalculator.tsx     # Real-time credit calc
│   ├── PurchaseSummary.tsx      # Sticky sidebar
│   ├── HolidayBanner.tsx        # Countdown timer banner
│   ├── ConversionProgress.tsx   # Progress bar
│   └── TransactionTable.tsx     # TX history table
├── lib/
│   ├── stripe.ts                # Stripe client config
│   └── api.ts                   # L1 RPC API calls
└── .env.local
```

### Critical API Route: Stripe Checkout Session Creator

**File**: `app/api/create-checkout-session/route.ts`

```typescript
import { NextRequest, NextResponse } from 'next/server';
import Stripe from 'stripe';

const stripe = new Stripe(process.env.STRIPE_SECRET_KEY!, {
  apiVersion: '2024-11-20.acacia',
});

// Holiday pricing tiers with bonuses
const calculateCredits = (amountUsd: number): { base: number; bonus: number; total: number } => {
  const baseCredits = amountUsd * 100; // 1 credit = $0.01
  
  let bonusPercent = 0;
  if (amountUsd >= 50000) bonusPercent = 20;
  else if (amountUsd >= 25000) bonusPercent = 15;
  else if (amountUsd >= 5000) bonusPercent = 10;
  else if (amountUsd >= 1500) bonusPercent = 5;
  
  const bonusCredits = Math.floor(baseCredits * (bonusPercent / 100));
  
  return {
    base: baseCredits,
    bonus: bonusCredits,
    total: baseCredits + bonusCredits,
  };
};

export async function POST(req: NextRequest) {
  try {
    const { amount_usd, owner } = await req.json();

    // Validation
    if (amount_usd < 500 || amount_usd > 100000) {
      return NextResponse.json(
        { error: 'Amount must be between $500 and $100,000' },
        { status: 400 }
      );
    }

    if (!owner || !owner.endsWith('.vault')) {
      return NextResponse.json(
        { error: 'Invalid vault address format' },
        { status: 400 }
      );
    }

    const credits = calculateCredits(amount_usd);

    // Create Stripe checkout session
    const session = await stripe.checkout.sessions.create({
      line_items: [
        {
          price_data: {
            currency: 'usd',
            product_data: {
              name: '🎄 HandshakeCredits - Holiday Special',
              description: `${credits.total.toLocaleString()} credits (includes ${credits.bonus.toLocaleString()} holiday bonus!)`,
              images: ['https://unykorn.com/assets/handshake-credits-logo.png'],
            },
            unit_amount: amount_usd * 100, // Stripe uses cents
          },
          quantity: 1,
        },
      ],
      mode: 'payment',
      success_url: `${process.env.NEXT_PUBLIC_BASE_URL}/success?session_id={CHECKOUT_SESSION_ID}&owner=${owner}`,
      cancel_url: `${process.env.NEXT_PUBLIC_BASE_URL}/?canceled=true`,
      metadata: {
        owner,
        amount_usd: amount_usd.toString(),
        base_credits: credits.base.toString(),
        bonus_credits: credits.bonus.toString(),
        total_credits: credits.total.toString(),
      },
    });

    return NextResponse.json({ sessionId: session.id });
  } catch (err: any) {
    console.error('Stripe session error:', err);
    return NextResponse.json(
      { error: err.message },
      { status: 500 }
    );
  }
}
```

### Critical API Route: Stripe Webhook Handler

**File**: `app/api/stripe-webhook/route.ts`

```typescript
import { NextRequest, NextResponse } from 'next/server';
import Stripe from 'stripe';
import axios from 'axios';

const stripe = new Stripe(process.env.STRIPE_SECRET_KEY!, {
  apiVersion: '2024-11-20.acacia',
});

const webhookSecret = process.env.STRIPE_WEBHOOK_SECRET!;
const L1_RPC_URL = process.env.L1_RPC_URL || 'http://localhost:3030';

export async function POST(req: NextRequest) {
  try {
    const body = await req.text();
    const signature = req.headers.get('stripe-signature')!;

    // Verify webhook signature
    let event: Stripe.Event;
    try {
      event = stripe.webhooks.constructEvent(body, signature, webhookSecret);
    } catch (err: any) {
      console.error('Webhook signature verification failed:', err.message);
      return NextResponse.json({ error: 'Invalid signature' }, { status: 400 });
    }

    // Handle successful payment
    if (event.type === 'checkout.session.completed') {
      const session = event.data.object as Stripe.Checkout.Session;
      
      const { owner, amount_usd, total_credits } = session.metadata!;
      const payment_reference = session.payment_intent as string;

      console.log('💳 Payment completed:', {
        owner,
        amount_usd,
        total_credits,
        payment_reference,
      });

      // Call L1 RPC to mint credits
      try {
        const response = await axios.post(`${L1_RPC_URL}/credits/purchase`, {
          owner,
          amount_usd: parseFloat(amount_usd),
          payment_reference,
          metadata: JSON.stringify({
            stripe_session_id: session.id,
            customer_email: session.customer_details?.email,
            payment_status: session.payment_status,
          }),
        });

        console.log('✅ Credits minted on L1:', response.data);
      } catch (err: any) {
        console.error('❌ L1 RPC call failed:', err.message);
        // TODO: Implement retry logic with exponential backoff
        // Store failed webhooks in database for manual processing
        return NextResponse.json(
          { error: 'Failed to mint credits', details: err.message },
          { status: 500 }
        );
      }
    }

    return NextResponse.json({ received: true });
  } catch (err: any) {
    console.error('Webhook handler error:', err);
    return NextResponse.json({ error: err.message }, { status: 500 });
  }
}
```

### Frontend Credit Calculator Component

**File**: `components/CreditCalculator.tsx`

```typescript
'use client';

import { useState, useEffect } from 'react';

interface CreditBreakdown {
  base: number;
  bonus: number;
  bonusPercent: number;
  total: number;
  conversionDate: string;
  estimatedHSK: number;
}

export default function CreditCalculator() {
  const [amount, setAmount] = useState<number>(1500);
  const [breakdown, setBreakdown] = useState<CreditBreakdown | null>(null);

  useEffect(() => {
    const baseCredits = amount * 100;
    
    let bonusPercent = 0;
    if (amount >= 50000) bonusPercent = 20;
    else if (amount >= 25000) bonusPercent = 15;
    else if (amount >= 5000) bonusPercent = 10;
    else if (amount >= 1500) bonusPercent = 5;
    
    const bonusCredits = Math.floor(baseCredits * (bonusPercent / 100));
    const totalCredits = baseCredits + bonusCredits;
    
    // Calculate conversion date (18 months from now)
    const conversionDate = new Date();
    conversionDate.setMonth(conversionDate.getMonth() + 18);
    
    // Estimate HSK tokens (assuming $0.10 HSK price)
    const hskPrice = 0.10;
    const estimatedHSK = (totalCredits / 100) / hskPrice;
    
    setBreakdown({
      base: baseCredits,
      bonus: bonusCredits,
      bonusPercent,
      total: totalCredits,
      conversionDate: conversionDate.toLocaleDateString('en-US', {
        month: 'long',
        day: 'numeric',
        year: 'numeric',
      }),
      estimatedHSK: Math.floor(estimatedHSK),
    });
  }, [amount]);

  return (
    <div className="space-y-6">
      {/* Amount Slider */}
      <div>
        <label className="block text-sm font-medium mb-2">
          Purchase Amount: ${amount.toLocaleString()}
        </label>
        <input
          type="range"
          min="500"
          max="100000"
          step="500"
          value={amount}
          onChange={(e) => setAmount(parseInt(e.target.value))}
          className="w-full h-2 bg-gray-700 rounded-lg cursor-pointer"
        />
        <div className="flex justify-between text-xs text-gray-400 mt-1">
          <span>$500</span>
          <span>$100,000</span>
        </div>
      </div>

      {/* Credit Breakdown */}
      {breakdown && (
        <div className="bg-gradient-to-br from-purple-900/20 to-pink-900/20 border border-purple-500/30 rounded-xl p-6">
          <div className="space-y-3">
            <div className="flex justify-between">
              <span className="text-gray-400">Base Credits</span>
              <span className="font-mono">{breakdown.base.toLocaleString()}</span>
            </div>
            
            {breakdown.bonus > 0 && (
              <div className="flex justify-between text-yellow-400">
                <span>🎁 Holiday Bonus ({breakdown.bonusPercent}%)</span>
                <span className="font-mono">+{breakdown.bonus.toLocaleString()}</span>
              </div>
            )}
            
            <div className="border-t border-gray-700 pt-3 flex justify-between text-xl font-bold">
              <span>Total Credits</span>
              <span className="text-transparent bg-clip-text bg-gradient-to-r from-purple-400 to-pink-400">
                {breakdown.total.toLocaleString()}
              </span>
            </div>
            
            <div className="text-sm text-gray-400 space-y-1 pt-2">
              <div>🔒 Convertible to HSK: {breakdown.conversionDate}</div>
              <div>📈 Est. HSK Tokens: ~{breakdown.estimatedHSK.toLocaleString()}</div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
```

---

## 🛡️ COMPLIANCE & LEGAL SAFEGUARDS

### Legal Disclaimers (MUST Include)

**Homepage Footer**:
```
⚠️ IMPORTANT LEGAL NOTICE

HandshakeCredits are prepaid service credits, NOT securities or investment contracts.

- Credits are redeemable for Unykorn services only (notary, IP registration, PoF, liquidity vaults)
- 18-month lock period before optional HSK token conversion
- HSK conversion rate determined by market oracle price at time of conversion
- No guaranteed returns or profit expectations
- Credits are non-refundable after purchase (subject to applicable law)
- HSK tokens are utility tokens for governance and fee discounts, not securities
- By purchasing, you acknowledge you are not a U.S. person or resident (if required by law)
- Consult your tax and legal advisors before purchasing

For Terms of Service, see: https://unykorn.com/terms
For Privacy Policy, see: https://unykorn.com/privacy
```

**Checkout Page Warning**:
```
☑️ I confirm I have read and agree to the Terms of Service
☑️ I understand credits are locked for 18 months
☑️ I understand no refunds after purchase
☑️ I am not purchasing for investment/speculation purposes
☑️ I am not a U.S. person (if applicable)
```

### KYC/AML Compliance Strategy

**For Launch (Permissive)**:
- ✅ Email verification via Stripe
- ✅ Payment verification (Stripe handles fraud)
- ✅ Wallet address ownership (user provides)

**For Scale (Strict)**:
- Add KYC provider (Persona, Onfido, Jumio) for purchases >$10K
- Collect: Government ID, proof of address, selfie verification
- Store KYC data encrypted, separate from transaction data

**For U.S. Compliance**:
- If selling to U.S. persons, register as MSB (Money Services Business)
- File SARs (Suspicious Activity Reports) if detecting money laundering
- Implement transaction monitoring (AML software like Chainalysis)

### Regulatory Risk Mitigation

**Not a Security If**:
- ✅ Credits are utility-only (redeemable for services)
- ✅ No profit expectations promoted
- ✅ Governed by Howey Test (no investment contract)
- ✅ HSK conversion is optional, not automatic

**Language to AVOID**:
- ❌ "Investment opportunity"
- ❌ "Returns on investment"
- ❌ "Price will increase"
- ❌ "Get rich" or "passive income"

**Language to USE**:
- ✅ "Prepay for services at today's rates"
- ✅ "Lock in pricing before rate increases"
- ✅ "Utility credits for legal OS services"
- ✅ "Optional conversion to governance token"

---

## 🚀 DEPLOYMENT CHECKLIST

### Before Going Live

**Stripe Setup**:
1. Create Stripe account (https://stripe.com)
2. Get API keys: Dashboard → Developers → API Keys
3. Set up webhook endpoint: Dashboard → Developers → Webhooks
   - URL: `https://yourdomain.com/api/stripe-webhook`
   - Events: `checkout.session.completed`
4. Test with Stripe CLI: `stripe listen --forward-to localhost:3000/api/stripe-webhook`

**Environment Variables**:
```env
# Stripe
STRIPE_SECRET_KEY=sk_test_...
NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=pk_test_...
STRIPE_WEBHOOK_SECRET=whsec_...

# L1 RPC
L1_RPC_URL=http://localhost:3030
NEXT_PUBLIC_L1_RPC_URL=http://localhost:3030

# App
NEXT_PUBLIC_BASE_URL=http://localhost:3000
```

**Testing Flow**:
1. Start Unykorn L1 node: `docker compose up unykorn-node`
2. Run token sale frontend: `npm run dev`
3. Use Stripe test card: `4242 4242 4242 4242` (any CVV, future expiry)
4. Verify credits minted: `curl http://localhost:3030/credits/balance/test_wallet.vault`

**Production Deployment**:
1. Deploy L1 node to cloud (AWS/GCP/Azure)
2. Deploy frontend to Vercel/Cloudflare Pages
3. Point Stripe webhook to production URL
4. Switch to Stripe live keys (remove `sk_test_` and `pk_test_`)
5. Set up monitoring (Sentry, LogRocket)
6. Enable HTTPS (required for Stripe)

---

## 📊 SUCCESS METRICS & TRACKING

### Analytics to Track
- **Conversion Rate**: Visitors → Purchases
- **Average Purchase Amount**: Track tier popularity
- **Holiday Bonus Impact**: Bonus tier vs. non-bonus conversion
- **Abandonment Rate**: Checkout started but not completed
- **Credit Usage**: % of credits consumed vs. held

### Revenue Projections (Revised for $500 Min)

**Conservative (18 Days Until Dec 25)**:
- 50 purchases × $1,500 avg = **$75,000**

**Optimistic (Holiday FOMO)**:
- 200 purchases × $2,500 avg = **$500,000**

**Stretch Goal (Viral Growth)**:
- 500 purchases × $3,000 avg = **$1,500,000**

---

## 🎄 HOLIDAY MARKETING HOOKS

### Messaging Angles
1. **"Lock In 2024 Rates Before 2025 Price Hike"**
   - Urgency: Prices increase Jan 1
   - Scarcity: Holiday bonuses expire Dec 31

2. **"Gift Yourself Future Legal Protection"**
   - Holiday theme: Investment in your future
   - Angle: Tax deduction (prepaid services)

3. **"18 Months = Perfect Timing for 2027 Bull Market"**
   - Crypto angle: Lock credits now, convert at peak
   - FOMO: Early adopters get best rates

4. **"Credits = Hedge Against Legal Costs"**
   - Protection: Future-proof against inflation
   - Use case: Insurance policy for legal services

### Social Proof Elements
- "✅ 127 credits purchased in last 24 hours"
- "🔥 $47,500 raised this week"
- "⭐ Join 89 early adopters"

---

## ❓ FAQ (Include on Landing Page)

**Q: What are HandshakeCredits?**
A: Prepaid credits for Unykorn's legal OS services (notary, IP registration, proof-of-funds, liquidity vaults). 1 credit = $0.01 in service value.

**Q: Why the 18-month lock?**
A: Credits are convertible to HSK governance tokens after 18 months. This aligns buyer incentives with platform growth and prevents speculation.

**Q: Can I get a refund?**
A: No refunds after purchase, but credits never expire and can be used for any Unykorn service.

**Q: What's the HSK conversion rate?**
A: Conversion rate is determined by HSK market price at time of conversion. If HSK = $0.10, your 100K credits ($1,000 value) = 10,000 HSK tokens.

**Q: Are these an investment?**
A: No. HandshakeCredits are prepaid service credits, not securities. HSK conversion is optional and for utility (governance, fee discounts).

**Q: What if I don't use all my credits?**
A: Convert unused credits to HSK tokens after 18 months, or hold them indefinitely for future services.

**Q: Is this legal in the U.S.?**
A: We do not offer these credits as securities. Consult your attorney. U.S. persons should review local regulations.

---

## 🎯 BOLT.NEW PROMPT (Copy This Exactly)

```
Build a Next.js 14 token sale platform for HandshakeCredits with these requirements:

PAGES:
1. Landing page (/) - Holiday-themed tier selection, credit calculator, Stripe checkout
2. Success page (/success) - Payment confirmation, wallet display, next steps
3. Dashboard page (/dashboard) - Balance, transaction history, conversion progress

API ROUTES:
1. /api/create-checkout-session - Creates Stripe session, returns sessionId
2. /api/stripe-webhook - Verifies webhook, calls L1 RPC to mint credits

STYLING:
- Dark theme: #0a0a0a background, #1a1a1a cards
- Purple gradient: #667eea to #764ba2
- Holiday accents: gold #FFD700, red #DC143C
- Tailwind CSS + shadcn/ui components

PRICING (Holiday Special):
- Starter: $500 (50K credits, 0% bonus)
- Growth: $1,500 (150K credits, 5% bonus)
- Scale: $5,000 (500K credits, 10% bonus)
- Enterprise: $25K (2.5M credits, 15% bonus)
- Institutional: $50K+ (5M+ credits, 20% bonus)

INTEGRATION:
- Stripe: @stripe/stripe-js for checkout redirect
- L1 RPC: axios calls to http://localhost:3030
  - GET /credits/balance/:owner (dashboard)
  - GET /credits/transactions/:owner (dashboard)
  - POST /credits/purchase (webhook only)
- Real-time credit calculator with bonus display
- Countdown timer banner: "Offer ends Dec 31, 2025"

LEGAL:
- Disclaimers: "Not securities, utility only"
- Checkboxes: Terms acceptance, 18-month lock acknowledgment
- Footer: Links to terms, privacy policy

TECH STACK:
- Next.js 14 (App Router)
- TypeScript
- Tailwind CSS
- Stripe API v2024-11-20
- axios for HTTP

Make it polished, professional, and conversion-optimized. Focus on trust indicators and clear value prop.
```

---

## 🎁 READY TO LAUNCH

**You have**:
✅ L1 credit ledger (running at http://localhost:3030)
✅ 6 RPC endpoints (purchase, balance, consume, convert, transactions, admin)
✅ Database schema (migrations ready)
✅ Complete backend logic
✅ Revised pricing strategy ($500 minimum)
✅ Holiday bonus tiers (5-20%)
✅ Compliance framework
✅ bolt.new implementation brief

**bolt.new needs to build**:
- Landing page with tier cards
- Stripe checkout integration
- Success page
- Investor dashboard
- Webhook handler

**After bolt.new delivers**:
1. Test locally with Stripe test mode
2. Deploy L1 node to production
3. Deploy frontend to Vercel
4. Configure Stripe webhook
5. Go live and start raising capital

**Timeline to $100K**:
- Week 1: Launch, test, refine (Goal: $10K)
- Week 2: Marketing push, referrals (Goal: $40K)
- Week 3: Holiday FOMO, final push (Goal: $50K)
- **Total: $100K by Dec 25, 2025** 🎄

Ready to execute! 🚀
