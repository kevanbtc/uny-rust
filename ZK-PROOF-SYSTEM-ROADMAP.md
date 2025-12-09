# 🔐 Unykorn Zero-Knowledge Proof System Roadmap
## From Scaffold to Sovereign Privacy Engine

**Current Status:** Structural skeleton with placeholder cryptography  
**Target:** Production-grade ZK-SNARK system for institutional RWA finance  
**Timeline:** 5 phases over 12 months

---

## Current State Assessment

### ✅ What's Built (zkp_core.rs - 500 lines)

**Data Structures:**
- `G1Point`, `G2Point` (BLS12-381 curve point containers)
- `ZKProof` (Groth16 proof structure)
- `VerificationKey` (pairing-based verification)
- `ConfidentialTxProof`, `IdentityProof`, `ComplianceProof`
- `MerkleTree` with inclusion proof generation
- `PedersenCommitment` (hash-based placeholder)
- `RangeProofGenerator` (structural only)
- `ZKVerifier` (structural validation, no real pairings)

**Strengths:**
- Well-organized type system
- Clear separation of concerns (tx/identity/compliance proofs)
- Merkle tree implementation functional
- Integration hooks into USS-1, USS-2, USS-30

### ⚠️ What's Missing (Critical Gaps)

**1. Real Pairing Checks**
Current: `verify_groth16()` checks structure, not cryptographic validity  
Needed: Actual pairing equation `e(A, B) == e(alpha, beta) * e(...)`

**2. Circuit System**
Current: No way to define or compile ZK circuits  
Needed: DSL for compliance rules → circuits

**3. Transcript Engine**
Current: No Fiat-Shamir transformation  
Needed: Challenge generation for non-interactive proofs

**4. Nullifier Registry**
Current: Nullifiers generated but not persisted  
Needed: Global "spent note" database

**5. Real Pedersen Commitments**
Current: Hash-based (insecure)  
Needed: Elliptic curve commitment with hiding property

**6. Proof Aggregation**
Current: Each proof verified independently  
Needed: Recursive proofs / batch verification

---

## Phase 1: Real Cryptography (Months 1-2)

### Objective
Replace placeholder cryptography with production-grade primitives using **arkworks** library.

### Deliverables

#### 1.1 BLS12-381 Curve Operations

```rust
// Add dependency: ark-bls12-381, ark-ec, ark-ff
use ark_bls12_381::{Bls12_381, Fr, G1Affine, G2Affine};
use ark_ec::{pairing::Pairing, CurveGroup};
use ark_ff::Field;

pub struct G1Point {
    inner: G1Affine,  // Real curve point
}

pub struct G2Point {
    inner: G2Affine,
}

impl G1Point {
    pub fn add(&self, other: &G1Point) -> G1Point {
        let sum = self.inner + other.inner;
        G1Point { inner: sum.into() }
    }
    
    pub fn scalar_mul(&self, scalar: &Fr) -> G1Point {
        let result = self.inner.mul(scalar);
        G1Point { inner: result.into() }
    }
}
```

#### 1.2 Real Pairing Verification

```rust
pub fn verify_groth16(
    proof: &ZKProof,
    vk: &VerificationKey,
    public_inputs: &[[u8; 32]],
) -> Result<bool, ZKError> {
    // Convert public inputs to field elements
    let inputs_fr: Vec<Fr> = public_inputs.iter()
        .map(|bytes| Fr::from_le_bytes_mod_order(bytes))
        .collect();
    
    // Compute gamma_abc * public_inputs
    let mut gamma_abc_sum = vk.gamma_abc[0].inner;
    for (i, input) in inputs_fr.iter().enumerate() {
        gamma_abc_sum += vk.gamma_abc[i + 1].inner.mul(input);
    }
    
    // Pairing check: e(A, B) == e(alpha, beta) * e(gamma_abc_sum, gamma) * e(C, delta)
    let lhs = Bls12_381::pairing(proof.a.inner, proof.b.inner);
    let rhs = Bls12_381::multi_pairing([
        (vk.alpha.inner, vk.beta.inner),
        (gamma_abc_sum.into(), vk.gamma.inner),
        (proof.c.inner, vk.delta.inner),
    ]);
    
    Ok(lhs == rhs)
}
```

#### 1.3 Real Pedersen Commitments

