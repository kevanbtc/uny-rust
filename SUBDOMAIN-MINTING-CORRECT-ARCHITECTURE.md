# 🦄 UNYKORN SUBDOMAIN MINTING PORTAL - CORRECT ARCHITECTURE

**CRITICAL CORRECTION**: Unykorn does NOT sell TLD roots. The roots (.gold, .reit, .energy, etc.) are **sovereign asset ecosystems** owned and governed by Unykorn. Users mint **SUBDOMAINS** - programmable identity units, vaults, AI agents, and asset accounts.

---

## 🎯 THE CORRECT MENTAL MODEL

### ❌ WRONG (Old Thinking):
"Buy `.gold` TLD for 1000 UNYK"

### ✅ CORRECT (Unykorn Architecture):
"Mint `myvault.gold` subdomain identity for 1000 UNYK"

---

## 🏗️ WHAT IS ACTUALLY BEING MINTED

When a user pays UNYK/U-USD, they receive:

### 1. **A Sovereign Subdomain NFT**
- Example: `aurum.gold`, `alpha.agent`, `vault007.private`
- Functions as: identity anchor, vault address, AI agent endpoint
- Compliant with: TLD-specific rules (gold requires assay certs, REIT requires deed)

### 2. **An ERC-6551 Vault Wallet**
- Automatically created token-bound account
- Can hold assets, execute transactions
- Inherits compliance from parent TLD

### 3. **A Compliance Profile**
- Tied to TLD Authority rules
- Subject to hierarchical enforcement (Root → TLD → Jurisdiction)
- KYC/sanctions checked at mint time

### 4. **Ecosystem Membership**
- Access to TLD-specific features
- Participation in asset-backed network
- Revenue-sharing eligibility (if applicable)

---

## 💎 THE 9 SOVEREIGN ECOSYSTEMS

### 🥇 `.gold` — Precious Metal Identity Network

**What You're Minting:** A gold-backed vault identity  
**Examples:** `aurum.gold` • `vault001.gold` • `premium.gold`  
**Price:** 1000 UNYK per subdomain  
**Asset Backing:** Physical gold reserves (VaultProof-certified)  
**Your Subdomain Gives You:**
- Sovereign identity NFT with gold asset class
- ERC-6551 vault wallet for precious metals
- Compliance profile: GOLD-ASSAY, GOLD-CUSTODY, GOLD-PURITY rules
- Membership in gold-backed financial network

**Use Cases:**
- Institutional gold vault accounts
- Fractional gold ownership identities
- Precious metals custody endpoints
- Gold-backed stablecoin issuers

---

### 🏢 `.reit` — Tokenized Real Estate Network

**What You're Minting:** A real estate entity identity  
**Examples:** `alpha.reit` • `fund3.reit` • `trust.reit`  
**Price:** 1500 UNYK per subdomain  
**Asset Backing:** Commercial real estate network  
**Compliance:** REIT-DEED, REIT-VALUATION, REIT-DISCLOSURE

**Use Cases:**
- REIT participant identities
- Property vault accounts
- Fractional ownership units
- Real estate fund entities

---

### ⚡ `.energy` — Energy Infrastructure Ecosystem

**What You're Minting:** An energy producer/consumer identity  
**Examples:** `node58.energy` • `gridlink.energy` • `solarhub.energy`  
**Price:** 2000 UNYK per subdomain  
**Asset Backing:** Renewable energy credits, mining infrastructure  
**Compliance:** ENERGY-METER, ENERGY-AUDIT, ENERGY-CARBON

**Use Cases:**
- Smart meter identities
- Mining operation endpoints
- Carbon-linked devices
- Energy credit vaults
- Grid operator accounts

---

### 🌱 `.carbon` — Global Carbon Offset Network

**What You're Minting:** A carbon market participant identity  
**Examples:** `offset22.carbon` • `forest.carbon` • `green.carbon`  
**Price:** 1200 UNYK per subdomain  
**Asset Backing:** Verified carbon offsets  

**Use Cases:**
- Carbon certificate vaults
- Offset issuer identities
- Environmental project accounts
- Carbon credit trading endpoints

---

### 🤖 `.agent` — AI Agent Identity Network

**What You're Minting:** An autonomous AI agent wallet  
**Examples:** `sales.agent` • `orion.agent` • `guardian.agent`  
**Price:** 800 UNYK per subdomain  
**Asset Backing:** AI agent revenue streams  

**Use Cases:**
- Autonomous trading bots
- AI-controlled wallets
- Smart contract executors
- Revenue-generating agents
- DAO automation endpoints

