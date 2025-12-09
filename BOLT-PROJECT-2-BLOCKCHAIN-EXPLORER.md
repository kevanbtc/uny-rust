# 🔍 BOLT.NEW PROJECT 2: BLOCKCHAIN EXPLORER

**Deploy to:** `explorer.unykorn.org` or `scan.unykorn.org`

---

## PROJECT BRIEF FOR BOLT.NEW

**Create a production-ready blockchain explorer for Unykorn L1 - similar to Etherscan but optimized for a 3-second block time sovereign chain with TLD registry, asset tracking, and MEV-aware consensus.**

---

## TECHNICAL REQUIREMENTS

### Tech Stack
- **Framework:** Next.js 14 with TypeScript + App Router
- **Styling:** TailwindCSS with custom dark theme
- **Charts:** Recharts for network statistics
- **API:** RESTful API at `https://api.unykorn.org/explorer` (or localhost:3030 for dev)
- **Real-time:** Server-Sent Events (SSE) for live block feed
- **Search:** Algolia or local search for addresses/transactions/blocks

### Key Features
1. **Live Block Feed** with 3-second updates
2. **Transaction Details** with gas, MEV analysis, status
3. **TLD Registry** showing all 11 sovereign domains
4. **Address Explorer** with balance, transactions, TLD ownership
5. **Network Statistics** (TPS, block time, total revenue)
6. **Search Bar** (blocks, transactions, addresses, TLDs)

---

## BACKEND API INTEGRATION

### Base URL
```
Production: https://api.unykorn.org/explorer
Development: http://localhost:3030
```

### API Endpoints

#### 1. Get Latest Blocks
```http
GET /api/explorer/blocks/latest?limit=20
```

**Response:**
```json
{
  "blocks": [
    {
      "height": 156789,
      "hash": "0x7f3a9c2b1e5d4f6a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
      "timestamp": 1670000000,
      "transactions": 247,
      "gasUsed": 12500000,
      "gasLimit": 30000000,
      "revenue": 15234,
      "mevRevenue": 1234,
      "miner": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
      "parentHash": "0x6e2a8b1c0d9e3f5a7b8c9d0e1f2a3b4c5d6e7f8a9b0c1d2e3f4a5b6c7d8e9f0",
      "size": 125000,
      "stateRoot": "0x5d1a7b0c9d8e2f4a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9"
    }
  ]
}
```

#### 2. Get Block by Number
```http
GET /api/explorer/blocks/156789
```

**Response:**
```json
{
  "block": {
    "height": 156789,
    "hash": "0x7f3a9c2b1e5d4f6a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
    "timestamp": 1670000000,
    "transactions": [
      {
        "hash": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
        "from": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
        "to": "0x853e46Dd7745D0643D0754Af375C0542A6B8e0E5",
        "value": "100000000000000000",
        "gasPrice": 50000000000,
        "gasUsed": 21000,
        "status": "success",
        "type": "transfer"
      }
    ],
    "mevAnalysis": {
      "totalMevRevenue": 1234,
      "frontRunAttempts": 0,
      "sandwichAttacks": 0,
      "liquidations": 3
    }
  }
}
```

#### 3. Get Transaction Details
```http
GET /api/explorer/transactions/0x1a2b3c4d...
```

**Response:**
```json
{
  "transaction": {
    "hash": "0x1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
    "blockNumber": 156789,
    "blockHash": "0x7f3a9c2b1e5d4f6a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
    "timestamp": 1670000000,
    "from": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
    "to": "0x853e46Dd7745D0643D0754Af375C0542A6B8e0E5",
    "value": "100000000000000000",
    "gasPrice": 50000000000,
    "gasUsed": 21000,
    "gasLimit": 30000,
    "nonce": 42,
    "status": "success",
    "type": "transfer",
    "input": "0x",
    "logs": []
  }
}
```

#### 4. Get All TLDs
```http
GET /api/explorer/tlds
```

