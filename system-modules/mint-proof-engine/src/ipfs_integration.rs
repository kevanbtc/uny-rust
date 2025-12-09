/// Real IPFS Integration using ipfs-api-backend-hyper
/// Production-grade IPFS uploads replacing simulated CID generation

use anyhow::{Result, Context};
use ipfs_api_backend_hyper::{IpfsApi, IpfsClient, TryFromUri};
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use futures::TryStreamExt;

/// IPFS upload manager
pub struct IpfsUploadManager {
    client: IpfsClient,
    gateway_url: String,
}

impl IpfsUploadManager {
    /// Create new IPFS manager (connects to local node by default)
    pub fn new() -> Result<Self> {
        Self::with_config("http://127.0.0.1:5001", "https://ipfs.io/ipfs")
    }
    
    /// Create with custom IPFS node and gateway URLs
    pub fn with_config(node_url: &str, gateway_url: &str) -> Result<Self> {
        let client = IpfsClient::from_str(node_url)
            .context("Failed to create IPFS client")?;
        
        Ok(Self {
            client,
            gateway_url: gateway_url.to_string(),
        })
    }
    
    /// Upload certificate data to IPFS (returns real CID)
    pub async fn upload_certificate(&self, certificate_data: &[u8]) -> Result<IpfsUploadResult> {
        // Upload to IPFS (real network upload)
        // Need to own the data for the async operation
        let data_owned = certificate_data.to_vec();
        let reader = Cursor::new(data_owned);
        let response = self.client
            .add(reader)
            .await
            .context("IPFS upload failed")?;
        
        let cid = response.hash;
        let size_str = response.size;
        let size = size_str.parse::<u64>().unwrap_or(0);
        
        // Construct gateway URL for browser access
        let gateway_link = format!("{}/{}", self.gateway_url, cid);
        
        Ok(IpfsUploadResult {
            cid,
            size,
            gateway_url: gateway_link,
        })
    }
    
    /// Upload JSON metadata to IPFS
    pub async fn upload_metadata<T: Serialize>(&self, metadata: &T) -> Result<IpfsUploadResult> {
        let json_bytes = serde_json::to_vec_pretty(metadata)
            .context("Failed to serialize metadata")?;
        
        self.upload_certificate(&json_bytes).await
    }
    
    /// Verify connectivity to IPFS node
    pub async fn verify_connectivity(&self) -> Result<IpfsNodeInfo> {
        let version = self.client
            .version()
            .await
            .context("Failed to connect to IPFS node")?;
        
        Ok(IpfsNodeInfo {
            version: version.version,
            commit: version.commit,
            repo: version.repo,
        })
    }
    
    /// Retrieve content from IPFS (for verification)
    pub async fn retrieve_content(&self, cid: &str) -> Result<Vec<u8>> {
        let mut content = Vec::new();
        
        let stream = self.client
            .cat(cid)
            .map_ok(|chunk| chunk.to_vec())
            .try_collect::<Vec<_>>()
            .await
            .context("Failed to retrieve content from IPFS")?;
        
        for chunk in stream {
            content.extend_from_slice(&chunk);
        }
        
        Ok(content)
    }
}

/// Result from IPFS upload
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpfsUploadResult {
    pub cid: String,           // Content Identifier (e.g., "QmXxx...")
    pub size: u64,             // Size in bytes
    pub gateway_url: String,   // Browser-accessible URL
}

/// IPFS node information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpfsNodeInfo {
    pub version: String,
    pub commit: String,
    pub repo: String,
}

/// Certificate metadata for IPFS storage
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintCertificateMetadata {
    pub certificate_id: String,
    pub mint_timestamp: i64,
    pub merkle_root: String,
    pub bls_signature: String,
    pub validator_count: usize,
    pub certificate_data_cid: Option<String>,  // CID of the actual certificate
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    #[ignore] // Requires running IPFS node
    async fn test_ipfs_connectivity() {
        let manager = IpfsUploadManager::new().unwrap();
        let info = manager.verify_connectivity().await.unwrap();
        println!("IPFS Node: {} ({})", info.version, info.commit);
        assert!(!info.version.is_empty());
    }
    
    #[tokio::test]
    #[ignore] // Requires running IPFS node
    async fn test_ipfs_upload() {
        let manager = IpfsUploadManager::new().unwrap();
        let test_data = b"UNYKORN Mint Certificate - Test";
        
        let result = manager.upload_certificate(test_data).await.unwrap();
        
        println!("Uploaded to IPFS:");
        println!("  CID: {}", result.cid);
        println!("  Size: {} bytes", result.size);
        println!("  Gateway: {}", result.gateway_url);
        
        assert!(result.cid.starts_with("Qm") || result.cid.starts_with("bafy"));
        assert_eq!(result.size as usize, test_data.len());
    }
    
    #[tokio::test]
    #[ignore] // Requires running IPFS node
    async fn test_ipfs_metadata_upload() {
        let manager = IpfsUploadManager::new().unwrap();
        
        let metadata = MintCertificateMetadata {
            certificate_id: "CERT-123456".to_string(),
            mint_timestamp: 1234567890,
            merkle_root: "0xabcdef...".to_string(),
            bls_signature: "0x123456...".to_string(),
            validator_count: 5,
            certificate_data_cid: None,
        };
        
        let result = manager.upload_metadata(&metadata).await.unwrap();
        
        println!("Metadata CID: {}", result.cid);
        assert!(result.cid.len() > 0);
    }
    
    #[tokio::test]
    #[ignore] // Requires running IPFS node
    async fn test_ipfs_retrieve() {
        let manager = IpfsUploadManager::new().unwrap();
        let test_data = b"Test retrieval content";
        
        // Upload first
        let upload_result = manager.upload_certificate(test_data).await.unwrap();
        
        // Retrieve and verify
        let retrieved = manager.retrieve_content(&upload_result.cid).await.unwrap();
        assert_eq!(retrieved, test_data);
    }
}
