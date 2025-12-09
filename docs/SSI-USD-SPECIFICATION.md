# USS-ST1: Sovereign Settlement Instrument (SSI-USD)
## Technical Specification v1.0

---

## Executive Summary

**SSI-USD** is an institutional-grade, USD-denominated settlement instrument built on the Unykorn Sovereign Asset Settlement Infrastructure. It combines on-chain transparency with off-chain asset attestation through a hybrid reserve model, enabling compliant, auditable, and privacy-preserving digital settlement for institutional counterparties.

**Key Differentiators:**
- Hybrid reserve model (on-chain + off-chain RWA)
- Multi-oracle consensus verification
- Zero-knowledge privacy for reserve composition
- SRA (Sovereign Registry Authority) integration
- USS standards compliance (USS-1, USS-2, USS-11, USS-20, USS-21, USS-30)
- FATF/Basel III/MiCA regulatory alignment

---

## 1. Architecture Overview

### 1.1 Reserve Mechanism

SSI-USD implements a **hybrid collateralization model**:

#### On-Chain Reserves (USS-11 Vaults)
- **Real-time verification**: Collateral locked in multi-signature USS-11 vaults
- **Transparent balances**: All on-chain assets publicly verifiable
- **Instant settlement**: No external custody delay
- **ZK-provable**: Reserve composition provable without revealing specifics

#### Off-Chain Reserves (RWA Attestation)
- **Bank deposits**: Monthly IPFS-anchored attestations from regulated institutions
- **US Treasury Bills**: Custody receipts with CUSIP identifiers
- **Physical gold**: Vault receipts from Brink's/Loomis (London Good Delivery)
- **Commercial paper** (future): Investment-grade short-term debt

#### Multi-Oracle Consensus
Minimum 2 oracles required for reserve verification:
1. **Chainlink Price Feeds**: On-chain asset valuations
2. **Internal Validator Consensus**: Off-chain attestation verification
3. **SRA-Registered Notaries**: Legal document authentication

### 1.2 Collateralization Requirements

| Metric | Value |
|--------|-------|
| **Minimum Collateralization Ratio** | 110% |
| **Target Collateralization** | 115-120% |
| **Emergency Threshold** | 105% (pause minting) |
| **Reserve Rebalancing Frequency** | Monthly |
| **Oracle Attestation Frequency** | Weekly |

---

## 2. Minting & Burning Workflow

### 2.1 Mint Authorization Process

```
1. Entity Registration
   └─> Mint authority registers with SRA
   └─> Compliance verification (KYC/AML)
   └─> USS-11 vault authorization

2. Reserve Proof Submission
   └─> On-chain vault balance verification
   └─> Off-chain attestation anchoring (IPFS)
   └─> Multi-oracle consensus verification
   └─> ZK solvency proof generation

3. Mint Execution
   └─> Collateralization ratio verification (>110%)
   └─> Multi-signature approval (2-of-3)
   └─> Validator consensus checkpoint
   └─> SSI-USD issuance to recipient

4. Event Logging
   └─> Mint event recorded on-chain
   └─> IPFS metadata anchored
   └─> Explorer update
   └─> Compliance log
```

### 2.2 Burn (Redemption) Process

```
1. Redemption Request
   └─> Holder submits burn request
   └─> Balance verification
   └─> Compliance check (sanctions screening)

2. Reserve Release Proof
   └─> Off-chain asset liquidation attestation
   └─> IPFS redemption proof anchoring
   └─> Oracle verification of fiat transfer

3. Burn Execution
   └─> SSI-USD tokens destroyed
   └─> On-chain supply reduction
   └─> Event logging
   └─> Settlement finalization
```

---

## 3. Reserve Breakdown Example

### Sample $10M SSI-USD Issuance

