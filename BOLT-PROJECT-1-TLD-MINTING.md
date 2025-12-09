# 🚀 BOLT.NEW PROJECT 1: TLD MINTING PORTAL

**Deploy to:** `demo.unykorn.org` or `mint.unykorn.org`

---

## PROJECT BRIEF FOR BOLT.NEW

**Create a production-ready sovereign TLD minting portal for the Unykorn L1 blockchain. This is NOT a simple domain registrar - it's a Web3 application for registering asset-backed top-level domains as L1 primitives.**

---

## TECHNICAL REQUIREMENTS

### Tech Stack
- **Framework:** Next.js 14 with TypeScript
- **Styling:** TailwindCSS + Framer Motion for animations
- **Web3:** ethers.js v6 for wallet connection
- **Backend API:** RESTful API at `https://api.unykorn.org` (or localhost:3030 for dev)
- **State:** React hooks (useState, useEffect) + Web3 wallet state

### Key Features
1. **Wallet Connection** (MetaMask, WalletConnect, Coinbase Wallet)
2. **TLD Selection Grid** with 9 asset-backed TLDs
3. **Real-time Pricing** in UNYK tokens
4. **Live Minting** with blockchain transaction confirmation
5. **Transaction Explorer** link after successful mint
6. **Responsive Design** (mobile-first)

---

## BACKEND API INTEGRATION

### Base URL
```
Production: https://api.unykorn.org
Development: http://localhost:3030
```

### Authentication
```typescript
// No authentication required for public endpoints
// Wallet signature required for minting
```

### API Endpoints

#### 1. Get Available TLDs
```http
GET /api/tlds/available
```

**Response:**
```json
{
  "tlds": [
    {
      "name": ".gold",
      "price": 1000,
      "priceUsd": 2500,
      "description": "Gold & Precious Metals",
      "icon": "🥇",
      "available": true,
      "assetBacked": "Physical gold reserves",
      "minInvestment": "1000 UNYK minimum"
    },
    {
      "name": ".reit",
      "price": 1500,
      "priceUsd": 3750,
      "description": "Real Estate Investment Trusts",
      "icon": "🏢",
      "available": true,
      "assetBacked": "Commercial real estate",
      "minInvestment": "50000 UNYK minimum"
    },
    {
      "name": ".energy",
      "price": 2000,
      "priceUsd": 5000,
      "description": "Energy & Utilities",
      "icon": "⚡",
      "available": true,
      "assetBacked": "Carbon credits & energy production",
      "minInvestment": "2000 UNYK minimum"
    },
    {
      "name": ".carbon",
      "price": 1200,
      "priceUsd": 3000,
      "description": "Carbon Credits",
      "icon": "🌱",
      "available": true,
      "assetBacked": "Verified carbon offsets",
      "minInvestment": "1200 UNYK minimum"
    },
    {
      "name": ".agent",
      "price": 800,
      "priceUsd": 2000,
      "description": "AI Agent Marketplace",
      "icon": "🤖",
      "available": true,
      "assetBacked": "AI agent revenue streams",
      "minInvestment": "800 UNYK minimum"
    },
    {
      "name": ".private",
      "price": 5000,
      "priceUsd": 12500,
      "description": "Private Banking",
      "icon": "🔒",
      "available": true,
      "assetBacked": "Private banking reserves",
      "minInvestment": "5000 UNYK minimum"
    },
    {
      "name": ".vault",
      "price": 3000,
      "priceUsd": 7500,
      "description": "Digital Asset Vaults",
      "icon": "🔐",
      "available": true,
      "assetBacked": "Multi-asset custody",
      "minInvestment": "3000 UNYK minimum"
    },
    {
      "name": ".rwa",
      "price": 2500,
      "priceUsd": 6250,
      "description": "Real World Assets",
      "icon": "💎",
      "available": true,
      "assetBacked": "Tokenized real-world assets",
      "minInvestment": "2500 UNYK minimum"
    },
    {
      "name": ".oil",
      "price": 1800,
      "priceUsd": 4500,
      "description": "Oil & Gas",
      "icon": "🛢️",
      "available": true,
      "assetBacked": "Oil & gas production",
      "minInvestment": "1800 UNYK minimum"
    }
  ]
}
```