```rust
pub struct PedersenCommitment {
    g: G1Affine,  // Generator G
    h: G1Affine,  // Generator H (nothing-up-my-sleeve)
}

impl PedersenCommitment {
    pub fn new() -> Self {
        // Use deterministic generators from Blake2b hash
        let g = hash_to_curve(b"unykorn_generator_g");
        let h = hash_to_curve(b"unykorn_generator_h");
        PedersenCommitment { g, h }
    }
    
    pub fn commit(&self, value: u128, randomness: &Fr) -> G1Point {
        let value_fr = Fr::from(value);
        let commitment = self.g.mul(value_fr) + self.h.mul(randomness);
        G1Point { inner: commitment.into() }
    }
    
    pub fn verify(&self, commitment: &G1Point, value: u128, randomness: &Fr) -> bool {
        let recomputed = self.commit(value, randomness);
        commitment.inner == recomputed.inner
    }
}
```

#### 1.4 Transcript Engine (Fiat-Shamir)

```rust
use blake2::{Blake2b512, Digest};

pub struct Transcript {
    state: Blake2b512,
}

impl Transcript {
    pub fn new(label: &[u8]) -> Self {
        let mut state = Blake2b512::new();
        state.update(label);
        Transcript { state }
    }
    
    pub fn append_message(&mut self, label: &[u8], message: &[u8]) {
        self.state.update(label);
        self.state.update(&(message.len() as u64).to_le_bytes());
        self.state.update(message);
    }
    
    pub fn challenge_scalar(&mut self, label: &[u8]) -> Fr {
        self.append_message(label, &[]);
        let hash = self.state.clone().finalize();
        Fr::from_le_bytes_mod_order(&hash[..32])
    }
}
```

### Success Criteria
- [ ] All USS contracts use real pairings (USS-1, USS-2, USS-30)
- [ ] Pedersen commitments cryptographically secure
- [ ] Test vectors pass with known Groth16 proofs
- [ ] Performance: <50ms per proof verification (single-threaded)

---

## Phase 2: Circuit System (Months 3-4)

### Objective
Create **UnyCircuit DSL** for defining compliance rules as ZK circuits.

### Deliverables

#### 2.1 Circuit DSL

```rust
// UnyCircuit: high-level compliance language
use unycircuit::prelude::*;

#[circuit]
fn kyc_compliance_circuit() {
    // Public inputs
    let compliance_commitment = public_input::<G1Point>();
    let timestamp = public_input::<u64>();
    
    // Private inputs
    let kyc_verified = private_input::<bool>();
    let aml_risk_score = private_input::<u8>();
    let sanctioned = private_input::<bool>();
    let randomness = private_input::<Fr>();
    
    // Constraints
    constrain_equal(kyc_verified, true);
    constrain_less_than(aml_risk_score, 30);
    constrain_equal(sanctioned, false);
    
    // Commitment verification
    let computed_commitment = pedersen_commit(&[
        kyc_verified.to_field(),
        aml_risk_score.to_field(),
        sanctioned.to_field(),
    ], randomness);
    constrain_equal(compliance_commitment, computed_commitment);
}
```

#### 2.2 Circuit Compiler

```rust
pub struct CircuitCompiler {
    circuits: HashMap<String, CompiledCircuit>,
}

impl CircuitCompiler {
    pub fn compile(&mut self, circuit_fn: &str) -> Result<CompiledCircuit, Error> {
        // Parse circuit DSL
        // Generate R1CS constraints
        // Optimize constraint system
        // Generate proving/verification keys
    }
    
    pub fn generate_keys(&self, circuit: &CompiledCircuit) -> (ProvingKey, VerificationKey) {
        // Groth16 setup (requires toxic waste / trusted setup)
        // OR use PLONK for universal setup
    }
}
```

#### 2.3 Witness Generator

```rust
pub fn generate_witness(
    circuit: &CompiledCircuit,
    public_inputs: &[Fr],
    private_inputs: &[Fr],
) -> Result<Witness, Error> {
    // Compute all intermediate variables
    // Satisfy all constraints
    // Generate proof-ready witness
}
```

### Success Criteria
- [ ] Compile KYC compliance circuit
- [ ] Compile identity ownership circuit
- [ ] Compile RWA valuation circuit
- [ ] Generate valid proofs for all circuits
- [ ] Verification keys stored on-chain

---

## Phase 3: Nullifier Registry & Proof Lifecycle (Months 5-6)

### Objective
Add global nullifier tracking and proof management system.

### Deliverables

#### 3.1 Nullifier Registry

