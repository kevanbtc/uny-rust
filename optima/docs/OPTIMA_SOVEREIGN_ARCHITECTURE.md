# Optima Sovereign Architecture v1.0

**Canonical Specification – December 8, 2025**

---

## Executive Summary

**Optima** is a unified financial platform offering RWAs, stablecoins, custody, yield products, and AI strategies across multiple jurisdictions (Dubai, Turkey, Jordan, etc.).

**Under the hood:** Optima runs on **Unykorn L1**, a sovereign Rust-based blockchain that acts as the invisible settlement & vault engine.

**Mental Model:**
```
USERS / BANKS / PARTNERS
          ⬇
     Optima Frontends
 (Dubai / Turkey / Jordan)
          ⬇
        Optima-L2
  (tokens, RWAs, stablecoins, strategies)
          ⬇
      Unykorn L1 Engine
 (RWA vaults, PoR, settlement, validators, compliance)
```

Only infrastructure teams care about Unykorn. Everyone else lives in **Optima**.

---

## 1. Layered Architecture

### Layer 0 – Unykorn L1 (Invisible Engine)

**Responsibilities:**
- RWA vault registry (gold, real estate, claims, revenue streams)
- Settlement of all Optima-L2 final balances
- Proof-of-Reserves (on-chain + IPFS proofs)
- Identity + permissions (addresses, roles)
- Invariants enforcement (no over-minting, collateral ratios)
- Validator security + consensus

**Treat it as:** "Optima's internal core banking + RWA ledger."

**Key Modules:**
- `vault-registry` – tracks all real-world assets
- `settlement-engine` – finalizes L2 state
- `proof-of-reserves` – cryptographic proof of backing
- `identity-system` – sovereign identity registry
- `compliance-core` – base rules enforcement

### Layer 1 – Optima-L2 (Financial Universe)

This is the **Optima chain** – the only chain your documentation and applications reference.

**Core Modules:**

#### Stablecoin Engine
- `OPTUSD` – primary Optima dollar
- Future: `OPTGOLD`, `OPTEUR`, etc.

#### RWA Tokens
- Vault share tokens (fractional ownership)
- Tranches (senior/junior, sukuk-style structures)
- Example: `OGLD-001` (Optima Gold Vault 1)
- Example: `ORE-001` (Optima Real Estate Pool 1)

#### Strategy Tokens
- AI-managed credit pools
- Yield baskets
- Structured notes
- Example: `OPT-YIELD-001` (diversified credit + T-bills)
- Example: `OPT-AI-CRD-001` (AI-allocated lending pool)

#### Fee Engine
- Protocol fees (basis points on AUM, swaps, performance)
- Fee distribution:
  - Optima treasury
  - Referrers / partners
  - Validators (if L2 has own consensus)

#### Compliance Hooks
- Address whitelists
- Region flags
- Product availability checks per jurisdiction
- Travel Rule integration

#### Bridge Adapter to Unykorn L1
- Periodic checkpointing
- Collateral synchronization
- Mint/burn approvals for stables & RWAs

**Think of Optima-L2 as:** The legal + economic surface where regulators interact.

### Layer 2 – Country Frontends / Legal Shells

For each jurisdiction:

**Optima MENA (Dubai)**
- Main VASP entity
- Full product suite over time
- Primary regulatory relationship

**Optima Turkey**
- Integrated via local CSP/partner
- Subset of products based on licensing

**Optima Jordan**
- Early RWA & stablecoin integration
- Local license requirements

All three are different **faces** of the same Optima-L2 and Unykorn L1 backend.

---

## 2. RWA Vault & Allowance Model

### How Power Flows

#### Step 1 – Real Assets → Unykorn Vault

**Asset Onboarding:**
1. Bring real assets:
   - Gold bars
   - Sukuk / bonds
   - Real estate SPV shares
   - Revenue streams
   - Invoices

2. Document, appraise, and notarize

