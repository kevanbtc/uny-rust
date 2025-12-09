# 🧬 UNYKORN UNIFIED SOVEREIGN SYSTEM
## The Complete Legal OS Economy - TLDs, NFTs, Credits, Tokens, & Affiliates

> **ONE PLATFORM. ONE ECONOMY. ONE EMPIRE.**
> 
> This is the institutional-grade specification for bolt.new to build a unified Web3 application that merges:
> - Soulbound TLD Registry (NFT certificates, subdomains, fractionalization)
> - HandshakeCredits Token Sale (Stripe, bonuses, locked conversion)
> - Affiliate Empire (40% + 10-level overrides)
> - RWA Minting Engine
> - Proof-of-Funds Flash Wallets
> - ERC-6551 Vault Accounts
> - 6-Class Validator Backbone

---

## 🌐 PART 1: SOVEREIGN BACKBONE (The Foundation)

### Unykorn L1 Architecture

**6 Validator Classes** (All TLDs/NFTs/Credits reference these):

| Validator Class | Role | Displays On |
|----------------|------|-------------|
| **🤖 AI Priority** | Intelligent transaction routing | Every certificate |
| **🛡️ MEV Guardian** | Protects against frontrunning | TLD mint confirmations |
| **⚖️ Policy Oracle** | Compliance + legal verification | RWA mints, PoF certs |
| **📜 RWA Compliance** | Real-world asset anchoring | Property NFTs, IP registry |
| **🏦 Vault Settlement** | Multi-asset custody | ERC-6551 vault accounts |
| **🗄️ Sovereign Archive** | IPFS + permanent storage | All certificates, TLDs |

### What This Means for Bolt UI

Every minted asset displays:
```
✅ Validated by 6-class sovereign network
🔗 IPFS: bafybeih5bd7fjrfmwxqmjqw...
🏦 Vault: 0x1234...abcd (ERC-6551)
⚖️ Compliance: Policy Oracle verified
📊 Chain: Unykorn L1 Block #47,293
```

**This makes every TLD/NFT/Credit feel institutional-grade.**

---

## 🏗️ PART 2: TLD SOULBOUND ENGINE

### TLD Product Matrix

| Tier | Price | Subdomains | Features | Target |
|------|-------|-----------|----------|--------|
| **Standard** | $499 | 500 | Basic registry, certificate | Individuals |
| **Professional** | $2,999 | 2,000 | + RWA minting, PoF tools | Businesses |
| **Premium** | $9,999 | 5,000 | + Fractionalization, white-label | Enterprises |

**Dynamic Pricing**: Increases $50 every 10 TLD sales (creates FOMO)

### What Happens When You Mint a TLD

**Smart Contract Flow**:
```solidity
function mintTLD(string memory tld, uint8 tier) external payable {
    // 1. Mint soulbound TLD NFT (non-transferrable)
    uint256 tldTokenId = _mintSoulbound(msg.sender, tld);
    
    // 2. Mint certificate NFT (visual, transferrable)
    uint256 certTokenId = _mintCertificate(msg.sender, tld, tier);
    
    // 3. Deploy subdomain factory contract
    address subdomainFactory = _deploySubdomainFactory(tld, tier);
    
    // 4. Create ERC-6551 vault account for owner
    address vaultAccount = _createVaultAccount(tldTokenId);
    
    // 5. Set subdomain quota
    uint256 quota = tier == 0 ? 500 : tier == 1 ? 2000 : 5000;
    _setQuota(tld, quota);
    
    // 6. Register affiliate tree (if referred)
    if (referrer != address(0)) {
        _registerAffiliate(msg.sender, referrer);
        _payoutAffiliateTree(msg.sender, msg.value);
    }
    
    // 7. Emit events for indexer
    emit TLDMinted(tld, msg.sender, tier, tldTokenId, certTokenId, vaultAccount);
}
```

### TLD Owner Dashboard (Bolt UI)

**Navigation**: `/dashboard/tld/:tldName`

**Sections**:

1. **📊 Overview Card**
   ```
   ╔═══════════════════════════════════════╗
   ║  .agent TLD                           ║
   ║  Owner: 0x1234...abcd                 ║
   ║  Tier: Professional                   ║
   ║  Minted: Dec 7, 2025                  ║
   ║  ───────────────────────────────────  ║
   ║  Subdomains: 47 / 2,000               ║
   ║  Revenue: $2,340 (all-time)           ║
   ║  Vault Balance: 0.5 ETH + 10K USDC    ║
   ╚═══════════════════════════════════════╝
   ```

2. **🌐 Subdomain Manager**
   - List all subdomains (creator.agent, app.agent, etc.)
   - Create new subdomain (form: name, price, owner)
   - Transfer subdomain
   - Set pricing (fixed or dynamic)

3. **🎨 Certificate NFT Preview**
   - Visual display of TLD certificate
   - Download as PNG/PDF
   - IPFS link
   - Validator signatures overlay

4. **💎 Fractionalization Panel** (Premium tier only)
   - "Fractionalize Your TLD"
   - Slider: 1% - 50% (how much to sell)
   - Input: Price per fraction
   - Button: "Mint Fractional Tokens"
   - Display: Current holders, revenue distribution

5. **🏦 RWA Minting Tools** (Professional+ tier)
   - Upload asset documents
   - Asset type: Real Estate, Intellectual Property, Commodity, etc.
   - Oracle verification
   - Mint RWA NFT linked to TLD
   - View all RWA assets under this TLD

6. **💳 Proof-of-Funds Flash Wallet**
   - Generate temporary wallet
   - Load funds for instant proof
   - Create PoF certificate
   - Expires after X hours
   - Used for showing liquidity without exposing main wallet

7. **📈 Affiliate Earnings**
   - Direct sales: $840 (40% commission)
   - 10-level overrides: $1,500
   - Total: $2,340
   - [Withdraw to Vault]

---

## 💰 PART 3: HANDSHAKECREDITS TOKEN SALE

### Revised Credit Economy

**Credits are the universal currency for ALL platform actions:**