**Response:**
```json
{
  "tlds": [
    {
      "name": ".gold",
      "owner": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
      "registeredAt": 1670000000,
      "assetValue": 1000000,
      "assetType": "Physical Gold",
      "transactions": 12345,
      "totalRevenue": 567890
    },
    {
      "name": ".reit",
      "owner": "0x853e46Dd7745D0643D0754Af375C0542A6B8e0E5",
      "registeredAt": 1670001000,
      "assetValue": 5000000,
      "assetType": "Real Estate",
      "transactions": 8765,
      "totalRevenue": 234567
    }
  ]
}
```

#### 5. Get Address Details
```http
GET /api/explorer/address/0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4
```

**Response:**
```json
{
  "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "balance": "500000000000000000000",
  "balanceUNYK": "500.00",
  "balanceUsd": 125000,
  "transactionCount": 1234,
  "ownedTlds": [".gold", ".energy"],
  "firstSeen": 1660000000,
  "lastActive": 1670000000,
  "isContract": false,
  "transactions": [
    {
      "hash": "0x1a2b3c4d...",
      "timestamp": 1670000000,
      "from": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
      "to": "0x853e46Dd7745D0643D0754Af375C0542A6B8e0E5",
      "value": "100000000000000000",
      "status": "success"
    }
  ]
}
```

#### 6. Get Network Statistics
```http
GET /api/explorer/stats
```

**Response:**
```json
{
  "latestBlock": 156789,
  "totalBlocks": 156789,
  "totalTransactions": 12456789,
  "totalAddresses": 45678,
  "tps": 1247,
  "avgBlockTime": 3.02,
  "totalRevenue": 15234567,
  "totalMevRevenue": 234567,
  "activeTlds": 11,
  "networkHashrate": "125.4 TH/s",
  "difficulty": 1234567890,
  "gasPrice": {
    "low": 30000000000,
    "medium": 50000000000,
    "high": 100000000000
  }
}
```

#### 7. Search
```http
GET /api/explorer/search?q=0x742d35Cc
```

**Response:**
```json
{
  "results": [
    {
      "type": "address",
      "value": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
      "label": "Address (12345 txs)"
    },
    {
      "type": "transaction",
      "value": "0x742d35Cc...",
      "label": "Transaction in block 156789"
    }
  ]
}
```

#### 8. Real-time Block Feed (SSE)
```http
GET /api/explorer/blocks/stream
Accept: text/event-stream
```

**Response (Server-Sent Events):**
```
event: block
data: {"height":156790,"hash":"0x8f4b0d3e...","timestamp":1670000003,"transactions":152,"revenue":8945}

event: block
data: {"height":156791,"hash":"0x9e5c1f4a...","timestamp":1670000006,"transactions":189,"revenue":12456}
```

---

## DESIGN SPECIFICATION

### Color Palette
```css
Background: #0F172A (Slate-900)
Secondary BG: #1E293B (Slate-800)
Border: #334155 (Slate-700)
Primary: #06B6D4 (Cyan-500)
Accent: #3B82F6 (Blue-500)
Success: #10B981 (Green-500)
Warning: #F59E0B (Amber-500)
Error: #EF4444 (Red-500)
Text: #F1F5F9 (Slate-100)
Text Muted: #64748B (Slate-500)
```

### Typography
```
Headings: Inter Bold
Body: Inter Regular
Monospace: JetBrains Mono (addresses, hashes, code)
```

---

## PAGE STRUCTURE

### Home Page (`/`)

**Header:**
```tsx
<header className="sticky top-0 z-50 bg-slate-900/80 backdrop-blur-lg border-b border-slate-700">
  <nav className="max-w-7xl mx-auto px-4 py-4">
    <div className="flex items-center justify-between">
      <div className="flex items-center gap-2">
        <img src="/unykorn-logo.svg" alt="Unykorn" className="h-8" />
        <span className="text-xl font-bold text-white">UnykornScan</span>
      </div>
      
      {/* Search Bar */}
      <div className="flex-1 max-w-2xl mx-8">
        <input
          type="text"
          placeholder="Search blocks, transactions, addresses, TLDs..."
          className="w-full px-4 py-2 bg-slate-800 border border-slate-700 rounded-lg text-white focus:border-cyan-500"
        />
      </div>
      
      {/* Network Status */}
      <div className="flex items-center gap-2 text-sm">
        <div className="w-2 h-2 bg-green-400 rounded-full animate-pulse" />
        <span className="text-slate-300">Chain 8810</span>
        <span className="text-slate-500">•</span>
        <span className="text-cyan-400">{tps} TPS</span>
      </div>
    </div>
  </nav>
</header>
```

