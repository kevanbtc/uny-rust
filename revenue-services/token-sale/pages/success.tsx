import { useEffect, useState } from 'react'
import { useRouter } from 'next/router'
import Link from 'next/link'

export default function Success() {
  const router = useRouter()
  const { session_id, owner } = router.query
  const [loading, setLoading] = useState(true)
  const [error, setError] = useState('')

  useEffect(() => {
    if (session_id && owner) {
      // Optionally verify payment status
      setTimeout(() => setLoading(false), 2000)
    }
  }, [session_id, owner])

  if (loading) {
    return (
      <div className="container">
        <div className="loader">
          <div className="spinner"></div>
          <h2>Processing your purchase...</h2>
          <p>Credits are being minted to your vault</p>
        </div>
        <style jsx>{`
          .container {
            display: flex;
            justify-content: center;
            align-items: center;
            min-height: 100vh;
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
          }
          .loader {
            text-align: center;
          }
          .spinner {
            width: 60px;
            height: 60px;
            border: 6px solid #f3f3f3;
            border-top: 6px solid #667eea;
            border-radius: 50%;
            animation: spin 1s linear infinite;
            margin: 0 auto 30px;
          }
          @keyframes spin {
            0% { transform: rotate(0deg); }
            100% { transform: rotate(360deg); }
          }
        `}</style>
      </div>
    )
  }

  return (
    <div className="container">
      <div className="success-box">
        <div className="icon">✅</div>
        <h1>Purchase Successful!</h1>
        <p>Your HandshakeCredits have been minted to:</p>
        <div className="owner-box">{owner}</div>

        <div className="next-steps">
          <h3>What's Next?</h3>
          <ul>
            <li>✅ Credits are immediately available for use</li>
            <li>✅ Use credits for Notary, IP Registration, PoF, Liquidity Services</li>
            <li>✅ Convertible to HSK token after <strong>18 months</strong></li>
            <li>✅ Track your balance in the investor dashboard</li>
          </ul>
        </div>

        <div className="actions">
          <Link href={`/dashboard?owner=${owner}`}>
            <button className="dashboard-button">View Dashboard</button>
          </Link>
          <Link href="/">
            <button className="home-button">Buy More Credits</button>
          </Link>
        </div>

        <div className="receipt">
          <p>Session ID: <code>{session_id}</code></p>
          <p>Receipt sent to your email</p>
        </div>
      </div>

      <style jsx>{`
        .container {
          max-width: 800px;
          margin: 0 auto;
          padding: 40px 20px;
          font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif;
        }
        .success-box {
          background: white;
          border: 2px solid #10b981;
          border-radius: 12px;
          padding: 60px;
          text-align: center;
        }
        .icon {
          font-size: 80px;
          margin-bottom: 20px;
        }
        h1 {
          color: #10b981;
          margin-bottom: 20px;
        }
        .owner-box {
          background: #f8f9fa;
          padding: 20px;
          border-radius: 8px;
          font-family: monospace;
          font-size: 18px;
          margin: 30px 0;
          word-break: break-all;
        }
        .next-steps {
          text-align: left;
          background: #f8f9fa;
          padding: 30px;
          border-radius: 8px;
          margin: 30px 0;
        }
        .next-steps ul {
          list-style: none;
          padding: 0;
        }
        .next-steps li {
          padding: 8px 0;
          font-size: 16px;
        }
        .actions {
          display: flex;
          gap: 20px;
          justify-content: center;
          margin: 40px 0;
        }
        .dashboard-button, .home-button {
          padding: 15px 40px;
          font-size: 18px;
          font-weight: bold;
          border: none;
          border-radius: 8px;
          cursor: pointer;
          transition: all 0.3s;
        }
        .dashboard-button {
          background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
          color: white;
        }
        .home-button {
          background: white;
          color: #667eea;
          border: 2px solid #667eea;
        }
        button:hover {
          transform: translateY(-2px);
          box-shadow: 0 10px 30px rgba(102, 126, 234, 0.3);
        }
        .receipt {
          margin-top: 40px;
          padding-top: 30px;
          border-top: 2px solid #e0e0e0;
          color: #666;
          font-size: 14px;
        }
        .receipt code {
          background: #f8f9fa;
          padding: 2px 8px;
          border-radius: 4px;
          font-size: 12px;
        }
      `}</style>
    </div>
  )
}