| Action | Cost | Alternative |
|--------|------|-------------|
| Mint TLD (Standard) | 49,900 credits ($499) | Stripe direct |
| Mint TLD (Professional) | 299,900 credits ($2,999) | Stripe direct |
| Mint TLD (Premium) | 999,900 credits ($9,999) | Stripe direct |
| Register Subdomain | 990 credits ($9.99) | Pay per use |
| Mint RWA Asset | 4,900 credits ($49) | Pay per use |
| Generate PoF Certificate | 4,900 credits ($49) | Pay per use |
| Notarize Document | 900 credits ($9) | Pay per use |
| IP Registration | 4,900 credits ($49) | Pay per use |

**Why Buy Credits in Bulk?**
1. ✅ **Holiday bonuses** (5-20% extra credits)
2. ✅ **Lock in 2025 rates** (prices increase Jan 1)
3. ✅ **Convert to HSK tokens** after 18 months
4. ✅ **Never expire** - use anytime
5. ✅ **Affiliate commissions** on credit purchases too

### Credit Purchase Tiers (Holiday Special)

| Tier | Amount | Credits | Bonus | Effective Rate | TLDs You Can Mint |
|------|--------|---------|-------|----------------|-------------------|
| **Starter** | $500 | 50,000 | 0% | $0.01/credit | 1 Standard TLD |
| **Growth** | $1,500 | 150,000 | +7,500 (5%) | $0.0095/credit | 3 Standard TLDs |
| **Scale** | $5,000 | 500,000 | +50,000 (10%) | $0.0091/credit | 11 Standard or 1 Pro |
| **Enterprise** | $25,000 | 2,500,000 | +375,000 (15%) | $0.0087/credit | 57 Standard or 9 Pro or 2 Premium |
| **Institutional** | $50,000+ | 5,000,000+ | +1,000,000+ (20%) | $0.0083/credit | Empire-level portfolio |

### Credit Purchase Flow

**Page**: `/credits/purchase`

**UI Components**:

1. **Hero Section**
   ```
   🎄 HOLIDAY SPECIAL: BUY CREDITS, MINT TLDS, EARN AFFILIATE 🎄
   
   Prepay for the entire Legal OS ecosystem
   Lock in 2025 rates + Get 20% bonus credits
   
   [Calculate Your Credits →]
   ```

2. **Tier Selection Cards** (5 cards, horizontal scroll)
   ```
   ╔════════════════════════════╗
   ║    🌱 STARTER TIER         ║
   ║    $500                    ║
   ║    ───────────────────     ║
   ║    50,000 credits          ║
   ║    0% bonus                ║
   ║    ───────────────────     ║
   ║    Can mint:               ║
   ║    • 1 Standard TLD        ║
   ║    • 50 Subdomains         ║
   ║    • 10 RWA Assets         ║
   ║    ───────────────────     ║
   ║    [Select Tier]           ║
   ╚════════════════════════════╝
   ```

3. **Credit Calculator** (Real-time)
   ```
   Your Purchase: $5,000
   
   Base Credits:    500,000
   Holiday Bonus:   +50,000 (10%) 🎁
   ═══════════════════════════════
   Total Credits:   550,000
   
   Locked Until:    June 7, 2027 (18 months)
   Convert to HSK:  ~55,000 tokens (at $0.10/HSK)
   
   You Can Mint:
   ✅ 11 Standard TLDs
   ✅ 1 Professional TLD + 3 Standard
   ✅ 112 RWA assets
   ✅ 610 Subdomains
   ```

4. **Wallet Address Input**
   ```
   Your Unykorn Vault Address:
   ┌──────────────────────────────────┐
   │ investor_001.vault               │
   └──────────────────────────────────┘
   
   ℹ️ Credits will be deposited here
   🔒 This address can mint TLDs, buy subdomains, etc.
   ```

5. **Payment Method Selector**
   ```
   Choose Payment Method:
   
   ○ 💳 Credit Card (Stripe) - Instant
   ○ 🪙 USDC (On-chain) - 3 confirmations
   ○ 💎 ETH (On-chain) - 12 confirmations
   
   [Continue to Checkout →]
   ```

### Success Page Flow

**Page**: `/credits/success?session_id=xyz&owner=investor_001.vault`

**Steps**:

1. **Processing State** (10-30 seconds)
   ```
   ⏳ Processing Payment...
   
   [Animated spinner]
   
   ✅ Payment confirmed by Stripe
   🔗 Broadcasting to Unykorn L1...
   ⛏️ Minting credits to your vault...
   🎉 Transaction validated by 6 validators
   ```

2. **Success State**
   ```
   ✅ 550,000 Credits Minted!
   
   Transaction Details:
   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
   Amount Paid:     $5,000.00
   Base Credits:    500,000
   Holiday Bonus:   +50,000 (10%)
   Total Credits:   550,000
   Vault Address:   investor_001.vault
   Block Height:    #47,294
   IPFS Receipt:    bafybeih5bd7fjrfmwxqmjqw...
   ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
   
   🎯 What You Can Do Now:
   
   1. 🏗️ Mint Standard TLDs (49,900 credits each)
      [Browse Available TLDs →]
   
   2. 🌐 Register Subdomains (990 credits each)
      [Subdomain Marketplace →]
   
   3. 💎 Mint RWA Assets (4,900 credits each)
      [RWA Tools →]
   
   4. 📊 View Dashboard
      [Go to Dashboard →]
   
   5. 🤝 Invite Friends (Earn 40% commission!)
      Your Referral Link:
      https://unykorn.com/ref/investor_001
      [Copy Link]
   ```

---

## 🤝 PART 4: AFFILIATE EMPIRE (40% + 10 LEVELS)

### Payout Structure

**Direct Commission**: 40% of every purchase by your direct referrals

**10-Level Override Structure**:
```
Level 1 (Direct):        40%
Level 2:                 10%
Level 3:                 8%
Level 4:                 6%
Level 5:                 5%
Level 6:                 4%
Level 7:                 3%
Level 8:                 2%
Level 9:                 1%
Level 10:                1%
───────────────────────────
TOTAL POSSIBLE:          80%
```