**Network Stats Overview:**
```tsx
<section className="max-w-7xl mx-auto px-4 py-8">
  <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
    <StatCard
      icon="📊"
      title="Latest Block"
      value={latestBlock.toLocaleString()}
      subtitle={`${blockTime}s ago`}
      trend="up"
    />
    <StatCard
      icon="⚡"
      title="Transactions/sec"
      value={tps}
      subtitle="3s block time"
      trend="neutral"
    />
    <StatCard
      icon="💰"
      title="Total Revenue"
      value={`${(totalRevenue / 1e18).toFixed(2)} UNYK`}
      subtitle={`$${(totalRevenue * 2.5).toLocaleString()}`}
      trend="up"
    />
    <StatCard
      icon="🌐"
      title="Active TLDs"
      value={activeTlds}
      subtitle="Sovereign domains"
      trend="up"
    />
  </div>
</section>
```

**Latest Blocks Table:**
```tsx
<section className="max-w-7xl mx-auto px-4 py-8">
  <div className="flex items-center justify-between mb-6">
    <h2 className="text-2xl font-bold text-white">Latest Blocks</h2>
    <div className="flex items-center gap-2 text-green-400 text-sm">
      <div className="w-2 h-2 bg-green-400 rounded-full animate-pulse" />
      <span>Live updating every 3s</span>
    </div>
  </div>
  
  <div className="bg-slate-800 border border-slate-700 rounded-lg overflow-hidden">
    <table className="w-full">
      <thead className="bg-slate-900 border-b border-slate-700">
        <tr>
          <th className="text-left px-6 py-4 text-slate-400 font-medium">Block</th>
          <th className="text-left px-6 py-4 text-slate-400 font-medium">Age</th>
          <th className="text-left px-6 py-4 text-slate-400 font-medium">Txns</th>
          <th className="text-left px-6 py-4 text-slate-400 font-medium">Gas Used</th>
          <th className="text-left px-6 py-4 text-slate-400 font-medium">Revenue</th>
          <th className="text-left px-6 py-4 text-slate-400 font-medium">MEV</th>
        </tr>
      </thead>
      <tbody>
        {blocks.map(block => (
          <tr key={block.height} className="border-b border-slate-700 hover:bg-slate-700/50 transition-colors">
            <td className="px-6 py-4">
              <Link href={`/block/${block.height}`} className="text-cyan-400 hover:text-cyan-300 font-mono">
                {block.height}
              </Link>
            </td>
            <td className="px-6 py-4 text-slate-300">
              {formatTime(block.timestamp)}
            </td>
            <td className="px-6 py-4">
              <span className="px-2 py-1 bg-blue-500/20 text-blue-300 rounded text-sm">
                {block.transactions}
              </span>
            </td>
            <td className="px-6 py-4 text-slate-300">
              <div className="flex items-center gap-2">
                <div className="w-20 h-2 bg-slate-700 rounded-full overflow-hidden">
                  <div 
                    className="h-full bg-cyan-500" 
                    style={{width: `${(block.gasUsed / block.gasLimit) * 100}%`}}
                  />
                </div>
                <span className="text-sm">{((block.gasUsed / block.gasLimit) * 100).toFixed(1)}%</span>
              </div>
            </td>
            <td className="px-6 py-4 text-green-400 font-semibold">
              {(block.revenue / 1e18).toFixed(4)} UNYK
            </td>
            <td className="px-6 py-4 text-amber-400 font-semibold">
              {(block.mevRevenue / 1e18).toFixed(4)} UNYK
            </td>
          </tr>
        ))}
      </tbody>
    </table>
  </div>
</section>
```

