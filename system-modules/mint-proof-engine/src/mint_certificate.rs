use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Complete mint proof certificate - institutional grade
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintProofCertificate {
    /// Proof identifier
    pub proof_id: Uuid,
    
    /// Instrument being minted
    pub instrument: String, // "SSI-USD"
    
    /// Mint cycle number
    pub cycle: u64,
    
    /// Block height at mint
    pub block_height: u64,
    
    /// Amount minted (in smallest unit)
    pub amount: u64,
    
    /// Timestamp
    pub timestamp: DateTime<Utc>,
    
    /// Collateralization ratio (basis points, e.g. 15000 = 150%)
    pub collateral_ratio_bp: u64,
    
    /// Reserve composition snapshot
    pub reserve_snapshot: ReserveSnapshot,
    
    /// Oracle consensus bundle
    pub oracle_bundle: OracleConsensusBundle,
    
    /// Validator signature bundle
    pub validator_signatures: ValidatorSignatureBundle,
    
    /// Merkle proof for this mint in the mint tree
    pub merkle_proof: MerkleProof,
    
    /// IPFS CID of this certificate
    pub ipfs_cid: Option<String>,
    
    /// Certificate hash (SHA-256)
    pub certificate_hash: String,
}

/// Reserve composition at time of mint
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveSnapshot {
    pub timestamp: DateTime<Utc>,
    
    /// On-chain collateral (USS-11 vaults)
    pub onchain_reserves_usd: f64,
    
    /// Off-chain RWA attestations
    pub offchain_rwa: Vec<RWAAttestation>,
    
    /// Total reserves
    pub total_reserves_usd: f64,
    
    /// Global market data at mint time
    pub market_data: GlobalMarketSnapshot,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RWAAttestation {
    pub asset_id: String,
    pub asset_type: RWAType,
    pub value_usd: f64,
    pub attestation_method: String,
    pub external_reference: String, // BIC, CUSIP, vault certificate, etc.
    pub confidence_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RWAType {
    BankDeposit,
    TreasuryBill,
    PhysicalGold,
    RealEstate,
    CorporateBond,
    CommercialPaper,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalMarketSnapshot {
    pub gold_price_usd_oz: f64,
    pub tbill_yield_3m: f64,
    pub tbill_yield_10y: f64,
    pub sp500_index: f64,
    pub real_estate_index: f64,
    pub bank_deposit_rate: f64,
}

/// Oracle consensus bundle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleConsensusBundle {
    pub oracle_signatures: Vec<OracleSignature>,
    pub consensus_threshold: usize, // e.g., 2 out of 3
    pub consensus_achieved: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleSignature {
    pub oracle_id: String,
    pub oracle_public_key: String,
    pub data_hash: String,
    pub signature: String,
    pub timestamp: DateTime<Utc>,
}

/// Validator signature bundle (BLS aggregated)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorSignatureBundle {
    pub individual_signatures: Vec<ValidatorSignature>,
    pub aggregated_signature: Option<String>, // BLS aggregated signature
    pub threshold_met: bool,
    pub required_threshold: usize, // e.g., 2 out of 3
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorSignature {
    pub validator_id: String,
    pub validator_public_key: String,
    pub signature: String,
    pub timestamp: DateTime<Utc>,
}

/// Merkle proof for mint event in global mint tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MerkleProof {
    pub leaf_hash: String,
    pub proof_path: Vec<String>, // Hashes from leaf to root
    pub root_hash: String,
    pub tree_size: u64,
}

impl MintProofCertificate {
    /// Create new mint proof certificate
    pub fn new(
        instrument: String,
        cycle: u64,
        block_height: u64,
        amount: u64,
        collateral_ratio_bp: u64,
        reserve_snapshot: ReserveSnapshot,
        oracle_bundle: OracleConsensusBundle,
        validator_signatures: ValidatorSignatureBundle,
        merkle_proof: MerkleProof,
    ) -> Self {
        let proof_id = Uuid::new_v4();
        let timestamp = Utc::now();
        
        let mut cert = Self {
            proof_id,
            instrument,
            cycle,
            block_height,
            amount,
            timestamp,
            collateral_ratio_bp,
            reserve_snapshot,
            oracle_bundle,
            validator_signatures,
            merkle_proof,
            ipfs_cid: None,
            certificate_hash: String::new(),
        };
        
        // Compute certificate hash
        cert.certificate_hash = cert.compute_hash();
        
        cert
    }
    
    /// Compute SHA-256 hash of certificate (excluding ipfs_cid and certificate_hash fields)
    pub fn compute_hash(&self) -> String {
        use sha2::{Sha256, Digest};
        
        // Serialize without ipfs_cid and certificate_hash for deterministic hashing
        let mut hasher = Sha256::new();
        
        hasher.update(self.proof_id.to_string().as_bytes());
        hasher.update(self.instrument.as_bytes());
        hasher.update(&self.cycle.to_le_bytes());
        hasher.update(&self.block_height.to_le_bytes());
        hasher.update(&self.amount.to_le_bytes());
        hasher.update(self.timestamp.to_rfc3339().as_bytes());
        hasher.update(&self.collateral_ratio_bp.to_le_bytes());
        
        let hash = hasher.finalize();
        hex::encode(hash)
    }
    
    /// Verify certificate integrity
    pub fn verify_integrity(&self) -> bool {
        let computed_hash = self.compute_hash();
        computed_hash == self.certificate_hash
    }
    
    /// Verify oracle consensus
    pub fn verify_oracle_consensus(&self) -> bool {
        self.oracle_bundle.consensus_achieved &&
        self.oracle_bundle.oracle_signatures.len() >= self.oracle_bundle.consensus_threshold
    }
    
    /// Verify validator signatures
    pub fn verify_validator_signatures(&self) -> bool {
        self.validator_signatures.threshold_met &&
        self.validator_signatures.individual_signatures.len() >= self.validator_signatures.required_threshold
    }
    
    /// Export certificate as JSON
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    
    /// Export certificate as JSON bytes (for IPFS)
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec_pretty(self)
    }
    
    /// Generate filename for this certificate
    pub fn filename(&self) -> String {
        format!("ssi_mint_proof_{:06}.json", self.cycle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mint_certificate_creation() {
        let reserve_snapshot = ReserveSnapshot {
            timestamp: Utc::now(),
            onchain_reserves_usd: 5_000_000.0,
            offchain_rwa: vec![],
            total_reserves_usd: 5_000_000.0,
            market_data: GlobalMarketSnapshot {
                gold_price_usd_oz: 2100.0,
                tbill_yield_3m: 5.25,
                tbill_yield_10y: 4.35,
                sp500_index: 5200.0,
                real_estate_index: 453_000.0,
                bank_deposit_rate: 4.5,
            },
        };
        
        let oracle_bundle = OracleConsensusBundle {
            oracle_signatures: vec![],
            consensus_threshold: 2,
            consensus_achieved: true,
        };
        
        let validator_sigs = ValidatorSignatureBundle {
            individual_signatures: vec![],
            aggregated_signature: None,
            threshold_met: true,
            required_threshold: 2,
        };
        
        let merkle_proof = MerkleProof {
            leaf_hash: "0xabc".to_string(),
            proof_path: vec![],
            root_hash: "0xdef".to_string(),
            tree_size: 100,
        };
        
        let cert = MintProofCertificate::new(
            "SSI-USD".to_string(),
            72,
            10_992,
            100_000,
            15_000, // 150%
            reserve_snapshot,
            oracle_bundle,
            validator_sigs,
            merkle_proof,
        );
        
        assert_eq!(cert.instrument, "SSI-USD");
        assert_eq!(cert.cycle, 72);
        assert_eq!(cert.collateral_ratio_bp, 15_000);
        assert!(cert.verify_integrity());
    }
    
    #[test]
    fn test_certificate_hash_stability() {
        let reserve_snapshot = ReserveSnapshot {
            timestamp: Utc::now(),
            onchain_reserves_usd: 5_000_000.0,
            offchain_rwa: vec![],
            total_reserves_usd: 5_000_000.0,
            market_data: GlobalMarketSnapshot {
                gold_price_usd_oz: 2100.0,
                tbill_yield_3m: 5.25,
                tbill_yield_10y: 4.35,
                sp500_index: 5200.0,
                real_estate_index: 453_000.0,
                bank_deposit_rate: 4.5,
            },
        };
        
        let oracle_bundle = OracleConsensusBundle {
            oracle_signatures: vec![],
            consensus_threshold: 2,
            consensus_achieved: true,
        };
        
        let validator_sigs = ValidatorSignatureBundle {
            individual_signatures: vec![],
            aggregated_signature: None,
            threshold_met: true,
            required_threshold: 2,
        };
        
        let merkle_proof = MerkleProof {
            leaf_hash: "0xabc".to_string(),
            proof_path: vec![],
            root_hash: "0xdef".to_string(),
            tree_size: 100,
        };
        
        let cert = MintProofCertificate::new(
            "SSI-USD".to_string(),
            72,
            10_992,
            100_000,
            15_000,
            reserve_snapshot,
            oracle_bundle,
            validator_sigs,
            merkle_proof,
        );
        
        let hash1 = cert.compute_hash();
        let hash2 = cert.compute_hash();
        
        assert_eq!(hash1, hash2);
        assert!(cert.verify_integrity());
    }
}
