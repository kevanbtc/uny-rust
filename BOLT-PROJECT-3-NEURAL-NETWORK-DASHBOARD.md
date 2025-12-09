# 🧠 BOLT.NEW PROJECT 3: NEURAL NETWORK DASHBOARD

**Deploy to:** `legal.unykorn.org` or `neural.unykorn.org`

---

## PROJECT BRIEF FOR BOLT.NEW

**Create a production-ready interactive dashboard for the Unykorn Hierarchical Compliance Engine - a 3-layer financial neural network that visualizes real-time compliance signals, network topology, and transaction flows across Root Registry → TLD Authorities → Jurisdiction Shells.**

This is NOT a simple blockchain explorer. This is a **regulatory brain visualization** showing how compliance signals propagate through the network in real-time.

---

## TECHNICAL REQUIREMENTS

### Tech Stack
- **Framework:** Next.js 14 with TypeScript
- **Visualization:** D3.js or React Flow for network graph
- **Styling:** TailwindCSS + custom gradients
- **Real-time:** WebSocket for live signal propagation
- **API:** RESTful + WebSocket at `https://api.unykorn.org/compliance` (or localhost:8899 for dev)

### Key Features
1. **3-Layer Network Topology Visualization** (interactive node graph)
2. **Live Signal Propagation** (animated compliance events)
3. **Transaction Testing Interface** (submit test transactions)
4. **Compliance Rule Inspector** (view all rules by layer)
5. **Sanctions Registry** (global blacklist)
6. **KYC Provider Registry** (approved verifiers)

---

## BACKEND API INTEGRATION

### Base URL
```
Production: https://api.unykorn.org/compliance
Development: http://localhost:8899
```

### API Endpoints

#### 1. Get Network Topology
```http
GET /api/topology
```

**Response:**
```json
{
  "layers": [
    {
      "name": "Root Compliance Registry",
      "id": "root",
      "type": "registry",
      "address": "0xROOT_COMPLIANCE_REGISTRY",
      "rules": [
        {
          "id": "FATF-R16",
          "description": "FATF Recommendation 16: Wire transfers >$1000 require KYC",
          "mandatory": true,
          "severity": "critical"
        },
        {
          "id": "SEC-17a-4",
          "description": "SEC Rule 17a-4: Financial records must be retained 6 years",
          "mandatory": true,
          "severity": "high"
        }
      ],
      "sanctionedEntities": [
        "0xBADADD4E55",
        "0xEVILADDRE55"
      ],
      "approvedKycProviders": [
        "Onfido",
        "Jumio",
        "Sumsub"
      ]
    },
    {
      "name": "TLD Authorities",
      "id": "tlds",
      "type": "authorities",
      "children": [
        {
          "name": ".gold",
          "id": "gold",
          "address": "0xGOLD_AUTHORITY",
          "rules": [
            {
              "id": "GOLD-ASSAY",
              "description": "Valid assay certificate required",
              "mandatory": true,
              "severity": "critical"
            },
            {
              "id": "GOLD-CUSTODY",
              "description": "Physical gold in approved vault with insurance",
              "mandatory": true,
              "severity": "critical"
            }
          ],
          "minAssetValue": "1000 UNYK",
          "fractionalOwnership": true
        },
        {
          "name": ".reit",
          "id": "reit",
          "address": "0xREIT_AUTHORITY",
          "rules": [
            {
              "id": "REIT-DEED",
              "description": "Legal deed and title insurance required",
              "mandatory": true,
              "severity": "critical"
            },
            {
              "id": "REIT-APPRAISAL",
              "description": "Professional appraisal within 90 days",
              "mandatory": true,
              "severity": "high"
            }
          ],
          "minAssetValue": "50000 UNYK",
          "fractionalOwnership": true
        },
        {
          "name": ".energy",
          "id": "energy",
          "address": "0xENERGY_AUTHORITY",
          "rules": [
            {
              "id": "ENERGY-METER",
              "description": "Verified meter readings from approved source",
              "mandatory": true,
              "severity": "high"
            },
            {
              "id": "ENERGY-CARBON",
              "description": "Carbon intensity metadata required",
              "mandatory": true,
              "severity": "medium"
            }
          ],
          "minAssetValue": "2000 UNYK",
          "fractionalOwnership": true,
          "crossBorder": true
        }
      ]
    },
    {
      "name": "Jurisdiction Shells",
      "id": "jurisdictions",
      "type": "shells",
      "children": [
        {
          "name": "UAE DMCC Bank",
          "id": "uae-dmcc",
          "parentTld": "gold",
          "address": "0xUAE_DMCC_BANK",
          "clientType": "Bank",
          "rules": [
            {
              "id": "UAE-CAPITAL",
              "description": "Maintain UAE Central Bank capital requirements",
              "mandatory": true,
              "severity": "critical"
            }
          ],
          "maxTransactionSize": "1000000 USD",
          "kycRefreshDays": 365,
          "accreditedOnly": false
        },
        {
          "name": "Singapore MAS Fund",
          "id": "sg-mas",
          "parentTld": "reit",
          "address": "0xSINGAPORE_MAS_FUND",
          "clientType": "Investment Fund",
          "rules": [
            {
              "id": "SG-ACCREDITED",
              "description": "Only accredited investors permitted",
              "mandatory": true,
              "severity": "critical"
            }
          ],
          "maxTransactionSize": "10000000 USD",
          "kycRefreshDays": 180,
          "accreditedOnly": true
        }
      ]
    }
  ]
}
```