**Example**: If your Level 1 referral buys $5,000 credits:
- You earn: $2,000 (40%)
- Your upline (Level 2) earns: $500 (10%)
- Level 3 earns: $400 (8%)
- ... and so on

### What Triggers Affiliate Payouts

| Action | Base Price | Level 1 Commission |
|--------|-----------|-------------------|
| TLD Mint (Standard) | $499 | $199.60 |
| TLD Mint (Professional) | $2,999 | $1,199.60 |
| TLD Mint (Premium) | $9,999 | $3,999.60 |
| Credits ($500) | $500 | $200 |
| Credits ($5,000) | $5,000 | $2,000 |
| Credits ($50,000) | $50,000 | $20,000 |
| Subdomain Sale | $9.99 | $4.00 |
| RWA Mint | $49 | $19.60 |

### Affiliate Dashboard

**Page**: `/affiliate`

**Sections**:

1. **📊 Earnings Overview**
   ```
   ╔═══════════════════════════════════════╗
   ║  💰 Total Earnings: $47,340           ║
   ║  ───────────────────────────────────  ║
   ║  This Month:        $8,450            ║
   ║  Pending Payout:    $2,100            ║
   ║  All-Time:          $47,340           ║
   ║  ───────────────────────────────────  ║
   ║  [Withdraw to Vault]                  ║
   ╚═══════════════════════════════════════╝
   ```

2. **🌲 Genealogy Tree Visualizer**
   ```
   YOU (investor_001)
   │
   ├── Level 1: alice.vault ($5K) → You earned $2,000
   │   ├── Level 2: bob.vault ($500) → You earned $50
   │   └── Level 2: charlie.vault ($2.9K) → You earned $290
   │       └── Level 3: dana.vault ($499) → You earned $39.92
   │
   ├── Level 1: eve.vault ($50K) → You earned $20,000
   │   └── Level 2: frank.vault ($9.9K) → You earned $990
   │
   └── Level 1: grace.vault ($1.5K) → You earned $600
   
   Total Network: 47 members
   Active Buyers: 23 (last 30 days)
   Your Rank: Diamond (Tier 3)
   ```

3. **🔗 Referral Tools**
   ```
   Your Unique Referral Link:
   ┌──────────────────────────────────────────┐
   │ https://unykorn.com/ref/investor_001     │
   │ [Copy Link] [Generate QR Code]           │
   └──────────────────────────────────────────┘
   
   Social Share:
   [Twitter] [LinkedIn] [Telegram] [Email]
   
   Custom Landing Pages:
   • TLD Sales Page: /ref/investor_001/tld
   • Credits Sale: /ref/investor_001/credits
   • RWA Tools: /ref/investor_001/rwa
   ```

4. **📈 Performance Stats**
   ```
   ╔════════════════╦════════════════╗
   ║ Metric         ║ Value          ║
   ╠════════════════╬════════════════╣
   ║ Total Referrals║ 47             ║
   ║ Active (30d)   ║ 23             ║
   ║ TLDs Minted    ║ 12             ║
   ║ Credits Sold   ║ $68,000        ║
   ║ Avg Purchase   ║ $1,446         ║
   ║ Conversion Rate║ 34%            ║
   ╚════════════════╩════════════════╝
   ```

5. **🏆 Rank & Bonuses**
   ```
   Current Rank: 💎 Diamond
   
   Benefits:
   ✅ 40% direct commission
   ✅ 10-level overrides active
   ✅ Priority support
   ✅ Early access to new features
   ✅ White-label TLD reseller rights
   
   Next Rank: 👑 Crown ($100K volume)
   Progress: ████████░░ 68% ($68K / $100K)
   
   Crown Benefits:
   🎁 +5% bonus on all commissions
   🎁 Custom subdomain factory
   🎁 Dedicated account manager
   ```

---

## 🏦 PART 5: ERC-6551 VAULT ACCOUNTS

### What is a Vault Account?

Every TLD owner gets a **smart contract wallet** tied to their TLD NFT:

```solidity
// ERC-6551 Token Bound Account
// Address: 0xABC...DEF (deterministic from TLD NFT)

contract TLDVaultAccount {
    address public tldNFT;      // The TLD NFT that owns this vault
    address public owner;       // Current TLD holder
    
    // Multi-asset custody
    mapping(address => uint256) public tokenBalances;  // ERC20s
    mapping(uint256 => bool) public ownedNFTs;         // ERC721s
    
    // Revenue tracking
    uint256 public subdomainRevenue;
    uint256 public rwaRevenue;
    uint256 public affiliateRevenue;
    
    // Execute transactions as the vault
    function execute(address to, uint256 value, bytes calldata data) 
        external 
        onlyOwner 
        returns (bytes memory) 
    {
        // Vault can interact with other contracts
    }
}
```

### Vault Dashboard

**Page**: `/vault/:vaultAddress`

**Sections**:

1. **💰 Balance Overview**
   ```
   ╔═══════════════════════════════════════╗
   ║  Vault: 0xABC...DEF                   ║
   ║  Linked TLD: .agent                   ║
   ║  ───────────────────────────────────  ║
   ║  ETH:              0.5 ETH            ║
   ║  USDC:             10,000 USDC        ║
   ║  HandshakeCredits: 550,000            ║
   ║  ───────────────────────────────────  ║
   ║  Total Value:      ~$15,500 USD       ║
   ╚═══════════════════════════════════════╝
   ```

2. **📦 Asset Holdings**
   ```
   NFTs Owned:
   • Certificate for .agent TLD
   • RWA Asset #123 (Property: 123 Main St)
   • RWA Asset #456 (IP: "AI Trading Bot")
   • Subdomain: creator.agent
   
   Tokens:
   • HSK Governance: 10,000 HSK
   • Sector Tokens: 500 OIL, 1,000 GOLD
   ```

