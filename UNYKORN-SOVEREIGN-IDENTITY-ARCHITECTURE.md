# 🟣 UNYKORN SOVEREIGN IDENTITY ARCHITECTURE

## **ERC-721 and ERC-6551 Have Been ELIMINATED**

Unykorn is **NOT** an Ethereum DApp.  
Unykorn is a **sovereign Layer-1 blockchain** with native identity objects.

This document explains the complete replacement architecture.

---

## ✅ **WHAT WAS REMOVED**

### ❌ **ERC-721 (NFT Standard)**
- Token IDs (uint256)
- Token contracts
- transferFrom/approve/ownerOf functions
- OpenZea-style marketplace assumptions

### ❌ **ERC-6551 (Token-Bound Accounts)**
- Ethereum-style hex addresses (0x...)
- Token-bound account registry
- Proxy wallet deployment
- EVM-specific account abstraction

### ❌ **ENS (Ethereum Name Service)**
- ENS Registry contracts
- ENS Resolver contracts
- BaseRegistrarImplementation
- NameWrapper ERC-1155 hacks

---

## ✅ **WHAT REPLACED THEM**

### 🟦 **UNYK-ID (Sovereign Identity Object)**

Replaces: ERC-721 NFTs

**Database Table:** `unyk_identities`

**Key Fields:**
- `id` (UUID) — **NOT** a token ID, a sovereign identity
- `public_key` — Ed25519 or secp256k1 public key
- `owner_address` — Owner's wallet address
- `identity_type` — `subdomain`, `agent`, `vault`, `entity`, `device`
- `subdomain_name`, `tld`, `full_domain` — Namespace binding (for subdomain identities)
- `vault_id` (UUID) — Linked UNYK-VAULT
- `compliance_profile` (JSONB) — KYC, sanctions, jurisdiction, asset class
- `frozen`, `blacklisted` — Compliance state
- `metadata` (JSONB) — Extensible properties

**Example UNYK-ID:**
```json
{
  "id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "public_key": "0x04a1b2c3d4e5f6...",
  "owner_address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "identity_type": "subdomain",
  "subdomain_name": "myvault",
  "tld": "gold",
  "full_domain": "myvault.gold",
  "vault_id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "compliance_profile": {
    "kyc_verified": false,
    "sanctions_risk": 0,
    "jurisdiction": "global",
    "asset_class": "gold",
    "rules": []
  },
  "frozen": false,
  "blacklisted": false,
  "metadata": {"minted_via": "web_portal"},
  "created_at": "2025-12-09T05:23:00Z"
}
```

**NOT an NFT. A sovereign identity object.**

---

### 🟦 **UNYK-VAULT (Sovereign Vault Object)**

Replaces: ERC-6551 Token-Bound Accounts, Gnosis Safe, MPC wallets

**Database Table:** `unyk_vaults`

**Key Fields:**
- `id` (UUID) — **NOT** an Ethereum address, a sovereign vault
- `owner_identity_id` (UUID) — Links to UNYK-ID
- `vault_type` — `identity`, `custody`, `multisig`, `agent`, `treasury`
- `balances` (JSONB) — Native asset balances (UNYK, U-USD, U-GOLD, etc.)
- `rules` (JSONB) — Programmable spending limits, withdrawal delays, multisig thresholds
- `compliance_state` (JSONB) — Frozen, sanctions-blocked, transfer restrictions
- `permissions` (JSONB) — Agent access, staking, minting, governance rights

**Example UNYK-VAULT:**
```json
{
  "id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "owner_identity_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "vault_type": "identity",
  "balances": {
    "UNYK": 5000000000000000000000,
    "U-USD": 10000000000000000000000,
    "U-GOLD": 500000000000000000000,
    "U-CARBON": 0,
    "U-ENERGY": 0
  },
  "rules": {
    "spending_limit": null,
    "withdrawal_delay": 0,
    "multisig_threshold": 1,
    "authorized_agents": []
  },
  "compliance_state": {
    "frozen": false,
    "sanctions_blocked": false,
    "transfer_restrictions": []
  },
  "permissions": {
    "agent_access": false,
    "staking_enabled": true,
    "minting_enabled": false,
    "governance_rights": true
  },
  "created_at": "2025-12-09T05:23:00Z"
}
```

**NOT an EVM wallet. A programmable sovereign vault.**

---

### 🟦 **UNYK-SUB (Subdomain Registry)**

Replaces: ENS Registry, ENS Registrar

**Database Table:** `unyk_subdomains`