#### 2. Check Transaction Compliance
```http
POST /api/check-compliance
Content-Type: application/json
```

**Request:**
```json
{
  "from": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "to": "0x853e46Dd7745D0643D0754Af375C0542A6B8e0E5",
  "value": 5000,
  "asset": ".gold",
  "jurisdiction": "uae-dmcc",
  "metadata": {
    "kycVerified": true,
    "kycProvider": "Onfido",
    "kycTimestamp": 1670000000,
    "assayCertificate": "ASSAY-12345",
    "vaultLocation": "Dubai DMCC"
  }
}
```

**Response (Success):**
```json
{
  "compliant": true,
  "checks": [
    {
      "layer": "Root",
      "rule": "FATF-R16",
      "status": "PASS",
      "reason": "KYC verified via Onfido"
    },
    {
      "layer": "Root",
      "rule": "SANCTIONS-CHECK",
      "status": "PASS",
      "reason": "No sanctioned entities detected"
    },
    {
      "layer": "TLD (.gold)",
      "rule": "GOLD-ASSAY",
      "status": "PASS",
      "reason": "Valid assay certificate: ASSAY-12345"
    },
    {
      "layer": "TLD (.gold)",
      "rule": "GOLD-CUSTODY",
      "status": "PASS",
      "reason": "Gold in approved vault: Dubai DMCC"
    },
    {
      "layer": "Jurisdiction (UAE DMCC)",
      "rule": "UAE-CAPITAL",
      "status": "PASS",
      "reason": "Capital requirements satisfied"
    }
  ],
  "timestamp": 1670000000
}
```

**Response (Failure):**
```json
{
  "compliant": false,
  "checks": [
    {
      "layer": "Root",
      "rule": "SANCTIONS-CHECK",
      "status": "FAIL",
      "reason": "Sender address is sanctioned: 0x742d35Cc..."
    }
  ],
  "rejectionReason": "Sanctioned entity detected at Root layer",
  "timestamp": 1670000000
}
```

#### 3. Propagate Compliance Signal
```http
POST /api/propagate-signal
Content-Type: application/json
```

**Request:**
```json
{
  "source": "uae-dmcc",
  "signal": "fraud_detected",
  "severity": "critical",
  "entity": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "details": "Suspicious transaction pattern detected"
}
```

**Response:**
```json
{
  "propagated": true,
  "path": [
    "uae-dmcc (Jurisdiction)",
    "gold (TLD Authority)",
    "root (Root Registry)"
  ],
  "notified": [
    "all .gold jurisdictions",
    "all TLD authorities",
    "global registry"
  ],
  "timestamp": 1670000000
}
```

#### 4. Get Sanctions List
```http
GET /api/sanctions
```

**Response:**
```json
{
  "sanctionedEntities": [
    {
      "address": "0xBADADD4E55",
      "reason": "OFAC sanctions",
      "addedAt": 1660000000,
      "jurisdiction": "US"
    },
    {
      "address": "0xEVILADDRE55",
      "reason": "EU sanctions",
      "addedAt": 1665000000,
      "jurisdiction": "EU"
    }
  ]
}
```

#### 5. Get KYC Providers
```http
GET /api/kyc-providers
```

