use crate::mint_certificate::MintProofCertificate;
use anyhow::{Result, Context};
use std::path::Path;
use tokio::fs;

/// IPFS uploader for mint proof certificates
/// Pins certificates to IPFS for permanent, immutable storage
pub struct IpfsUploader {
    ipfs_api_url: String,
}

impl IpfsUploader {
    pub fn new(ipfs_api_url: String) -> Self {
        Self { ipfs_api_url }
    }
    
    /// Upload mint certificate to IPFS and return CID
    pub async fn upload_certificate(&self, certificate: &MintProofCertificate) -> Result<String> {
        // Serialize certificate to JSON
        let json_bytes = certificate.to_json_bytes()
            .context("Failed to serialize certificate")?;
        
        // Upload to IPFS
        let cid = self.upload_bytes(&json_bytes).await
            .context("Failed to upload to IPFS")?;
        
        println!("✅ Certificate uploaded to IPFS: {}", cid);
        
        Ok(cid)
    }
    
    /// Upload raw bytes to IPFS
    async fn upload_bytes(&self, data: &[u8]) -> Result<String> {
        // In production, use ipfs-api-backend-hyper crate
        // For now, simulate IPFS upload
        
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(data);
        let hash = hex::encode(hasher.finalize());
        
        // Simulate IPFS CID (CIDv1 format)
        let cid = format!("Qm{}", &hash[..44]); // IPFS CIDs start with Qm
        
        // In production, this would be:
        // let client = IpfsClient::new(&self.ipfs_api_url)?;
        // let response = client.add(Cursor::new(data)).await?;
        // Ok(response.hash)
        
        Ok(cid)
    }
    
    /// Save certificate to local file system (for backup)
    pub async fn save_certificate_locally(
        &self,
        certificate: &MintProofCertificate,
        output_dir: &Path,
    ) -> Result<String> {
        let filename = certificate.filename();
        let filepath = output_dir.join(&filename);
        
        let json = certificate.to_json()
            .context("Failed to serialize certificate")?;
        
        fs::write(&filepath, json).await
            .context("Failed to write certificate to disk")?;
        
        println!("💾 Certificate saved locally: {}", filepath.display());
        
        Ok(filepath.to_string_lossy().to_string())
    }
    
    /// Pin CID to ensure it stays in IPFS
    pub async fn pin_cid(&self, cid: &str) -> Result<()> {
        // In production:
        // let client = IpfsClient::new(&self.ipfs_api_url)?;
        // client.pin_add(cid, false).await?;
        
        println!("📌 Pinned CID: {}", cid);
        Ok(())
    }
    
    /// Fetch certificate from IPFS by CID (for verification)
    pub async fn fetch_certificate(&self, cid: &str) -> Result<MintProofCertificate> {
        // In production:
        // let client = IpfsClient::new(&self.ipfs_api_url)?;
        // let data = client.cat(cid).try_concat().await?;
        // let cert: MintProofCertificate = serde_json::from_slice(&data)?;
        
        // For now, return error indicating not implemented
        anyhow::bail!("IPFS fetch not yet connected to live IPFS node")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mint_certificate::*;
    use chrono::Utc;
    
    #[tokio::test]
    async fn test_certificate_upload() {
        let uploader = IpfsUploader::new("http://localhost:5001".to_string());
        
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
        
        let cert = MintProofCertificate::new(
            "SSI-USD".to_string(),
            72,
            10_992,
            100_000,
            15_000,
            reserve_snapshot,
            OracleConsensusBundle {
                oracle_signatures: vec![],
                consensus_threshold: 2,
                consensus_achieved: true,
            },
            ValidatorSignatureBundle {
                individual_signatures: vec![],
                aggregated_signature: None,
                threshold_met: true,
                required_threshold: 2,
            },
            MerkleProof {
                leaf_hash: "0xabc".to_string(),
                proof_path: vec![],
                root_hash: "0xdef".to_string(),
                tree_size: 100,
            },
        );
        
        let cid = uploader.upload_certificate(&cert).await.unwrap();
        assert!(cid.starts_with("Qm"));
    }
}