#### 2. Mint TLD
```http
POST /api/tlds/mint
Content-Type: application/json
```

**Request Body:**
```json
{
  "tldName": ".gold",
  "ownerAddress": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "signature": "0x...", // Wallet signature of the mint request
  "nonce": 1234567890,
  "chainId": 8810
}
```

**Response (Success):**
```json
{
  "success": true,
  "transactionHash": "0xabc123...",
  "tldName": ".gold",
  "ownerAddress": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "blockNumber": 12345,
  "timestamp": 1670000000,
  "explorerUrl": "https://explorer.unykorn.org/tx/0xabc123..."
}
```

**Response (Error):**
```json
{
  "success": false,
  "error": "TLD already registered",
  "code": "TLD_TAKEN"
}
```

#### 3. Check TLD Availability
```http
GET /api/tlds/check?name=.gold
```

**Response:**
```json
{
  "available": false,
  "owner": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "registeredAt": 1670000000,
  "assetValue": "1000000 USD"
}
```

#### 4. Get Network Stats
```http
GET /api/stats
```

**Response:**
```json
{
  "totalTlds": 11,
  "totalBlocks": 156789,
  "tps": 1247,
  "totalRevenue": 15234567,
  "networkStatus": "healthy",
  "chainId": 8810,
  "blockTime": 3
}
```

---

## DESIGN SPECIFICATION

### Color Palette
```css
Primary: #7C3AED (Purple-600)
Secondary: #EC4899 (Pink-500)
Accent: #06B6D4 (Cyan-500)
Background: Linear gradient from #0F172A (Slate-900) to #1E293B (Slate-800)
Success: #10B981 (Green-500)
Error: #EF4444 (Red-500)
Text: #F1F5F9 (Slate-100)
Text Muted: #94A3B8 (Slate-400)
```

### Typography
```
Headings: Inter Bold
Body: Inter Regular
Monospace: JetBrains Mono (for addresses/hashes)
```

### Layout
1. **Header**: Logo + Wallet Connect Button (sticky)
2. **Hero Section**: Title + Subtitle + Network Status Badge
3. **TLD Grid**: 3 columns (desktop), 1 column (mobile)
4. **Minting Form**: Slide-in modal after TLD selection
5. **Footer**: Links to explorer, docs, social

---

## PAGE STRUCTURE

### Main Page (`/`)

**Header Component:**
```tsx
<header className="sticky top-0 z-50 bg-slate-900/80 backdrop-blur-lg border-b border-purple-500/30">
  <nav className="max-w-7xl mx-auto px-4 py-4 flex items-center justify-between">
    <div className="flex items-center gap-2">
      <img src="/unykorn-logo.svg" alt="Unykorn" className="h-10" />
      <span className="text-2xl font-bold text-white">Unykorn</span>
    </div>
    
    {/* Network Status Badge */}
    <div className="flex items-center gap-2 bg-green-500/20 border border-green-500/50 rounded-full px-4 py-2">
      <div className="w-3 h-3 bg-green-400 rounded-full animate-pulse" />
      <span className="text-green-300 text-sm">Chain 8810 Live</span>
    </div>
    
    {/* Wallet Connect Button */}
    <button 
      onClick={connectWallet}
      className="px-6 py-3 bg-gradient-to-r from-purple-500 to-pink-500 rounded-lg font-semibold hover:shadow-lg transition-all"
    >
      {walletConnected ? truncateAddress(address) : 'Connect Wallet'}
    </button>
  </nav>
</header>
```

**Hero Section:**
```tsx
<section className="text-center py-20 px-4">
  <h1 className="text-7xl font-bold mb-6">
    <span className="bg-gradient-to-r from-purple-400 via-pink-400 to-cyan-400 bg-clip-text text-transparent">
      Mint Sovereign TLDs
    </span>
  </h1>
  <p className="text-2xl text-slate-300 mb-8">
    Register asset-backed top-level domains on the Unykorn L1 blockchain
  </p>
  <p className="text-lg text-slate-400 max-w-2xl mx-auto">
    Each TLD is backed by real-world assets: gold, real estate, energy credits, and more. 
    True ownership stored on Layer 1. No intermediaries. No censorship.
  </p>
</section>
```