**Response:**
```json
{
  "providers": [
    {
      "name": "Onfido",
      "approved": true,
      "certifications": ["ISO 27001", "SOC 2"],
      "coverage": ["Global"]
    },
    {
      "name": "Jumio",
      "approved": true,
      "certifications": ["ISO 27001"],
      "coverage": ["Global"]
    }
  ]
}
```

#### 6. WebSocket for Live Signal Feed
```
wss://api.unykorn.org/compliance/ws
```

**Messages:**
```json
{
  "event": "signal_propagated",
  "data": {
    "signal": "fraud_detected",
    "source": "uae-dmcc",
    "severity": "critical",
    "path": ["uae-dmcc", "gold", "root"],
    "timestamp": 1670000000
  }
}
```

---

## DESIGN SPECIFICATION

### Color Palette
```css
Background: #0A0E1A (Deep Navy)
Secondary: #1A1F2E (Dark Slate)
Border: #2D3548 (Slate-700)

Layer Colors:
- Root: #DC2626 (Red-600) - Critical global rules
- TLD: #F59E0B (Amber-500) - Asset-specific authorities
- Jurisdiction: #3B82F6 (Blue-500) - Client-specific shells

Signals:
- Fraud: #EF4444 (Red-500)
- Warning: #F59E0B (Amber-500)
- Success: #10B981 (Green-500)

Text:
- Primary: #F1F5F9 (Slate-100)
- Secondary: #94A3B8 (Slate-400)
- Accent: #06B6D4 (Cyan-400)
```

### Typography
```
Headings: Inter Bold
Body: Inter Regular
Technical: JetBrains Mono
```

---

## PAGE STRUCTURE

### Main Dashboard (`/`)

**Header:**
```tsx
<header className="bg-slate-900/80 backdrop-blur-lg border-b border-slate-700 sticky top-0 z-50">
  <nav className="max-w-7xl mx-auto px-4 py-4">
    <div className="flex items-center justify-between">
      <div className="flex items-center gap-3">
        <div className="w-10 h-10 bg-gradient-to-br from-red-500 via-amber-500 to-blue-500 rounded-lg" />
        <div>
          <h1 className="text-xl font-bold text-white">Unykorn Neural Network</h1>
          <p className="text-xs text-slate-400">Hierarchical Compliance Engine</p>
        </div>
      </div>
      
      <div className="flex items-center gap-6">
        <div className="text-sm">
          <span className="text-slate-400">Active Nodes:</span>
          <span className="text-white ml-2 font-bold">6</span>
        </div>
        <div className="text-sm">
          <span className="text-slate-400">Signals Today:</span>
          <span className="text-cyan-400 ml-2 font-bold">1,247</span>
        </div>
        <div className="flex items-center gap-2">
          <div className="w-2 h-2 bg-green-400 rounded-full animate-pulse" />
          <span className="text-green-300 text-sm">Network Live</span>
        </div>
      </div>
    </div>
  </nav>
</header>
```

**Network Topology Visualization:**
```tsx
<section className="max-w-7xl mx-auto px-4 py-8">
  <div className="bg-slate-900 border border-slate-700 rounded-xl p-8 mb-8">
    <h2 className="text-2xl font-bold text-white mb-6">3-Layer Neural Architecture</h2>
    
    {/* D3/React Flow Network Graph */}
    <div className="h-[600px] relative">
      <NetworkGraph topology={topology} onNodeClick={handleNodeClick} />
    </div>
    
    {/* Legend */}
    <div className="flex items-center gap-6 mt-6 text-sm">
      <div className="flex items-center gap-2">
        <div className="w-4 h-4 bg-red-600 rounded-full" />
        <span className="text-slate-300">Root Registry (Layer 1)</span>
      </div>
      <div className="flex items-center gap-2">
        <div className="w-4 h-4 bg-amber-500 rounded-full" />
        <span className="text-slate-300">TLD Authorities (Layer 2)</span>
      </div>
      <div className="flex items-center gap-2">
        <div className="w-4 h-4 bg-blue-500 rounded-full" />
        <span className="text-slate-300">Jurisdiction Shells (Layer 3)</span>
      </div>
    </div>
  </div>
</section>
```

