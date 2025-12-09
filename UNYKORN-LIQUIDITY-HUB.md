# 🌊 Unykorn Liquidity Hub
## The Beating Heart of Sovereign Financial Movement

**Status:** Architecture Design  
**Purpose:** Canonical liquidity nucleus for RWA settlement, OTC, and stablecoin operations  
**Analogy:** Fnality RLN + JPM Coin + Uniswap V4 for institutional finance

---

## Problem Statement

Unykorn has:
- Stablecoin infrastructure (TGUSD)
- OTC private settlement
- Proof-of-Funds systems
- RWA backing
- Multi-signature vaults

**The gap:** No unified liquidity center answering: **"Where does liquidity come from?"**

**The solution:** A programmable settlement + liquidity pool + credit facility serving as the **internal sink/source of funds**.

---

## Architecture: The Liquidity Nucleus

```
┌─────────────────────────────────────────────────────────────────┐
│                    UNYKORN LIQUIDITY HUB                        │
├─────────────────────────────────────────────────────────────────┤
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │                  LIQUIDITY POOLS                         │  │
│  │  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐    │  │
│  │  │ TGUSD   │  │  RWA    │  │  OTC    │  │ Credit  │    │  │
│  │  │ Pool    │  │ Basket  │  │ Settle  │  │Facility │    │  │
│  │  └─────────┘  └─────────┘  └─────────┘  └─────────┘    │  │
│  └──────────────────────────────────────────────────────────┘  │
│                           ▼                                     │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              SETTLEMENT ENGINE                           │  │
│  │  • Atomic swaps                                          │  │
│  │  • DVP (Delivery vs Payment)                             │  │
│  │  • PvP (Payment vs Payment)                              │  │
│  │  • Net settlement (multi-party)                          │  │
│  └──────────────────────────────────────────────────────────┘  │
│                           ▼                                     │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              CREDIT ENGINE                               │  │
│  │  • Collateralized lending                                │  │
│  │  • RWA-backed credit lines                               │  │
│  │  • Flash liquidity (intra-block)                         │  │
│  └──────────────────────────────────────────────────────────┘  │
│                           ▼                                     │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │          TREASURY & RESERVES                             │  │
│  │  • Multi-sig vault (USS-11)                              │  │
│  │  • HSM-secured keys                                      │  │
│  │  • Reserve ratio management                              │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

---

## Core Components

### 1. Liquidity Pools

#### TGUSD Stablecoin Pool
**Purpose:** Primary settlement token liquidity

**Mechanics:**
- Institutions deposit USD (off-chain) → mint TGUSD (on-chain)
- TGUSD backed 1:1 by bank reserves or treasury bonds
- Redeemable 1:1 for USD (T+1 settlement)
- Pool provides instant TGUSD liquidity for OTC settlements

**Parameters:**
```rust
pub struct TGUSDPool {
    pub total_supply: u128,          // Total TGUSD in circulation
    pub reserve_balance: u128,       // Off-chain reserve in USD
    pub reserve_ratio: f64,          // Must be >= 1.0 (100% backing)
    pub mint_fee: u64,               // Basis points (e.g., 10 = 0.1%)
    pub redemption_fee: u64,         // Basis points
    pub daily_mint_limit: u128,      // Anti-manipulation
    pub daily_redemption_limit: u128,
}
```

**Integration:**
- USS-1 (Fungible Asset) for TGUSD token
- USS-30 (Compliance) for KYC/AML on mint/redemption
- USS-11 (Vault) for reserve custody

---

#### RWA Basket Pool
**Purpose:** Multi-asset collateral pool for credit

**Mechanics:**
- Tokenized RWAs (real estate, bonds, commodities) deposited as collateral
- Oracle-provided valuations (USS-31)
- Weighted basket (e.g., 40% real estate, 30% bonds, 30% commodities)
- Provides over-collateralized backing for TGUSD or credit lines

**Parameters:**
```rust
pub struct RWABasketPool {
    pub assets: Vec<RWAAsset>,       // List of tokenized assets
    pub total_valuation: u128,       // Sum of oracle valuations
    pub collateral_ratio: f64,       // E.g., 1.5 (150% over-collateralized)
    pub liquidation_threshold: f64,  // E.g., 1.2 (120%)
    pub rebalance_frequency: u64,    // Blocks between rebalancing
}