3. Create vault record on Unykorn L1:
   ```rust
   Vault {
       vault_id: "VAULT_001",
       asset_type: AssetType::Gold,
       nav: 10_000_000_00, // $10M
       proof_cid: "ipfs://Qm...",
       appraisal_cid: "ipfs://Qm...",
       custodian: "Brink's Dubai",
       last_audit: timestamp,
   }
   ```

4. Store documentation on IPFS, save CIDs in vault record

**Result:** Unykorn L1 knows "Vault 001 has $10M of safe collateral."

#### Step 2 – L1 Grants Allowance to Optima-L2

From each vault, L1 authorizes specific minting allowances:

```rust
VaultAllowance {
    vault_id: "VAULT_001",
    allowance_for_OPTUSD: 7_000_000_00,      // $7M stable
    allowance_for_RWASHARE_001: 3_000_000_00, // $3M shares
    utilization_OPTUSD: 0,
    utilization_RWASHARE: 0,
}
```

**Hard Caps Enforced:** Optima-L2 cannot mint beyond these allowances.

#### Step 3 – Optima-L2 Mints Tokens

When users:
- Deposit funds
- Subscribe to products
- Buy into pools

**Minting Process:**
1. User request arrives at Optima-L2
2. Bridge adapter checks allowance from Unykorn L1
3. If available: mint tokens and update utilization
4. If exceeded: reject with `InsufficientAllowance` error

**Safety Guarantee:** Optima-L2 never exceeds allowances. Unykorn never lies about vault NAV.

---

## 3. Token Types in Optima

### Core Stablecoin
**OPTUSD** – Main unit of account
- Fully backed by vault allowances
- 1:1 redeemable for USD equivalents
- Can map to bank USD, USDT/USDC, or RWA cash reserves

### RWA Tokens
**Asset-Backed Tokens:**
- `OGLD-001` – Optima Gold Vault 1
- `ORE-001` – Optima Real Estate Pool 1
- `OSUK-001` – Optima Sukuk Series 1

Each maps directly to a Unykorn L1 vault.

**Properties:**
- Transferable (subject to compliance checks)
- Redeemable for underlying assets or cash equivalent
- Earns vault yield/appreciation

### Strategy / Yield Tokens
**AI-Managed Products:**
- `OPT-YIELD-001` – Diversified credit + T-bills
- `OPT-AI-CRD-001` – AI-allocated lending pool
- `OPT-BALANCED-001` – Multi-asset balanced strategy

**Backing:** Combinations of stablecoins + RWA tokens, managed by AI strategies.

---

## 4. Compliance & Risk Engine

### Architecture

**The "Brain"** is logically in Optima-L2 but reads truth from Unykorn L1.

#### Risk Monitor

**Tracks:**
- Vault collateralization ratios
- Strategy leverage levels
- Concentration risk metrics
- Liquidity depth

**Exposes Metrics:**
```rust
RiskLevel {
    status: Safe | Watch | Danger,
    collateral_ratio: 143.5, // %
    concentration_score: 0.23,
    liquidity_depth_days: 45,
}
```

#### Policy Engine

**Hard Rules:**
- No product can exceed 90% allowance from any single vault
- If NAV drops > 10%, freeze new subscriptions
- Maximum leverage ratios per product type
- Circuit breakers on rapid outflows

**Country Rules:**
```rust
PolicyRule {
    product_id: "OPT-LEVERAGE-001",
    allowed_jurisdictions: vec!["UAE", "BH"],
    blocked_jurisdictions: vec!["JO", "TR"],
    reason: "Leverage products require specific licensing",
}
```

#### Compliance Layer

**Components:**
- KYC status verification
- Sanctions screening (OFAC, UN, local lists)
- Jurisdiction flags
- Travel Rule integration (TRISA/TRUST)
- Transaction monitoring

**Decision Points:**
```rust
ComplianceCheck {
    mint: bool,      // Can mint new tokens?
    transfer: bool,  // Can transfer existing?
    redeem: bool,    // Can redeem for underlying?
    product_access: bool, // Can access this product?
}
```