**Key Fields:**
- `id` (UUID) — Subdomain record ID
- `subdomain_name` — e.g., "myvault"
- `tld` — e.g., "gold"
- `full_domain` — e.g., "myvault.gold"
- `identity_id` (UUID) — Linked UNYK-ID
- `vault_id` (UUID) — Linked UNYK-VAULT
- `owner_identity_id` (UUID) — Owner's UNYK-ID
- `payment_reference` — Transaction hash from payment
- `mint_tx_reference` — Minting transaction hash
- `price_paid_unyk` — Price in UNYK tokens (bigint, 18 decimals)
- `compliance_verified`, `kyc_verified`, `sanctions_risk`
- `expires_at`, `auto_renew` — Renewal logic

**Example UNYK-SUB:**
```json
{
  "id": "c3d4e5f6-a7b8-9012-cdef-123456789012",
  "subdomain_name": "myvault",
  "tld": "gold",
  "full_domain": "myvault.gold",
  "identity_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "vault_id": "b2c3d4e5-f6a7-8901-bcde-f12345678901",
  "owner_identity_id": "a1b2c3d4-e5f6-7890-abcd-ef1234567890",
  "payment_reference": "0xabc123...",
  "mint_tx_reference": "0xdef456...",
  "price_paid_unyk": 1000000000000000000000,
  "compliance_verified": true,
  "kyc_verified": false,
  "sanctions_risk": 0,
  "minted_at": "2025-12-09T05:23:00Z",
  "active": true
}
```

**NOT an ENS domain. A sovereign namespace identity.**

---

### 🟦 **UNYK-SIG (Signature Registry)**

Replaces: EIP-712 typed signatures (but better)

**Database Table:** `unyk_signatures`

**Key Fields:**
- `id` (UUID) — Signature record ID
- `signature_type` — `ed25519`, `secp256k1`, `bls`
- `signature_data` (BYTEA) — Raw signature bytes
- `public_key` — Signer's public key
- `payload_hash` — Hash of signed data
- `payload_data` (JSONB) — Original data (optional)
- `compliance_envelope` (JSONB) — Travel Rule data, jurisdiction, timestamp
- `verified` — Signature verification status

**Example UNYK-SIG:**
```json
{
  "id": "d4e5f6a7-b8c9-0123-def0-123456789abc",
  "signature_type": "ed25519",
  "signature_data": "0x1a2b3c4d...",
  "public_key": "0x04a1b2c3...",
  "payload_hash": "0x5e6f7a8b...",
  "payload_data": {"transaction": "transfer", "amount": 1000},
  "compliance_envelope": {
    "travel_rule_data": {"sender": "myvault.gold", "receiver": "alpha.agent"},
    "jurisdiction": "global",
    "timestamp": "2025-12-09T05:23:00Z"
  },
  "verified": true,
  "created_at": "2025-12-09T05:23:00Z"
}
```

**NOT an EIP-712 signature. A sovereign compliance-aware signature.**

---

### 🟦 **UNYK-KYC (KYC Records)**

**Database Table:** `unyk_kyc_records`

**Key Fields:**
- `id` (UUID)
- `identity_id` (UUID) — Linked UNYK-ID
- `kyc_level` — `none`, `basic`, `verified`, `institutional`
- `verification_data` (JSONB) — Encrypted KYC data
- `status` — `pending`, `approved`, `rejected`, `expired`
- `verified_by` — KYC provider name
- `verified_at`, `expires_at`

---

### 🟦 **UNYK-SANCTIONS (Sanctions Checks)**

**Database Table:** `unyk_sanctions_checks`

**Key Fields:**
- `id` (UUID)
- `identity_id` (UUID) — Linked UNYK-ID
- `risk_score` (0-100) — Sanctions risk score
- `matches` (JSONB) — Matched sanctions list entries
- `status` — `clear`, `flagged`, `blocked`
- `checked_at` — Timestamp of check

---

## ✅ **DATABASE VIEW: Complete Subdomain Query**

Unykorn provides a **view** that joins all related objects:

**View:** `v_subdomain_complete`

```sql
SELECT 
    s.id AS subdomain_id,
    s.full_domain,
    
    -- Identity
    i.id AS identity_id,
    i.public_key,
    i.owner_address,
    i.compliance_profile,
    i.frozen AS identity_frozen,
    i.blacklisted,
    
    -- Vault
    v.id AS vault_id,
    v.vault_type,
    v.balances AS vault_balances,
    v.rules AS vault_rules,
    v.compliance_state AS vault_compliance,
    
    -- KYC
    k.kyc_level,
    k.status AS kyc_status,
    k.verified_at AS kyc_verified_at,
    
    -- Sanctions
    sc.risk_score AS sanctions_risk_score,
    sc.status AS sanctions_status
    
FROM unyk_subdomains s
JOIN unyk_identities i ON s.identity_id = i.id
JOIN unyk_vaults v ON s.vault_id = v.id
LEFT JOIN unyk_kyc_records k ON i.id = k.identity_id AND k.status = 'approved'
LEFT JOIN unyk_sanctions_checks sc ON i.id = sc.identity_id;
```