pub struct RWAAsset {
    pub asset_id: String,
    pub asset_type: AssetType,       // RealEstate, Bond, Commodity, Equity
    pub valuation_usd: u128,
    pub weight: f64,                 // % of basket (sum to 1.0)
    pub last_updated: u64,
}
```

**Integration:**
- USS-31 (Proof-of-Asset Oracle) for valuations
- USS-1 (Fungible Asset) for RWA tokens
- USS-30 (Compliance) for asset eligibility

---

#### OTC Settlement Pool
**Purpose:** Temporary liquidity for large private trades

**Mechanics:**
- Institution A wants to sell $10M tokenized real estate
- Institution B wants to buy with TGUSD
- OTC pool provides escrow + atomic swap
- Confidential amounts (ZK proofs)

**Parameters:**
```rust
pub struct OTCSettlementPool {
    pub pending_trades: Vec<OTCTrade>,
    pub escrow_balance: u128,
    pub max_trade_size: u128,        // E.g., $50M per trade
    pub settlement_time: u64,        // Blocks for settlement window
}

pub struct OTCTrade {
    pub trade_id: String,
    pub seller: String,              // DID
    pub buyer: String,               // DID
    pub asset_id: String,
    pub amount: u128,                // Hidden in ZK proof
    pub price_tgusd: u128,           // Hidden in ZK proof
    pub proof_of_funds: Vec<u8>,     // ZK proof
    pub status: TradeStatus,
}
```

**Integration:**
- USS-1 (Confidential Transfer) for private settlement
- USS-2 (Identity) for DID verification
- USS-30 (Compliance) for trade eligibility

---

#### Credit Facility
**Purpose:** Collateralized lending against RWA

**Mechanics:**
- Institution deposits $10M tokenized bonds (RWA)
- Oracle values at $10M, collateral ratio 1.5x required
- Institution can borrow up to $6.66M TGUSD
- Interest accrues per block
- Liquidation if collateral drops below threshold

**Parameters:**
```rust
pub struct CreditFacility {
    pub loans: Vec<Loan>,
    pub total_borrowed: u128,
    pub total_collateral: u128,
    pub interest_rate: f64,          // APR (e.g., 0.05 = 5%)
    pub liquidation_bonus: f64,      // E.g., 0.08 (8% bonus to liquidator)
}

pub struct Loan {
    pub loan_id: String,
    pub borrower: String,            // DID
    pub collateral_asset_id: String,
    pub collateral_value: u128,
    pub borrowed_amount: u128,
    pub interest_accrued: u128,
    pub created_at: u64,
    pub health_factor: f64,          // collateral_value / borrowed_amount
}
```

**Integration:**
- USS-31 (Oracle) for collateral valuation
- USS-11 (Vault) for collateral custody
- USS-30 (Compliance) for borrower eligibility

---

### 2. Settlement Engine

#### Atomic Swap Protocol
**Purpose:** Trustless asset exchange

**Flow:**
```rust
1. Party A locks Asset X in escrow
2. Party B locks Asset Y in escrow
3. Both parties sign transaction
4. If both signatures valid within time window:
   → Assets swap atomically
5. Else:
   → Assets return to original owners
```

**Implementation:**
```rust
pub fn atomic_swap(
    party_a: &str,
    asset_x: &str,
    amount_x: u128,
    party_b: &str,
    asset_y: &str,
    amount_y: u128,
    timeout_blocks: u64,
) -> Result<SwapEvent, String> {
    // Lock assets in escrow
    // Wait for signatures
    // Execute or refund
}
```

---

#### DVP (Delivery vs Payment)
**Purpose:** Simultaneous asset delivery and payment

**Flow:**
```rust
1. Seller delivers asset to escrow
2. Buyer delivers payment (TGUSD) to escrow
3. Compliance checks (USS-30)
4. If both present and compliant:
   → Asset → Buyer, Payment → Seller
5. Else:
   → Refund both parties
```

**Use Case:** RWA sales where asset transfer and payment must be atomic

---

#### Net Settlement (Multi-Party)
**Purpose:** Reduce settlement volume for multiple trades

**Example:**
```
Party A owes Party B: $10M
Party B owes Party C: $8M
Party C owes Party A: $3M

Net settlement:
- Party A pays Party B: $10M - $3M = $7M
- Party B pays Party C: $8M - $7M = $1M
- Party C pays nothing (net zero)