---

### 🔒 `.private` — Private Banking & Sovereign Trust Network

**What You're Minting:** A private banking entity  
**Examples:** `famtrust.private` • `vault007.private` • `alpha.private`  
**Price:** 5000 UNYK per subdomain  
**Asset Backing:** Private banking reserves  

**Use Cases:**
- Family trust identities
- Private wealth vaults
- Sovereign individual accounts
- Ultra-high-net-worth custody
- Offshore structure endpoints

---

### 🔐 `.vault` — Multi-Asset Digital Vault System

**What You're Minting:** A custodial vault identity  
**Examples:** `prime.vault` • `otc32.vault` • `custody.vault`  
**Price:** 3000 UNYK per subdomain  
**Asset Backing:** Multi-asset custody reserves  

**Use Cases:**
- Institutional custody accounts
- OTC desk identities
- Multi-sig vault endpoints
- Prime brokerage accounts
- Crypto custodian identities

---

### 💎 `.rwa` — Global Real-World Asset Registry

**What You're Minting:** An RWA issuer/asset identity  
**Examples:** `land47.rwa` • `carbon.rwa` • `art.rwa`  
**Price:** 2500 UNYK per subdomain  
**Asset Backing:** Tokenized real-world assets  

**Use Cases:**
- Asset tokenization endpoints
- SPV identities
- RWA issuer accounts
- Physical asset anchors
- Commodity vault identities

---

### 🛢️ `.oil` — Oil & Gas Asset Ecosystem

**What You're Minting:** An oil/gas production identity  
**Examples:** `well11.oil` • `midstream.oil` • `refinery.oil`  
**Price:** 1800 UNYK per subdomain  
**Asset Backing:** Oil & gas production rights  

**Use Cases:**
- Well operator identities
- Barrel tokenization anchors
- Production line endpoints
- Commodity vault accounts
- Energy futures identities

---

## 🎨 UPDATED UI COMPONENT

```tsx
'use client';

interface EcosystemCardProps {
  icon: string;
  tldName: string;           // ".gold"
  title: string;             // "Precious Metal Identity Network"
  pricePerSubdomain: string; // "1000 UNYK"
  assetBacking: string;
  exampleSubdomains: string[]; // ["aurum.gold", "vault001.gold"]
  useCases: string[];
  complianceRules?: string[];
}

export const EcosystemCard: React.FC<EcosystemCardProps> = ({
  icon,
  tldName,
  title,
  pricePerSubdomain,
  assetBacking,
  exampleSubdomains,
  useCases,
  complianceRules,
}) => {
  return (
    <div className="ecosystem-card">
      {/* Icon */}
      <div className="text-6xl mb-4">{icon}</div>
      
      {/* TLD Name */}
      <h3 className="text-3xl font-bold bg-gradient-to-r from-cyan-400 to-violet-500 bg-clip-text text-transparent">
        {tldName}
      </h3>
      
      {/* Ecosystem Title */}
      <p className="text-slate-300 text-lg mb-4">{title}</p>
      
      {/* What You're Minting */}
      <div className="bg-slate-800/50 rounded-lg p-4 mb-4">
        <p className="text-xs text-slate-400 mb-2">MINTING:</p>
        <p className="text-sm text-cyan-400">Sovereign Subdomain Identity</p>
      </div>
      
      {/* Example Subdomains */}
      <div className="mb-4">
        <p className="text-xs text-slate-400 mb-2">EXAMPLES:</p>
        <div className="flex flex-wrap gap-2">
          {exampleSubdomains.map((subdomain, i) => (
            <span 
              key={i}
              className="px-2 py-1 bg-violet-500/20 text-violet-300 rounded text-xs font-mono"
            >
              {subdomain}
            </span>
          ))}
        </div>
      </div>
      
      {/* Price */}
      <div className="bg-cyan-500/10 border border-cyan-500/30 rounded-lg p-4 mb-4">
        <p className="text-xs text-slate-400 mb-1">PRICE PER SUBDOMAIN</p>
        <p className="text-2xl font-bold text-cyan-400">{pricePerSubdomain}</p>
      </div>
      
      {/* Asset Backing */}
      <div className="mb-4">
        <p className="text-xs text-slate-400 mb-1">ECOSYSTEM BACKING:</p>
        <p className="text-sm text-slate-200">{assetBacking}</p>
      </div>
      
      {/* Compliance Rules */}
      {complianceRules && (
        <div className="mb-4">
          <p className="text-xs text-slate-400 mb-2">COMPLIANCE:</p>
          <div className="flex flex-wrap gap-1">
            {complianceRules.map((rule, i) => (
              <span 
                key={i}
                className="px-2 py-1 bg-amber-500/20 text-amber-300 rounded text-xs"
              >
                {rule}
              </span>
            ))}
          </div>
        </div>
      )}
      
      {/* Use Cases */}
      <div className="mb-4">
        <p className="text-xs text-slate-400 mb-2">USE CASES:</p>
        <ul className="text-xs text-slate-300 space-y-1">
          {useCases.map((useCase, i) => (
            <li key={i} className="flex items-start">
              <span className="text-cyan-400 mr-2">•</span>
              {useCase}
            </li>
          ))}
        </ul>
      </div>
      
      {/* Mint Button */}
      <button className="w-full py-3 bg-gradient-to-r from-cyan-500 to-violet-600 rounded-lg font-bold text-white hover:shadow-lg hover:shadow-cyan-500/50 transition">
        Mint Subdomain
      </button>
    </div>
  );
};
```