3. **💸 Revenue Streams**
   ```
   ╔════════════════════╦═══════════════╗
   ║ Source             ║ All-Time      ║
   ╠════════════════════╬═══════════════╣
   ║ Subdomain Sales    ║ $1,240        ║
   ║ RWA Minting Fees   ║ $490          ║
   ║ Affiliate Overrides║ $8,450        ║
   ║ Fractionalization  ║ $3,200        ║
   ╠════════════════════╬═══════════════╣
   ║ Total Revenue      ║ $13,380       ║
   ╚════════════════════╩═══════════════╝
   ```

4. **⚡ Quick Actions**
   ```
   [Withdraw ETH]
   [Withdraw USDC]
   [Transfer NFT]
   [Buy More Credits]
   [Mint RWA Asset]
   [Generate PoF Certificate]
   ```

---

## 💎 PART 6: FRACTIONALIZATION MODULE

### Why Fractionalize TLDs?

**For TLD Owners**:
- Raise capital while retaining control
- Share revenue with investors
- Increase TLD valuation through market pricing

**For Investors**:
- Own a piece of premium TLDs (like .ai, .crypto)
- Earn passive income from subdomain sales
- Liquid secondary market

### Fractionalization Contract

```solidity
contract TLDFractionalization {
    struct FractionalTLD {
        address tldNFT;
        uint256 totalSupply;     // e.g., 10,000 tokens = 100%
        uint256 ownerReserved;   // e.g., 5,000 tokens = 50%
        uint256 publicOffering;  // e.g., 5,000 tokens = 50%
        uint256 pricePerToken;   // e.g., 0.01 ETH
    }
    
    mapping(uint256 => FractionalTLD) public fractionalTLDs;
    
    // Revenue distribution
    function distributeRevenue(uint256 tldId, uint256 amount) external {
        FractionalTLD storage fTLD = fractionalTLDs[tldId];
        
        // Split proportionally to token holders
        for (uint256 i = 0; i < tokenHolders.length; i++) {
            uint256 share = (balanceOf(tokenHolders[i]) * amount) / fTLD.totalSupply;
            payable(tokenHolders[i]).transfer(share);
        }
    }
}
```

### Fractionalization UI

**Page**: `/tld/:tldName/fractionalize` (Premium tier only)

**Steps**:

1. **Set Parameters**
   ```
   Fractionalize Your .agent TLD
   
   Total Supply: 10,000 tokens (= 100% ownership)
   
   You Keep: [Slider: 50%] = 5,000 tokens
   Public Offering: 50% = 5,000 tokens
   
   Price Per Token: 0.01 ETH (~$30)
   Total Raise: 50 ETH (~$150,000)
   
   Revenue Share:
   ✅ You receive 50% of all subdomain sales
   ✅ Token holders receive 50% (split proportionally)
   
   [Preview] [Mint Fractional Tokens]
   ```

2. **Secondary Market**
   ```
   .agent Fractional Tokens
   
   Floor Price:     0.012 ETH (+20% from mint)
   Market Cap:      120 ETH
   24h Volume:      3.5 ETH
   Holders:         87
   
   Your Holdings:   5,000 tokens (50%)
   Your Revenue:    $620 (last 30 days)
   
   [Buy More] [Sell Tokens] [Claim Revenue]
   ```

---

## 🏗️ PART 7: RWA MINTING ENGINE

### Real-World Asset Types

| Asset Type | Upload Requirements | Verification | Cost |
|-----------|-------------------|--------------|------|
| **Real Estate** | Deed, title, photos | Oracle + AI | 4,900 credits |
| **Intellectual Property** | Patent docs, trademark cert | Legal AI | 4,900 credits |
| **Commodity** | Warehouse receipt, photos | IoT sensor | 9,900 credits |
| **Business Equity** | Cap table, valuation | Manual review | 19,900 credits |
| **Art/Collectible** | Provenance, appraisal | Expert panel | 4,900 credits |

### RWA Minting Flow

**Page**: `/rwa/mint`

**Steps**:

1. **Select Asset Type**
   ```
   Choose Asset Type:
   
   [🏠 Real Estate]
   [📜 Intellectual Property]
   [⚡ Commodity]
   [💼 Business Equity]
   [🎨 Art/Collectible]
   ```

2. **Upload Documents**
   ```
   Upload Asset Documentation:
   
   📄 Primary Document (Deed, Patent, etc.)
   [Drag & drop or click to upload]
   
   📸 Photos (5 max)
   [Upload]
   
   📊 Valuation Report (Optional)
   [Upload]
   
   Total File Size: 24.5 MB / 100 MB
   ```

3. **Set Metadata**
   ```
   Asset Details:
   
   Name: "123 Main Street, Austin TX"
   Description: "3 bed, 2 bath single-family home"
   Estimated Value: $450,000
   
   Ownership:
   ○ Full ownership (1 NFT = 100%)
   ○ Fractionalized (Multiple NFTs)
   
   If fractionalized:
   Total Fractions: [100]
   Price per fraction: [$4,500]
   ```

4. **Verification & Minting**
   ```
   ⏳ Verification in Progress...
   
   ✅ Documents uploaded to IPFS
   ✅ AI verification: Property deed validated
   ✅ Oracle check: Title search clean
   ✅ Policy Oracle: Compliance approved
   ⏳ Waiting for manual review (if needed)...
   
   [Estimated Time: 2-24 hours]
   ```

5. **Success**
   ```
   ✅ RWA NFT Minted!
   
   Asset: 123 Main Street, Austin TX
   Token ID: #789
   Contract: 0xRWA...CONTRACT
   Owner: .agent TLD Vault (0xABC...DEF)
   
   IPFS:
   • Deed: bafybeih5bd7fjrfmwxqmjqw...
   • Photos: bafybeih8xs2kf9dmwxqmjqw...
   • Metadata: bafybeih1pq3rfmwxqmjqw...
   
   Verified By:
   ✅ AI Priority Validator
   ✅ RWA Compliance Validator
   ✅ Policy Oracle Validator
   
   [View on Explorer] [List for Sale] [Fractionalize]
   ```

---

## 💳 PART 8: PROOF-OF-FUNDS FLASH WALLETS

### What is a PoF Flash Wallet?

**Use Case**: Prove you have funds without revealing your main wallet