Result: 2 transfers instead of 3
```

**Implementation:**
```rust
pub fn net_settlement(trades: Vec<Trade>) -> Vec<NetTransfer> {
    // Build directed graph of obligations
    // Calculate net positions
    // Execute minimal transfers
}
```

---

### 3. Credit Engine

#### Collateralized Lending
**Mechanics:**
- Over-collateralization (150% typical)
- Dynamic interest rates (utilization-based)
- Liquidation if health factor < 1.2

**Interest Rate Model (Aave-style):**
```rust
fn calculate_interest_rate(utilization: f64) -> f64 {
    let base_rate = 0.02;  // 2% base
    let slope1 = 0.04;     // 4% before kink
    let slope2 = 0.60;     // 60% after kink
    let optimal_utilization = 0.80;  // 80% target

    if utilization <= optimal_utilization {
        base_rate + (utilization / optimal_utilization) * slope1
    } else {
        base_rate + slope1 + ((utilization - optimal_utilization) / (1.0 - optimal_utilization)) * slope2
    }
}
```

**Liquidation:**
```rust
pub fn liquidate_loan(loan_id: &str, liquidator: &str) -> Result<LiquidationEvent, String> {
    let loan = get_loan(loan_id)?;
    
    // Check health factor
    if loan.health_factor >= 1.2 {
        return Err("Loan is healthy".to_string());
    }
    
    // Liquidator pays debt
    // Liquidator receives collateral + 8% bonus
    // Loan closed
}
```

---

#### Flash Liquidity (Intra-Block)
**Purpose:** Uncollateralized loans within single transaction

**Mechanics:**
```rust
1. Borrow X TGUSD (no collateral)
2. Use for arbitrage / settlement / rebalancing
3. Repay X + fee within same transaction
4. If not repaid → entire transaction reverts
```

**Use Case:**
- Arbitrage between liquidity pools
- Collateral swaps (refinance loan with different asset)
- Just-in-time settlement

**Implementation:**
```rust
pub fn flash_loan(
    borrower: &str,
    amount: u128,
    callback: fn(&str, u128) -> Result<(), String>,
) -> Result<FlashLoanEvent, String> {
    // Mint temporary TGUSD
    // Execute callback
    // Verify repayment + fee
    // Burn temporary TGUSD
}
```

---

### 4. Treasury & Reserves

#### Multi-Sig Vault (USS-11)
**Configuration:**
- 5 signers (Unykorn core team + institutional partners)
- 3-of-5 threshold for normal operations
- 4-of-5 for emergency actions (pause, drain)
- HSM-backed keys for institutional signers

**Operations:**
- Mint/burn TGUSD reserve
- Rebalance RWA basket
- Adjust collateral ratios
- Emergency pause

---

#### Reserve Ratio Management
**Target:** 100% backing minimum, 120% target for safety margin

**Monitoring:**
```rust
pub fn check_reserve_health() -> ReserveHealth {
    let tgusd_supply = get_tgusd_supply();
    let reserve_balance = get_reserve_balance();  // Off-chain via oracle
    let ratio = reserve_balance as f64 / tgusd_supply as f64;
    
    ReserveHealth {
        ratio,
        status: if ratio >= 1.2 { "Healthy" } else if ratio >= 1.0 { "Warning" } else { "Critical" },
        last_updated: current_timestamp(),
    }
}
```

**Alerts:**
- Ratio < 1.2 → Warning email to treasury multisig
- Ratio < 1.05 → Emergency notification + auto-pause new mints
- Ratio < 1.0 → Critical alert + freeze all redemptions

---

## USS Integration

### USS-50: Liquidity Hub Standard

**New USS contract for liquidity management:**

```rust
pub struct USS50Contract {
    pub tgusd_pool: TGUSDPool,
    pub rwa_basket: RWABasketPool,
    pub otc_pool: OTCSettlementPool,
    pub credit_facility: CreditFacility,
    pub treasury_vault: String,  // USS-11 vault address
    pub events: Vec<USS50Event>,
}

impl USS50Contract {
    // TGUSD operations
    pub fn mint_tgusd(&mut self, user: &str, usd_amount: u128) -> Result<USS50Event, String>;
    pub fn redeem_tgusd(&mut self, user: &str, tgusd_amount: u128) -> Result<USS50Event, String>;
    