**Live Signal Feed:**
```tsx
<section className="max-w-7xl mx-auto px-4 py-8">
  <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
    {/* Signal Feed */}
    <div className="bg-slate-900 border border-slate-700 rounded-xl p-6">
      <div className="flex items-center justify-between mb-6">
        <h3 className="text-xl font-bold text-white">Live Compliance Signals</h3>
        <div className="flex items-center gap-2 text-green-400 text-sm">
          <div className="w-2 h-2 bg-green-400 rounded-full animate-pulse" />
          <span>Real-time</span>
        </div>
      </div>
      
      <div className="space-y-3 max-h-[400px] overflow-y-auto">
        {signals.map(signal => (
          <SignalCard key={signal.id} signal={signal} />
        ))}
      </div>
    </div>
    
    {/* Transaction Testing */}
    <div className="bg-slate-900 border border-slate-700 rounded-xl p-6">
      <h3 className="text-xl font-bold text-white mb-6">Test Transaction Compliance</h3>
      
      <form onSubmit={handleTestTransaction} className="space-y-4">
        <input
          type="text"
          placeholder="From Address (0x...)"
          className="w-full px-4 py-2 bg-slate-800 border border-slate-700 rounded text-white"
          value={testTx.from}
          onChange={(e) => setTestTx({...testTx, from: e.target.value})}
        />
        
        <input
          type="text"
          placeholder="To Address (0x...)"
          className="w-full px-4 py-2 bg-slate-800 border border-slate-700 rounded text-white"
          value={testTx.to}
          onChange={(e) => setTestTx({...testTx, to: e.target.value})}
        />
        
        <input
          type="number"
          placeholder="Amount (USD)"
          className="w-full px-4 py-2 bg-slate-800 border border-slate-700 rounded text-white"
          value={testTx.value}
          onChange={(e) => setTestTx({...testTx, value: e.target.value})}
        />
        
        <select
          className="w-full px-4 py-2 bg-slate-800 border border-slate-700 rounded text-white"
          value={testTx.asset}
          onChange={(e) => setTestTx({...testTx, asset: e.target.value})}
        >
          <option value="">Select TLD Asset</option>
          <option value=".gold">Gold (.gold)</option>
          <option value=".reit">Real Estate (.reit)</option>
          <option value=".energy">Energy (.energy)</option>
        </select>
        
        <button
          type="submit"
          className="w-full py-3 bg-gradient-to-r from-cyan-500 to-blue-500 rounded-lg font-semibold hover:shadow-lg transition-all"
        >
          Check Compliance
        </button>
      </form>
      
      {/* Results */}
      {complianceResult && (
        <div className={`mt-6 p-4 rounded-lg border-2 ${
          complianceResult.compliant 
            ? 'bg-green-500/10 border-green-500' 
            : 'bg-red-500/10 border-red-500'
        }`}>
          <div className="flex items-center gap-2 mb-4">
            <span className="text-2xl">{complianceResult.compliant ? '✅' : '❌'}</span>
            <span className={`font-bold ${
              complianceResult.compliant ? 'text-green-300' : 'text-red-300'
            }`}>
              {complianceResult.compliant ? 'COMPLIANT' : 'REJECTED'}
            </span>
          </div>
          
          <div className="space-y-2">
            {complianceResult.checks.map((check, i) => (
              <div key={i} className="flex items-center gap-2 text-sm">
                <span className={check.status === 'PASS' ? 'text-green-400' : 'text-red-400'}>
                  {check.status === 'PASS' ? '✓' : '✗'}
                </span>
                <span className="text-slate-300">
                  <span className="font-mono text-cyan-400">{check.rule}</span> @ {check.layer}
                </span>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  </div>
</section>
```

**Signal Card Component:**
```tsx
function SignalCard({ signal }: { signal: Signal }) {
  const severityColors = {
    critical: 'bg-red-500/20 border-red-500 text-red-300',
    high: 'bg-orange-500/20 border-orange-500 text-orange-300',
    medium: 'bg-amber-500/20 border-amber-500 text-amber-300',
    low: 'bg-blue-500/20 border-blue-500 text-blue-300'
  }
  
  return (
    <div className={`border rounded-lg p-4 ${severityColors[signal.severity]}`}>
      <div className="flex items-center justify-between mb-2">
        <span className="font-semibold">{signal.signal.replace('_', ' ').toUpperCase()}</span>
        <span className="text-xs">{formatTime(signal.timestamp)}</span>
      </div>
      
      <div className="text-sm mb-2">
        <span className="opacity-70">Source:</span> <span className="font-mono">{signal.source}</span>
      </div>
      
      <div className="text-sm mb-3">
        <span className="opacity-70">Path:</span> {signal.path.join(' → ')}
      </div>
      
      {signal.entity && (
        <div className="text-xs font-mono bg-black/20 rounded px-2 py-1">
          Entity: {truncateAddress(signal.entity)}
        </div>
      )}
    </div>
  )
}
```