---

### Block Detail Page (`/block/[height]`)

```tsx
<div className="max-w-7xl mx-auto px-4 py-8">
  <h1 className="text-3xl font-bold text-white mb-8">Block #{block.height}</h1>
  
  {/* Block Overview */}
  <div className="bg-slate-800 border border-slate-700 rounded-lg p-6 mb-8">
    <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
      <DetailRow label="Block Hash" value={block.hash} copyable />
      <DetailRow label="Timestamp" value={formatDate(block.timestamp)} />
      <DetailRow label="Transactions" value={block.transactions} />
      <DetailRow label="Gas Used" value={`${block.gasUsed.toLocaleString()} / ${block.gasLimit.toLocaleString()}`} />
      <DetailRow label="Revenue" value={`${(block.revenue / 1e18).toFixed(4)} UNYK`} />
      <DetailRow label="MEV Revenue" value={`${(block.mevRevenue / 1e18).toFixed(4)} UNYK`} />
      <DetailRow label="Parent Hash" value={block.parentHash} copyable />
      <DetailRow label="State Root" value={block.stateRoot} copyable />
    </div>
  </div>
  
  {/* MEV Analysis */}
  <div className="bg-slate-800 border border-slate-700 rounded-lg p-6 mb-8">
    <h2 className="text-xl font-bold text-white mb-4">MEV Analysis</h2>
    <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
      <StatCard 
        title="Total MEV Revenue" 
        value={`${(block.mevAnalysis.totalMevRevenue / 1e18).toFixed(4)} UNYK`}
        icon="💰"
      />
      <StatCard 
        title="Front-run Attempts" 
        value={block.mevAnalysis.frontRunAttempts}
        icon="🚫"
      />
      <StatCard 
        title="Liquidations" 
        value={block.mevAnalysis.liquidations}
        icon="⚡"
      />
    </div>
  </div>
  
  {/* Transactions */}
  <div className="bg-slate-800 border border-slate-700 rounded-lg p-6">
    <h2 className="text-xl font-bold text-white mb-4">Transactions</h2>
    <TransactionTable transactions={block.transactions} />
  </div>
</div>
```

---

### Transaction Detail Page (`/tx/[hash]`)

```tsx
<div className="max-w-7xl mx-auto px-4 py-8">
  <div className="flex items-center gap-4 mb-8">
    <h1 className="text-3xl font-bold text-white">Transaction Details</h1>
    <StatusBadge status={tx.status} />
  </div>
  
  <div className="bg-slate-800 border border-slate-700 rounded-lg p-6">
    <div className="space-y-6">
      <DetailRow label="Transaction Hash" value={tx.hash} copyable />
      <DetailRow label="Block" value={tx.blockNumber} linkTo={`/block/${tx.blockNumber}`} />
      <DetailRow label="Timestamp" value={formatDate(tx.timestamp)} />
      
      <div className="border-t border-slate-700 pt-6" />
      
      <DetailRow label="From" value={tx.from} linkTo={`/address/${tx.from}`} copyable />
      <DetailRow label="To" value={tx.to} linkTo={`/address/${tx.to}`} copyable />
      <DetailRow label="Value" value={`${(parseFloat(tx.value) / 1e18).toFixed(4)} UNYK`} />
      
      <div className="border-t border-slate-700 pt-6" />
      
      <DetailRow label="Gas Price" value={`${tx.gasPrice / 1e9} Gwei`} />
      <DetailRow label="Gas Used" value={tx.gasUsed.toLocaleString()} />
      <DetailRow label="Transaction Fee" value={`${((tx.gasUsed * tx.gasPrice) / 1e18).toFixed(6)} UNYK`} />
      <DetailRow label="Nonce" value={tx.nonce} />
      
      {tx.input !== '0x' && (
        <>
          <div className="border-t border-slate-700 pt-6" />
          <div>
            <label className="block text-slate-400 mb-2">Input Data</label>
            <pre className="bg-slate-900 border border-slate-700 rounded p-4 overflow-x-auto text-sm font-mono text-cyan-400">
              {tx.input}
            </pre>
          </div>
        </>
      )}
    </div>
  </div>
</div>
```

