import { useState } from 'react'
import Head from 'next/head'
import { loadStripe } from '@stripe/stripe-js'
import axios from 'axios'

const stripePromise = loadStripe(process.env.NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY!)

const CREDIT_TIERS = [
  {
    name: 'Startup',
    min_usd: 5000,
    max_usd: 9999,
    credits: 500000,
    bonus: 0,
    description: 'Perfect for early-stage projects',
  },
  {
    name: 'Growth',
    min_usd: 10000,
    max_usd: 24999,
    credits: 1000000,
    bonus: 0,
    description: 'Scale your operations',
  },
  {
    name: 'Scale',
    min_usd: 25000,
    max_usd: 49999,
    credits: 2500000,
    bonus: 5,
    description: '5% bonus credits included',
  },
  {
    name: 'Enterprise',
    min_usd: 50000,
    max_usd: 100000,
    credits: 5000000,
    bonus: 10,
    description: '10% bonus credits included',
  },
]

export default function Home() {
  const [selectedTier, setSelectedTier] = useState<number | null>(null)
  const [customAmount, setCustomAmount] = useState('')
  const [ownerAddress, setOwnerAddress] = useState('')
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState('')

  const calculateCredits = (usd: number) => {
    const baseCredits = usd * 100
    let bonus = 0
    if (usd >= 50000) bonus = 10
    else if (usd >= 25000) bonus = 5
    const bonusCredits = Math.floor((baseCredits * bonus) / 100)
    return { base: baseCredits, bonus: bonusCredits, total: baseCredits + bonusCredits }
  }

  const handlePurchase = async () => {
    if (!ownerAddress) {
      setError('Please enter your wallet address')
      return
    }

    const amount = selectedTier !== null 
      ? CREDIT_TIERS[selectedTier].min_usd 
      : parseInt(customAmount)

    if (!amount || amount < 5000 || amount > 100000) {
      setError('Amount must be between $5,000 and $100,000')
      return
    }

    setLoading(true)
    setError('')

    try {
      // Create Stripe checkout session
      const { data } = await axios.post('/api/create-checkout-session', {
        amount_usd: amount,
        owner: ownerAddress,
      })

      // Redirect to Stripe Checkout
      const stripe = await stripePromise
      await stripe?.redirectToCheckout({ sessionId: data.sessionId })
    } catch (err: any) {
      setError(err.response?.data?.error || 'Payment failed')
      setLoading(false)
    }
  }

  const credits = selectedTier !== null
    ? calculateCredits(CREDIT_TIERS[selectedTier].min_usd)
    : customAmount
    ? calculateCredits(parseInt(customAmount))
    : null

  return (
    <>
      <Head>
        <title>HandshakeCredits | Token Sale</title>
        <meta name="description" content="Purchase HandshakeCredits for Handshake AI ecosystem" />
      </Head>

      <div className="container">
        <header>
          <h1>🟣 HandshakeCredits Token Sale</h1>
          <p className="subtitle">Prepaid utility credits convertible to HSK token after 18 months</p>
        </header>

        <section className="info-box">
          <h2>What are HandshakeCredits?</h2>
          <ul>
            <li>✅ <strong>Prepaid utility credits</strong> (not securities)</li>
            <li>✅ <strong>1 credit = $0.01</strong> USD value</li>
            <li>✅ <strong>Redeemable</strong> for Handshake AI services (Notary, IP Registration, PoF, Liquidity Vaults)</li>
            <li>✅ <strong>Convertible to HSK token</strong> after 18 months at oracle price</li>
            <li>✅ <strong>Non-transferable</strong> during lock period (compliance-safe)</li>
            <li>✅ <strong>Bonus credits</strong> for larger purchases (5-10%)</li>
          </ul>
        </section>

        <section className="tiers">
          <h2>Select Your Tier</h2>
          <div className="tier-grid">
            {CREDIT_TIERS.map((tier, idx) => (
              <div
                key={idx}
                className={`tier-card ${selectedTier === idx ? 'selected' : ''}`}
                onClick={() => {
                  setSelectedTier(idx)
                  setCustomAmount('')
                }}
              >
                <h3>{tier.name}</h3>
                <div className="price">${tier.min_usd.toLocaleString()}</div>
                <div className="credits">{(tier.credits / 1000).toFixed(0)}K credits</div>
                {tier.bonus > 0 && <div className="bonus">+{tier.bonus}% bonus</div>}
                <p>{tier.description}</p>
              </div>
            ))}
          </div>
        </section>

        <section className="custom-amount">
          <h3>Or Enter Custom Amount</h3>
          <input
            type="number"
            placeholder="Enter USD amount (5,000 - 100,000)"
            value={customAmount}
            onChange={(e) => {
              setCustomAmount(e.target.value)
              setSelectedTier(null)
            }}
            min="5000"
            max="100000"
          />
          {credits && (
            <div className="credit-breakdown">
              <div>Base Credits: <strong>{credits.base.toLocaleString()}</strong></div>
              {credits.bonus > 0 && <div>Bonus Credits: <strong>+{credits.bonus.toLocaleString()}</strong></div>}
              <div className="total">Total Credits: <strong>{credits.total.toLocaleString()}</strong></div>
            </div>
          )}
        </section>

        <section className="checkout">
          <h3>Checkout</h3>
          <input
            type="text"
            placeholder="Your wallet address (e.g., investor_001.vault)"
            value={ownerAddress}
            onChange={(e) => setOwnerAddress(e.target.value)}
            className="wallet-input"
          />

          {credits && (
            <div className="summary">
              <div className="summary-row">
                <span>Amount:</span>
                <span><strong>${(selectedTier !== null ? CREDIT_TIERS[selectedTier].min_usd : parseInt(customAmount)).toLocaleString()}</strong></span>
              </div>
              <div className="summary-row">
                <span>Credits:</span>
                <span><strong>{credits.total.toLocaleString()}</strong></span>
              </div>
              <div className="summary-row">
                <span>Conversion Eligible:</span>
                <span><strong>18 months</strong></span>
              </div>
            </div>
          )}

          {error && <div className="error">{error}</div>}

          <button
            onClick={handlePurchase}
            disabled={loading || !credits || !ownerAddress}
            className="buy-button"
          >
            {loading ? 'Processing...' : 'Purchase with Stripe'}
          </button>

          <p className="legal">
            By purchasing, you agree to the <a href="/terms">Terms of Service</a>.
            Credits are non-refundable and non-transferable during lock period.
          </p>
        </section>

        <style jsx>{`
          .container {
            max-width: 1200px;
            margin: 0 auto;
            padding: 40px 20px;
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
          }
          header {
            text-align: center;
            margin-bottom: 60px;
          }
          h1 {
            font-size: 48px;
            margin-bottom: 10px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
          }
          .subtitle {
            font-size: 18px;
            color: #666;
          }
          .info-box {
            background: #f8f9fa;
            padding: 30px;
            border-radius: 12px;
            margin-bottom: 40px;
          }
          .info-box h2 {
            margin-top: 0;
          }
          .info-box ul {
            list-style: none;
            padding: 0;
          }
          .info-box li {
            padding: 8px 0;
            font-size: 16px;
          }
          .tier-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 20px;
            margin-bottom: 40px;
          }
          .tier-card {
            background: white;
            border: 2px solid #e0e0e0;
            border-radius: 12px;
            padding: 30px;
            text-align: center;
            cursor: pointer;
            transition: all 0.3s;
          }
          .tier-card:hover {
            border-color: #667eea;
            transform: translateY(-5px);
            box-shadow: 0 10px 30px rgba(102, 126, 234, 0.2);
          }
          .tier-card.selected {
            border-color: #667eea;
            background: linear-gradient(135deg, #667eea10 0%, #764ba210 100%);
          }
          .tier-card h3 {
            margin-top: 0;
            color: #667eea;
          }
          .price {
            font-size: 32px;
            font-weight: bold;
            margin: 15px 0;
          }
          .credits {
            font-size: 18px;
            color: #666;
            margin-bottom: 10px;
          }
          .bonus {
            display: inline-block;
            background: #10b981;
            color: white;
            padding: 4px 12px;
            border-radius: 20px;
            font-size: 14px;
            margin-bottom: 10px;
          }
          .custom-amount {
            margin-bottom: 40px;
          }
          .custom-amount input {
            width: 100%;
            padding: 15px;
            font-size: 16px;
            border: 2px solid #e0e0e0;
            border-radius: 8px;
            margin-bottom: 20px;
          }
          .credit-breakdown {
            background: #f8f9fa;
            padding: 20px;
            border-radius: 8px;
            text-align: center;
          }
          .credit-breakdown .total {
            font-size: 24px;
            color: #667eea;
            margin-top: 10px;
            padding-top: 10px;
            border-top: 2px solid #e0e0e0;
          }
          .checkout {
            background: white;
            border: 2px solid #667eea;
            border-radius: 12px;
            padding: 40px;
          }
          .wallet-input {
            width: 100%;
            padding: 15px;
            font-size: 16px;
            border: 2px solid #e0e0e0;
            border-radius: 8px;
            margin-bottom: 30px;
          }
          .summary {
            background: #f8f9fa;
            padding: 20px;
            border-radius: 8px;
            margin-bottom: 30px;
          }
          .summary-row {
            display: flex;
            justify-content: space-between;
            padding: 10px 0;
            font-size: 18px;
          }
          .buy-button {
            width: 100%;
            padding: 20px;
            font-size: 20px;
            font-weight: bold;
            color: white;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            border: none;
            border-radius: 8px;
            cursor: pointer;
            transition: all 0.3s;
          }
          .buy-button:hover:not(:disabled) {
            transform: translateY(-2px);
            box-shadow: 0 10px 30px rgba(102, 126, 234, 0.4);
          }
          .buy-button:disabled {
            opacity: 0.5;
            cursor: not-allowed;
          }
          .error {
            background: #fee;
            color: #c00;
            padding: 15px;
            border-radius: 8px;
            margin-bottom: 20px;
            text-align: center;
          }
          .legal {
            text-align: center;
            color: #666;
            font-size: 14px;
            margin-top: 20px;
          }
          .legal a {
            color: #667eea;
            text-decoration: none;
          }
        `}</style>
      </div>
    </>
  )
}