```rust
pub struct NullifierRegistry {
    spent_nullifiers: HashMap<[u8; 32], NullifierRecord>,
}

pub struct NullifierRecord {
    pub nullifier: [u8; 32],
    pub spent_at_block: u64,
    pub spent_by: String,  // DID
}

impl NullifierRegistry {
    pub fn mark_spent(&mut self, nullifier: [u8; 32], spender: &str) -> Result<(), Error> {
        if self.spent_nullifiers.contains_key(&nullifier) {
            return Err(Error::NullifierAlreadySpent);
        }
        
        self.spent_nullifiers.insert(nullifier, NullifierRecord {
            nullifier,
            spent_at_block: current_block_height(),
            spent_by: spender.to_string(),
        });
        
        Ok(())
    }
    
    pub fn is_spent(&self, nullifier: &[u8; 32]) -> bool {
        self.spent_nullifiers.contains_key(nullifier)
    }
}
```

#### 3.2 Proof Lifecycle Manager

```rust
pub struct ProofLifecycleManager {
    active_proofs: HashMap<String, ProofMetadata>,
    proof_cache: LRU<String, CachedProof>,
}

pub struct ProofMetadata {
    pub proof_id: String,
    pub proof_type: UZK1ProofType,
    pub created_at: u64,
    pub expires_at: u64,
    pub creator_did: String,
    pub verification_count: u32,
    pub invalidated: bool,
}

impl ProofLifecycleManager {
    pub fn register_proof(&mut self, proof: &UZK1Proof, creator: &str) -> String {
        let proof_id = generate_proof_id(proof);
        // Store metadata
        // Cache verification result
        // Set expiration
        proof_id
    }
    
    pub fn verify_with_cache(&mut self, proof_id: &str) -> Result<bool, Error> {
        // Check cache first
        // If expired, recompute
        // Update verification count
    }
    
    pub fn invalidate_proof(&mut self, proof_id: &str, reason: &str) -> Result<(), Error> {
        // Mark proof as invalid
        // Emit InvalidationEvent
        // Notify dependent systems
    }
}
```

### Success Criteria
- [ ] Double-spend prevention working (nullifier registry)
- [ ] Proof caching reduces verification time by 80%
- [ ] Expiration handled automatically
- [ ] Audit trail exportable for regulators

---

## Phase 4: Performance & Scalability (Months 7-9)

### Objective
Optimize for institutional-scale loads (1000s of proofs/day).

### Deliverables

#### 4.1 GPU Proving

```rust
// Add dependency: bellman-cuda or arkworks-cuda
#[cfg(feature = "gpu")]
pub fn prove_on_gpu(
    circuit: &CompiledCircuit,
    witness: &Witness,
    proving_key: &ProvingKey,
) -> Result<ZKProof, Error> {
    // Offload MSM (multi-scalar multiplication) to GPU
    // 10-100x speedup for large circuits
}
```

#### 4.2 Batch Verification

```rust
pub fn batch_verify_proofs(
    proofs: &[ZKProof],
    vks: &[VerificationKey],
    public_inputs: &[Vec<Fr>],
) -> Result<Vec<bool>, Error> {
    // Randomize proofs (batch verification trick)
    // Single pairing check for all proofs
    // 50% faster than individual verification
}
```

#### 4.3 Recursive Proofs (Halo2-style)

```rust
pub fn aggregate_proofs(
    proofs: Vec<ZKProof>,
) -> Result<AggregatedProof, Error> {
    // Prove "I have N valid proofs"
    // Constant-size verification
    // Enables ZK rollups
}
```

### Success Criteria
- [ ] GPU proving: <1s for compliance proofs
- [ ] Batch verification: 100 proofs in <5s
- [ ] Recursive proofs working (proof-of-proofs)
- [ ] Handle 10,000 proofs/day without bottleneck

---

## Phase 5: Institutional Integration (Months 10-12)

### Objective
Wire ZK system into all Unykorn components.

### Deliverables

#### 5.1 USS Integration Adapters

```rust
// ZK-Vault Adapter
pub fn vault_confidential_balance(
    vault_id: &str,
    balance_commitment: &G1Point,
) -> Result<(), Error> {
    // USS-11 integration
    // Store commitment instead of plaintext balance
}

// ZK-AFO Circuit Adapter
pub fn afo_compliance_proof(
    fee_params: &FeeParams,
) -> Result<ZKProof, Error> {
    // Prove fee calculation correct without revealing internal state
}

// ZK-RWA Appraisal Adapter
pub fn rwa_valuation_proof(
    asset_id: &str,
    valuation_commitment: &G1Point,
) -> Result<ZKProof, Error> {
    // Prove oracle valuation in acceptable range
}
```

#### 5.2 Identity Filter (USS-2 + ZK)

```rust
pub fn verify_identity_with_privacy(
    did: &str,
    credential_type: &str,
) -> Result<bool, Error> {
    // Build Merkle tree of credentials
    // Generate ZK inclusion proof
    // Verify without revealing specific credential
}
```

#### 5.3 TLD Zone Privacy (USS-20 + ZK)