---

### TLD Registry Page (`/tlds`)

```tsx
<div className="max-w-7xl mx-auto px-4 py-8">
  <h1 className="text-3xl font-bold text-white mb-8">Sovereign TLD Registry</h1>
  
  <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
    {tlds.map(tld => (
      <div key={tld.name} className="bg-slate-800 border border-slate-700 rounded-lg p-6 hover:border-cyan-500 transition-colors">
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-2xl font-bold text-white">{tld.name}</h2>
          <span className="px-3 py-1 bg-green-500/20 text-green-300 rounded-full text-sm">
            Active
          </span>
        </div>
        
        <div className="space-y-3">
          <div className="flex justify-between">
            <span className="text-slate-400">Owner</span>
            <Link href={`/address/${tld.owner}`} className="text-cyan-400 hover:text-cyan-300 font-mono text-sm">
              {truncateAddress(tld.owner)}
            </Link>
          </div>
          
          <div className="flex justify-between">
            <span className="text-slate-400">Asset Type</span>
            <span className="text-white">{tld.assetType}</span>
          </div>
          
          <div className="flex justify-between">
            <span className="text-slate-400">Asset Value</span>
            <span className="text-green-400 font-semibold">
              ${tld.assetValue.toLocaleString()}
            </span>
          </div>
          
          <div className="flex justify-between">
            <span className="text-slate-400">Transactions</span>
            <span className="text-white">{tld.transactions.toLocaleString()}</span>
          </div>
          
          <div className="flex justify-between">
            <span className="text-slate-400">Total Revenue</span>
            <span className="text-cyan-400 font-semibold">
              {(tld.totalRevenue / 1e18).toFixed(2)} UNYK
            </span>
          </div>
          
          <div className="flex justify-between">
            <span className="text-slate-400">Registered</span>
            <span className="text-slate-300">{formatDate(tld.registeredAt)}</span>
          </div>
        </div>
      </div>
    ))}
  </div>
</div>
```

---

### Address Page (`/address/[address]`)

```tsx
<div className="max-w-7xl mx-auto px-4 py-8">
  <h1 className="text-3xl font-bold text-white mb-8">Address Details</h1>
  
  {/* Address Overview */}
  <div className="bg-slate-800 border border-slate-700 rounded-lg p-6 mb-8">
    <div className="space-y-6">
      <DetailRow label="Address" value={address.address} copyable />
      <DetailRow label="Balance" value={`${(parseFloat(address.balance) / 1e18).toFixed(4)} UNYK`} />
      <DetailRow label="USD Value" value={`$${address.balanceUsd.toLocaleString()}`} />
      <DetailRow label="Transaction Count" value={address.transactionCount.toLocaleString()} />
      <DetailRow label="First Seen" value={formatDate(address.firstSeen)} />
      <DetailRow label="Last Active" value={formatDate(address.lastActive)} />
      
      {address.ownedTlds.length > 0 && (
        <div>
          <label className="block text-slate-400 mb-2">Owned TLDs</label>
          <div className="flex gap-2">
            {address.ownedTlds.map(tld => (
              <Link 
                key={tld} 
                href="/tlds"
                className="px-3 py-1 bg-purple-500/20 text-purple-300 rounded-full text-sm hover:bg-purple-500/30"
              >
                {tld}
              </Link>
            ))}
          </div>
        </div>
      )}
    </div>
  </div>
  
  {/* Recent Transactions */}
  <div className="bg-slate-800 border border-slate-700 rounded-lg p-6">
    <h2 className="text-xl font-bold text-white mb-4">Recent Transactions</h2>
    <TransactionTable transactions={address.transactions} />
  </div>
</div>
```

---

## REAL-TIME UPDATES