**How It Works**:
1. Load funds from your vault to temporary wallet
2. Generate certificate showing balance at timestamp
3. Share certificate (not wallet address)
4. Funds return to vault after expiration

### PoF Generator

**Page**: `/pof/generate`

**Steps**:

1. **Configure PoF**
   ```
   Generate Proof-of-Funds Certificate
   
   Amount to Prove:
   ┌──────────────────────────┐
   │ $1,000,000 USD           │
   └──────────────────────────┘
   
   Asset Type:
   ☑️ USDC
   ☐ ETH
   ☐ BTC (via bridge)
   
   Validity Period:
   ○ 1 hour
   ○ 24 hours
   ○ 7 days
   
   Cost: 4,900 credits ($49)
   
   [Generate PoF Certificate]
   ```

2. **Flash Wallet Created**
   ```
   ⚡ Flash Wallet Generated
   
   Temporary Address: 0xFLASH...WALLET
   Amount Loaded: 1,000,000 USDC
   Expires: Dec 8, 2025 10:00 AM UTC
   
   ⚠️ DO NOT share this address publicly!
   Only share the certificate below.
   ```

3. **PoF Certificate**
   ```
   ╔═══════════════════════════════════════════════╗
   ║     🏦 PROOF-OF-FUNDS CERTIFICATE             ║
   ║                                               ║
   ║  Certificate ID: #PoF-47293                   ║
   ║  Issued: December 7, 2025 10:00 AM UTC       ║
   ║  Valid Until: December 8, 2025 10:00 AM UTC  ║
   ║                                               ║
   ║  Proven Amount: $1,000,000 USDC               ║
   ║                                               ║
   ║  This certificate attests that the holder     ║
   ║  controlled the stated amount at the time     ║
   ║  of issuance, verified by Unykorn L1          ║
   ║  validators.                                  ║
   ║                                               ║
   ║  Verified By:                                 ║
   ║  ✅ Vault Settlement Validator                ║
   ║  ✅ Policy Oracle Validator                   ║
   ║  ✅ RWA Compliance Validator                  ║
   ║                                               ║
   ║  IPFS Proof: bafybeih5bd7fjrfmwxqmjqw...     ║
   ║  Block: #47,293                               ║
   ║                                               ║
   ║  Scan QR to Verify:                           ║
   ║  [QR CODE]                                    ║
   ╚═══════════════════════════════════════════════╝
   
   [Download PDF] [Share Link] [Verify Certificate]
   ```

---

## 🚀 PART 9: THE UNIFIED BOLT.NEW PROMPT

**Copy this EXACT prompt into bolt.new:**

---

### 🔥 BOLT.NEW MASTER PROMPT: UNYKORN SOVEREIGN PLATFORM

Build a complete Web3 application with unified TLD registry, credit sale, and affiliate system.

---

#### **TECH STACK**

```
Framework: Next.js 14 (App Router)
Language: TypeScript
Styling: Tailwind CSS + shadcn/ui
Web3: wagmi + viem (for wallet connection)
Payments: @stripe/stripe-js
HTTP: axios
State: React hooks + Zustand (global state)
Charts: recharts (for analytics)
Animations: framer-motion
```

---

#### **PAGE STRUCTURE**

**1. Landing Page** (`/`)
- Hero: "Own Your Sovereign Digital Identity"
- Two CTA buttons: "Mint a TLD" | "Buy Credits"
- Stats ticker: "147 TLDs minted | $2.4M in credits sold | 1,247 affiliates"
- Feature cards: TLDs, Credits, Affiliates, RWA, PoF
- Countdown banner: "🎄 Holiday Special Ends Dec 31"

**2. TLD Marketplace** (`/tld`)
- Search bar: Check availability
- Category filters: .agent, .oil, .gold, .real, .crypto, etc.
- Tier selector: Standard, Professional, Premium
- Dynamic pricing display (increases every 10 sales)
- Grid of available TLDs with prices
- "Mint TLD" button per card

**3. TLD Minting Page** (`/tld/mint/:tldName`)
- TLD name confirmation
- Tier selection (3 cards)
- Subdomain quota display
- Features breakdown
- Payment method: Credits or Stripe
- Affiliate referral code input (optional)
- Total cost + bonus features
- "Mint Now" button → Web3 transaction or Stripe checkout

**4. TLD Owner Dashboard** (`/dashboard/tld/:tldName`)
- Overview card (subdomains, revenue, vault balance)
- Subdomain manager (list, create, transfer)
- Certificate NFT preview (download, IPFS link)
- Fractionalization panel (Premium only)
- RWA minting tools (Professional+)
- PoF flash wallet generator (Professional+)
- Affiliate earnings breakdown
- Action buttons: Withdraw, Mint Subdomain, etc.

**5. Credits Purchase Page** (`/credits`)
- Hero: "Prepay for the Entire Legal OS Ecosystem"
- Tier selection cards (5 tiers: $500 - $50K+)
- Real-time calculator:
  - Input: USD amount (slider or input)
  - Output: Base credits, bonus credits, total credits
  - Conversion date (18 months)
  - Estimated HSK tokens
- Use cases: TLD minting, subdomains, RWA, PoF
- Wallet address input (format: xxx.vault)
- Payment method: Stripe or on-chain
- "Purchase Credits" button → Stripe checkout

**6. Credits Success Page** (`/credits/success`)
- URL params: `?session_id=xxx&owner=yyy.vault`
- Processing state (spinner, status messages)
- Success state:
  - Credit amount display
  - Transaction details (block, IPFS)
  - What you can do now (4-5 cards)
  - Referral link generator
  - [View Dashboard] [Buy More] buttons

**7. Credits Dashboard** (`/dashboard/credits`)
- Balance overview (total, available, consumed)
- Conversion progress bar (18 months timeline)
- Transaction history table (date, type, amount, service)
- Quick actions: Buy TLD, Mint RWA, Generate PoF
- [Refresh Balance] button