**TLD Grid:**
```tsx
<section className="max-w-7xl mx-auto px-4 py-12">
  <h2 className="text-4xl font-bold text-white mb-8">Available Sovereign TLDs</h2>
  
  <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
    {tlds.map(tld => (
      <TLDCard 
        key={tld.name}
        tld={tld}
        onSelect={() => setSelectedTLD(tld)}
        isSelected={selectedTLD?.name === tld.name}
      />
    ))}
  </div>
</section>
```

**TLD Card Component:**
```tsx
interface TLDCardProps {
  tld: TLD
  onSelect: () => void
  isSelected: boolean
}

function TLDCard({ tld, onSelect, isSelected }: TLDCardProps) {
  return (
    <button
      onClick={onSelect}
      className={`text-left p-6 rounded-xl backdrop-blur-sm transition-all transform hover:scale-105 ${
        isSelected 
          ? 'bg-purple-500/30 border-2 border-purple-400 shadow-lg shadow-purple-500/50'
          : 'bg-white/10 border border-white/20 hover:bg-white/20'
      }`}
    >
      <div className="flex items-center gap-4 mb-4">
        <div className="text-5xl">{tld.icon}</div>
        <div className="flex-1">
          <div className="text-3xl font-bold text-white">{tld.name}</div>
          <div className="text-purple-300 text-sm">{tld.description}</div>
        </div>
      </div>
      
      <div className="space-y-2 mb-4">
        <div className="flex items-center justify-between">
          <span className="text-slate-400 text-sm">Price</span>
          <span className="text-2xl font-bold text-pink-400">{tld.price} UNYK</span>
        </div>
        <div className="flex items-center justify-between">
          <span className="text-slate-400 text-sm">USD Value</span>
          <span className="text-lg text-slate-300">${tld.priceUsd.toLocaleString()}</span>
        </div>
      </div>
      
      <div className="bg-purple-500/10 border border-purple-500/30 rounded-lg p-3 mb-3">
        <div className="text-xs text-purple-300 mb-1">Asset Backed By:</div>
        <div className="text-sm text-white">{tld.assetBacked}</div>
      </div>
      
      <div className="flex items-center justify-between">
        <div className="text-xs text-slate-400">Min: {tld.minInvestment}</div>
        <div className="px-3 py-1 bg-green-500/20 border border-green-500 rounded-full text-green-300 text-xs">
          Available
        </div>
      </div>
    </button>
  )
}
```

