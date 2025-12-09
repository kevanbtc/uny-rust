import { useEffect, useState } from 'react'
import { useRouter } from 'next/router'
import axios from 'axios'
import Head from 'next/head'

const L1_RPC_URL = process.env.NEXT_PUBLIC_L1_RPC_URL || 'http://localhost:3030'

interface CreditBalance {
  success: boolean
  owner: string
  total_credits: string
  consumed_credits: string
  available_credits: string
  purchase_date: number
  conversion_eligible_at: number
  converted_to_hsk: boolean
  days_until_conversion: number
}

interface CreditTransaction {
  tx_id: number
  tx_type: string
  amount_credits: string
  service: string | null
  reference_id: string | null
  timestamp: number
}

export default function Dashboard() {
  const router = useRouter()
  const { owner } = router.query

  const [balance, setBalance] = useState<CreditBalance | null>(null)
  const [transactions, setTransactions] = useState<CreditTransaction[]>([])
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')

  useEffect(() => {
    if (owner) {
      fetchBalance()
      fetchTransactions()
    }
  }, [owner])

  const fetchBalance = async () => {
    try {
      const { data } = await axios.get(`${L1_RPC_URL}/credits/balance/${owner}`)
      setBalance(data)
      setLoading(false)
    } catch (err: any) {
      setError('Failed to fetch balance')
      setLoading(false)
    }
  }

  const fetchTransactions = async () => {
    try {
      const { data } = await axios.get(`${L1_RPC_URL}/credits/transactions/${owner}`)
      setTransactions(data.transactions || [])
    } catch (err: any) {
      console.error('Failed to fetch transactions:', err)
    }
  }

  const formatNumber = (str: string) => {
    return parseInt(str).toLocaleString()
  }

  const formatDate = (timestamp: number) => {
    return new Date(timestamp * 1000).toLocaleDateString('en-US', {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
    })
  }

  const conversionProgress = balance 
    ? Math.min(100, Math.max(0, 100 - (balance.days_until_conversion / 548) * 100))
    : 0

  if (loading) {
    return (
      <div className="container">
        <div className="loader">
          <div className="spinner"></div>
          <p>Loading dashboard...</p>
        </div>
      </div>
    )
  }

  if (error || !balance || !balance.success) {
    return (
      <div className="container">
        <div className="error-box">
          <h2>❌ No Credits Found</h2>
          <p>No HandshakeCredits balance for: <code>{owner}</code></p>
          <button onClick={() => router.push('/')}>Purchase Credits</button>
        </div>
      </div>
    )
  }

  return (
    <>
      <Head>
        <title>Investor Dashboard | HandshakeCredits</title>
      </Head>

      <div className="container">
        <header>
          <h1>🟣 Investor Dashboard</h1>
          <div className="owner-badge">{balance.owner}</div>
        </header>

        <div className="stats-grid">
          <div className="stat-card">
            <div className="stat-label">Total Credits</div>
            <div className="stat-value">{formatNumber(balance.total_credits)}</div>
            <div className="stat-usd">${(parseInt(balance.total_credits) / 100).toLocaleString()} USD value</div>
          </div>

          <div className="stat-card">
            <div className="stat-label">Available Credits</div>
            <div className="stat-value">{formatNumber(balance.available_credits)}</div>
            <div className="stat-usd">${(parseInt(balance.available_credits) / 100).toLocaleString()} remaining</div>
          </div>

          <div className="stat-card">
            <div className="stat-label">Consumed Credits</div>
            <div className="stat-value">{formatNumber(balance.consumed_credits)}</div>
            <div className="stat-usd">${(parseInt(balance.consumed_credits) / 100).toLocaleString()} used</div>
          </div>

          <div className="stat-card">
            <div className="stat-label">HSK Conversion</div>
            <div className="stat-value">
              {balance.converted_to_hsk ? '✅ Converted' : `${balance.days_until_conversion} days`}
            </div>
            <div className="stat-usd">
              {balance.converted_to_hsk ? 'Credits converted to HSK' : `Eligible ${formatDate(balance.conversion_eligible_at)}`}
            </div>
          </div>
        </div>

        {!balance.converted_to_hsk && (
          <div className="conversion-box">
            <h3>🎯 Conversion Progress</h3>
            <div className="progress-bar">
              <div className="progress-fill" style={{ width: `${conversionProgress}%` }}></div>
            </div>
            <p>
              <strong>{conversionProgress.toFixed(1)}%</strong> complete · 
              <strong> {balance.days_until_conversion} days</strong> until HSK conversion eligible
            </p>
            {balance.days_until_conversion === 0 && (
              <button className="convert-button">Convert to HSK Token</button>
            )}
          </div>
        )}

        <div className="transactions-section">
          <h3>📊 Transaction History</h3>
          {transactions.length === 0 ? (
            <p>No transactions yet</p>
          ) : (
            <div className="transaction-list">
              {transactions.map((tx) => (
                <div key={tx.tx_id} className="transaction-item">
                  <div className="tx-left">
                    <div className={`tx-type ${tx.tx_type.toLowerCase()}`}>{tx.tx_type}</div>
                    <div className="tx-date">{formatDate(tx.timestamp)}</div>
                  </div>
                  <div className="tx-right">
                    <div className="tx-amount">
                      {tx.tx_type === 'Consumption' ? '-' : '+'}{formatNumber(tx.amount_credits)} credits
                    </div>
                    {tx.service && <div className="tx-service">{tx.service}</div>}
                    {tx.reference_id && <div className="tx-ref">{tx.reference_id.substring(0, 20)}...</div>}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>

        <div className="actions">
          <button onClick={() => router.push('/')}>Buy More Credits</button>
          <button onClick={fetchBalance}>Refresh Balance</button>
        </div>

        <style jsx>{`
          .container {
            max-width: 1200px;
            margin: 0 auto;
            padding: 40px 20px;
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
          }
          header {
            text-align: center;
            margin-bottom: 40px;
          }
          h1 {
            font-size: 42px;
            margin-bottom: 15px;
          }
          .owner-badge {
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: white;
            padding: 10px 30px;
            border-radius: 25px;
            display: inline-block;
            font-family: monospace;
          }
          .stats-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
            gap: 20px;
            margin-bottom: 40px;
          }
          .stat-card {
            background: white;
            border: 2px solid #e0e0e0;
            border-radius: 12px;
            padding: 30px;
            text-align: center;
            transition: all 0.3s;
          }
          .stat-card:hover {
            border-color: #667eea;
            box-shadow: 0 10px 30px rgba(102, 126, 234, 0.2);
          }
          .stat-label {
            font-size: 14px;
            color: #666;
            text-transform: uppercase;
            letter-spacing: 1px;
            margin-bottom: 10px;
          }
          .stat-value {
            font-size: 36px;
            font-weight: bold;
            color: #667eea;
            margin-bottom: 5px;
          }
          .stat-usd {
            font-size: 14px;
            color: #888;
          }
          .conversion-box {
            background: linear-gradient(135deg, #667eea10 0%, #764ba210 100%);
            border: 2px solid #667eea;
            border-radius: 12px;
            padding: 30px;
            margin-bottom: 40px;
            text-align: center;
          }
          .progress-bar {
            width: 100%;
            height: 30px;
            background: #e0e0e0;
            border-radius: 15px;
            overflow: hidden;
            margin: 20px 0;
          }
          .progress-fill {
            height: 100%;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            transition: width 0.5s;
          }
          .convert-button {
            background: linear-gradient(135deg, #10b981 0%, #059669 100%);
            color: white;
            padding: 15px 40px;
            border: none;
            border-radius: 8px;
            font-size: 18px;
            font-weight: bold;
            cursor: pointer;
            margin-top: 20px;
          }
          .transactions-section {
            background: white;
            border: 2px solid #e0e0e0;
            border-radius: 12px;
            padding: 30px;
            margin-bottom: 40px;
          }
          .transaction-list {
            margin-top: 20px;
          }
          .transaction-item {
            display: flex;
            justify-content: space-between;
            align-items: center;
            padding: 20px;
            border-bottom: 1px solid #e0e0e0;
          }
          .transaction-item:last-child {
            border-bottom: none;
          }
          .tx-type {
            display: inline-block;
            padding: 5px 15px;
            border-radius: 20px;
            font-size: 12px;
            font-weight: bold;
            text-transform: uppercase;
            margin-bottom: 5px;
          }
          .tx-type.purchase {
            background: #10b981;
            color: white;
          }
          .tx-type.consumption {
            background: #ef4444;
            color: white;
          }
          .tx-type.conversion {
            background: #667eea;
            color: white;
          }
          .tx-date {
            font-size: 14px;
            color: #666;
          }
          .tx-amount {
            font-size: 20px;
            font-weight: bold;
            text-align: right;
          }
          .tx-service, .tx-ref {
            font-size: 12px;
            color: #888;
            text-align: right;
          }
          .actions {
            display: flex;
            gap: 20px;
            justify-content: center;
          }
          .actions button {
            padding: 15px 40px;
            font-size: 16px;
            font-weight: bold;
            border: 2px solid #667eea;
            background: white;
            color: #667eea;
            border-radius: 8px;
            cursor: pointer;
            transition: all 0.3s;
          }
          .actions button:hover {
            background: #667eea;
            color: white;
          }
          .loader {
            text-align: center;
            padding: 100px 0;
          }
          .spinner {
            width: 50px;
            height: 50px;
            border: 5px solid #f3f3f3;
            border-top: 5px solid #667eea;
            border-radius: 50%;
            animation: spin 1s linear infinite;
            margin: 0 auto 20px;
          }
          @keyframes spin {
            0% { transform: rotate(0deg); }
            100% { transform: rotate(360deg); }
          }
          .error-box {
            background: #fee;
            border: 2px solid #c00;
            border-radius: 12px;
            padding: 60px;
            text-align: center;
          }
          .error-box button {
            margin-top: 20px;
            padding: 15px 40px;
            background: #667eea;
            color: white;
            border: none;
            border-radius: 8px;
            font-size: 16px;
            cursor: pointer;
          }
        `}</style>
      </div>
    </>
  )
}