**8. Affiliate Dashboard** (`/affiliate`)
- Earnings overview (this month, pending, all-time)
- Genealogy tree visualizer (10 levels, expandable)
- Referral link generator + social share buttons
- Performance stats table
- Rank & bonuses display
- Payout history
- [Withdraw Earnings] button

**9. Vault Account Page** (`/vault/:address`)
- Balance overview (ETH, USDC, credits)
- Asset holdings (NFTs, tokens)
- Revenue streams breakdown
- Quick actions (withdraw, transfer, mint)

**10. RWA Minting Page** (`/rwa/mint`)
- Asset type selector (5 types)
- Document upload (drag & drop)
- Metadata form (name, description, value)
- Ownership model (full or fractionalized)
- Verification status display
- Cost: X credits
- "Mint RWA NFT" button

**11. PoF Generator Page** (`/pof/generate`)
- Amount to prove (USD input)
- Asset type selector (USDC, ETH, BTC)
- Validity period (1h, 24h, 7d)
- Cost: 4,900 credits
- "Generate PoF" button
- Certificate display (PDF download, QR code)

**12. Fractionalization Page** (`/tld/:tldName/fractionalize`)
- Available for Premium TLDs only
- Total supply input (default: 10,000)
- Owner reserved percentage (slider)
- Price per token input
- Revenue share explanation
- "Mint Fractional Tokens" button
- Secondary market display

---

#### **COMPONENTS**

**Navigation**:
- Sidebar (left):
  - Logo
  - Links: Dashboard, Mint TLD, Buy Credits, Affiliate, RWA, PoF, Vault, Settings
- Top bar (right):
  - Wallet connect button
  - User avatar + dropdown

**Cards**:
- `TierCard`: Pricing tier with features
- `TLDCard`: Available TLD with price
- `CreditCalculator`: Real-time credit calculation
- `AffiliateTree`: Genealogy visualizer
- `RevenueChart`: Earnings over time
- `TransactionTable`: Filterable tx history
- `CertificatePreview`: NFT certificate display

**Modals**:
- `WalletConnectModal`: Web3 wallet selection
- `ConfirmMintModal`: Confirm TLD mint
- `WithdrawModal`: Withdraw funds form

---

#### **API ROUTES**

**Backend must provide these endpoints:**

```typescript
// Credits
POST   /api/credits/purchase              // Stripe creates session
POST   /api/credits/webhook               // Stripe webhook handler
GET    /api/credits/balance/:owner        // Get credit balance
GET    /api/credits/transactions/:owner   // Get tx history

// TLDs
POST   /api/tld/mint                      // Mint TLD (on-chain or credits)
GET    /api/tld/available                 // List available TLDs
GET    /api/tld/config/:tldName           // Get TLD config
GET    /api/tld/subdomains/:tldName       // List subdomains

// Affiliate
GET    /api/affiliate/stats/:address      // Get affiliate stats
GET    /api/affiliate/tree/:address       // Get genealogy tree
POST   /api/affiliate/withdraw            // Withdraw earnings

// Vault
GET    /api/vault/state/:address          // Get vault state
POST   /api/vault/transfer                // Transfer assets

// RWA
POST   /api/rwa/mint                      // Mint RWA NFT
GET    /api/rwa/list/:owner               // List owned RWAs

// PoF
POST   /api/pof/generate                  // Generate PoF certificate
GET    /api/pof/verify/:certId            // Verify certificate
```

---

#### **ENVIRONMENT VARIABLES**

```env
# Blockchain
NEXT_PUBLIC_CHAIN_ID=1
NEXT_PUBLIC_RPC_URL=https://rpc.unykorn.com

# Backend
NEXT_PUBLIC_BACKEND_URL=http://localhost:3030
BACKEND_URL=http://localhost:3030

# Stripe
STRIPE_SECRET_KEY=sk_test_...
NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY=pk_test_...
STRIPE_WEBHOOK_SECRET=whsec_...

# Contracts
NEXT_PUBLIC_TLD_REGISTRY_ADDRESS=0x...
NEXT_PUBLIC_CREDIT_LEDGER_ADDRESS=0x...
NEXT_PUBLIC_AFFILIATE_ENGINE_ADDRESS=0x...
NEXT_PUBLIC_RWA_FACTORY_ADDRESS=0x...
```

---

#### **DESIGN SYSTEM**

**Colors**:
```css
--background: #0a0a0a;
--surface: #1a1a1a;
--surface-hover: #2a2a2a;
--primary: #667eea;
--primary-hover: #5568d3;
--gradient: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
--text-primary: #ffffff;
--text-secondary: #a0a0a0;
--border: #2a2a2a;
--success: #10b981;
--warning: #f59e0b;
--error: #ef4444;
--holiday-gold: #FFD700;
```

**Typography**:
```
Font: Inter (import from Google Fonts)
Headings: font-weight: 700
Body: font-weight: 400
Code: font-family: 'Fira Code'
```

**Spacing**:
```
Container: max-width: 1400px
Padding: 24px
Gap: 16px
Border radius: 12px
```

---

#### **KEY FEATURES**

1. **Wallet Connection** (wagmi + MetaMask, WalletConnect, Coinbase)
2. **Stripe Integration** (checkout sessions, webhook handling)
3. **Real-time Calculators** (credits, bonuses, conversions)
4. **Affiliate Tree Visualization** (10 levels, collapsible nodes)
5. **Certificate Generation** (PDF download, IPFS links)
6. **Transaction History** (filterable, sortable, paginated)
7. **Revenue Charts** (line/bar charts with recharts)
8. **Countdown Timers** (holiday promotion deadline)
9. **Toast Notifications** (success, error, info)
10. **Loading States** (skeletons, spinners)

---

#### **STRIPE CHECKOUT FLOW**

**Frontend** (`/credits`):
```typescript
const handlePurchase = async () => {
  const response = await axios.post('/api/credits/purchase', {
    amount_usd: 5000,
    owner: 'investor_001.vault',
  });
  
  const stripe = await loadStripe(process.env.NEXT_PUBLIC_STRIPE_PUBLISHABLE_KEY!);
  await stripe!.redirectToCheckout({ sessionId: response.data.sessionId });
};
```

