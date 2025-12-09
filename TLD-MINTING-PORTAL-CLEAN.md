# 🦄 UNYKORN TLD MINTING PORTAL - CLEAN SPECIFICATION

**100% Sovereign**: No ETH. No Ethereum. Only UNYK tokens on Unykorn L1 (Chain ID 8810).

---

## 🎯 THE HERO SECTION

```tsx
<section className="hero">
  <h1>MINT SOVEREIGN TLDs</h1>
  <p>Register asset-backed top-level domains on the Unykorn L1 blockchain</p>
  
  <p className="subtitle">
    Each TLD is backed by real-world assets: gold, real estate, energy credits, and more. 
    True ownership stored on Layer 1. No intermediaries. No censorship.
  </p>
</section>
```

---

## 💎 THE 9 TLD CARDS (100% UNYK)

### Card 1: .gold
```tsx
<TLDCard
  icon="🥇"
  name=".gold"
  title="Gold & Precious Metals"
  price="1000 UNYK"
  usdValue="$2,500"
  assetBacking="Physical gold reserves"
  minimum="1,000 UNYK minimum"
  available={true}
/>
```

### Card 2: .reit
```tsx
<TLDCard
  icon="🏢"
  name=".reit"
  title="Real Estate Investment Trusts"
  price="1500 UNYK"
  usdValue="$3,750"
  assetBacking="Commercial real estate"
  minimum="1,500 UNYK minimum"
  available={true}
/>
```

### Card 3: .energy
```tsx
<TLDCard
  icon="⚡"
  name=".energy"
  title="Energy & Utilities"
  price="2000 UNYK"
  usdValue="$5,000"
  assetBacking="Carbon credits & energy production"
  minimum="2,000 UNYK minimum"
  available={true}
/>
```

### Card 4: .carbon
```tsx
<TLDCard
  icon="🌱"
  name=".carbon"
  title="Carbon Credits"
  price="1200 UNYK"
  usdValue="$3,000"
  assetBacking="Verified carbon offsets"
  minimum="1,200 UNYK minimum"
  available={true}
/>
```

### Card 5: .agent
```tsx
<TLDCard
  icon="🤖"
  name=".agent"
  title="AI Agent Marketplace"
  price="800 UNYK"
  usdValue="$2,000"
  assetBacking="AI agent revenue streams"
  minimum="800 UNYK minimum"
  available={true}
/>
```

### Card 6: .private
```tsx
<TLDCard
  icon="🔒"
  name=".private"
  title="Private Banking"
  price="5000 UNYK"
  usdValue="$12,500"
  assetBacking="Private banking reserves"
  minimum="5,000 UNYK minimum"
  available={true}
/>
```

### Card 7: .vault
```tsx
<TLDCard
  icon="🔐"
  name=".vault"
  title="Digital Asset Vaults"
  price="3000 UNYK"
  usdValue="$7,500"
  assetBacking="Multi-asset custody"
  minimum="3,000 UNYK minimum"
  available={true}
/>
```

### Card 8: .rwa
```tsx
<TLDCard
  icon="💎"
  name=".rwa"
  title="Real World Assets"
  price="2500 UNYK"
  usdValue="$6,250"
  assetBacking="Tokenized real-world assets"
  minimum="2,500 UNYK minimum"
  available={true}
/>
```

### Card 9: .oil
```tsx
<TLDCard
  icon="🛢️"
  name=".oil"
  title="Oil & Gas"
  price="1800 UNYK"
  usdValue="$4,500"
  assetBacking="Oil & gas production"
  minimum="1,800 UNYK minimum"
  available={true}
/>
```

---

## 🎨 COMPLETE TLD CARD COMPONENT