```rust
pub fn register_tld_confidential(
    tld: &str,
    price_commitment: &G1Point,
    payment_proof: &ZKProof,
) -> Result<(), Error> {
    // Hide TLD registration price
    // Prove payment sufficient
    // Maintain public DNS records
}
```

### Success Criteria
- [ ] All 8 USS contracts have ZK-enabled methods
- [ ] Confidential transactions working (USS-1)
- [ ] Private identity verification (USS-2)
- [ ] ZK compliance checks (USS-30)
- [ ] Audit-ready documentation

---

## Technology Stack

### Core Libraries

| Component | Library | Reason |
|-----------|---------|--------|
| **Curve Operations** | `ark-bls12-381` | Production-grade, used by Aleo, Mina |
| **Proving System** | `ark-groth16` | Fastest verification, Zcash-proven |
| **Circuit DSL** | Custom (inspired by Circom) | Unykorn-specific compliance rules |
| **Transcript** | `merlin` | Fiat-Shamir with domain separation |
| **GPU Proving** | `bellman-cuda` | NVIDIA CUDA acceleration |
| **Hashing** | `blake2` | Fast, ZK-friendly |
| **Serialization** | `serde` + `bincode` | Efficient proof storage |

### Alternative: PLONK instead of Groth16

**Consideration:** PLONK has **universal trusted setup** (one-time, no circuit-specific setup)

**Trade-off:**
- Groth16: Faster verification (2 pairings), circuit-specific setup
- PLONK: Slower verification (3+ pairings), universal setup

**Recommendation:** Start with Groth16 (faster, proven), migrate to PLONK if universal setup becomes priority.

---

## Security Considerations

### Trusted Setup
Groth16 requires **toxic waste** ceremony:
- Multi-party computation (MPC)
- 100+ participants
- 1 honest participant sufficient

**Mitigation:** Use Perpetual Powers of Tau (existing Ethereum ceremony) or migrate to PLONK.

### Soundness vs Completeness
- **Soundness:** Invalid proofs cannot be accepted (guaranteed by pairing checks)
- **Completeness:** Valid proofs always verify (guaranteed by correct circuit compilation)

### Side-Channel Attacks
- Timing attacks on proof verification → use constant-time ops
- Power analysis on HSM devices → use secure enclaves

---

## Performance Targets

| Operation | Current | Target (Phase 5) |
|-----------|---------|------------------|
| **Proof Generation** | N/A (placeholder) | <2s (CPU), <500ms (GPU) |
| **Proof Verification** | <1ms (structural) | <50ms (real pairing) |
| **Batch Verification (100)** | N/A | <5s |
| **Circuit Compilation** | N/A | <10s |
| **Nullifier Check** | N/A | <1ms (hash table) |

---

## Budget Estimate

| Phase | Duration | Engineering | External Audits | Total |
|-------|----------|-------------|-----------------|-------|
| **Phase 1** | 2 months | $200K | - | $200K |
| **Phase 2** | 2 months | $200K | - | $200K |
| **Phase 3** | 2 months | $150K | - | $150K |
| **Phase 4** | 3 months | $250K | $100K (security audit) | $350K |
| **Phase 5** | 3 months | $300K | $150K (final audit) | $450K |
| **Total** | **12 months** | **$1.1M** | **$250K** | **$1.35M** |

---

## Next Immediate Steps

### Week 1-2: Foundation
1. Add `ark-bls12-381`, `ark-groth16`, `ark-ec`, `ark-ff` dependencies
2. Implement real `G1Point` and `G2Point` with curve operations
3. Implement real `verify_groth16()` with pairing checks
4. Test with known Groth16 proof vectors

### Week 3-4: Integration
5. Replace hash-based Pedersen with elliptic curve version
6. Add transcript engine (Fiat-Shamir)
7. Update USS-1 confidential_transfer to use real proofs
8. Update USS-2 verify_identity_zkp to use real proofs

### Month 2: Testing
9. Generate test circuits (simple arithmetic)
10. Prove + verify in USS-30 compliance checks
11. Performance benchmarking (1000 proofs)
12. Documentation update (README ZK section)

---

## Success Definition

**Unykorn ZK Engine v1.0 is production-ready when:**

✅ All USS contracts use cryptographically sound ZK proofs  
✅ Compliance circuits compiled and deployed  
✅ Nullifier registry prevents double-spending  
✅ Performance: 1000 proofs/day without bottleneck  
✅ Security audit complete (Trail of Bits or equivalent)  
✅ Institutional demo: confidential RWA settlement with ZK compliance  

---

**The roadmap is clear. The skeleton awaits its cryptographic soul.**