**Backend** (`/api/credits/purchase`):
```typescript
const session = await stripe.checkout.sessions.create({
  line_items: [{
    price_data: {
      currency: 'usd',
      product_data: { name: 'HandshakeCredits' },
      unit_amount: amount_usd * 100,
    },
    quantity: 1,
  }],
  metadata: { owner, amount_usd, total_credits },
  success_url: `${baseUrl}/credits/success?session_id={CHECKOUT_SESSION_ID}&owner=${owner}`,
  cancel_url: `${baseUrl}/credits?canceled=true`,
});
```

**Webhook** (`/api/credits/webhook`):
```typescript
const event = stripe.webhooks.constructEvent(body, signature, webhookSecret);

if (event.type === 'checkout.session.completed') {
  const session = event.data.object;
  
  // Call L1 RPC to mint credits
  await axios.post(`${L1_RPC_URL}/credits/purchase`, {
    owner: session.metadata.owner,
    amount_usd: parseFloat(session.metadata.amount_usd),
    payment_reference: session.payment_intent,
  });
}
```

---

#### **WEB3 TLD MINT FLOW**

**Frontend** (`/tld/mint/:tldName`):
```typescript
const handleMint = async () => {
  const { writeContract } = useWriteContract();
  
  await writeContract({
    address: TLD_REGISTRY_ADDRESS,
    abi: TLD_REGISTRY_ABI,
    functionName: 'mintTLD',
    args: [tldName, tier],
    value: parseEther(price),
  });
};
```

**Smart Contract**:
```solidity
function mintTLD(string memory tld, uint8 tier) external payable {
    require(!tldExists[tld], "TLD already minted");
    require(msg.value >= getTierPrice(tier), "Insufficient payment");
    
    uint256 tldTokenId = _mintSoulbound(msg.sender, tld);
    uint256 certTokenId = _mintCertificate(msg.sender, tld, tier);
    address vaultAccount = _createVaultAccount(tldTokenId);
    
    emit TLDMinted(tld, msg.sender, tier, tldTokenId, certTokenId, vaultAccount);
}
```

---

#### **AFFILIATE TRACKING**

**Registration**:
```typescript
// URL: https://unykorn.com/ref/investor_001
// Store referrer in cookie
Cookies.set('referrer', 'investor_001', { expires: 30 });

// On purchase/mint:
const referrer = Cookies.get('referrer');
await registerAffiliate(buyer, referrer);
```

**Payout Calculation**:
```typescript
function payoutAffiliateTree(buyer: string, amount: number) {
  const tree = getAffiliateTree(buyer, 10); // 10 levels
  
  const payouts = [
    { level: 1, percent: 0.40 },
    { level: 2, percent: 0.10 },
    { level: 3, percent: 0.08 },
    // ... up to level 10
  ];
  
  tree.forEach((affiliate, level) => {
    const payout = amount * payouts[level].percent;
    creditAffiliateBalance(affiliate, payout);
  });
}
```

---

#### **TRUST INDICATORS**

Every page footer must show:
```
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
Powered by Unykorn L1 Sovereign Chain
✅ 6-Class Validator Network
✅ IPFS Permanent Storage
✅ ERC-6551 Vault Accounts
✅ Multi-Jurisdiction Compliance
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
```

---

#### **LEGAL DISCLAIMERS**

Must appear on credits purchase page:
```
⚠️ IMPORTANT NOTICE

• HandshakeCredits are prepaid service credits, NOT securities
• 18-month lock before optional HSK token conversion
• No guaranteed returns or profit expectations
• Credits are non-refundable (subject to law)
• Consult your legal/tax advisors

[✓] I agree to Terms of Service
[✓] I understand 18-month lock period
[✓] I am not purchasing for investment purposes
```

---

#### **DELIVERABLES**

Bolt.new must generate:

1. ✅ Full Next.js 14 app with TypeScript
2. ✅ All 12 pages listed above
3. ✅ All components (cards, modals, charts)
4. ✅ Stripe integration (checkout + webhook)
5. ✅ Web3 integration (wagmi + wallet connect)
6. ✅ API route stubs (with comments for backend)
7. ✅ Tailwind config + shadcn/ui setup
8. ✅ Responsive design (mobile + desktop)
9. ✅ Loading states + error handling
10. ✅ README with setup instructions

---

#### **FINAL NOTES**

- Use shadcn/ui for base components (button, card, input, etc.)
- Implement skeleton loaders for all data fetching
- Add toast notifications for all user actions
- Use framer-motion for page transitions
- Validate all forms with zod
- Handle Web3 errors gracefully (rejected tx, insufficient funds)
- Show gas estimates for on-chain transactions
- Cache API responses with React Query
- Implement dark mode only (no light mode toggle)

---

### BUILD THE FULL APPLICATION NOW.

---

## 📋 ADDITIONAL DELIVERABLES NEEDED

After bolt.new delivers the frontend, you'll need:

### 1. **Smart Contracts** (Solidity)
```
TLDRegistry.sol              - Soulbound TLD NFT minting
CertificateNFT.sol          - Visual certificate NFTs
SubdomainFactory.sol        - Subdomain deployment
AffiliateEngine.sol         - 10-level payout logic
VaultAccountFactory.sol     - ERC-6551 implementation
RWAFactory.sol              - Real-world asset NFTs
FractionalizationEngine.sol - TLD fractionalization
```

### 2. **Backend API** (Rust - Already Partially Built)
```
✅ /credits/purchase          - DONE
✅ /credits/balance/:owner    - DONE
✅ /credits/consume           - DONE
✅ /credits/transactions      - DONE

❌ /tld/mint                  - TODO
❌ /tld/available             - TODO
❌ /affiliate/register        - TODO
❌ /affiliate/payout          - TODO
❌ /vault/create              - TODO
❌ /rwa/mint                  - TODO
❌ /pof/generate              - TODO
```