### SSE Integration
```typescript
// hooks/useBlockStream.ts
import { useEffect, useState } from 'react'

export function useBlockStream() {
  const [latestBlock, setLatestBlock] = useState(null)
  
  useEffect(() => {
    const eventSource = new EventSource('https://api.unykorn.org/explorer/api/explorer/blocks/stream')
    
    eventSource.addEventListener('block', (event) => {
      const block = JSON.parse(event.data)
      setLatestBlock(block)
    })
    
    return () => eventSource.close()
  }, [])
  
  return latestBlock
}

// Usage in component
const latestBlock = useBlockStream()
```

---

## UTILITY COMPONENTS

### DetailRow
```tsx
function DetailRow({ label, value, copyable, linkTo }: DetailRowProps) {
  const [copied, setCopied] = useState(false)
  
  const handleCopy = () => {
    navigator.clipboard.writeText(value)
    setCopied(true)
    setTimeout(() => setCopied(false), 2000)
  }
  
  return (
    <div className="flex justify-between items-center">
      <span className="text-slate-400">{label}</span>
      <div className="flex items-center gap-2">
        {linkTo ? (
          <Link href={linkTo} className="text-cyan-400 hover:text-cyan-300 font-mono text-sm">
            {value}
          </Link>
        ) : (
          <span className="text-white font-mono text-sm">{value}</span>
        )}
        {copyable && (
          <button 
            onClick={handleCopy}
            className="text-slate-500 hover:text-cyan-400 transition-colors"
          >
            {copied ? '✓' : '📋'}
          </button>
        )}
      </div>
    </div>
  )
}
```

### StatusBadge
```tsx
function StatusBadge({ status }: { status: string }) {
  const colors = {
    success: 'bg-green-500/20 text-green-300 border-green-500',
    failed: 'bg-red-500/20 text-red-300 border-red-500',
    pending: 'bg-amber-500/20 text-amber-300 border-amber-500'
  }
  
  return (
    <span className={`px-3 py-1 border rounded-full text-sm font-semibold ${colors[status]}`}>
      {status.toUpperCase()}
    </span>
  )
}
```

---

## DEPLOYMENT INSTRUCTIONS

### Environment Variables
```bash
NEXT_PUBLIC_API_URL=https://api.unykorn.org/explorer
NEXT_PUBLIC_CHAIN_ID=8810
```

### Build & Deploy
```bash
npm run build
npm run start
```

### Cloudflare Pages
- Custom domain: `explorer.unykorn.org`
- Build: `npm run build`
- Output: `.next`

---

## BOLT.NEW PROMPT

```
Create a production blockchain explorer for Unykorn L1 (chain 8810) with Next.js 14, TypeScript, and TailwindCSS.

FEATURES:
1. Header with search bar (blocks/txs/addresses/TLDs) and network status (live TPS, chain 8810)
2. Home page with 4 stat cards: Latest Block, TPS, Total Revenue, Active TLDs
3. Live block feed table (auto-updates every 3s via SSE) - shows height, age, txs, gas%, revenue, MEV
4. Block detail page showing hash, timestamp, gas, revenue, MEV analysis, transaction list
5. Transaction detail page with from/to addresses, value, gas, status badge, input data
6. TLD registry page with grid of 11 TLD cards (name, owner, asset type, value, transactions, revenue)
7. Address page showing balance, USD value, tx count, owned TLDs, recent transactions

COLOR SCHEME:
- Background: slate-900, slate-800
- Primary: cyan-500
- Accent: blue-500
- Success: green-500
- Text: slate-100, slate-400

API ENDPOINTS:
- GET /api/explorer/blocks/latest
- GET /api/explorer/blocks/{height}
- GET /api/explorer/transactions/{hash}
- GET /api/explorer/address/{address}
- GET /api/explorer/tlds
- GET /api/explorer/stats
- SSE /api/explorer/blocks/stream

Make it production-ready with smooth animations, responsive design, and real-time updates.
```

---

**TIME TO BUILD:** ~45 minutes in Bolt.new  
**RESULT:** Full-featured blockchain explorer with live updates