    // RWA basket operations
    pub fn deposit_rwa(&mut self, asset_id: &str, valuation: u128) -> Result<USS50Event, String>;
    pub fn withdraw_rwa(&mut self, asset_id: &str) -> Result<USS50Event, String>;
    pub fn rebalance_basket(&mut self) -> Result<USS50Event, String>;
    
    // OTC settlement
    pub fn initiate_otc_trade(&mut self, trade: OTCTrade) -> Result<USS50Event, String>;
    pub fn execute_otc_trade(&mut self, trade_id: &str) -> Result<USS50Event, String>;
    
    // Credit operations
    pub fn borrow(&mut self, borrower: &str, collateral_id: &str, amount: u128) -> Result<USS50Event, String>;
    pub fn repay(&mut self, loan_id: &str, amount: u128) -> Result<USS50Event, String>;
    pub fn liquidate(&mut self, loan_id: &str, liquidator: &str) -> Result<USS50Event, String>;
    
    // Flash loans
    pub fn flash_loan(&mut self, borrower: &str, amount: u128, callback: Vec<u8>) -> Result<USS50Event, String>;
}
```

---

## Economic Flywheel

### Unykorn Credits System

**Concept:** Every operation consumes network credits (like AWS compute cycles)

**Credit Consumption:**

| Operation | Credits | USD Equivalent |
|-----------|---------|----------------|
| TGUSD mint | 100 | $1 |
| TGUSD redemption | 100 | $1 |
| RWA tokenization | 500 | $5 |
| OTC settlement | 1000 | $10 |
| Compliance check (ZK proof) | 50 | $0.50 |
| Identity credential issuance | 50 | $0.50 |
| Vault transaction | 200 | $2 |
| Oracle attestation | 300 | $3 |
| Flash loan | 500 | $5 |

**Credit Acquisition:**
- Purchase credits with TGUSD
- Earn credits by providing liquidity (LP rewards)
- Earn credits by running validator nodes (future PoS)
- Institutional packages (e.g., $10K = 1M credits)

**Demand Generation:**
Every asset mint, every settlement, every compliance check → burns credits → creates natural demand

---

## API Surface

```rust
// Liquidity Hub API
POST /api/v1/liquidity/mint_tgusd
POST /api/v1/liquidity/redeem_tgusd
POST /api/v1/liquidity/deposit_rwa
POST /api/v1/liquidity/initiate_otc
POST /api/v1/liquidity/borrow
POST /api/v1/liquidity/repay
POST /api/v1/liquidity/flash_loan

GET  /api/v1/liquidity/reserve_health
GET  /api/v1/liquidity/pool_stats
GET  /api/v1/liquidity/loan/{loan_id}
GET  /api/v1/liquidity/otc_trade/{trade_id}
```

---

## Success Metrics

| Metric | Target | Timeline |
|--------|--------|----------|
| **Total Value Locked (TVL)** | $100M | 6 months |
| **Daily Settlement Volume** | $10M | 3 months |
| **TGUSD in Circulation** | $50M | 6 months |
| **Credit Facility Utilization** | 70% | 6 months |
| **Flash Loan Volume** | $1M/day | 6 months |

---

## Competitive Positioning

| Platform | Focus | Unykorn Advantage |
|----------|-------|-------------------|
| **Fnality** | Wholesale settlement | Unykorn: RWA-native + ZK privacy |
| **JPM Coin** | Bank-to-bank settlement | Unykorn: Open to all institutions + compliance automation |
| **Aave** | DeFi lending | Unykorn: RWA collateral + institutional KYC |
| **Uniswap** | DEX liquidity | Unykorn: Confidential settlement + multi-party net settlement |

**Unykorn's unique value:** The **only** liquidity hub combining stablecoin settlement, RWA collateral, OTC privacy, and institutional compliance in a **single programmable nucleus**.

---

## Next Steps

1. **Implement USS-50:** Liquidity Hub Standard contract
2. **Deploy Treasury Vault:** USS-11 multi-sig with 3-of-5 threshold
3. **Integrate TGUSD:** Mint/redemption workflow
4. **Build Credit Engine:** Collateralized lending + liquidation
5. **Create Dashboard:** Liquidity Hub monitoring UI

---

**The nucleus now beats. Liquidity flows through the sovereign heart.**