**One query returns EVERYTHING about a subdomain identity.**

---

## ✅ **ARCHITECTURE COMPARISON**

| Feature | Ethereum | Unykorn |
|---------|----------|---------|
| Identity | ERC-721 token ID (uint256) | UNYK-ID (UUID) |
| Wallet | ERC-6551 TBA (0x... address) | UNYK-VAULT (UUID) |
| Domains | ENS contracts | UNYK-SUB native registry |
| Balances | ERC-20 token contracts | Native vault balances (JSONB) |
| Compliance | Off-chain, bolt-on | Native, enforced at protocol level |
| KYC | Third-party integrations | UNYK-KYC table, on-chain credentialing |
| Sanctions | Off-chain screening | UNYK-SANCTIONS table, real-time checks |
| Governance | DAO contracts | UNYK-GOV native module |
| Signatures | EIP-712 | UNYK-SIG with compliance envelopes |

---

## ✅ **LEGAL & REGULATORY NARRATIVE**

### **Ethereum Model:**
- "We're selling NFTs" → toy collectibles
- "We're using ERC-6551" → experimental hack
- "We're compatible with MetaMask" → consumer DApp

### **Unykorn Model:**
- "We're issuing sovereign identities" → DIF/W3C DID-aligned
- "We're providing programmable vaults" → institutional custody architecture
- "We're enforcing compliance at protocol level" → BIS Agorá / Project Guardian-compatible

**This is the difference between:**
- OpenSea listing vs. Bloomberg Terminal integration
- NFT marketplace vs. Capital Markets infrastructure
- Consumer toy vs. Institutional-grade sovereign identity layer

---

## ✅ **WHAT THIS MEANS FOR DAVID OTTO LEGAL MEETING**

### **OLD PITCH (Ethereum-style):**
"We're selling domain NFTs with smart contract wallets."

### **NEW PITCH (Sovereign-style):**
"We've built a Layer-1 sovereign identity system where every subdomain is a compliance-native digital identity with a programmable vault. This is aligned with W3C DID standards, BIS mBridge identity primitives, and MiCA-compliant asset-backed tokenization frameworks."

**Investors hear:**
- DIF (Decentralized Identity Foundation) alignment
- BIS innovation hub compatibility
- MiCA compliance readiness
- Institutional custody architecture
- Real capital markets infrastructure

**NOT:**
- NFT marketplace
- Ethereum DApp
- Consumer collectibles

---

## ✅ **NEXT STEPS**

### **1. Update Backend API**
- Replace `subdomain_handlers.rs` with `unykorn_identity_handlers.rs`
- Update routes to return UUIDs instead of hex addresses
- Add endpoints for UNYK-VAULT balance queries

### **2. Update Frontend UI**
- Display `identity_id` and `vault_id` as UUIDs
- Show vault balances from JSONB field
- Remove all "NFT" language, use "Sovereign Identity"

### **3. Generate Smart Contracts (Rust Modules)**
- UNYK-ID module (identity lifecycle)
- UNYK-VAULT module (vault operations)
- UNYK-SUB module (subdomain minting)
- UNYK-PAY module (payment settlement)

### **4. Create Legal Whitepaper**
- "Unykorn Sovereign Identity Architecture"
- Technical specification document
- Regulatory compliance mapping
- Capital markets integration guide

---

## ✅ **FILE LOCATIONS**

- **Migration:** `migrations/003_unykorn_native_identity_system.sql`
- **Backend Handlers:** `node/src/unykorn_identity_handlers.rs`
- **Documentation:** This file

---

## 🟣 **SUMMARY**

Unykorn has **ELIMINATED** all Ethereum ERC standards.

Unykorn now uses **native sovereign identity objects**:
- **UNYK-ID** (not ERC-721)
- **UNYK-VAULT** (not ERC-6551)
- **UNYK-SUB** (not ENS)
- **UNYK-SIG** (not EIP-712)
- **UNYK-KYC** (not off-chain)
- **UNYK-SANCTIONS** (not off-chain)

This is a **Layer-1 sovereign blockchain**, not an Ethereum DApp.

This is **institutional infrastructure**, not consumer NFTs.

This is **capital markets ready**, not collectibles marketplace.

---

**🚀 Unykorn = Sovereign Identity Infrastructure**

**Not Ethereum. Not NFTs. Not Toy Collectibles.**

**Real Sovereign Layer-1 Identity System.**