---

## 📋 UPDATED BACKEND API

### POST /api/subdomains/mint

```json
{
  "tld": ".gold",
  "subdomain": "myvault",
  "fullDomain": "myvault.gold",
  "ownerAddress": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "signature": "0xabc123...",
  "nonce": 1670000000,
  "chainId": 8810
}
```

**Response:**
```json
{
  "success": true,
  "subdomain": "myvault.gold",
  "nftTokenId": "115792089237316195423570985008687907853269984665640564039457584007913129639935",
  "vaultAddress": "0xNEW_ERC6551_VAULT_ADDRESS",
  "transactionHash": "0x7f3a9c2b...",
  "blockNumber": 156789,
  "complianceStatus": {
    "rootCheck": "PASS",
    "tldCheck": "PASS",
    "jurisdictionCheck": "PASS"
  },
  "explorerUrl": "https://explorer.unykorn.org/tx/0x7f3a9c2b..."
}
```

---

## 🔧 ROOT GOVERNANCE (NEVER FOR SALE)

### TLD Roots Are Immutable:
```rust
// In smart contract
struct TLDRoot {
    name: String,              // ".gold"
    owner: Address,            // Unykorn DAO
    authority: Address,        // Gold Authority contract
    asset_backing: AssetType,  // Physical gold
    rules: Vec<ComplianceRule>,
    immutable: bool,           // ALWAYS true
}

// TLD roots CANNOT be transferred
fn transfer_tld_root() -> Result<()> {
    Err("TLD roots are sovereign and non-transferable")
}
```

### Subdomains Are Mintable:
```rust
struct Subdomain {
    full_name: String,         // "myvault.gold"
    parent_tld: String,        // ".gold"
    owner: Address,            // User address
    nft_id: U256,              // ERC-721 token ID
    vault_address: Address,    // ERC-6551 vault
    minted_at: u64,
    transferable: bool,        // true
}
```

---

## 🎯 UPDATED HERO SECTION

```tsx
<section className="hero">
  <h1 className="text-7xl font-bold bg-gradient-to-r from-cyan-400 to-violet-500 bg-clip-text text-transparent">
    Mint Sovereign Subdomains
  </h1>
  
  <p className="text-2xl text-slate-300 mt-4">
    Identity, Vaults, AI Agents, and RWA Accounts Under Institutional-Class TLD Networks
  </p>
  
  <p className="text-lg text-slate-400 mt-6 max-w-3xl mx-auto">
    Each Unykorn TLD represents a sovereign asset ecosystem. You are <strong>not</strong> buying the root. 
    You are minting a <strong>subdomain</strong> — a programmable identity, vault, or agent within that ecosystem.
  </p>
  
  <div className="mt-8 flex gap-4 justify-center">
    <div className="px-6 py-3 bg-slate-800 rounded-lg border border-slate-700">
      <p className="text-xs text-slate-400">ROOTS OWNED BY</p>
      <p className="text-sm text-cyan-400 font-bold">Unykorn DAO</p>
    </div>
    
    <div className="px-6 py-3 bg-slate-800 rounded-lg border border-slate-700">
      <p className="text-xs text-slate-400">SUBDOMAINS MINTED</p>
      <p className="text-sm text-violet-400 font-bold">156,789</p>
    </div>
    
    <div className="px-6 py-3 bg-slate-800 rounded-lg border border-slate-700">
      <p className="text-xs text-slate-400">TOTAL ECOSYSTEMS</p>
      <p className="text-sm text-cyan-400 font-bold">9 Live Networks</p>
    </div>
  </div>
</section>
```