**Rule Inspector Section:**
```tsx
<section className="max-w-7xl mx-auto px-4 py-8">
  <h2 className="text-2xl font-bold text-white mb-6">Compliance Rules by Layer</h2>
  
  <div className="space-y-6">
    {/* Root Rules */}
    <div className="bg-slate-900 border-2 border-red-600 rounded-xl p-6">
      <div className="flex items-center gap-3 mb-4">
        <div className="w-10 h-10 bg-red-600 rounded-lg flex items-center justify-center text-2xl">
          🌐
        </div>
        <div>
          <h3 className="text-xl font-bold text-white">Root Compliance Registry</h3>
          <p className="text-sm text-slate-400">Global financial law enforcement</p>
        </div>
      </div>
      
      <div className="space-y-3">
        {rootRules.map(rule => (
          <RuleCard key={rule.id} rule={rule} layer="root" />
        ))}
      </div>
    </div>
    
    {/* TLD Rules */}
    <div className="bg-slate-900 border-2 border-amber-500 rounded-xl p-6">
      <div className="flex items-center gap-3 mb-4">
        <div className="w-10 h-10 bg-amber-500 rounded-lg flex items-center justify-center text-2xl">
          🏛️
        </div>
        <div>
          <h3 className="text-xl font-bold text-white">TLD Authorities</h3>
          <p className="text-sm text-slate-400">Asset-specific regulatory authorities</p>
        </div>
      </div>
      
      {tldAuthorities.map(tld => (
        <div key={tld.id} className="mb-4">
          <h4 className="text-lg font-semibold text-amber-300 mb-2">{tld.name}</h4>
          <div className="space-y-2">
            {tld.rules.map(rule => (
              <RuleCard key={rule.id} rule={rule} layer="tld" />
            ))}
          </div>
        </div>
      ))}
    </div>
    
    {/* Jurisdiction Rules */}
    <div className="bg-slate-900 border-2 border-blue-500 rounded-xl p-6">
      <div className="flex items-center gap-3 mb-4">
        <div className="w-10 h-10 bg-blue-500 rounded-lg flex items-center justify-center text-2xl">
          🏦
        </div>
        <div>
          <h3 className="text-xl font-bold text-white">Jurisdiction Shells</h3>
          <p className="text-sm text-slate-400">Client-specific authorities</p>
        </div>
      </div>
      
      {jurisdictions.map(juris => (
        <div key={juris.id} className="mb-4">
          <h4 className="text-lg font-semibold text-blue-300 mb-2">{juris.name}</h4>
          <div className="space-y-2">
            {juris.rules.map(rule => (
              <RuleCard key={rule.id} rule={rule} layer="jurisdiction" />
            ))}
          </div>
        </div>
      ))}
    </div>
  </div>
</section>
```

**Rule Card Component:**
```tsx
function RuleCard({ rule, layer }: { rule: Rule; layer: string }) {
  const layerColors = {
    root: 'border-red-500/30 bg-red-500/5',
    tld: 'border-amber-500/30 bg-amber-500/5',
    jurisdiction: 'border-blue-500/30 bg-blue-500/5'
  }
  
  return (
    <div className={`border rounded-lg p-4 ${layerColors[layer]}`}>
      <div className="flex items-center justify-between mb-2">
        <span className="font-mono text-cyan-400 font-semibold">{rule.id}</span>
        {rule.mandatory && (
          <span className="px-2 py-1 bg-red-500/20 border border-red-500 rounded text-red-300 text-xs">
            MANDATORY
          </span>
        )}
      </div>
      <p className="text-slate-300 text-sm">{rule.description}</p>
    </div>
  )
}
```

---

## NETWORK GRAPH IMPLEMENTATION

