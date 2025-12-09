'use client'

import { useState, useEffect } from 'react'

interface Block {
  height: number
  hash: string
  timestamp: number
  txCount: number
  revenue: number
  validator?: string
}

interface Stats {
  latestBlock: number
  totalBlocks: number
  tps: number
  revenue: number
}

interface TLD {
  name: string
  owner: string
  registered: string
}

export default function Explorer() {
  const [blocks, setBlocks] = useState<Block[]>([])
  const [stats, setStats] = useState<Stats>({ latestBlock: 0, totalBlocks: 0, tps: 0, revenue: 0 })
  const [tlds, setTlds] = useState<TLD[]>([])
  const [loading, setLoading] = useState(true)
  const [activeTab, setActiveTab] = useState<'blocks' | 'tlds' | 'stats'>('blocks')

  // Mock data fetching - replace with actual API calls
  useEffect(() => {
    const fetchData = async () => {
      try {
        // Simulate API call
        const mockBlocks: Block[] = Array.from({ length: 10 }, (_, i) => ({
          height: 100 - i,
          hash: `0x${Math.random().toString(16).substring(2, 66)}`,
          timestamp: Date.now() - i * 3000,
          txCount: Math.floor(Math.random() * 10) + 1,
          revenue: Math.floor(Math.random() * 50) + 10,
          validator: '0xValidatorAddress...'
        }))

        const mockStats: Stats = {
          latestBlock: 100,
          totalBlocks: 100,
          tps: 3.33,
          revenue: 1250
        }

        const mockTlds: TLD[] = [
          { name: '.gold', owner: '0xOwner1...', registered: '2025-12-08' },
          { name: '.reit', owner: '0xOwner2...', registered: '2025-12-08' },
          { name: '.energy', owner: '0xOwner3...', registered: '2025-12-08' },
          { name: '.carbon', owner: '0xOwner4...', registered: '2025-12-08' },
          { name: '.agent', owner: '0xOwner5...', registered: '2025-12-08' },
          { name: '.private', owner: '0xOwner6...', registered: '2025-12-08' },
          { name: '.mainnet', owner: '0xOwner7...', registered: '2025-12-08' },
          { name: '.vault', owner: '0xOwner8...', registered: '2025-12-08' },
          { name: '.rwa', owner: '0xOwner9...', registered: '2025-12-08' },
          { name: '.oil', owner: '0xOwner10...', registered: '2025-12-08' },
          { name: '.u', owner: '0xOwner11...', registered: '2025-12-08' }
        ]

        setBlocks(mockBlocks)
        setStats(mockStats)
        setTlds(mockTlds)
        setLoading(false)
      } catch (error) {
        console.error('Error fetching data:', error)
        setLoading(false)
      }
    }

    fetchData()
    const interval = setInterval(fetchData, 5000)
    return () => clearInterval(interval)
  }, [])

  const formatTime = (timestamp: number) => {
    const seconds = Math.floor((Date.now() - timestamp) / 1000)
    if (seconds < 60) return `${seconds}s ago`
    if (seconds < 3600) return `${Math.floor(seconds / 60)}m ago`
    return `${Math.floor(seconds / 3600)}h ago`
  }

  return (
    <div className="min-h-screen bg-gradient-to-br from-slate-900 via-slate-800 to-slate-900">
      {/* Header */}
      <header className="bg-slate-900/50 backdrop-blur-sm border-b border-cyan-500/20">
        <div className="max-w-7xl mx-auto px-4 py-6">
          <div className="flex items-center justify-between">
            <div>
              <h1 className="text-4xl font-bold bg-gradient-to-r from-cyan-400 to-blue-500 bg-clip-text text-transparent">
                UnykornScan
              </h1>
              <p className="text-slate-400 text-sm mt-1">Sovereign L1 Blockchain Explorer</p>
            </div>
            <div className="flex gap-4">
              <div className="bg-slate-800/50 rounded-lg px-4 py-2 border border-cyan-500/20">
                <div className="text-xs text-slate-400">Latest Block</div>
                <div className="text-2xl font-bold text-cyan-400">{stats.latestBlock}</div>
              </div>
              <div className="bg-slate-800/50 rounded-lg px-4 py-2 border border-cyan-500/20">
                <div className="text-xs text-slate-400">TPS</div>
                <div className="text-2xl font-bold text-green-400">{stats.tps.toFixed(2)}</div>
              </div>
              <div className="bg-slate-800/50 rounded-lg px-4 py-2 border border-cyan-500/20">
                <div className="text-xs text-slate-400">Revenue</div>
                <div className="text-2xl font-bold text-purple-400">{stats.revenue}</div>
              </div>
            </div>
          </div>
        </div>
      </header>

      {/* Tabs */}
      <div className="max-w-7xl mx-auto px-4 py-6">
        <div className="flex gap-2 mb-6">
          <button
            onClick={() => setActiveTab('blocks')}
            className={`px-6 py-3 rounded-lg font-medium transition-all ${
              activeTab === 'blocks'
                ? 'bg-cyan-500 text-white shadow-lg shadow-cyan-500/50'
                : 'bg-slate-800/50 text-slate-400 hover:bg-slate-800'
            }`}
          >
            Latest Blocks
          </button>
          <button
            onClick={() => setActiveTab('tlds')}
            className={`px-6 py-3 rounded-lg font-medium transition-all ${
              activeTab === 'tlds'
                ? 'bg-cyan-500 text-white shadow-lg shadow-cyan-500/50'
                : 'bg-slate-800/50 text-slate-400 hover:bg-slate-800'
            }`}
          >
            Sovereign TLDs
          </button>
          <button
            onClick={() => setActiveTab('stats')}
            className={`px-6 py-3 rounded-lg font-medium transition-all ${
              activeTab === 'stats'
                ? 'bg-cyan-500 text-white shadow-lg shadow-cyan-500/50'
                : 'bg-slate-800/50 text-slate-400 hover:bg-slate-800'
            }`}
          >
            Network Stats
          </button>
        </div>

        {/* Content */}
        {loading ? (
          <div className="text-center py-20">
            <div className="inline-block animate-spin rounded-full h-12 w-12 border-4 border-cyan-500 border-t-transparent"></div>
            <p className="mt-4 text-slate-400">Loading blockchain data...</p>
          </div>
        ) : (
          <>
            {/* Blocks Tab */}
            {activeTab === 'blocks' && (
              <div className="space-y-4">
                {blocks.map((block) => (
                  <div
                    key={block.height}
                    className="bg-slate-800/50 rounded-lg p-6 border border-cyan-500/20 hover:border-cyan-500/40 transition-all hover:shadow-lg hover:shadow-cyan-500/10"
                  >
                    <div className="flex items-center justify-between">
                      <div className="flex items-center gap-6">
                        <div className="bg-cyan-500/10 rounded-lg p-4">
                          <div className="text-cyan-400 font-mono text-2xl font-bold">
                            #{block.height}
                          </div>
                        </div>
                        <div>
                          <div className="text-slate-300 font-medium mb-2">Block Hash</div>
                          <div className="font-mono text-sm text-slate-400 bg-slate-900/50 px-3 py-1 rounded">
                            {block.hash.substring(0, 20)}...{block.hash.substring(block.hash.length - 20)}
                          </div>
                        </div>
                      </div>
                      <div className="flex gap-8 text-right">
                        <div>
                          <div className="text-slate-400 text-sm mb-1">Transactions</div>
                          <div className="text-2xl font-bold text-green-400">{block.txCount}</div>
                        </div>
                        <div>
                          <div className="text-slate-400 text-sm mb-1">Revenue</div>
                          <div className="text-2xl font-bold text-purple-400">{block.revenue}</div>
                        </div>
                        <div>
                          <div className="text-slate-400 text-sm mb-1">Time</div>
                          <div className="text-lg font-medium text-cyan-400">{formatTime(block.timestamp)}</div>
                        </div>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            )}

            {/* TLDs Tab */}
            {activeTab === 'tlds' && (
              <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
                {tlds.map((tld) => (
                  <div
                    key={tld.name}
                    className="bg-slate-800/50 rounded-lg p-6 border border-cyan-500/20 hover:border-cyan-500/40 transition-all hover:shadow-lg hover:shadow-cyan-500/10"
                  >
                    <div className="text-3xl font-bold text-cyan-400 mb-3">{tld.name}</div>
                    <div className="space-y-2">
                      <div>
                        <div className="text-xs text-slate-400">Owner</div>
                        <div className="font-mono text-sm text-slate-300 bg-slate-900/50 px-2 py-1 rounded mt-1">
                          {tld.owner}
                        </div>
                      </div>
                      <div>
                        <div className="text-xs text-slate-400">Registered</div>
                        <div className="text-sm text-slate-300 mt-1">{tld.registered}</div>
                      </div>
                    </div>
                  </div>
                ))}
              </div>
            )}

            {/* Stats Tab */}
            {activeTab === 'stats' && (
              <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div className="bg-slate-800/50 rounded-lg p-8 border border-cyan-500/20">
                  <h3 className="text-2xl font-bold text-cyan-400 mb-6">Network Overview</h3>
                  <div className="space-y-4">
                    <div className="flex justify-between items-center py-3 border-b border-slate-700">
                      <span className="text-slate-400">Total Blocks</span>
                      <span className="text-2xl font-bold text-white">{stats.totalBlocks}</span>
                    </div>
                    <div className="flex justify-between items-center py-3 border-b border-slate-700">
                      <span className="text-slate-400">Transactions Per Second</span>
                      <span className="text-2xl font-bold text-green-400">{stats.tps.toFixed(2)}</span>
                    </div>
                    <div className="flex justify-between items-center py-3 border-b border-slate-700">
                      <span className="text-slate-400">Total Revenue</span>
                      <span className="text-2xl font-bold text-purple-400">{stats.revenue}</span>
                    </div>
                    <div className="flex justify-between items-center py-3">
                      <span className="text-slate-400">Registered TLDs</span>
                      <span className="text-2xl font-bold text-cyan-400">{tlds.length}</span>
                    </div>
                  </div>
                </div>

                <div className="bg-slate-800/50 rounded-lg p-8 border border-cyan-500/20">
                  <h3 className="text-2xl font-bold text-cyan-400 mb-6">Features</h3>
                  <div className="space-y-3">
                    <div className="flex items-center gap-3">
                      <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                      <span className="text-slate-300">MEV Protection Active</span>
                    </div>
                    <div className="flex items-center gap-3">
                      <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                      <span className="text-slate-300">AI Policy Engine Running</span>
                    </div>
                    <div className="flex items-center gap-3">
                      <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                      <span className="text-slate-300">Hierarchical Compliance</span>
                    </div>
                    <div className="flex items-center gap-3">
                      <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                      <span className="text-slate-300">Dynamic Fee Optimization</span>
                    </div>
                    <div className="flex items-center gap-3">
                      <div className="w-2 h-2 bg-green-400 rounded-full"></div>
                      <span className="text-slate-300">Real-time Risk Assessment</span>
                    </div>
                  </div>
                </div>
              </div>
            )}
          </>
        )}
      </div>

      {/* Footer */}
      <footer className="mt-20 bg-slate-900/50 backdrop-blur-sm border-t border-cyan-500/20 py-6">
        <div className="max-w-7xl mx-auto px-4 text-center text-slate-400 text-sm">
          <p>Unykorn Sovereign L1 Blockchain • Production Ready</p>
          <p className="mt-2">Gateway: <span className="text-cyan-400">http://localhost:3030</span></p>
        </div>
      </footer>
    </div>
  )
}