---

## 🚀 BOLT.NEW CORRECTED PROMPT

```
Create a Next.js 14 + TypeScript subdomain minting portal for Unykorn L1 blockchain.

CRITICAL ARCHITECTURE:
- TLD roots (.gold, .reit, .energy, etc.) are NEVER for sale
- Roots are owned and governed by Unykorn DAO
- Users mint SUBDOMAINS (e.g., myvault.gold, alpha.agent)
- Each subdomain is: identity NFT + ERC-6551 vault + compliance profile

Hero Section:
- H1: "Mint Sovereign Subdomains"
- Subtitle: "Identity, Vaults, AI Agents, and RWA Accounts Under Institutional-Class TLD Networks"
- Clarify: "You are NOT buying the root. You are minting a subdomain — a programmable identity, vault, or agent."

9 Ecosystem Cards:

1. .gold - Precious Metal Identity Network
   Price: 1000 UNYK per subdomain
   Examples: aurum.gold, vault001.gold, premium.gold
   What You Get: Identity NFT + Gold vault wallet + GOLD-ASSAY compliance
   Use Cases: Gold custody, fractional ownership, metals trading

2. .reit - Tokenized Real Estate Network
   Price: 1500 UNYK per subdomain
   Examples: alpha.reit, fund3.reit, trust.reit
   Compliance: REIT-DEED, REIT-VALUATION

3. .energy - Energy Infrastructure Ecosystem
   Price: 2000 UNYK per subdomain
   Examples: node58.energy, gridlink.energy, solarhub.energy
   Use Cases: Smart meters, mining ops, carbon devices

4. .carbon - Global Carbon Offset Network
   Price: 1200 UNYK per subdomain
   Examples: offset22.carbon, forest.carbon

5. .agent - AI Agent Identity Network
   Price: 800 UNYK per subdomain
   Examples: sales.agent, orion.agent, guardian.agent
   Use Cases: Autonomous AI wallets, trading bots

6. .private - Private Banking & Sovereign Trust Network
   Price: 5000 UNYK per subdomain
   Examples: famtrust.private, vault007.private
   Use Cases: Family trusts, offshore structures

7. .vault - Multi-Asset Digital Vault System
   Price: 3000 UNYK per subdomain
   Examples: prime.vault, otc32.vault
   Use Cases: Institutional custody, OTC desks

8. .rwa - Global Real-World Asset Registry
   Price: 2500 UNYK per subdomain
   Examples: land47.rwa, carbon.rwa
   Use Cases: Asset tokenization, SPV identities

9. .oil - Oil & Gas Asset Ecosystem
   Price: 1800 UNYK per subdomain
   Examples: well11.oil, midstream.oil
   Use Cases: Well operators, commodity vaults

Each card shows:
- Icon + TLD name
- "What You're Minting: Sovereign Subdomain Identity"
- Example subdomains (3-4 examples in code-style tags)
- Price per subdomain in UNYK
- Ecosystem backing
- Compliance rules (if applicable)
- Use cases (4-5 bullet points)
- "Mint Subdomain" button

Minting Modal:
- Input: Desired subdomain name (e.g., "myvault")
- Shows: Full domain preview (e.g., "myvault.gold")
- Checks: Availability via API
- Price: Shows total in UNYK
- Creates: Identity NFT + ERC-6551 vault + compliance profile

API Endpoints:
- POST /api/subdomains/mint
- GET /api/subdomains/check?tld=.gold&name=myvault
- GET /api/ecosystems/stats

Design: Dark theme, cyan/violet accents, institutional feel

IMPORTANT: This is NOT a domain marketplace. This is sovereign identity minting.
```

---

## ✅ NEXT STEPS

**What needs to be fixed RIGHT NOW:**

1. **Rewrite TLD Demo UI** - Change from "Buy TLD" to "Mint Subdomain"
2. **Update API Endpoints** - Change from `/api/tlds/mint` to `/api/subdomains/mint`
3. **Add Subdomain Input** - Users type desired name (e.g., "myvault")
4. **Show Full Domain Preview** - Display "myvault.gold" before minting
5. **Update Smart Contracts** - Ensure roots are immutable, subdomains mintable
6. **Fix Explorer** - Show subdomain registrations, not TLD sales

**Should I start with #1 (UI rewrite) or #2 (API correction)?** 🚀