### Using React Flow
```tsx
import ReactFlow, { Node, Edge } from 'reactflow'
import 'reactflow/dist/style.css'

function NetworkGraph({ topology, onNodeClick }) {
  const nodes: Node[] = [
    // Root node
    {
      id: 'root',
      type: 'custom',
      position: { x: 400, y: 50 },
      data: { 
        label: 'Root Registry',
        layer: 'root',
        rules: topology.layers[0].rules.length
      }
    },
    // TLD nodes
    ...topology.layers[1].children.map((tld, i) => ({
      id: tld.id,
      type: 'custom',
      position: { x: 200 + (i * 200), y: 250 },
      data: {
        label: tld.name,
        layer: 'tld',
        rules: tld.rules.length
      }
    })),
    // Jurisdiction nodes
    ...topology.layers[2].children.map((juris, i) => ({
      id: juris.id,
      type: 'custom',
      position: { x: 150 + (i * 250), y: 450 },
      data: {
        label: juris.name,
        layer: 'jurisdiction',
        rules: juris.rules.length
      }
    }))
  ]
  
  const edges: Edge[] = [
    // Root → TLDs
    ...topology.layers[1].children.map(tld => ({
      id: `root-${tld.id}`,
      source: 'root',
      target: tld.id,
      animated: true,
      style: { stroke: '#F59E0B' }
    })),
    // TLDs → Jurisdictions
    ...topology.layers[2].children.map(juris => ({
      id: `${juris.parentTld}-${juris.id}`,
      source: juris.parentTld,
      target: juris.id,
      animated: true,
      style: { stroke: '#3B82F6' }
    }))
  ]
  
  return (
    <ReactFlow
      nodes={nodes}
      edges={edges}
      onNodeClick={(event, node) => onNodeClick(node)}
      fitView
    >
      <Background />
      <Controls />
    </ReactFlow>
  )
}
```

---

## WEBSOCKET INTEGRATION

```typescript
// hooks/useSignalFeed.ts
import { useEffect, useState } from 'react'

export function useSignalFeed() {
  const [signals, setSignals] = useState<Signal[]>([])
  
  useEffect(() => {
    const ws = new WebSocket('wss://api.unykorn.org/compliance/ws')
    
    ws.onmessage = (event) => {
      const data = JSON.parse(event.data)
      if (data.event === 'signal_propagated') {
        setSignals(prev => [data.data, ...prev].slice(0, 50))
      }
    }
    
    return () => ws.close()
  }, [])
  
  return signals
}
```

---

## DEPLOYMENT

### Environment Variables
```bash
NEXT_PUBLIC_API_URL=https://api.unykorn.org/compliance
NEXT_PUBLIC_WS_URL=wss://api.unykorn.org/compliance/ws
```

### Cloudflare Pages
- Domain: `legal.unykorn.org` or `neural.unykorn.org`
- Build: `npm run build`
- Output: `.next`

---

## BOLT.NEW PROMPT

```
Create a production-ready hierarchical compliance engine dashboard for Unykorn neural network.

TECH STACK:
Next.js 14, TypeScript, TailwindCSS, React Flow (network graph), WebSocket

FEATURES:
1. 3-layer network topology graph showing Root Registry → TLD Authorities → Jurisdiction Shells
2. Live signal feed (WebSocket) showing fraud alerts, warnings, compliance events
3. Transaction compliance tester - input from/to/amount/asset, get real-time compliance check
4. Rule inspector showing all rules by layer (Root=red, TLD=amber, Jurisdiction=blue)
5. Sanctions registry table
6. Network stats in header (active nodes, signals today, live indicator)

NETWORK GRAPH:
- Root node at top (red, circle, 100px)
- 3 TLD nodes middle layer (amber, circles, 80px)
- 2 jurisdiction nodes bottom (blue, circles, 60px)
- Animated edges showing signal flow
- Click node → show details sidebar

LIVE SIGNAL FEED:
- Real-time WebSocket updates
- Color-coded by severity (critical=red, high=orange, medium=amber, low=blue)
- Show: signal type, source, path, timestamp, entity address

TRANSACTION TESTER:
- Form: from, to, amount, asset dropdown (.gold/.reit/.energy)
- Submit → call POST /api/check-compliance
- Show results: ✅ COMPLIANT or ❌ REJECTED with rule-by-rule breakdown

COLOR SCHEME:
- Background: deep navy #0A0E1A
- Root layer: red-600
- TLD layer: amber-500
- Jurisdiction layer: blue-500
- Text: slate-100

API:
- GET /api/topology - network structure
- POST /api/check-compliance - test transaction
- WSS /ws - live signal feed

Make it visually stunning with smooth animations and production-ready.
```

---

**TIME TO BUILD:** ~60 minutes in Bolt.new  
**RESULT:** Interactive neural network compliance dashboard with live signal propagation
