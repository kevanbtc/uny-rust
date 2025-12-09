# 📜 Unykorn Standards Suite (USS)
## External Interoperability Standards for Institutional Adoption

**Version:** 1.0.0  
**Status:** Draft Specification  
**Purpose:** IEEE/RFC-style standards for external integration

---

## Overview

Institutions trust **standards**, not ecosystems. The Unykorn Standards Suite (USS) provides formal specifications enabling:
- Third-party implementations
- Cross-chain bridges
- Auditor validation
- Regulatory compliance
- Long-term stability guarantees

---

## Standards Registry

| Standard | Name | Purpose | Status |
|----------|------|---------|--------|
| **URWA-1** | Real-World Asset Token Standard | RWA tokenization format | ✅ Draft |
| **USM-1** | Settlement Message Standard | ISO-20022 compatible settlement | ✅ Draft |
| **UIC-1** | Identity Certificate Standard | W3C DID + verifiable credentials | ✅ Draft |
| **UVT-1** | Vault Standard | Multi-sig custody specification | ✅ Draft |
| **UZK-1** | Zero-Knowledge Compliance Standard | ZK proof format for compliance | ✅ Draft |
| **ULC-1** | Liquidity Contract Standard | Liquidity pool interface | ✅ Draft |
| **UOC-1** | Oracle Communication Standard | Oracle attestation format | ✅ Draft |
| **UAG-1** | AI Governance Standard | AI policy proposal format | ✅ Draft |

---

## URWA-1: Real-World Asset Token Standard

### Abstract
URWA-1 defines a standard interface for tokenized real-world assets (real estate, bonds, commodities, equity) with oracle-provided valuations, compliance hooks, and fractional ownership support.

### Motivation
RWA tokenization lacks standardization across blockchains. URWA-1 provides a universal format enabling:
- Cross-platform RWA recognition
- Auditor validation
- Regulatory reporting
- Fractional ownership
- Oracle integration

### Specification

#### Data Structures

```rust
pub struct URWAToken {
    // ERC-20 compatible fields
    pub name: String,                   // E.g., "Tokenized Manhattan Office Building"
    pub symbol: String,                 // E.g., "TMOB"
    pub decimals: u8,                   // 18 (fractional ownership)
    pub total_supply: u128,             // Total shares
    
    // RWA-specific fields
    pub asset_type: AssetType,          // RealEstate, Bond, Commodity, Equity
    pub underlying_value_usd: u128,     // Oracle-provided valuation
    pub oracle_provider: String,        // DID of oracle (USS-31)
    pub last_valuation_timestamp: u64,
    pub ipfs_metadata: String,          // IPFS hash (deed, appraisal, photos)
    pub jurisdiction: String,           // E.g., "US-NY"
    pub issuer_did: String,             // W3C DID (USS-2)
    pub compliance_engine: String,      // USS-30 contract address
    pub transferable: bool,             // Can be transferred or locked
}

pub enum AssetType {
    RealEstate,
    Bond,
    Commodity,
    Equity,
    Other(String),
}
```

#### Methods

```rust
// ERC-20 standard
fn transfer(from: &str, to: &str, amount: u128) -> Result<Event, Error>;
fn approve(owner: &str, spender: &str, amount: u128) -> Result<Event, Error>;
fn transfer_from(owner: &str, spender: &str, to: &str, amount: u128) -> Result<Event, Error>;
fn balance_of(owner: &str) -> u128;
fn total_supply() -> u128;

// URWA-1 extensions
fn update_valuation(new_value: u128, oracle_signature: Vec<u8>) -> Result<Event, Error>;
fn fractional_transfer(from: &str, to: &str, fraction: f64) -> Result<Event, Error>;
fn get_metadata() -> URWAMetadata;
fn check_transfer_compliance(from: &str, to: &str) -> Result<bool, Error>;
```

#### Events

```rust
event Transfer(address indexed from, address indexed to, uint256 value);
event Approval(address indexed owner, address indexed spender, uint256 value);
event ValuationUpdated(uint256 newValue, address indexed oracle, uint256 timestamp);
event ComplianceCheckPassed(address indexed from, address indexed to);
```

### Security Considerations
- Oracle manipulation risk mitigated by multi-oracle consensus (USS-31)
- Transfer compliance enforced via USS-30 integration
- Metadata immutability via IPFS content addressing