**Minting Modal:**
```tsx
function MintingModal({ tld, onClose }: MintingModalProps) {
  const [ownerAddress, setOwnerAddress] = useState('')
  const [minting, setMinting] = useState(false)
  const [txHash, setTxHash] = useState<string | null>(null)

  const handleMint = async () => {
    setMinting(true)
    try {
      // Sign the mint request with wallet
      const nonce = Date.now()
      const message = `Mint ${tld.name} to ${ownerAddress} at ${nonce}`
      const signature = await signMessage(message)
      
      // Call the mint API
      const response = await fetch('https://api.unykorn.org/api/tlds/mint', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          tldName: tld.name,
          ownerAddress,
          signature,
          nonce,
          chainId: 8810
        })
      })
      
      const data = await response.json()
      
      if (data.success) {
        setTxHash(data.transactionHash)
      } else {
        alert(`Error: ${data.error}`)
      }
    } catch (error) {
      console.error('Mint error:', error)
      alert('Minting failed. Please try again.')
    } finally {
      setMinting(false)
    }
  }

  return (
    <div className="fixed inset-0 bg-black/80 backdrop-blur-sm flex items-center justify-center z-50">
      <div className="bg-slate-900 border-2 border-purple-500 rounded-2xl p-8 max-w-lg w-full mx-4">
        {!txHash ? (
          <>
            <h2 className="text-3xl font-bold text-white mb-6">
              Register {tld.name}
            </h2>
            
            <div className="space-y-6">
              <div>
                <label className="block text-purple-200 mb-2 font-medium">
                  Owner Unykorn Address
                </label>
                <input
                  type="text"
                  value={ownerAddress}
                  onChange={(e) => setOwnerAddress(e.target.value)}
                  placeholder="0x..."
                  className="w-full px-4 py-3 bg-white/10 border border-purple-500/30 rounded-lg text-white"
                />
              </div>

              {/* Pricing Summary */}
              <div className="bg-purple-500/10 border border-purple-500/30 rounded-lg p-6">
                <h3 className="text-xl font-bold text-purple-200 mb-4">Summary</h3>
                <div className="space-y-3">
                  <div className="flex justify-between">
                    <span className="text-purple-300">TLD:</span>
                    <span className="text-white font-bold">{tld.name}</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-purple-300">Price:</span>
                    <span className="text-pink-400 font-bold">{tld.price} UNYK</span>
                  </div>
                  <div className="flex justify-between">
                    <span className="text-purple-300">Network Fee:</span>
                    <span className="text-white">~5 UNYK</span>
                  </div>
                  <div className="border-t border-purple-500/30 pt-3 flex justify-between">
                    <span className="text-purple-200 font-bold">Total:</span>
                    <span className="text-pink-400 font-bold text-xl">{tld.price + 5} UNYK</span>
                  </div>
                </div>
              </div>

              <div className="flex gap-4">
                <button
                  onClick={onClose}
                  className="flex-1 py-3 bg-slate-700 rounded-lg font-semibold hover:bg-slate-600"
                >
                  Cancel
                </button>
                <button
                  onClick={handleMint}
                  disabled={!ownerAddress || minting}
                  className="flex-1 py-3 bg-gradient-to-r from-purple-500 to-pink-500 rounded-lg font-semibold disabled:opacity-50"
                >
                  {minting ? 'Minting...' : 'Mint TLD'}
                </button>
              </div>
            </div>
          </>
        ) : (
          <>
            <div className="text-center">
              <div className="text-6xl mb-4">✅</div>
              <h2 className="text-3xl font-bold text-green-300 mb-4">
                TLD Minted Successfully!
              </h2>
              <p className="text-green-200 mb-6">
                Your sovereign domain {tld.name} has been registered.
              </p>
              
              <div className="bg-black/30 rounded-lg p-4 mb-6 font-mono text-sm">
                <div className="text-green-400 mb-1">Transaction Hash:</div>
                <div className="text-green-200 break-all">{txHash}</div>
              </div>
              
              <div className="flex gap-4">
                <a
                  href={`https://explorer.unykorn.org/tx/${txHash}`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="flex-1 py-3 bg-green-500 rounded-lg font-semibold hover:bg-green-600"
                >
                  View in Explorer
                </a>
                <button
                  onClick={onClose}
                  className="flex-1 py-3 bg-purple-500 rounded-lg font-semibold hover:bg-purple-600"
                >
                  Close
                </button>
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  )
}
```

---

## WALLET INTEGRATION

### Web3 Setup
```typescript
import { ethers } from 'ethers'

// Connect Wallet
async function connectWallet() {
  if (!window.ethereum) {
    alert('Please install MetaMask!')
    return
  }
  
  try {
    const provider = new ethers.BrowserProvider(window.ethereum)
    const accounts = await provider.send('eth_requestAccounts', [])
    const signer = await provider.getSigner()
    const address = await signer.getAddress()
    
    // Switch to Unykorn chain (8810)
    try {
      await provider.send('wallet_switchEthereumChain', [{ chainId: '0x226A' }])
    } catch (error: any) {
      if (error.code === 4902) {
        // Add Unykorn chain if not present
        await provider.send('wallet_addEthereumChain', [{
          chainId: '0x226A',
          chainName: 'Unykorn L1',
          nativeCurrency: {
            name: 'UNYK',
            symbol: 'UNYK',
            decimals: 18
          },
          rpcUrls: ['https://rpc.unykorn.org'],
          blockExplorerUrls: ['https://explorer.unykorn.org']
        }])
      }
    }
    
    return { provider, signer, address }
  } catch (error) {
    console.error('Wallet connection error:', error)
    throw error
  }
}

