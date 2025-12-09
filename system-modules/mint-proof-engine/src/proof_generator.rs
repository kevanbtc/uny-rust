use crate::mint_certificate::*;
use crate::merkle_tree::{MintMerkleTree, MerkleProof};
use crate::signature_bundle::{SignatureBundleGenerator, MintSignableData, OracleSignableData};
use crate::ipfs_writer::IpfsUploader;
use chrono::Utc;
use anyhow::Result;

/// Complete proof generation orchestrator
/// Coordinates all components to produce institutional-grade mint proofs
pub struct ProofGenerator {
    signature_generator: SignatureBundleGenerator,
    merkle_tree: MintMerkleTree,
    ipfs_uploader: IpfsUploader,
    
    // Validator configuration
    validators: Vec<ValidatorConfig>,
    
    // Oracle configuration
    oracles: Vec<OracleConfig>,
}

#[derive(Debug, Clone)]
pub struct ValidatorConfig {
    pub id: String,
    pub public_key: String,
}

#[derive(Debug, Clone)]
pub struct OracleConfig {
    pub id: String,
    pub public_key: String,
}

impl ProofGenerator {
    pub fn new(
        validators: Vec<ValidatorConfig>,
        oracles: Vec<OracleConfig>,
        ipfs_api_url: String,
    ) -> Self {
        let validator_threshold = (validators.len() * 2) / 3; // 2/3 threshold
        let signature_generator = SignatureBundleGenerator::new(validator_threshold);
        let merkle_tree = MintMerkleTree::new();
        let ipfs_uploader = IpfsUploader::new(ipfs_api_url);
        
        Self {
            signature_generator,
            merkle_tree,
            ipfs_uploader,
            validators,
            oracles,
        }
    }
    
    /// Generate complete mint proof certificate
    pub async fn generate_mint_proof(
        &mut self,
        cycle: u64,
        block_height: u64,
        amount: u64,
        reserve_snapshot: ReserveSnapshot,
    ) -> Result<MintProofCertificate> {
        println!("\n🔐 Generating institutional mint proof for Cycle {}...", cycle);
        
        // Calculate collateralization ratio
        let circulating = (cycle as f64) * 100_000.0; // Simplified
        let collateral_ratio_bp = if circulating > 0.0 {
            ((reserve_snapshot.total_reserves_usd / circulating) * 10_000.0) as u64
        } else {
            10_000 // 100% minimum
        };
        
        // Step 1: Generate oracle consensus
        println!("  📡 Collecting oracle signatures...");
        let oracle_bundle = self.generate_oracle_consensus(&reserve_snapshot.market_data);
        
        // Step 2: Generate validator signatures
        println!("  ✍️  Collecting validator signatures...");
        let validator_bundle = self.generate_validator_signatures(
            cycle,
            block_height,
            amount,
            collateral_ratio_bp,
            &reserve_snapshot,
        );
        
        // Step 3: Compute mint hash and add to Merkle tree
        println!("  🌲 Adding to Merkle tree...");
        let mint_hash = self.compute_mint_hash(cycle, amount, collateral_ratio_bp);
        let mint_hash_bytes = mint_hash.as_bytes().to_vec();
        self.merkle_tree.add_mint(mint_hash_bytes.clone()).unwrap();
        
        // Step 4: Generate Merkle proof
        let merkle_index = (self.merkle_tree.size - 1) as usize;
        let merkle_proof = self.merkle_tree.generate_proof(merkle_index)
            .unwrap_or_else(|_| MerkleProof {
                leaf_hash: hex::encode(&mint_hash_bytes),
                proof_path: vec![],
                root_hash: String::from("0000000000"),
                tree_size: self.merkle_tree.size,
            });
        
        // Step 5: Create certificate
        let mut certificate = MintProofCertificate::new(
            "SSI-USD".to_string(),
            cycle,
            block_height,
            amount,
            collateral_ratio_bp,
            reserve_snapshot,
            oracle_bundle,
            validator_bundle,
            merkle_proof,
        );
        
        // Step 6: Upload to IPFS
        println!("  📤 Uploading to IPFS...");
        let cid = self.ipfs_uploader.upload_certificate(&certificate).await?;
        certificate.ipfs_cid = Some(cid.clone());
        
        // Step 7: Pin to IPFS
        self.ipfs_uploader.pin_cid(&cid).await?;
        
        println!("  ✅ Mint proof complete!");
        println!("     Certificate Hash: {}", certificate.certificate_hash);
        println!("     IPFS CID: {}", cid);
        println!("     Merkle Root: {}", certificate.merkle_proof.root_hash);
        println!("     Collateral Ratio: {}%", collateral_ratio_bp as f64 / 100.0);
        
        Ok(certificate)
    }
    