| Reserve Type | Amount | Percentage | Verification Method |
|--------------|--------|------------|---------------------|
| **JPM Bank Deposit** | $4.5M | 40.9% | Monthly attestation (IPFS) |
| **US T-Bills (3-month)** | $3.5M | 31.8% | Custody receipt + CUSIP |
| **On-Chain USDC (USS-11 Vault)** | $2.0M | 18.2% | Real-time balance check |
| **Physical Gold (LBMA)** | $1.0M | 9.1% | Vault receipt (Brink's London) |
| **Total Reserves** | **$11.0M** | **110%** | Multi-oracle consensus |

**Collateralization Ratio**: 110% (meets minimum requirement)

---

## 4. Zero-Knowledge Privacy

### 4.1 What Is Hidden

- Exact reserve composition percentages
- Specific bank account identifiers
- Custodian details
- Gold vault locations
- Treasury bill CUSIP numbers

### 4.2 What Is Public

- Total reserve value (USD)
- Collateralization ratio
- Total circulating supply
- Number of participating oracles
- Compliance status (pass/fail)

### 4.3 ZK Circuit

```rust
// Groth16 BLS12-381 Solvency Circuit
pub fn solvency_proof(
    private_inputs: ReserveBreakdown,
    public_inputs: (TotalReserves, CirculatingSupply)
) -> ZKProof {
    // Prove: total_reserves >= circulating_supply * 1.10
    // Without revealing reserve composition
}
```

---

## 5. SRA/NRE Integration

### 5.1 Registry Entry

**SSI-USD** is registered in the Sovereign Registry Authority (USS-20) as:

```
SRA ID: sra://financial/settlement/ssi-usd
Entity Type: Settlement Instrument
Jurisdiction: Multi-jurisdictional
Regulatory Framework: FATF, Basel III, MiCA
Issuer: sra://institutions/unykorn-treasury
```

### 5.2 Namespace Routing (NRE)

**Namespace**: `ssi-usd.financial.unykorn`

**Routing Records**:
- **Mint Contract**: `0x...MintAuthority`
- **Reserve Oracle**: `0x...ReserveOracle`
- **Compliance Engine**: `0x...ComplianceEngine`
- **Explorer API**: `https://explorer.unykorn.network/ssi-usd`

---

## 6. USS Standards Compliance

| USS Standard | Integration | Purpose |
|--------------|-------------|---------|
| **USS-1** | Fungible asset transfers | SSI-USD transfer logic |
| **USS-2** | Identity verification | KYC/AML for mint recipients |
| **USS-11** | Multi-sig vaults | On-chain reserve custody |
| **USS-20** | SRA registration | SSI-USD registry entry |
| **USS-21** | NRE routing | Namespace resolution |
| **USS-30** | Compliance engine | Sanctions screening |

---

## 7. Security Model

### 7.1 Multi-Signature Requirements

- **Mint Authorization**: 2-of-3 signatures required
- **Reserve Rebalancing**: 3-of-5 signatures required
- **Emergency Pause**: 1-of-2 guardian signatures

### 7.2 Oracle Security

- **Minimum Oracles**: 2 (prevents single point of failure)
- **Consensus Threshold**: Simple majority
- **Outlier Detection**: Values >5% variance flagged
- **Oracle Rotation**: Quarterly oracle diversity review

### 7.3 Audit Trail

All events permanently logged:
- IPFS-anchored metadata
- On-chain event emissions
- Off-chain attestation documents
- Compliance check results

---

## 8. Regulatory Compliance

### 8.1 FATF Compliance

- **Travel Rule**: All transfers >$1K include originator/beneficiary info
- **KYC/AML**: Mandatory for all mint recipients
- **Sanctions Screening**: OFAC/EU/UN lists checked on mint
- **Record Keeping**: 7-year retention (IPFS + encrypted backup)

### 8.2 Basel III Alignment

- **Liquidity Coverage Ratio**: 110% minimum collateralization
- **High-Quality Liquid Assets**: US T-Bills + bank deposits
- **Stress Testing**: Monthly reserve stress scenarios

### 8.3 MiCA Framework (EU)

- **Reserve Transparency**: Monthly attestation reports
- **Redemption Rights**: 1:1 USD redemption guaranteed
- **Governance**: Multi-signature mint authority
- **Audit Requirements**: Annual third-party audit

---

## 9. Comparison: SSI-USD vs. Alternatives

| Feature | SSI-USD | USDC | USDT | JPYC (Fnality) |
|---------|---------|------|------|----------------|
| **Collateralization** | 110% hybrid | 100% cash | Opaque | 100% central bank |
| **Transparency** | ZK-provable | Monthly attestation | Quarterly | Private consortium |
| **Regulatory** | FATF/Basel/MiCA | Circle compliance | Limited | Central bank backed |
| **On-Chain Reserves** | Partial (USS-11) | No | No | No |
| **Off-Chain Attestation** | IPFS-anchored | Auditor reports | Auditor reports | N/A |
| **Multi-Oracle** | Yes (3+) | No | No | No |
| **Institutional Grade** | ✅ | ✅ | ❌ | ✅ |
| **Programmable** | ✅ USS standards | ❌ | ❌ | ⚠️ Limited |

---

## 10. Use Cases

### 10.1 Institutional Settlement
- Cross-border payments without SWIFT delays
- 24/7 settlement (no banking hours)
- Instant finality via validator consensus

### 10.2 Treasury Management
- On-chain/off-chain yield optimization
- Real-time balance monitoring
- Compliance-native transfers

### 10.3 DeFi Integration (Future)
- Lending/borrowing collateral
- Liquidity provision
- Algorithmic trading

### 10.4 RWA Tokenization
- Real estate transaction settlement
- Equipment financing payments
- Carbon credit trading

---

## 11. Roadmap

### Phase 1 (Q1 2026): Genesis Launch
- Mainnet deployment
- Initial mint authority onboarding
- $10M reserve target

### Phase 2 (Q2 2026): Institutional Adoption
- 5+ institutional mint authorities
- $100M circulating supply
- First third-party audit

### Phase 3 (Q3-Q4 2026): Ecosystem Expansion
- DeFi protocol integrations
- Cross-chain bridges (Ethereum, Polygon)
- $1B+ circulating supply

### Phase 4 (2027+): Global Settlement Layer
- Central bank digital currency (CBDC) interoperability
- ISO 20022 messaging integration
- Multi-currency SSI instruments (EUR, GBP, JPY)

---

## 12. Technical Implementation

### 12.1 Smart Contract

**File**: `contracts/uss/USS_ST1.rs`

**Core Functions**:
- `mint()` - Issue new SSI-USD with reserve proof
- `burn()` - Redeem SSI-USD for underlying assets
- `transfer()` - Transfer between accounts
- `attest_reserves()` - Submit multi-oracle reserve proof
- `get_collateralization_ratio()` - Query current backing

### 12.2 IPFS Structure

```
/ipfs/<root_cid>/
├── ssi_metadata.json          (mint event details)
├── ssi_attestation.json       (reserve proof)
├── ssi_registry_record.json   (SRA registration)
└── ssi_event_log.json         (historical events)
```

### 12.3 API Endpoints

```
GET  /api/v1/ssi-usd/supply              → Total circulating supply
GET  /api/v1/ssi-usd/reserves            → Current reserve breakdown
GET  /api/v1/ssi-usd/collateralization   → Current ratio
GET  /api/v1/ssi-usd/events              → Mint/burn history
POST /api/v1/ssi-usd/mint                → Mint request (auth required)
POST /api/v1/ssi-usd/burn                → Burn request (auth required)
```

---

## 13. Audit & Attestation

### 13.1 Monthly Reserve Attestation

**Provider**: Big Four accounting firm (TBD)

**Deliverables**:
- Reserve composition report
- Collateralization verification
- IPFS-anchored attestation
- Public summary (ZK-private details)

### 13.2 Annual Security Audit

**Provider**: Trail of Bits / Kudelski Security

**Scope**:
- Smart contract security review
- Multi-signature implementation
- Oracle consensus mechanism
- IPFS integrity verification

---

## 14. Governance

### 14.1 Mint Authority Governance

**Council**: 5 institutional members
- **Unykorn Treasury** (permanent seat)
- **Regulated Financial Institution** (2 seats, rotating)
- **Compliance Officer** (1 seat)
- **Technical Security Lead** (1 seat)

**Voting**: Simple majority for operational decisions, 4-of-5 for protocol upgrades

### 14.2 Emergency Powers

**Guardian Multi-Sig** (2-of-3):
- Pause minting (if collateralization <105%)
- Freeze suspicious addresses (OFAC sanctions)
- Trigger emergency reserve audit

---

## 15. Contact & Resources

**Documentation**: https://docs.unykorn.network/ssi-usd  
**Explorer**: https://explorer.unykorn.network/ssi-usd  
**GitHub**: https://github.com/kevanbtc/uny-rust/tree/master/contracts/uss/USS_ST1.rs  
**IPFS Gateway**: https://ipfs.unykorn.network/ssi/  

**Institutional Inquiries**: institutions@unykorn.network  
**Compliance Questions**: compliance@unykorn.network  
**Technical Support**: tech@unykorn.network  

---

**Document Version**: 1.0.0  
**Last Updated**: December 9, 2025  
**Authors**: Unykorn Labs Technical Team  
**Status**: Genesis Specification  