```tsx
'use client';

import React, { useState } from 'react';
import { motion } from 'framer-motion';

interface TLDCardProps {
  icon: string;
  name: string;
  title: string;
  price: string;        // "1000 UNYK"
  usdValue: string;     // "$2,500"
  assetBacking: string;
  minimum: string;      // "1,000 UNYK minimum"
  available: boolean;
}

export const TLDCard: React.FC<TLDCardProps> = ({
  icon,
  name,
  title,
  price,
  usdValue,
  assetBacking,
  minimum,
  available,
}) => {
  const [isHovered, setIsHovered] = useState(false);

  return (
    <motion.div
      className="tld-card"
      onMouseEnter={() => setIsHovered(true)}
      onMouseLeave={() => setIsHovered(false)}
      whileHover={{ scale: 1.02, y: -4 }}
      transition={{ duration: 0.2 }}
      style={{
        background: 'linear-gradient(135deg, rgba(10, 10, 10, 0.9), rgba(20, 20, 20, 0.9))',
        border: '1px solid rgba(0, 246, 255, 0.2)',
        borderRadius: '16px',
        padding: '24px',
        position: 'relative',
        overflow: 'hidden',
        cursor: available ? 'pointer' : 'not-allowed',
        opacity: available ? 1 : 0.6,
      }}
    >
      {/* Glow effect on hover */}
      <motion.div
        className="card-glow"
        animate={{
          opacity: isHovered ? 0.3 : 0,
        }}
        style={{
          position: 'absolute',
          inset: 0,
          background: 'radial-gradient(circle at 50% 50%, rgba(0, 246, 255, 0.2), transparent 70%)',
          pointerEvents: 'none',
        }}
      />

      {/* Icon */}
      <div style={{ fontSize: '48px', marginBottom: '16px' }}>
        {icon}
      </div>

      {/* TLD Name */}
      <h3 style={{
        fontSize: '32px',
        fontWeight: 'bold',
        background: 'linear-gradient(135deg, #00F6FF, #7D5CFF)',
        WebkitBackgroundClip: 'text',
        WebkitTextFillColor: 'transparent',
        marginBottom: '8px',
      }}>
        {name}
      </h3>

      {/* Title */}
      <p style={{
        color: '#CBD5E1',
        fontSize: '16px',
        marginBottom: '20px',
      }}>
        {title}
      </p>

      {/* Price Section */}
      <div style={{
        background: 'rgba(0, 246, 255, 0.05)',
        border: '1px solid rgba(0, 246, 255, 0.2)',
        borderRadius: '8px',
        padding: '16px',
        marginBottom: '16px',
      }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
          <div>
            <p style={{ color: '#94A3B8', fontSize: '12px', marginBottom: '4px' }}>
              Price
            </p>
            <p style={{ 
              color: '#00F6FF', 
              fontSize: '24px', 
              fontWeight: 'bold',
              textShadow: '0 0 10px rgba(0, 246, 255, 0.5)',
            }}>
              {price}
            </p>
          </div>
          <div style={{ textAlign: 'right' }}>
            <p style={{ color: '#94A3B8', fontSize: '12px', marginBottom: '4px' }}>
              USD Value
            </p>
            <p style={{ color: '#FFFFFF', fontSize: '18px', fontWeight: 'bold' }}>
              {usdValue}
            </p>
          </div>
        </div>
      </div>

      {/* Asset Backing */}
      <div style={{ marginBottom: '12px' }}>
        <p style={{ color: '#94A3B8', fontSize: '12px', marginBottom: '4px' }}>
          Asset Backed By:
        </p>
        <p style={{ color: '#E2E8F0', fontSize: '14px' }}>
          {assetBacking}
        </p>
      </div>

      {/* Minimum */}
      <div style={{ marginBottom: '20px' }}>
        <p style={{ color: '#94A3B8', fontSize: '12px', marginBottom: '4px' }}>
          Minimum:
        </p>
        <p style={{ color: '#7D5CFF', fontSize: '14px', fontWeight: 'bold' }}>
          {minimum}
        </p>
      </div>

      {/* Availability Badge */}
      <div style={{
        display: 'inline-block',
        padding: '6px 12px',
        borderRadius: '20px',
        background: available 
          ? 'rgba(34, 197, 94, 0.2)' 
          : 'rgba(239, 68, 68, 0.2)',
        border: `1px solid ${available ? '#22C55E' : '#EF4444'}`,
      }}>
        <p style={{
          color: available ? '#22C55E' : '#EF4444',
          fontSize: '12px',
          fontWeight: 'bold',
          margin: 0,
        }}>
          {available ? 'Available' : 'Sold Out'}
        </p>
      </div>
    </motion.div>
  );
};
```

---

## 🔗 WALLET CONNECTION (UNYKORN L1 ONLY)

```tsx
'use client';

import { ethers } from 'ethers';

export async function connectWalletToUnykorn() {
  if (!window.ethereum) {
    alert('Please install MetaMask to use Unykorn L1');
    return null;
  }

  try {
    // Request account access
    const provider = new ethers.BrowserProvider(window.ethereum);
    const accounts = await provider.send('eth_requestAccounts', []);
    const address = accounts[0];

    // Switch to Unykorn L1 (Chain ID 8810)
    const chainId = '0x226A'; // 8810 in hex

    try {
      await provider.send('wallet_switchEthereumChain', [{ chainId }]);
    } catch (switchError: any) {
      // Chain not added to MetaMask yet
      if (switchError.code === 4902) {
        await provider.send('wallet_addEthereumChain', [{
          chainId,
          chainName: 'Unykorn L1',
          nativeCurrency: {
            name: 'Unykorn',
            symbol: 'UNYK',  // ✅ CORRECT
            decimals: 18,
          },
          rpcUrls: ['https://rpc.unykorn.org'],
          blockExplorerUrls: ['https://explorer.unykorn.org'],
        }]);
      } else {
        throw switchError;
      }
    }

    console.log('Connected to Unykorn L1:', address);
    return address;

  } catch (error) {
    console.error('Failed to connect wallet:', error);
    return null;
  }
}
```