All decisions logged as machine-readable events for audit.

---

## 5. Jurisdiction-Specific Validator Networks

### Architecture Pattern

Each jurisdiction runs its own validator set that:
1. Validates local transactions
2. Maintains local compliance state
3. Checkpoints to Unykorn L1 for settlement

```
┌─────────────────────┐
│  Dubai Validators   │ ──┐
│  (3 nodes)          │   │
└─────────────────────┘   │
                          ├──► Unykorn L1 Settlement
┌─────────────────────┐   │
│  Turkey Validators  │ ──┤
│  (3 nodes)          │   │
└─────────────────────┘   │
                          │
┌─────────────────────┐   │
│  Jordan Validators  │ ──┘
│  (2 nodes)          │
└─────────────────────┘
```

### Validator Responsibilities

**Local Validation:**
- Process transactions for their jurisdiction
- Enforce local compliance rules
- Maintain local state

**Cross-Border Settlement:**
- Periodic checkpoints to Unykorn L1
- Atomic swaps between jurisdictions
- Global state consistency

**Compliance:**
- Local KYC/AML checks
- Jurisdiction-specific rules
- Travel Rule compliance

---

## 6. Code Repository Structure

```
optima/
├── docs/
│   ├── OPTIMA_SOVEREIGN_ARCHITECTURE.md  (this file)
│   ├── UNYKORN_ENGINE_OVERVIEW.md
│   ├── RWA_VAULT_MODEL.md
│   ├── OPTUSD_SPEC.md
│   ├── PRODUCT_CATALOG.md
│   └── JURISDICTION_GUIDES/
│       ├── DUBAI.md
│       ├── TURKEY.md
│       └── JORDAN.md
│
├── chain/
│   ├── optima-l2-node/           # Rust: consensus + networking
│   ├── optima-l2-runtime/        # Rust: core modules
│   │   ├── stablecoin/
│   │   ├── rwa-tokens/
│   │   ├── strategy-tokens/
│   │   ├── fee-engine/
│   │   └── compliance/
│   └── l1-bridge-adapter/        # Connect to Unykorn L1
│
├── services/
│   ├── indexer/                  # Index chain data for APIs
│   ├── risk-engine/              # Risk/policy evaluation
│   ├── compliance-gateway/       # KYC/AML + Travel Rule
│   ├── ai-strategy-runner/       # Execute AI strategies
│   └── vault-oracle/             # NAV updates from custodians
│
├── apps/
│   ├── portal-dubai/             # MENA client portal
│   ├── portal-turkey/            # Turkey partner/retail app
│   ├── portal-jordan/            # Jordan-facing app
│   └── ops-console/              # Internal ops/compliance
│
└── infra/
    ├── docker/
    │   ├── docker-compose.yml
    │   └── Dockerfiles/
    ├── k8s/                      # Kubernetes manifests
    ├── terraform/                # Infrastructure as Code
    └── monitoring/               # Prometheus/Grafana configs
```

---

## 7. Immediate Build Path

### Phase 1 – Core Foundation (Weeks 1-2)

**Lock the Specification:**
- ✅ Create canonical architecture doc
- Define first three assets: OPTUSD, OGLD-001, OPT-YIELD-001
- Document vault allowance model

**Implement Minimal Optima-L2:**
```rust
// Core modules needed:
- accounts_balances    // Basic account system
- optusd_stablecoin   // OPTUSD mint/burn
- rwa_vault_shares    // Simple RWA token
- l1_bridge_mock      // Mocked Unykorn L1 adapter
```

**Test Harness:**
- Input vault allowances from mock L1
- Mint OPTUSD tokens
- Transfer between accounts
- Redeem against allowance

### Phase 2 – Web Portal (Weeks 3-4)

**Minimal "Optima MENA Portal – Dev":**
- Dashboard showing OPTUSD and OGLD balances
- Mock 1-2 demo positions
- Simple mint/transfer UI
- Hardcoded compliance (everyone approved for dev)