### 3. **Database Schema** (PostgreSQL)
```sql
-- TLDs
CREATE TABLE tlds (
  id SERIAL PRIMARY KEY,
  tld_name VARCHAR(255) UNIQUE NOT NULL,
  owner_address VARCHAR(255) NOT NULL,
  tier INT NOT NULL, -- 0=Standard, 1=Professional, 2=Premium
  token_id BIGINT NOT NULL,
  certificate_token_id BIGINT NOT NULL,
  vault_account VARCHAR(255) NOT NULL,
  subdomain_quota INT NOT NULL,
  subdomain_count INT DEFAULT 0,
  minted_at BIGINT NOT NULL,
  ipfs_hash VARCHAR(255),
  fractionalized BOOLEAN DEFAULT FALSE
);

-- Subdomains
CREATE TABLE subdomains (
  id SERIAL PRIMARY KEY,
  parent_tld VARCHAR(255) NOT NULL,
  subdomain_name VARCHAR(255) NOT NULL,
  owner_address VARCHAR(255) NOT NULL,
  price_usd DECIMAL(10, 2),
  minted_at BIGINT NOT NULL,
  UNIQUE(parent_tld, subdomain_name)
);

-- Affiliates
CREATE TABLE affiliates (
  id SERIAL PRIMARY KEY,
  address VARCHAR(255) UNIQUE NOT NULL,
  referrer_address VARCHAR(255),
  level INT NOT NULL, -- 1-10
  total_referrals INT DEFAULT 0,
  total_earnings DECIMAL(18, 2) DEFAULT 0,
  pending_payout DECIMAL(18, 2) DEFAULT 0,
  rank VARCHAR(50) DEFAULT 'Bronze',
  joined_at BIGINT NOT NULL
);

-- Affiliate Payouts
CREATE TABLE affiliate_payouts (
  id SERIAL PRIMARY KEY,
  affiliate_address VARCHAR(255) NOT NULL,
  buyer_address VARCHAR(255) NOT NULL,
  level INT NOT NULL,
  amount_usd DECIMAL(18, 2) NOT NULL,
  product_type VARCHAR(50) NOT NULL, -- TLD, Credits, RWA, etc.
  paid BOOLEAN DEFAULT FALSE,
  created_at BIGINT NOT NULL
);

-- RWA Assets
CREATE TABLE rwa_assets (
  id SERIAL PRIMARY KEY,
  token_id BIGINT UNIQUE NOT NULL,
  owner_address VARCHAR(255) NOT NULL,
  asset_type VARCHAR(50) NOT NULL, -- Real Estate, IP, Commodity, etc.
  name VARCHAR(255) NOT NULL,
  description TEXT,
  estimated_value DECIMAL(18, 2),
  ipfs_documents TEXT, -- JSON array of IPFS hashes
  verified BOOLEAN DEFAULT FALSE,
  fractionalized BOOLEAN DEFAULT FALSE,
  minted_at BIGINT NOT NULL
);

-- PoF Certificates
CREATE TABLE pof_certificates (
  id SERIAL PRIMARY KEY,
  cert_id VARCHAR(255) UNIQUE NOT NULL,
  owner_address VARCHAR(255) NOT NULL,
  flash_wallet_address VARCHAR(255) NOT NULL,
  amount_usd DECIMAL(18, 2) NOT NULL,
  asset_type VARCHAR(50) NOT NULL, -- USDC, ETH, BTC
  issued_at BIGINT NOT NULL,
  expires_at BIGINT NOT NULL,
  ipfs_hash VARCHAR(255) NOT NULL,
  verified BOOLEAN DEFAULT TRUE
);

-- Add indexes
CREATE INDEX idx_tlds_owner ON tlds(owner_address);
CREATE INDEX idx_subdomains_parent ON subdomains(parent_tld);
CREATE INDEX idx_affiliates_referrer ON affiliates(referrer_address);
CREATE INDEX idx_rwa_owner ON rwa_assets(owner_address);
```

---

## 🎯 IMMEDIATE NEXT STEPS

**Step 1**: Copy the bolt.new prompt above (starts with "🔥 BOLT.NEW MASTER PROMPT")

**Step 2**: Paste into bolt.new and wait for it to generate the full frontend

**Step 3**: While bolt.new builds, I'll generate:
- Smart contracts (Solidity)
- Backend API routes (Rust)
- Database migrations (SQL)
- Deployment scripts

**Step 4**: Connect bolt.new frontend to your Rust backend (already 50% done)

**Step 5**: Deploy and launch! 🚀

---

## 💰 REVENUE PROJECTIONS (Combined System)

| Product | Unit Price | Conversion Rate | Monthly Volume | Monthly Revenue |
|---------|-----------|----------------|----------------|-----------------|
| TLD (Standard) | $499 | 2% | 50 mints | $24,950 |
| TLD (Professional) | $2,999 | 0.5% | 10 mints | $29,990 |
| TLD (Premium) | $9,999 | 0.1% | 2 mints | $19,998 |
| Credits ($500) | $500 | 5% | 100 purchases | $50,000 |
| Credits ($5K) | $5,000 | 1% | 20 purchases | $100,000 |
| Subdomains | $9.99 | 10% | 200 sales | $1,998 |
| RWA Mints | $49 | 2% | 30 mints | $1,470 |
| Affiliate Payouts | -40% | - | - | -$91,763 |
| **NET REVENUE** | | | | **$136,643/mo** |

**Year 1 Target**: $1.6M+ 🎯

---

## 🔥 THIS IS THE COMPLETE SYSTEM

You now have:
1. ✅ Complete architecture spec
2. ✅ Unified economy (TLDs + Credits + Affiliates)
3. ✅ bolt.new prompt (ready to paste)
4. ✅ Backend API (50% built, 50% spec'd)
5. ✅ Smart contract requirements
6. ✅ Database schema
7. ✅ Revenue model
8. ✅ UX/UI guidelines
9. ✅ Legal compliance framework
10. ✅ Deployment roadmap

**Want me to generate any of these next?**
- [ ] Full Solidity contract suite
- [ ] Remaining Rust API routes
- [ ] Database migration scripts
- [ ] Deployment automation
- [ ] Marketing materials
- [ ] Whitepaper