---

## 📋 BACKEND API (NO ETH REFERENCES)

### GET /api/tlds/available

```json
{
  "tlds": [
    {
      "name": ".gold",
      "price": 1000,
      "priceUsd": 2500,
      "priceDisplay": "1000 UNYK",
      "description": "Gold & Precious Metals",
      "icon": "🥇",
      "available": true,
      "assetBacked": "Physical gold reserves",
      "minimum": "1,000 UNYK minimum"
    },
    {
      "name": ".reit",
      "price": 1500,
      "priceUsd": 3750,
      "priceDisplay": "1500 UNYK",
      "description": "Real Estate Investment Trusts",
      "icon": "🏢",
      "available": true,
      "assetBacked": "Commercial real estate",
      "minimum": "1,500 UNYK minimum"
    },
    {
      "name": ".energy",
      "price": 2000,
      "priceUsd": 5000,
      "priceDisplay": "2000 UNYK",
      "description": "Energy & Utilities",
      "icon": "⚡",
      "available": true,
      "assetBacked": "Carbon credits & energy production",
      "minimum": "2,000 UNYK minimum"
    },
    {
      "name": ".carbon",
      "price": 1200,
      "priceUsd": 3000,
      "priceDisplay": "1200 UNYK",
      "description": "Carbon Credits",
      "icon": "🌱",
      "available": true,
      "assetBacked": "Verified carbon offsets",
      "minimum": "1,200 UNYK minimum"
    },
    {
      "name": ".agent",
      "price": 800,
      "priceUsd": 2000,
      "priceDisplay": "800 UNYK",
      "description": "AI Agent Marketplace",
      "icon": "🤖",
      "available": true,
      "assetBacked": "AI agent revenue streams",
      "minimum": "800 UNYK minimum"
    },
    {
      "name": ".private",
      "price": 5000,
      "priceUsd": 12500,
      "priceDisplay": "5000 UNYK",
      "description": "Private Banking",
      "icon": "🔒",
      "available": true,
      "assetBacked": "Private banking reserves",
      "minimum": "5,000 UNYK minimum"
    },
    {
      "name": ".vault",
      "price": 3000,
      "priceUsd": 7500,
      "priceDisplay": "3000 UNYK",
      "description": "Digital Asset Vaults",
      "icon": "🔐",
      "available": true,
      "assetBacked": "Multi-asset custody",
      "minimum": "3,000 UNYK minimum"
    },
    {
      "name": ".rwa",
      "price": 2500,
      "priceUsd": 6250,
      "priceDisplay": "2500 UNYK",
      "description": "Real World Assets",
      "icon": "💎",
      "available": true,
      "assetBacked": "Tokenized real-world assets",
      "minimum": "2,500 UNYK minimum"
    },
    {
      "name": ".oil",
      "price": 1800,
      "priceUsd": 4500,
      "priceDisplay": "1800 UNYK",
      "description": "Oil & Gas",
      "icon": "🛢️",
      "available": true,
      "assetBacking": "Oil & gas production",
      "minimum": "1,800 UNYK minimum"
    }
  ]
}
```

---

## 🎯 FOOTER CONTENT

```tsx
<footer className="footer">
  <div className="footer-branding">
    <UnykornIcon size={48} />
    <h3>Unykorn</h3>
    <p>The first asset-backed sovereign TLD blockchain.</p>
  </div>

  <div className="footer-links">
    <div className="footer-column">
      <h4>Resources</h4>
      <a href="https://explorer.unykorn.org">Block Explorer</a>
      <a href="https://docs.unykorn.org">Documentation</a>
      <a href="https://docs.unykorn.org/api">API Reference</a>
    </div>

    <div className="footer-column">
      <h4>Connect</h4>
      <a href="https://twitter.com/unykorn">Twitter</a>
      <a href="https://discord.gg/unykorn">Discord</a>
      <a href="https://github.com/unykorn">GitHub</a>
    </div>
  </div>

  <div className="footer-legal">
    <p>© 2024 Unykorn. All rights reserved.</p>
    <p>Chain ID: 8810 • Native Token: UNYK • 3-Second Finality</p>
  </div>
</footer>
```

---

## ✅ VERIFICATION CHECKLIST

### ❌ FORBIDDEN WORDS (must be removed):
- [ ] "ETH"
- [ ] "Ethereum"
- [ ] "Ether"
- [ ] "ETH equivalent"
- [ ] Any reference to other blockchains