**Proof Point:** End-to-end flow from mock vault → allowance → Optima-L2 → portal

### Phase 3 – Real Validators (Weeks 5-6)

**Deploy Jurisdiction Validators:**
- 3 Dubai validators (primary)
- 3 Turkey validators
- 2 Jordan validators

**Configure:**
- Libp2p networking between all nodes
- Checkpoint bridge to Unykorn L1
- Basic consensus (PBFT or similar)

### Phase 4 – First Real Vault (Weeks 7-8)

**Onboard Real Asset:**
- Physical gold allocation or
- Sukuk/bond holdings or
- Real estate SPV shares

**Process:**
1. Appraisal + documentation
2. Upload to IPFS
3. Create Unykorn L1 vault record
4. Set Optima-L2 allowance
5. Mint first real OPTUSD or OGLD tokens

**Result:** Provable, auditable RWA backing.

---

## 8. Key Design Principles

### 1. Separation of Concerns
- Unykorn L1 = Truth & settlement
- Optima-L2 = Economics & compliance
- Frontends = User experience & local law

### 2. Hard Caps & Invariants
- Never mint beyond vault allowances
- Enforce collateral ratios at protocol level
- Circuit breakers on all critical operations

### 3. Compliance by Design
- Every operation checks jurisdiction rules
- Machine-readable audit logs
- Modular compliance plugins per country

### 4. Proof of Reserves
- All vaults have IPFS documentation
- Regular third-party audits
- On-chain cryptographic proofs
- Public transparency dashboard

### 5. Scalability Through Jurisdictions
- Each country = independent validator set
- Local latency, global settlement
- Optima scales horizontally by adding jurisdictions

---

## 9. Integration Points

### For Banks / Partners
```
Bank API Integration
     ⬇
Optima Gateway Service
     ⬇
Optima-L2 (mint/redeem)
     ⬇
Unykorn L1 (settlement)
```

**What Banks See:**
- REST/GraphQL API
- Mint/redeem OPTUSD
- Transfer on behalf of clients
- Compliance checks pre-done

### For End Users
```
Web/Mobile App
     ⬇
Portal Service
     ⬇
Optima-L2 RPC
     ⬇
User wallet on Optima chain
```

**What Users See:**
- Simple dashboard
- Products available in their jurisdiction
- One-click subscribe/redeem
- Real-time balances & yields

### For Regulators
```
Compliance Dashboard
     ⬇
Read-only audit API
     ⬇
Optima-L2 indexed data
     ⬇
Jurisdiction-filtered view
```

**What Regulators See:**
- All transactions in their jurisdiction
- KYC/AML status of participants
- Proof of reserves for all products
- Risk metrics & alerts

---

## 10. Success Metrics

### Technical KPIs
- Block time: < 3 seconds
- TPS capacity: > 1,000
- Validator uptime: > 99.9%
- Settlement latency to L1: < 5 minutes

### Business KPIs
- Total Value Locked (TVL)
- OPTUSD in circulation
- Number of RWA vaults
- Active users per jurisdiction

### Compliance KPIs
- KYC approval time: < 24 hours
- Zero sanctions violations
- 100% transaction monitoring
- Audit findings: zero critical

---

## Conclusion

This architecture provides:

✅ **Clear separation** between engine (Unykorn) and interface (Optima)
✅ **Hard guarantees** via vault allowances and collateral ratios
✅ **Jurisdiction scalability** through independent validator sets
✅ **Regulatory compliance** built into every layer
✅ **Proof of reserves** for all assets
✅ **AI-powered strategies** within safe guardrails

**Next Step:** Build Phase 1 – minimal Optima-L2 with OPTUSD and prove the core loop works.

Then everything else becomes "scale up what already works."

---

**Document Version:** 1.0  
**Last Updated:** December 8, 2025  
**Status:** Canonical ✅