// Sign Message
async function signMessage(message: string) {
  const { signer } = await connectWallet()
  return await signer.signMessage(message)
}
```

---

## ANIMATIONS

### Animated Background Blobs
```tsx
<div className="fixed inset-0 overflow-hidden pointer-events-none">
  <div className="absolute -top-40 -right-40 w-80 h-80 bg-purple-500 rounded-full mix-blend-multiply filter blur-xl opacity-20 animate-blob" />
  <div className="absolute -bottom-40 -left-40 w-80 h-80 bg-pink-500 rounded-full mix-blend-multiply filter blur-xl opacity-20 animate-blob animation-delay-2000" />
  <div className="absolute top-1/2 left-1/2 w-80 h-80 bg-cyan-500 rounded-full mix-blend-multiply filter blur-xl opacity-20 animate-blob animation-delay-4000" />
</div>

<style jsx>{`
  @keyframes blob {
    0%, 100% { transform: translate(0px, 0px) scale(1); }
    33% { transform: translate(30px, -50px) scale(1.1); }
    66% { transform: translate(-20px, 20px) scale(0.9); }
  }
  .animate-blob { animation: blob 7s infinite; }
  .animation-delay-2000 { animation-delay: 2s; }
  .animation-delay-4000 { animation-delay: 4s; }
`}</style>
```

---

## DEPLOYMENT INSTRUCTIONS

### Environment Variables
Create `.env.local`:
```bash
NEXT_PUBLIC_API_URL=https://api.unykorn.org
NEXT_PUBLIC_CHAIN_ID=8810
NEXT_PUBLIC_EXPLORER_URL=https://explorer.unykorn.org
```

### Build & Deploy
```bash
npm run build
npm run start
```

### Cloudflare Pages Setup
1. Connect GitHub repo
2. Build command: `npm run build`
3. Output directory: `.next`
4. Add environment variables in dashboard
5. Custom domain: `demo.unykorn.org` or `mint.unykorn.org`

---

## SUCCESS CRITERIA

✅ **Wallet connects** to MetaMask/WalletConnect  
✅ **TLDs load** from API at `GET /api/tlds/available`  
✅ **Minting works** via `POST /api/tlds/mint`  
✅ **Transaction hash** links to explorer  
✅ **Responsive design** works on mobile  
✅ **Animations smooth** on 60fps  
✅ **Error handling** for failed transactions  
✅ **Network status** shows live chain state  

---

## BOLT.NEW PROMPT

**Copy this into Bolt.new:**

```
Create a production-ready Next.js 14 + TypeScript TLD minting portal for Unykorn L1 blockchain.

TECH STACK:
- Next.js 14, TypeScript, TailwindCSS, Framer Motion
- ethers.js v6 for wallet connection (MetaMask)
- API at https://api.unykorn.org

FEATURES:
1. Wallet connect button (top right) - connects to MetaMask and switches to chain 8810
2. Hero section with animated gradient title "Mint Sovereign TLDs"
3. Grid of 9 TLD cards showing .gold, .reit, .energy, .carbon, .agent, .private, .vault, .rwa, .oil
4. Each card shows: icon (emoji), name, price in UNYK, USD price, description, asset backing, availability badge
5. Click TLD card → opens minting modal with owner address input and pricing summary
6. Mint button signs transaction with wallet and calls POST /api/tlds/mint
7. Success screen shows transaction hash and "View in Explorer" link
8. Animated gradient background with floating blobs
9. Network status badge in header showing "Chain 8810 Live" with green pulse

COLOR SCHEME:
- Background: gradient from slate-900 to slate-800
- Primary: purple-500, pink-500, cyan-400
- Cards: white/10 with purple border on hover
- Success: green-500

API INTEGRATION:
GET /api/tlds/available - returns array of TLD objects
POST /api/tlds/mint - body: {tldName, ownerAddress, signature, nonce, chainId}

Make it beautiful, responsive, and production-ready with smooth animations.
```

---

**TIME TO BUILD:** ~30 minutes in Bolt.new  
**RESULT:** Fully functional TLD minting portal ready to deploy
