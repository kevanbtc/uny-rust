'use client'

import { useState } from 'react'

interface TLD {
  name: string
  price: number
  description: string
  icon: string
  available: boolean
}

const AVAILABLE_TLDS: TLD[] = [
  { name: '.gold', price: 1000, description: 'Gold & Precious Metals', icon: '🥇', available: true },
  { name: '.reit', price: 1500, description: 'Real Estate Investment Trusts', icon: '🏢', available: true },
  { name: '.energy', price: 2000, description: 'Energy & Utilities', icon: '⚡', available: true },
  { name: '.carbon', price: 1200, description: 'Carbon Credits', icon: '🌱', available: true },
  { name: '.agent', price: 800, description: 'AI Agent Marketplace', icon: '🤖', available: true },
  { name: '.private', price: 5000, description: 'Private Banking', icon: '🔒', available: true },
  { name: '.vault', price: 3000, description: 'Digital Asset Vaults', icon: '🔐', available: true },
  { name: '.rwa', price: 2500, description: 'Real World Assets', icon: '💎', available: true },
  { name: '.oil', price: 1800, description: 'Oil & Gas', icon: '🛢️', available: true },
]

export default function TLDDemo() {
  const [selectedTLD, setSelectedTLD] = useState<TLD | null>(null)
  const [ownerAddress, setOwnerAddress] = useState('')
  const [minting, setMinting] = useState(false)
  const [mintSuccess, setMintSuccess] = useState<string | null>(null)

  const handleMint = async () => {
    if (!selectedTLD || !ownerAddress) return

    setMinting(true)
    setMintSuccess(null)

    // Simulate minting transaction
    await new Promise(resolve => setTimeout(resolve, 2000))

    const txHash = `0x${Math.random().toString(16).substring(2, 66)}`
    setMintSuccess(txHash)
    setMinting(false)
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-indigo-900 via-purple-900 to-pink-900">
      {/* Animated background */}
      <div className="fixed inset-0 overflow-hidden pointer-events-none">
        <div className="absolute -top-40 -right-40 w-80 h-80 bg-purple-500 rounded-full mix-blend-multiply filter blur-xl opacity-20 animate-blob"></div>
        <div className="absolute -bottom-40 -left-40 w-80 h-80 bg-pink-500 rounded-full mix-blend-multiply filter blur-xl opacity-20 animate-blob animation-delay-2000"></div>
        <div className="absolute top-1/2 left-1/2 w-80 h-80 bg-indigo-500 rounded-full mix-blend-multiply filter blur-xl opacity-20 animate-blob animation-delay-4000"></div>
      </div>

      <div className="relative z-10">
        {/* Header */}
        <header className="bg-black/30 backdrop-blur-md border-b border-purple-500/30">
          <div className="max-w-7xl mx-auto px-4 py-8">
            <div className="text-center">
              <h1 className="text-6xl font-bold mb-4">
                <span className="bg-gradient-to-r from-purple-400 via-pink-400 to-indigo-400 bg-clip-text text-transparent">
                  Unykorn TLD Registry
                </span>
              </h1>
              <p className="text-2xl text-purple-200">Mint Your Sovereign Domain on L1</p>
              <div className="mt-4 inline-flex items-center gap-2 bg-green-500/20 border border-green-500/50 rounded-full px-6 py-2">
                <div className="w-3 h-3 bg-green-400 rounded-full animate-pulse"></div>
                <span className="text-green-300 font-medium">Blockchain Live</span>
              </div>
            </div>
          </div>
        </header>

        <div className="max-w-7xl mx-auto px-4 py-12">
          {/* Success Message */}
          {mintSuccess && (
            <div className="mb-8 bg-green-500/20 border-2 border-green-500 rounded-lg p-6 backdrop-blur-sm">
              <div className="flex items-start gap-4">
                <div className="text-4xl">✅</div>
                <div className="flex-1">
                  <h3 className="text-2xl font-bold text-green-300 mb-2">TLD Minted Successfully!</h3>
                  <p className="text-green-200 mb-3">
                    Your sovereign domain <span className="font-bold">{selectedTLD?.name}</span> has been registered on the Unykorn blockchain.
                  </p>
                  <div className="bg-black/30 rounded p-3 font-mono text-sm">
                    <div className="text-green-400 mb-1">Transaction Hash:</div>
                    <div className="text-green-200 break-all">{mintSuccess}</div>
                  </div>
                  <div className="mt-4 flex gap-3">
                    <a
                      href={`http://localhost:3001`}
                      target="_blank"
                      rel="noopener noreferrer"
                      className="px-4 py-2 bg-green-500 text-white rounded-lg hover:bg-green-600 transition-colors"
                    >
                      View in Explorer
                    </a>
                    <button
                      onClick={() => {
                        setMintSuccess(null)
                        setSelectedTLD(null)
                        setOwnerAddress('')
                      }}
                      className="px-4 py-2 bg-purple-500 text-white rounded-lg hover:bg-purple-600 transition-colors"
                    >
                      Mint Another
                    </button>
                  </div>
                </div>
              </div>
            </div>
          )}

          {/* TLD Grid */}
          <div className="mb-12">
            <h2 className="text-3xl font-bold text-white mb-6">Available Sovereign TLDs</h2>
            <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
              {AVAILABLE_TLDS.map((tld) => (
                <button
                  key={tld.name}
                  onClick={() => setSelectedTLD(tld)}
                  className={`text-left p-6 rounded-xl backdrop-blur-sm transition-all transform hover:scale-105 ${
                    selectedTLD?.name === tld.name
                      ? 'bg-purple-500/30 border-2 border-purple-400 shadow-lg shadow-purple-500/50'
                      : 'bg-white/10 border border-white/20 hover:bg-white/20'
                  }`}
                >
                  <div className="flex items-center gap-4 mb-4">
                    <div className="text-5xl">{tld.icon}</div>
                    <div>
                      <div className="text-3xl font-bold text-white">{tld.name}</div>
                      <div className="text-purple-300 text-sm">{tld.description}</div>
                    </div>
                  </div>
                  <div className="flex items-center justify-between">
                    <div className="text-2xl font-bold text-pink-400">{tld.price} UNYK</div>
                    <div className="px-3 py-1 bg-green-500/20 border border-green-500 rounded-full text-green-300 text-sm">
                      Available
                    </div>
                  </div>
                </button>
              ))}
            </div>
          </div>

          {/* Minting Form */}
          {selectedTLD && !mintSuccess && (
            <div className="bg-black/30 backdrop-blur-md border border-purple-500/30 rounded-xl p-8">
              <h2 className="text-3xl font-bold text-white mb-6">
                Register {selectedTLD.name}
              </h2>
              
              <div className="space-y-6">
                <div>
                  <label className="block text-purple-200 mb-2 font-medium">
                    Owner Ethereum Address
                  </label>
                  <input
                    type="text"
                    value={ownerAddress}
                    onChange={(e) => setOwnerAddress(e.target.value)}
                    placeholder="0x..."
                    className="w-full px-4 py-3 bg-white/10 border border-purple-500/30 rounded-lg text-white placeholder-purple-300/50 focus:outline-none focus:border-purple-400 focus:ring-2 focus:ring-purple-400/50"
                  />
                </div>

                <div className="bg-purple-500/10 border border-purple-500/30 rounded-lg p-6">
                  <h3 className="text-xl font-bold text-purple-200 mb-4">Registration Summary</h3>
                  <div className="space-y-3">
                    <div className="flex justify-between">
                      <span className="text-purple-300">TLD:</span>
                      <span className="text-white font-bold text-xl">{selectedTLD.name}</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-purple-300">Price:</span>
                      <span className="text-pink-400 font-bold text-xl">{selectedTLD.price} UNYK</span>
                    </div>
                    <div className="flex justify-between">
                      <span className="text-purple-300">Network Fee:</span>
                      <span className="text-white">~5 UNYK</span>
                    </div>
                    <div className="border-t border-purple-500/30 pt-3 mt-3 flex justify-between">
                      <span className="text-purple-200 font-bold">Total:</span>
                      <span className="text-pink-400 font-bold text-2xl">{selectedTLD.price + 5} UNYK</span>
                    </div>
                  </div>
                </div>

                <button
                  onClick={handleMint}
                  disabled={!ownerAddress || minting}
                  className={`w-full py-4 rounded-lg font-bold text-xl transition-all ${
                    !ownerAddress || minting
                      ? 'bg-gray-500 cursor-not-allowed'
                      : 'bg-gradient-to-r from-purple-500 to-pink-500 hover:from-purple-600 hover:to-pink-600 shadow-lg shadow-purple-500/50 hover:shadow-xl hover:shadow-purple-500/70'
                  }`}
                >
                  {minting ? (
                    <span className="flex items-center justify-center gap-3">
                      <div className="w-5 h-5 border-2 border-white border-t-transparent rounded-full animate-spin"></div>
                      Minting on Blockchain...
                    </span>
                  ) : (
                    'Mint TLD'
                  )}
                </button>
              </div>
            </div>
          )}

          {/* Features */}
          <div className="mt-12 grid grid-cols-1 md:grid-cols-3 gap-6">
            <div className="bg-black/30 backdrop-blur-sm border border-purple-500/30 rounded-xl p-6">
              <div className="text-4xl mb-4">🔒</div>
              <h3 className="text-xl font-bold text-white mb-2">Fully Sovereign</h3>
              <p className="text-purple-200">True ownership stored on L1. No intermediaries, no censorship.</p>
            </div>
            <div className="bg-black/30 backdrop-blur-sm border border-purple-500/30 rounded-xl p-6">
              <div className="text-4xl mb-4">⚡</div>
              <h3 className="text-xl font-bold text-white mb-2">Instant Settlement</h3>
              <p className="text-purple-200">3-second block time. Your TLD is live immediately.</p>
            </div>
            <div className="bg-black/30 backdrop-blur-sm border border-purple-500/30 rounded-xl p-6">
              <div className="text-4xl mb-4">💎</div>
              <h3 className="text-xl font-bold text-white mb-2">Asset-Backed</h3>
              <p className="text-purple-200">TLDs backed by real-world assets via proof-of-reserve.</p>
            </div>
          </div>
        </div>

        {/* Footer */}
        <footer className="mt-20 bg-black/30 backdrop-blur-md border-t border-purple-500/30 py-8">
          <div className="max-w-7xl mx-auto px-4 text-center">
            <p className="text-purple-300">
              Powered by Unykorn Sovereign L1 Blockchain
            </p>
            <p className="text-purple-400 text-sm mt-2">
              Gateway: <span className="text-purple-200">http://localhost:3030</span> • 
              Explorer: <span className="text-purple-200">http://localhost:3001</span>
            </p>
          </div>
        </footer>
      </div>

      <style jsx>{`
        @keyframes blob {
          0% { transform: translate(0px, 0px) scale(1); }
          33% { transform: translate(30px, -50px) scale(1.1); }
          66% { transform: translate(-20px, 20px) scale(0.9); }
          100% { transform: translate(0px, 0px) scale(1); }
        }
        .animate-blob {
          animation: blob 7s infinite;
        }
        .animation-delay-2000 {
          animation-delay: 2s;
        }
        .animation-delay-4000 {
          animation-delay: 4s;
        }
      `}</style>
    </div>
  )
}