### Test Vectors
```json
{
  "name": "Tokenized US Treasury Bond 2034",
  "symbol": "TUTB34",
  "decimals": 18,
  "total_supply": "10000000000000000000000",
  "asset_type": "Bond",
  "underlying_value_usd": "10000000",
  "oracle_provider": "did:unykorn:8810:0x1234...",
  "jurisdiction": "US",
  "ipfs_metadata": "QmX7Fzd..."
}
```

---

## USM-1: Settlement Message Standard

### Abstract
USM-1 defines ISO-20022 compatible settlement messages for institutional-grade payment vs payment (PvP) and delivery vs payment (DVP) operations.

### Motivation
Banks and financial institutions use ISO-20022 (SWIFT messaging standard) for cross-border settlement. USM-1 maps ISO-20022 to Unykorn's settlement layer.

### Specification

#### Message Types

```rust
pub enum SettlementMessageType {
    Pacs008,  // FIToFI Customer Credit Transfer
    Pacs009,  // Financial Institution Credit Transfer
    Sese023,  // Securities Settlement Transaction Instruction
    Semt018,  // Securities Transaction Pending Report
}
```

#### Data Structure (Pacs.008 example)

```rust
pub struct Pacs008Message {
    // ISO-20022 Group Header
    pub msg_id: String,                     // Unique message ID
    pub creation_date_time: String,         // ISO 8601 timestamp
    pub nb_of_txs: u32,                     // Number of transactions
    pub settlement_method: String,          // "INDA" (intraday), "INGA" (gross)
    
    // Payment Information
    pub payment_info: PaymentInfo,
    
    // Credit Transfer Transaction Information
    pub transactions: Vec<CreditTransfer>,
}

pub struct PaymentInfo {
    pub payment_id: String,
    pub payment_method: String,             // "TRF" (transfer)
    pub debtor_did: String,                 // USS-2 DID
    pub debtor_account: String,             // Vault address (USS-11)
    pub creditor_did: String,
    pub creditor_account: String,
}

pub struct CreditTransfer {
    pub payment_id: String,
    pub amount: Amount,
    pub creditor: Party,
    pub purpose: String,
    pub remittance_info: String,
}

pub struct Amount {
    pub value: u128,
    pub currency: String,                   // "TGUSD"
}

pub struct Party {
    pub did: String,                        // USS-2 DID
    pub name: String,
    pub postal_address: Option<String>,
}
```

#### Methods

```rust
fn parse_iso20022_xml(xml: &str) -> Result<Pacs008Message, Error>;
fn to_iso20022_xml(msg: &Pacs008Message) -> String;
fn validate_message(msg: &Pacs008Message) -> Result<(), Error>;
fn execute_settlement(msg: &Pacs008Message) -> Result<SettlementEvent, Error>;
```

### ISO-20022 Mapping

| ISO-20022 Field | Unykorn Equivalent |
|-----------------|-------------------|
| `Dbtr.Id` | USS-2 DID (debtor) |
| `Cdtr.Id` | USS-2 DID (creditor) |
| `DbtrAcct.Id.Othr.Id` | USS-11 Vault address |
| `InstdAmt` | TGUSD amount |
| `PmtMtd` | USS-50 settlement method |

### Example XML

```xml
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:pacs.008.001.08">
  <FIToFICstmrCdtTrf>
    <GrpHdr>
      <MsgId>UNY-SETTLE-2025-001</MsgId>
      <CreDtTm>2025-12-09T10:30:00Z</CreDtTm>
    </GrpHdr>
    <CdtTrfTxInf>
      <PmtId>
        <InstrId>UNY-TX-001</InstrId>
      </PmtId>
      <IntrBkSttlmAmt Ccy="TGUSD">10000000</IntrBkSttlmAmt>
      <Dbtr>
        <Id>
          <OrgId>
            <Othr>
              <Id>did:unykorn:8810:0xAAA...</Id>
            </Othr>
          </OrgId>
        </Id>
      </Dbtr>
      <Cdtr>
        <Id>
          <OrgId>
            <Othr>
              <Id>did:unykorn:8810:0xBBB...</Id>
            </Othr>
          </OrgId>
        </Id>
      </Cdtr>
    </CdtTrfTxInf>
  </FIToFICstmrCdtTrf>
</Document>
```

