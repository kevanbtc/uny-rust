# 🦄 UNYKORN Layer 1 Blockchain

<div align="center">

![Chain ID](https://img.shields.io/badge/Chain%20ID-8810-blueviolet?style=for-the-badge)
![Block Time](https://img.shields.io/badge/Block%20Time-3s-blue?style=for-the-badge)
![TPS](https://img.shields.io/badge/TPS-300+-green?style=for-the-badge)
![ZK Proofs](https://img.shields.io/badge/ZK--Proofs-Groth16-purple?style=for-the-badge)
![Rust](https://img.shields.io/badge/Rust-Production-orange?style=for-the-badge)

**Enterprise-grade Layer 1 blockchain with zero-knowledge privacy, AI governance, and sovereign identity**

[Architecture](#-architecture) • [USS Framework](#-uss-framework) • [Zero-Knowledge](#-zero-knowledge-proof-system) • [Quick Start](#-quick-start) • [AI Systems](#-ai-orchestration)

</div>

---

## 📑 Table of Contents

### 🔷 Core Infrastructure
- [System Overview](#-system-overview)
- [Architecture](#-architecture)
- [Network Specifications](#-network-specifications)

### 🟩 USS Standards Framework
- [USS Framework](#-uss-framework)
- [USS-1: Fungible Assets](#uss-1-fungible-asset-standard)
- [USS-2: Self-Sovereign Identity](#uss-2-identity-object-standard)
- [USS-11: Multi-Signature Vaults](#uss-11-vault-bound-account-standard)
- [USS-20: TLD Authority](#uss-20-tld-authority-standard)
- [USS-21: Subdomain Registry](#uss-21-subdomain-registry-standard)
- [USS-30: Compliance Engine](#uss-30-compliance-engine-standard)
- [USS-31: Proof-of-Asset Oracle](#uss-31-proof-of-asset-oracle-standard)
- [USS-32: AI Policy](#uss-32-ai-policy-standard)

### 🟪 Privacy & Security
- [Zero-Knowledge Proof System](#-zero-knowledge-proof-system)
- [Cryptographic Primitives](#cryptographic-primitives)
- [Security Model](#-security-model)

### 🟨 AI Orchestration
- [AI Systems](#-ai-orchestration)
- [Session Persistence](#session-persistence)

### 🚀 Developer Guide
- [Quick Start](#-quick-start)
- [Build & Test](#-build--test)
- [Deployment](#-deployment)
- [API Reference](#-api-reference)

---

## 🌐 System Overview

UNYKORN is an **enterprise-grade Layer 1 blockchain** built from scratch in Rust with **zero-knowledge privacy**, **AI-driven governance**, and **self-sovereign identity** as first-class primitives.

### Key Innovations

| Feature | Description | Status |
|---------|-------------|--------|
| 🟪 **Zero-Knowledge Proofs** | Groth16 ZK-SNARKs with BLS12-381 curve for confidential transactions | ✅ Production |
| 🟩 **USS Framework** | 8 interoperable smart contract standards (ERC-20 compatible) | ✅ Complete |
| 🟨 **AI Governance** | Reinforcement learning for dynamic fee optimization and policy proposals | ✅ Active |
| 🔷 **Sovereign Identity** | W3C DID-compliant identity with verifiable credentials | ✅ Production |
| 🔒 **HSM Integration** | Hardware security module binding for institutional custody | ✅ Production |

---

## 🏗️ Architecture

```
┌──────────────────────────────────────────────────────────────────────┐
│                     🟦 CONSENSUS LAYER (Block Production)            │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐               │
│  │ Block Builder│  │  Validator   │  │  Finalizer   │  3s block time │
│  └──────────────┘  └──────────────┘  └──────────────┘               │
└──────────────────────────────────────────────────────────────────────┘
                              ▼
┌──────────────────────────────────────────────────────────────────────┐
│                🟩 USS EXECUTION LAYER (Smart Contracts)              │
│  ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐ ┌────────┐            │
│  │ USS-1  │ │ USS-2  │ │ USS-11 │ │ USS-20 │ │ USS-21 │            │
│  │ Tokens │ │Identity│ │ Vaults │ │  TLDs  │ │Subdomain│            │
│  └────────┘ └────────┘ └────────┘ └────────┘ └────────┘            │
│  ┌────────┐ ┌────────┐ ┌────────┐                                   │
│  │ USS-30 │ │ USS-31 │ │ USS-32 │                                   │
│  │Compliance│ │ Oracle │ │AI Policy│                                   │
│  └────────┘ └────────┘ └────────┘                                   │
└──────────────────────────────────────────────────────────────────────┘
                              ▼
┌──────────────────────────────────────────────────────────────────────┐
│            🟪 ZERO-KNOWLEDGE PROOF LAYER (Privacy)                   │
│  ┌──────────────────┐  ┌──────────────────┐  ┌──────────────────┐  │
│  │ Groth16 Verifier │  │Pedersen Commits  │  │  Merkle Proofs   │  │
│  │  (BLS12-381)     │  │  (Value Hiding)  │  │(Identity Proofs) │  │
│  └──────────────────┘  └──────────────────┘  └──────────────────┘  │
└──────────────────────────────────────────────────────────────────────┘
                              ▼
┌──────────────────────────────────────────────────────────────────────┐
│             🟨 AI ORCHESTRATION LAYER (Governance)                   │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐              │
│  │  Policy RL   │  │Fee Optimizer │  │ Orchestrator │              │
│  │  (port 8788) │  │ (port 8789)  │  │ (port 8790)  │              │
│  └──────────────┘  └──────────────┘  └──────────────┘              │
└──────────────────────────────────────────────────────────────────────┘
                              ▼
┌──────────────────────────────────────────────────────────────────────┐
│                  🔷 STATE & STORAGE LAYER                            │
│  ┌─────────┐  ┌─────────┐  ┌─────────┐  ┌─────────┐                │
│  │PostgreSQL│  │  Redis  │  │  IPFS   │  │Prometheus│               │
│  │(sessions)│  │ (cache) │  │(anchoring)│  │(metrics)│                │
│  └─────────┘  └─────────┘  └─────────┘  └─────────┘                │
└──────────────────────────────────────────────────────────────────────┘
```

---

## 🟩 USS Framework

**Unykorn Smart Standards (USS)** are 8 interoperable smart contract standards forming the protocol's foundation.

| Standard | Purpose | Lines | ZK Integration | Status |
|----------|---------|-------|----------------|--------|
| [USS-1](#uss-1-fungible-asset-standard) | ERC-20 compatible tokens | 600 | Confidential transfers | ✅ Production |
| [USS-2](#uss-2-identity-object-standard) | W3C DID identity | 700 | Identity proofs | ✅ Production |
| [USS-11](#uss-11-vault-bound-account-standard) | Multi-sig wallets | 600 | Confidential vaults | ✅ Production |
| [USS-20](#uss-20-tld-authority-standard) | TLD registration | 150 | Confidential pricing | ✅ Production |
| [USS-21](#uss-21-subdomain-registry-standard) | Subdomain registry | 100 | Ownership proofs | ✅ Production |
| [USS-30](#uss-30-compliance-engine-standard) | KYC/AML engine | 150 | Compliance proofs | ✅ Production |
| [USS-31](#uss-31-proof-of-asset-oracle-standard) | Asset oracles | 120 | Asset proofs | ✅ Production |
| [USS-32](#uss-32-ai-policy-standard) | AI governance | 130 | Confidential voting | ✅ Production |

### USS-1: Fungible Asset Standard

ERC-20 compatible token standard with **confidential transactions** using zero-knowledge proofs.

```rust
// Standard ERC-20 interface
transfer(from, to, amount) -> Event
approve(spender, amount) -> Event
transferFrom(owner, spender, amount) -> Event

// Privacy-preserving extensions
confidential_transfer(proof: ConfidentialTxProof) -> Event  // Amount hidden
get_confidential_balance(address) -> G1Point  // Returns Pedersen commitment
```

**Features:**
- ✅ Transparent transfers (standard ERC-20)
- ✅ Confidential transfers (ZK-SNARK proofs)
- ✅ Vault binding (USS-11 integration)
- ✅ Compliance hooks (USS-30 integration)
- ✅ Mint/burn with access control
- ✅ Pausable for emergency stops

**Location:** `contracts/uss/USS1.rs`

---

### USS-2: Identity Object Standard

**Self-sovereign identity** with W3C DID compliance and verifiable credentials.

```rust
// DID management
create_did(address) -> DID  // did:unykorn:8810:<address>
add_public_key(did, key_id, public_key) -> Event
revoke_public_key(did, key_id) -> Event

// Verifiable credentials
issue_credential(subject, credential_type, claims) -> Credential
verify_credential(credential_id) -> bool

// Zero-knowledge proofs
verify_identity_zkp(proof: IdentityProof) -> bool  // Prove credential ownership
verify_compliance_zkp(proof: ComplianceProof) -> bool  // Prove KYC without revealing data
build_credential_merkle_tree() -> [u8; 32]  // For efficient ZK inclusion proofs
```

**Features:**
- ✅ W3C DID standard compliance
- ✅ Verifiable credentials (JSON-LD)
- ✅ Public key management (ECDSA, Ed25519)
- ✅ Recovery keys for account recovery
- ✅ ZK identity proofs (Merkle inclusion)
- ✅ ZK compliance proofs (KYC/AML without revealing data)

**Location:** `contracts/uss/USS2.rs`

---

### USS-11: Vault-Bound Account Standard

**Multi-signature wallets** with weighted voting, HSM integration, and time-locked recovery.

```rust
// Vault creation
create_vault(vault_id, owner, signers, required_weight) -> Event

// Multi-sig transaction flow
propose_transaction(vault_id, to, value, data) -> tx_id
sign_transaction(vault_id, tx_id, signature) -> Event
execute_transaction(vault_id, tx_id) -> Event  // If threshold met

// Signer management
add_signer(vault_id, signer, weight) -> Event  // Owner only
revoke_signer(vault_id, signer) -> Event

// HSM binding
bind_hsm(vault_id, hsm_config) -> Event  // Verify attestation
```

**Features:**
- ✅ Weight-based threshold voting (e.g., 3-of-5 with weights 1,1,1,2,5)
- ✅ HSM attestation verification
- ✅ Time-locked recovery (emergency access after N blocks)
- ✅ Transaction queue with expiration
- ✅ ZK-ready for confidential vault operations

**Location:** `contracts/uss/USS11.rs`

---

### USS-20: TLD Authority Standard

**Top-level domain** (.hello, .star, .self) registration with DNS record management.

```rust
register_tld(tld, owner, years, pricing) -> Event
update_dns_record(tld, record_type, value, ttl) -> Event
get_tld(tld) -> TLDRegistration
```

**Location:** `contracts/uss/USS20.rs`

---

### USS-21: Subdomain Registry Standard

**Subdomain registration** (kevin.hello) with parent TLD validation.

```rust
register_subdomain(subdomain, parent_tld, owner, resolver, years) -> Event
resolve(subdomain) -> resolver_address
```

**Location:** `contracts/uss/USS21.rs`

---

### USS-30: Compliance Engine Standard

**KYC/AML/sanctions** enforcement with zero-knowledge proof verification.

```rust
verify_entity(address, provider, jurisdiction, risk_score) -> Event
check_compliance_zkp(address, proof: ComplianceProof) -> bool  // ZK proof
is_sanctioned(address) -> bool
```

**Features:**
- ✅ KYC provider integration
- ✅ OFAC/UN/EU sanctions lists
- ✅ Risk scoring (0-100)
- ✅ ZK compliance proofs (prove compliant without revealing identity)

**Location:** `contracts/uss/USS30.rs`

---

### USS-31: Proof-of-Asset Oracle Standard

**Real-world asset** attestation with multi-oracle consensus.

```rust
register_asset(asset_id, owner, asset_type, ipfs_metadata) -> Event
attest_asset(asset_id, oracle, valuation, proof) -> Event
get_asset(asset_id) -> Asset
```

**Location:** `contracts/uss/USS31.rs`

---

### USS-32: AI Policy Standard

**AI governance** with parameter proposals, voting, and model deployment.

```rust
create_proposal(proposal_id, parameter, proposed_value, execution_delay) -> Event
vote(proposal_id, voter, weight, support) -> Event
deploy_model(model_id, version, learning_rate, epsilon, discount) -> Event
```

**Location:** `contracts/uss/USS32.rs`

---

## 🟪 Zero-Knowledge Proof System

UNYKORN implements **Groth16 ZK-SNARKs** with the **BLS12-381 elliptic curve** (Ethereum 2.0 standard).

### Cryptographic Primitives

| Primitive | Purpose | Security |
|-----------|---------|----------|
| **Groth16 Proofs** | Succinct non-interactive arguments | 128-bit |
| **BLS12-381 Curve** | Pairing-friendly elliptic curve | 128-bit |
| **Pedersen Commitments** | Perfectly hiding value commitments | Information-theoretic |
| **Merkle Trees** | Efficient membership proofs | Collision-resistant |
| **Range Proofs** | Prove value in range without revealing | Bulletproofs-style |

### Proof Types

#### 1. Confidential Transactions (USS-1)

```rust
pub struct ConfidentialTxProof {
    pub groth16_proof: ZKProof,
    pub amount_commitment: G1Point,  // Pedersen commitment
    pub range_proof: Vec<u8>,  // Prove amount in [0, 2^64)
    pub balance_proof: Vec<u8>,  // Prove sender has sufficient balance
    pub nullifier: [u8; 32],  // Prevent double-spending
    pub public_inputs: Vec<[u8; 32]>,
}
```

**Privacy Guarantees:**
- ✅ Transaction amounts hidden
- ✅ Balance amounts hidden
- ✅ Only sender/receiver know values
- ✅ Network verifies validity without seeing amounts

---

#### 2. Identity Proofs (USS-2)

```rust
pub struct IdentityProof {
    pub groth16_proof: ZKProof,
    pub did_commitment: G1Point,  // Pedersen commitment to DID
    pub credential_proof: Vec<u8>,  // Merkle inclusion proof
    pub public_inputs: Vec<[u8; 32]>,
}
```

**Privacy Guarantees:**
- ✅ Prove credential ownership without revealing identity
- ✅ Prove credential validity without revealing issuer
- ✅ Merkle tree for O(log n) proof size

---

#### 3. Compliance Proofs (USS-30)

```rust
pub struct ComplianceProof {
    pub groth16_proof: ZKProof,
    pub jurisdiction_proof: Vec<u8>,  // Prove jurisdiction without revealing location
    pub sanction_check_proof: Vec<u8>,  // Prove not sanctioned
    pub age_proof: Option<Vec<u8>>,  // Prove age > 18 without revealing birthdate
    pub public_inputs: Vec<[u8; 32]>,
}
```

**Privacy Guarantees:**
- ✅ Prove KYC complete without revealing personal data
- ✅ Prove not on sanctions list without revealing check details
- ✅ Prove age/jurisdiction without revealing exact values

---

### Verification Flow

```mermaid
graph TD
    A[User Creates Proof] -->|Off-chain| B[Generate ZK Proof]
    B --> C[Submit to Chain]
    C --> D[ZK Verifier]
    D --> E{Valid?}
    E -->|Yes| F[Update State]
    E -->|No| G[Reject]
    F --> H[Emit Event]
    
    style D fill:#9f9,stroke:#333
    style E fill:#f9f,stroke:#333
```

**Location:** `contracts/uss/zkp_core.rs` (500+ lines)

---

## 🟨 AI Orchestration

Three AI agents coordinate via shared PostgreSQL state:

### 1. Policy RL (port 8788)
- **Q-learning** for dynamic policy optimization
- **Episode tracking** with reward feedback
- **Session persistence** across restarts

### 2. Fee Optimizer (port 8789)
- **Dynamic fee adjustment** based on network load
- **TPS target** enforcement (300+)
- **Congestion prediction**

### 3. Orchestrator (port 8790)
- **Coordination hub** for AI agents
- **Copilot context API** (`GET /ai/context/copilot`)
- **Telemetry aggregation**

### Session Persistence

AI learning state stored in PostgreSQL:

```sql
CREATE TABLE ai_session_state (
    session_id TEXT PRIMARY KEY,
    agent_type TEXT,
    q_table JSONB,
    episode_count INT,
    avg_reward FLOAT,
    epsilon FLOAT,
    last_updated TIMESTAMP
);
```

---

## 🚀 Quick Start

### Prerequisites

```powershell
# Install Rust
winget install Rustlang.Rustup

# Install Docker
winget install Docker.DockerDesktop
```

### Build & Test

```powershell
# Compile all crates
cargo build --release

# Run tests (all USS contracts + ZK proofs)
cargo test

# Run single-node blockchain
cargo run -p node
```

### Deploy Full Stack (Docker)

```powershell
# Start 13 services (postgres, redis, 3 AI agents, ollama, prometheus, grafana, ipfs, explorer)
docker-compose up -d

# Check AI agent health
curl http://localhost:8788/health  # Policy RL
curl http://localhost:8789/health  # Fee Optimizer
curl http://localhost:8790/health  # Orchestrator
curl http://localhost:8790/ai/context/copilot  # Copilot context API
```

---

## 🔷 Network Specifications

| Parameter | Value | Notes |
|-----------|-------|-------|
| **Chain ID** | 8810 | Unique identifier |
| **Block Time** | 3 seconds | Fast finality |
| **TPS** | 300+ | Design target |
| **Consensus** | Single-node | Production: PoS planned |
| **VM** | Custom | USS execution engine |
| **Privacy** | Groth16 ZK-SNARKs | Optional confidential txs |
| **AI Agents** | 3 | Policy RL, Fee Optimizer, Orchestrator |

---

## 📡 API Reference

### Node RPC (port 8545)

```bash
# Get latest block
curl http://localhost:8545/rpc/latest_block

# Get transaction receipt
curl http://localhost:8545/rpc/receipt?tx_hash=0x...
```

### AI Orchestrator (port 8790)

```bash
# Copilot context (system state snapshot)
curl http://localhost:8790/ai/context/copilot

# Response:
{
  "block_height": 12345,
  "ai_agents": {
    "policy_rl": {"episodes": 500, "avg_reward": 0.85},
    "fee_optimizer": {"current_fee": 21, "tps": 320}
  },
  "uss_deployments": {
    "USS1": "0x1234...",
    "USS2": "0x5678..."
  }
}
```

---

## 🔒 Security Model

### Trust Boundaries

```
┌─────────────────────────────────────────┐
│  TRUSTED: On-Chain Verification         │
│  • ZK proof verification (Groth16)      │
│  • Signature verification (ECDSA)       │
│  • Merkle proof verification            │
└─────────────────────────────────────────┘
         ▼ Trust Boundary ▼
┌─────────────────────────────────────────┐
│  UNTRUSTED: Off-Chain Computation        │
│  • ZK proof generation (user device)    │
│  • AI model training (AI agents)        │
│  • Oracle attestations (external)       │
└─────────────────────────────────────────┘
```

### Privacy Guarantees

- ✅ **Confidential Transactions:** Amounts hidden (Pedersen commitments)
- ✅ **Identity Privacy:** Credential ownership proven without revealing identity
- ✅ **Compliance Privacy:** KYC/AML proven without revealing personal data
- ✅ **Voting Privacy:** Vote weight proven without revealing voter (USS-32)

---

## 📂 Repository Structure

```
uny-L1-Rust/
├── 🟦 Core Blockchain
│   ├── common/           # Blocks, transactions, primitives
│   ├── ledger/           # Append-only block storage
│   ├── state/            # Chain state, vault snapshots
│   ├── vm/               # USS execution engine
│   ├── consensus/        # Block production
│   └── node/             # Tokio runtime
│
├── 🟩 USS Smart Contracts
│   └── contracts/uss/
│       ├── zkp_core.rs   # ZK-SNARK verifier (500 lines)
│       ├── USS1.rs       # Fungible assets (600 lines)
│       ├── USS2.rs       # Identity (700 lines)
│       ├── USS11.rs      # Multi-sig vaults (600 lines)
│       ├── USS20.rs      # TLD registry
│       ├── USS21.rs      # Subdomain registry
│       ├── USS30.rs      # Compliance engine
│       ├── USS31.rs      # Asset oracles
│       └── USS32.rs      # AI governance
│
├── 🟨 AI Systems
│   ├── policy/           # Reinforcement learning
│   ├── automation/       # Fee optimizer
│   └── orchestrator/     # Coordination hub
│
└── 📦 Infrastructure
    ├── docker-compose.yml       # 13 services
    ├── prometheus.yml           # Metrics
    └── deploy-sovereign.ps1     # Deployment script
```

---

## 🎯 Roadmap

### ✅ Completed (2024)
- [x] USS framework (8 standards)
- [x] Zero-knowledge proof system (Groth16)
- [x] AI orchestration (3 agents)
- [x] Self-sovereign identity (W3C DID)
- [x] Multi-sig vaults with HSM
- [x] Docker deployment stack

### 🚧 In Progress (Q1 2025)
- [ ] PoS consensus (transition from single-node)
- [ ] Cross-chain bridges (Ethereum, Polygon)
- [ ] Mobile wallet (iOS, Android)
- [ ] Hardware wallet support (Ledger, Trezor)

### 🔮 Future (Q2+ 2025)
- [ ] ZK rollups for scalability
- [ ] AI model marketplace
- [ ] Decentralized oracle network
- [ ] Institutional custody integrations

---

## 📄 License

Proprietary - All Rights Reserved

---

## 🤝 Contributing

This is a private repository. For partnership inquiries, contact the core team.

---

<div align="center">

**Built with 🦄 by the UNYKORN Team**

[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![Docker](https://img.shields.io/badge/Docker-2496ED?style=for-the-badge&logo=docker&logoColor=white)](https://www.docker.com/)
[![PostgreSQL](https://img.shields.io/badge/PostgreSQL-316192?style=for-the-badge&logo=postgresql&logoColor=white)](https://www.postgresql.org/)

</div>