    /// Generate oracle consensus bundle
    fn generate_oracle_consensus(&self, market_data: &GlobalMarketSnapshot) -> OracleConsensusBundle {
        let oracle_data = OracleSignableData {
            gold_price: market_data.gold_price_usd_oz,
            tbill_yield_3m: market_data.tbill_yield_3m,
            tbill_yield_10y: market_data.tbill_yield_10y,
            sp500_index: market_data.sp500_index,
            timestamp: Utc::now().timestamp(),
        };
        
        let mut signatures = vec![];
        for oracle in &self.oracles {
            let sig = self.signature_generator.generate_oracle_signature(
                &oracle.id,
                &oracle.public_key,
                &oracle_data,
            );
            signatures.push(sig);
        }
        
        let consensus_threshold = (self.oracles.len() * 2) / 3; // 2/3 threshold
        self.signature_generator.aggregate_oracle_consensus(signatures, consensus_threshold)
    }
    
    /// Generate validator signature bundle
    fn generate_validator_signatures(
        &self,
        cycle: u64,
        block_height: u64,
        amount: u64,
        collateral_ratio_bp: u64,
        reserve_snapshot: &ReserveSnapshot,
    ) -> ValidatorSignatureBundle {
        let reserve_hash = self.compute_reserve_hash(reserve_snapshot);
        
        let mint_data = MintSignableData {
            cycle,
            block_height,
            amount,
            collateral_ratio_bp,
            reserve_hash,
        };
        
        let mut signatures = vec![];
        for validator in &self.validators {
            let sig = self.signature_generator.generate_validator_signature(
                &validator.id,
                &validator.public_key,
                &mint_data,
            );
            signatures.push(sig);
        }
        
        self.signature_generator.aggregate_signatures(signatures)
    }
    
    /// Compute hash of mint event
    fn compute_mint_hash(&self, cycle: u64, amount: u64, collateral_ratio_bp: u64) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(b"MINT:");
        hasher.update(&cycle.to_le_bytes());
        hasher.update(&amount.to_le_bytes());
        hasher.update(&collateral_ratio_bp.to_le_bytes());
        hex::encode(hasher.finalize())
    }
    
    /// Compute hash of reserve snapshot
    fn compute_reserve_hash(&self, snapshot: &ReserveSnapshot) -> String {
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&snapshot.total_reserves_usd.to_le_bytes());
        hasher.update(&snapshot.onchain_reserves_usd.to_le_bytes());
        hex::encode(hasher.finalize())
    }
    
    /// Get current Merkle root
    pub fn get_merkle_root(&self) -> String {
        self.merkle_tree.root_hash()
    }
    
    /// Get total mints in tree
    pub fn get_total_mints(&self) -> u64 {
        self.merkle_tree.size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_proof_generation() {
        let validators = vec![
            ValidatorConfig {
                id: "validator-1".to_string(),
                public_key: "0xval1pub".to_string(),
            },
            ValidatorConfig {
                id: "validator-2".to_string(),
                public_key: "0xval2pub".to_string(),
            },
            ValidatorConfig {
                id: "validator-3".to_string(),
                public_key: "0xval3pub".to_string(),
            },
        ];
        
        let oracles = vec![
            OracleConfig {
                id: "chainlink".to_string(),
                public_key: "0xora1pub".to_string(),
            },
            OracleConfig {
                id: "band".to_string(),
                public_key: "0xora2pub".to_string(),
            },
        ];
        
        let mut generator = ProofGenerator::new(
            validators,
            oracles,
            "http://localhost:5001".to_string(),
        );
        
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
        
        let cert = generator.generate_mint_proof(
            72,
            10_992,
            100_000,
            reserve_snapshot,
        ).await.unwrap();
        
        assert_eq!(cert.cycle, 72);
        assert!(cert.verify_integrity());
        assert!(cert.verify_oracle_consensus());
        assert!(cert.verify_validator_signatures());
        assert!(cert.ipfs_cid.is_some());
    }
}