---

## UIC-1: Identity Certificate Standard

### Abstract
UIC-1 extends W3C Decentralized Identifiers (DIDs) and Verifiable Credentials (VCs) with Unykorn-specific compliance fields and zero-knowledge proof support.

### Specification

#### DID Method

**Method Name:** `did:unykorn`

**Format:** `did:unykorn:<chain-id>:<address>`

**Example:** `did:unykorn:8810:0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb`

#### DID Document

```json
{
  "@context": [
    "https://www.w3.org/ns/did/v1",
    "https://unykorn.io/contexts/uic-1/v1"
  ],
  "id": "did:unykorn:8810:0x742d35...",
  "controller": "did:unykorn:8810:0x742d35...",
  "verificationMethod": [
    {
      "id": "did:unykorn:8810:0x742d35...#key-1",
      "type": "EcdsaSecp256k1VerificationKey2019",
      "controller": "did:unykorn:8810:0x742d35...",
      "publicKeyHex": "04a34b..."
    }
  ],
  "authentication": ["did:unykorn:8810:0x742d35...#key-1"],
  "assertionMethod": ["did:unykorn:8810:0x742d35...#key-1"],
  "service": [
    {
      "id": "did:unykorn:8810:0x742d35...#compliance-endpoint",
      "type": "USS30ComplianceEndpoint",
      "serviceEndpoint": "https://compliance.unykorn.io/api/v1/check"
    }
  ]
}
```

#### Verifiable Credential

```json
{
  "@context": [
    "https://www.w3.org/2018/credentials/v1",
    "https://unykorn.io/contexts/uic-1/v1"
  ],
  "id": "urn:uuid:3978344f-8596-4c3a-a978-8fcaba3903c5",
  "type": ["VerifiableCredential", "KYCCredential"],
  "issuer": "did:unykorn:8810:0xISSUER...",
  "issuanceDate": "2025-12-09T10:00:00Z",
  "expirationDate": "2026-12-09T10:00:00Z",
  "credentialSubject": {
    "id": "did:unykorn:8810:0xSUBJECT...",
    "type": "Institution",
    "name": "Goldman Sachs Asset Management",
    "jurisdiction": "US-NY",
    "kycProvider": "Jumio",
    "kycLevel": "Enhanced Due Diligence",
    "riskScore": 15,
    "sanctioned": false,
    "uic1Compliance": {
      "zkProofSupport": true,
      "merkleRoot": "0x7a3f...",
      "nullifier": "0x9b2e..."
    }
  },
  "proof": {
    "type": "EcdsaSecp256k1Signature2019",
    "created": "2025-12-09T10:00:00Z",
    "proofPurpose": "assertionMethod",
    "verificationMethod": "did:unykorn:8810:0xISSUER...#key-1",
    "jws": "eyJhbGciOiJFUzI1NksiLCJi..."
  }
}
```

---

## UZK-1: Zero-Knowledge Compliance Standard

### Abstract
UZK-1 standardizes zero-knowledge proof formats for privacy-preserving compliance, enabling institutions to prove KYC/AML compliance without revealing personal data.

### Specification

#### Proof Types

```rust
pub enum UZK1ProofType {
    IdentityOwnership,      // Prove credential ownership without revealing identity
    ComplianceStatus,       // Prove KYC/AML compliance without revealing data
    JurisdictionEligibility,// Prove jurisdiction without revealing location
    AgeVerification,        // Prove age > threshold without revealing birthdate
    SanctionClearance,      // Prove not on sanctions list
    AssetOwnership,         // Prove RWA ownership without revealing amount
}
```

#### Proof Structure (Groth16)

```rust
pub struct UZK1Proof {
    pub proof_type: UZK1ProofType,
    pub groth16_proof: Groth16Proof,
    pub public_inputs: Vec<[u8; 32]>,
    pub verification_key_id: String,    // Reference to VK registry
    pub created_at: u64,
    pub expires_at: u64,
}

pub struct Groth16Proof {
    pub a: G1Point,                     // BLS12-381 G1 point
    pub b: G2Point,                     // BLS12-381 G2 point
    pub c: G1Point,
}

pub struct G1Point {
    pub x: [u8; 48],                    // 48 bytes (BLS12-381)
    pub y: [u8; 48],
}

pub struct G2Point {
    pub x: [u8; 96],                    // 96 bytes (2 x 48)
    pub y: [u8; 96],
}
```