### ✅ REQUIRED EVERYWHERE:
- [x] "UNYK" for all token amounts
- [x] "Unykorn L1" for blockchain name
- [x] "Chain ID 8810"
- [x] Native currency symbol: "UNYK" (18 decimals)
- [x] All prices in UNYK
- [x] All minimums in UNYK

---

## 🚀 BOLT.NEW COPY-PASTE PROMPT

```
Create a Next.js 14 + TypeScript TLD minting portal for Unykorn L1 blockchain (Chain ID 8810).

CRITICAL: This is a SOVEREIGN blockchain. The native token is UNYK, NOT Ethereum or ETH.

Hero Section:
- H1: "MINT SOVEREIGN TLDs"
- Subtitle: "Register asset-backed top-level domains on the Unykorn L1 blockchain"
- Description: "Each TLD is backed by real-world assets: gold, real estate, energy credits, and more. True ownership stored on Layer 1. No intermediaries. No censorship."

9 TLD Cards (grid layout):

1. .gold - 1000 UNYK ($2,500) - Gold & Precious Metals
   Asset: Physical gold reserves
   Min: 1,000 UNYK minimum
   Icon: 🥇

2. .reit - 1500 UNYK ($3,750) - Real Estate Investment Trusts
   Asset: Commercial real estate
   Min: 1,500 UNYK minimum
   Icon: 🏢

3. .energy - 2000 UNYK ($5,000) - Energy & Utilities
   Asset: Carbon credits & energy production
   Min: 2,000 UNYK minimum
   Icon: ⚡

4. .carbon - 1200 UNYK ($3,000) - Carbon Credits
   Asset: Verified carbon offsets
   Min: 1,200 UNYK minimum
   Icon: 🌱

5. .agent - 800 UNYK ($2,000) - AI Agent Marketplace
   Asset: AI agent revenue streams
   Min: 800 UNYK minimum
   Icon: 🤖

6. .private - 5000 UNYK ($12,500) - Private Banking
   Asset: Private banking reserves
   Min: 5,000 UNYK minimum
   Icon: 🔒

7. .vault - 3000 UNYK ($7,500) - Digital Asset Vaults
   Asset: Multi-asset custody
   Min: 3,000 UNYK minimum
   Icon: 🔐

8. .rwa - 2500 UNYK ($6,250) - Real World Assets
   Asset: Tokenized real-world assets
   Min: 2,500 UNYK minimum
   Icon: 💎

9. .oil - 1800 UNYK ($4,500) - Oil & Gas
   Asset: Oil & gas production
   Min: 1,800 UNYK minimum
   Icon: 🛢️

Each card shows:
- Large emoji icon
- TLD name (gradient: cyan #00F6FF to violet #7D5CFF)
- Title
- Price box (UNYK amount in cyan glow + USD value)
- Asset backing info
- Minimum in violet
- "Available" or "Sold Out" badge

Wallet Connection:
- MetaMask integration
- Chain ID: 8810 (0x226A)
- Chain Name: "Unykorn L1"
- Native Currency: UNYK (symbol: UNYK, decimals: 18)
- RPC: https://rpc.unykorn.org
- Explorer: https://explorer.unykorn.org

Design:
- Black background (#000000)
- Cyan (#00F6FF) and violet (#7D5CFF) accents
- Matte obsidian card backgrounds
- Subtle glow effects on hover
- Glass morphism for cards

Tech:
- Next.js 14 App Router
- TypeScript
- TailwindCSS
- Framer Motion
- ethers.js v6

API endpoint: GET https://api.unykorn.org/api/tlds/available

Footer:
- Unykorn logo
- "The first asset-backed sovereign TLD blockchain"
- Links: Block Explorer, Documentation, API Reference
- Social: Twitter, Discord, GitHub
- Copyright: "© 2024 Unykorn. All rights reserved."
- Chain info: "Chain ID: 8810 • Native Token: UNYK • 3-Second Finality"

IMPORTANT: DO NOT use "ETH", "Ethereum", or "Ether" anywhere. This is Unykorn L1 with UNYK tokens.
```

---

## 🎯 KEY CORRECTIONS FROM ORIGINAL

| Original (Wrong) | Corrected |
|-----------------|-----------|
| "Min: 1 ETH equivalent" | "Min: 1,000 UNYK minimum" |
| "Min: 50 ETH equivalent" | "Min: 1,500 UNYK minimum" |
| "Min: 0.1 ETH equivalent" | "Min: 800 UNYK minimum" |
| Currency symbol: "UNY" | Currency symbol: "UNYK" |
| Any Ethereum reference | Unykorn L1 only |

---

**This is now 100% sovereign - no ETH confusion!** 🦄⚡