#### Verification

```rust
fn verify_uzk1_proof(proof: &UZK1Proof, vk: &VerificationKey) -> Result<bool, Error> {
    // 1. Check proof expiration
    if current_timestamp() > proof.expires_at {
        return Err(Error::ProofExpired);
    }
    
    // 2. Retrieve verification key
    let vk = get_verification_key(&proof.verification_key_id)?;
    
    // 3. Verify Groth16 pairing equation:
    //    e(A, B) == e(alpha, beta) * e(public_inputs * gamma_abc, gamma) * e(C, delta)
    let valid = verify_groth16_pairing(&proof.groth16_proof, &vk, &proof.public_inputs)?;
    
    Ok(valid)
}
```

#### Circuit Templates

**Identity Ownership Circuit:**
```
Public Inputs:
- merkle_root (credential Merkle tree root)
- nullifier (prevent proof reuse)

Private Inputs:
- credential_hash
- merkle_proof (path to root)
- randomness (for nullifier)

Constraints:
1. Verify merkle_proof(credential_hash) == merkle_root
2. Verify nullifier == hash(credential_hash || randomness)
3. Output: valid / invalid
```

**Compliance Status Circuit:**
```
Public Inputs:
- compliance_commitment (Pedersen commitment)
- timestamp

Private Inputs:
- kyc_status (0 = not verified, 1 = verified)
- aml_risk_score (0-100)
- sanctioned (0 = no, 1 = yes)
- randomness

Constraints:
1. Verify kyc_status == 1
2. Verify aml_risk_score <= 30
3. Verify sanctioned == 0
4. Verify compliance_commitment == Commit(kyc_status || aml_risk_score || sanctioned, randomness)
5. Output: valid / invalid
```

### Test Vectors

```json
{
  "proof_type": "ComplianceStatus",
  "groth16_proof": {
    "a": {
      "x": "0x1a2b3c...",
      "y": "0x4d5e6f..."
    },
    "b": {
      "x": "0x7g8h9i...",
      "y": "0xjklmno..."
    },
    "c": {
      "x": "0xpqrstu...",
      "y": "0xvwxyz0..."
    }
  },
  "public_inputs": [
    "0x7a3f2b1c...",
    "0x9e4d8c2a..."
  ],
  "verification_key_id": "uzk1-compliance-v1",
  "created_at": 1702123456,
  "expires_at": 1702209856
}
```

---

## Summary

The Unykorn Standards Suite provides:

✅ **URWA-1:** Universal RWA token format  
✅ **USM-1:** ISO-20022 settlement messages  
✅ **UIC-1:** W3C DID + verifiable credentials  
✅ **UVT-1:** Multi-sig vault specification (see USS-11.rs)  
✅ **UZK-1:** Zero-knowledge compliance proofs  
✅ **ULC-1:** Liquidity pool interface (see USS-50 design)  
✅ **UOC-1:** Oracle attestation format (see USS-31.rs)  
✅ **UAG-1:** AI governance proposals (see USS-32.rs)

These standards enable:
- Third-party implementations
- Auditor validation
- Cross-chain bridges
- Regulatory compliance
- Long-term ecosystem stability

---

## Adoption Path

### Phase 1: Internal Standardization (Complete)
✅ All USS contracts follow these standards

### Phase 2: Documentation (In Progress)
- [ ] IEEE/RFC-style spec documents for each standard
- [ ] OpenAPI 3.0 REST API specs
- [ ] Reference implementations in Rust

### Phase 3: External Validation (Q1 2025)
- [ ] Submit to W3C for DID method registration (UIC-1)
- [ ] Submit to ISO for RWA token consideration (URWA-1)
- [ ] Security audits (Trail of Bits, OpenZeppelin)

### Phase 4: Ecosystem Adoption (Q2 2025)
- [ ] Partner integrations (custodians, exchanges, RWA issuers)
- [ ] SDKs (JavaScript, Python, Java, Go)
- [ ] Developer documentation portal

---

**Standards published. Institutions can now integrate with confidence.**
