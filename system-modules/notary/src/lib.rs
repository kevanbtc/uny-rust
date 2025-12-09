/// Notary Module - On-Chain Legal Certificate Ledger
/// 
/// This module provides sovereign notarization services:
/// - Certificate minting (legal documents, contracts, compliance receipts)
/// - Permanent anchoring (Arweave/Bundlr/IPFS)
/// - Multi-jurisdiction support
/// - Digital signature tracking
/// - Proof-of-funds certification
/// 
/// **Core Use Cases:**
/// 1. Proof-of-Funds Certificates (PoF)
/// 2. Contract Notarization
/// 3. Compliance Receipt Anchoring
/// 4. Legal Document Timestamping
/// 5. IP Registration Proofs

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::Utc;
use sha2::{Sha256, Digest};
use hex;

#[cfg(feature = "persistence")]
use sqlx::{PgPool, Row};

/// Jurisdiction codes for legal compliance
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Jurisdiction {
    Global,
    US,
    EU,
    UK,
    CA,  // Canada
    AU,  // Australia
    SG,  // Singapore
    CH,  // Switzerland
    Custom(String),
}

impl Jurisdiction {
    pub fn code(&self) -> String {
        match self {
            Jurisdiction::Global => "GLB".to_string(),
            Jurisdiction::US => "USA".to_string(),
            Jurisdiction::EU => "EUR".to_string(),
            Jurisdiction::UK => "GBR".to_string(),
            Jurisdiction::CA => "CAN".to_string(),
            Jurisdiction::AU => "AUS".to_string(),
            Jurisdiction::SG => "SGP".to_string(),
            Jurisdiction::CH => "CHE".to_string(),
            Jurisdiction::Custom(code) => code.clone(),
        }
    }
}

/// Certificate types supported by the notary
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CertificateType {
    /// Proof of Funds - Instant liquidity verification
    ProofOfFunds,
    /// Contract notarization - Legal agreements
    Contract,
    /// Compliance receipt - Regulatory filings
    ComplianceReceipt,
    /// IP registration - Patents, trademarks, trade secrets
    IntellectualProperty,
    /// General document - Timestamped record
    Document,
    /// Custom certificate type
    Custom(String),
}

/// Certificate status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CertificateStatus {
    Active,
    Revoked,
    Expired,
    Pending,
}

/// On-chain certificate record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Certificate {
    /// Unique certificate ID (monotonically increasing)
    pub id: u64,
    
    /// Owner identity ID
    pub owner: String,
    
    /// Certificate type
    pub cert_type: CertificateType,
    
    /// Metadata hash (SHA256 of complete document)
    pub metadata_hash: String,
    
    /// Arweave transaction ID (permanent storage)
    pub arweave_tx: Option<String>,
    
    /// Bundlr transaction ID (fast permanent storage)
    pub bundlr_tx: Option<String>,
    
    /// IPFS CID (decentralized storage)
    pub ipfs_cid: Option<String>,
    
    /// Block timestamp (Unix epoch seconds)
    pub timestamp: u64,
    
    /// Jurisdiction code
    pub jurisdiction: Jurisdiction,
    
    /// Digital signature authorities (identity IDs)
    pub signers: Vec<String>,
    
    /// Legal compliance checksum
    pub compliance_hash: String,
    
    /// Certificate status
    pub status: CertificateStatus,
    
    /// Optional metadata JSON
    pub metadata_json: Option<String>,
    
    /// Expiration timestamp (if applicable)
    pub expires_at: Option<u64>,
}

impl Certificate {
    /// Verify certificate integrity
    pub fn verify_integrity(&self, expected_hash: &str) -> bool {
        self.metadata_hash == expected_hash
    }
    
    /// Check if certificate is expired
    pub fn is_expired(&self) -> bool {
        if let Some(expiry) = self.expires_at {
            let now = Utc::now().timestamp() as u64;
            now > expiry
        } else {
            false
        }
    }
    
    /// Check if certificate is valid
    pub fn is_valid(&self) -> bool {
        matches!(self.status, CertificateStatus::Active) && !self.is_expired()
    }
    
    /// Generate unique certificate fingerprint
    pub fn fingerprint(&self) -> String {
        let data = format!(
            "{}:{}:{}:{}",
            self.id,
            self.owner,
            self.metadata_hash,
            self.timestamp
        );
        
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hex::encode(hasher.finalize())
    }
}

/// Notary ledger - Certificate registry
pub struct NotaryLedger {
    certificates: HashMap<u64, Certificate>,
    next_id: u64,
    owner_index: HashMap<String, Vec<u64>>,  // owner -> cert_ids
    type_index: HashMap<String, Vec<u64>>,    // cert_type -> cert_ids
}

impl NotaryLedger {
    pub fn new() -> Self {
        Self {
            certificates: HashMap::new(),
            next_id: 1,
            owner_index: HashMap::new(),
            type_index: HashMap::new(),
        }
    }
    
    /// Mint new certificate (core notarization function)
    pub fn mint_certificate(
        &mut self,
        owner: String,
        cert_type: CertificateType,
        metadata_hash: String,
        arweave_tx: Option<String>,
        bundlr_tx: Option<String>,
        ipfs_cid: Option<String>,
        jurisdiction: Jurisdiction,
        signers: Vec<String>,
        metadata_json: Option<String>,
        expires_at: Option<u64>,
    ) -> Result<Certificate> {
        let certificate_id = self.next_id;
        self.next_id += 1;
        
        let timestamp = Utc::now().timestamp() as u64;
        
        // Generate compliance hash
        let compliance_data = format!(
            "{}:{}:{}:{}",
            certificate_id,
            metadata_hash,
            jurisdiction.code(),
            timestamp
        );
        let mut hasher = Sha256::new();
        hasher.update(compliance_data.as_bytes());
        let compliance_hash = hex::encode(hasher.finalize());
        
        let cert = Certificate {
            id: certificate_id,
            owner: owner.clone(),
            cert_type: cert_type.clone(),
            metadata_hash,
            arweave_tx,
            bundlr_tx,
            ipfs_cid,
            timestamp,
            jurisdiction,
            signers,
            compliance_hash,
            status: CertificateStatus::Active,
            metadata_json,
            expires_at,
        };
        
        // Store certificate
        self.certificates.insert(certificate_id, cert.clone());
        
        // Update owner index
        self.owner_index
            .entry(owner)
            .or_insert_with(Vec::new)
            .push(certificate_id);
        
        // Update type index
        let type_key = format!("{:?}", cert_type);
        self.type_index
            .entry(type_key)
            .or_insert_with(Vec::new)
            .push(certificate_id);
        
        Ok(cert)
    }
    
    /// Get certificate by ID
    pub fn get_certificate(&self, id: u64) -> Option<&Certificate> {
        self.certificates.get(&id)
    }
    
    /// List certificates by owner
    pub fn get_certificates_by_owner(&self, owner: &str) -> Vec<&Certificate> {
        if let Some(cert_ids) = self.owner_index.get(owner) {
            cert_ids
                .iter()
                .filter_map(|id| self.certificates.get(id))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// List certificates by type
    pub fn get_certificates_by_type(&self, cert_type: &CertificateType) -> Vec<&Certificate> {
        let type_key = format!("{:?}", cert_type);
        if let Some(cert_ids) = self.type_index.get(&type_key) {
            cert_ids
                .iter()
                .filter_map(|id| self.certificates.get(id))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Revoke certificate
    pub fn revoke_certificate(&mut self, id: u64) -> Result<()> {
        let cert = self.certificates.get_mut(&id)
            .ok_or_else(|| anyhow::anyhow!("Certificate {} not found", id))?;
        
        cert.status = CertificateStatus::Revoked;
        Ok(())
    }
    
    /// Total certificates minted
    pub fn total_certificates(&self) -> u64 {
        self.certificates.len() as u64
    }
    
    /// Verify certificate exists and is valid
    pub fn verify_certificate(&self, id: u64, expected_hash: &str) -> Result<bool> {
        let cert = self.get_certificate(id)
            .ok_or_else(|| anyhow::anyhow!("Certificate {} not found", id))?;
        
        Ok(cert.verify_integrity(expected_hash) && cert.is_valid())
    }
}

// ===== Database Persistence (Optional) =====

#[cfg(feature = "persistence")]
impl NotaryLedger {
    /// Save certificate to Postgres
    pub async fn save_certificate(
        &self,
        cert_id: u64,
        db_pool: &PgPool,
    ) -> Result<()> {
        let cert = self.get_certificate(cert_id)
            .ok_or_else(|| anyhow::anyhow!("Certificate {} not found", cert_id))?;
        
        let cert_json = serde_json::to_value(cert)?;
        
        sqlx::query(
            "INSERT INTO notary_certificates (cert_id, owner, cert_type, metadata_hash, arweave_tx, bundlr_tx, ipfs_cid, jurisdiction, timestamp, compliance_hash, status, cert_data, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, NOW())
             ON CONFLICT (cert_id)
             DO UPDATE SET cert_data = $12, updated_at = NOW()"
        )
        .bind(cert.id as i64)
        .bind(&cert.owner)
        .bind(format!("{:?}", cert.cert_type))
        .bind(&cert.metadata_hash)
        .bind(&cert.arweave_tx)
        .bind(&cert.bundlr_tx)
        .bind(&cert.ipfs_cid)
        .bind(cert.jurisdiction.code())
        .bind(cert.timestamp as i64)
        .bind(&cert.compliance_hash)
        .bind(format!("{:?}", cert.status))
        .bind(cert_json)
        .execute(db_pool)
        .await?;
        
        Ok(())
    }
    
    /// Load certificate from Postgres
    pub async fn load_certificate(
        &mut self,
        cert_id: u64,
        db_pool: &PgPool,
    ) -> Result<Option<Certificate>> {
        let row = sqlx::query(
            "SELECT cert_data FROM notary_certificates WHERE cert_id = $1"
        )
        .bind(cert_id as i64)
        .fetch_optional(db_pool)
        .await?;
        
        if let Some(row) = row {
            let cert_data: serde_json::Value = row.try_get("cert_data")?;
            let cert: Certificate = serde_json::from_value(cert_data)?;
            
            self.certificates.insert(cert_id, cert.clone());
            Ok(Some(cert))
        } else {
            Ok(None)
        }
    }
}

impl Default for NotaryLedger {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mint_proof_of_funds_certificate() {
        let mut ledger = NotaryLedger::new();
        
        let cert = ledger.mint_certificate(
            "investor_001.funds".to_string(),
            CertificateType::ProofOfFunds,
            "abc123hash".to_string(),
            Some("arweave_tx_001".to_string()),
            Some("bundlr_tx_001".to_string()),
            None,
            Jurisdiction::US,
            vec!["notary_1".to_string()],
            Some(r#"{"amount_usd": 1000000, "liquid": true}"#.to_string()),
            Some(Utc::now().timestamp() as u64 + 86400), // 24 hour expiry
        ).unwrap();
        
        assert_eq!(cert.id, 1);
        assert_eq!(cert.owner, "investor_001.funds");
        assert!(matches!(cert.cert_type, CertificateType::ProofOfFunds));
        assert!(cert.is_valid());
    }
    
    #[test]
    fn test_certificate_revocation() {
        let mut ledger = NotaryLedger::new();
        
        let cert = ledger.mint_certificate(
            "user_1".to_string(),
            CertificateType::Document,
            "hash123".to_string(),
            None,
            None,
            None,
            Jurisdiction::Global,
            vec![],
            None,
            None,
        ).unwrap();
        
        assert!(cert.is_valid());
        
        ledger.revoke_certificate(cert.id).unwrap();
        
        let revoked_cert = ledger.get_certificate(cert.id).unwrap();
        assert!(!revoked_cert.is_valid());
    }
    
    #[test]
    fn test_owner_indexing() {
        let mut ledger = NotaryLedger::new();
        
        ledger.mint_certificate(
            "alice".to_string(),
            CertificateType::Contract,
            "hash1".to_string(),
            None,
            None,
            None,
            Jurisdiction::US,
            vec![],
            None,
            None,
        ).unwrap();
        
        ledger.mint_certificate(
            "alice".to_string(),
            CertificateType::ProofOfFunds,
            "hash2".to_string(),
            None,
            None,
            None,
            Jurisdiction::EU,
            vec![],
            None,
            None,
        ).unwrap();
        
        let alice_certs = ledger.get_certificates_by_owner("alice");
        assert_eq!(alice_certs.len(), 2);
    }
    
    #[test]
    fn test_certificate_fingerprint() {
        let mut ledger = NotaryLedger::new();
        
        let cert = ledger.mint_certificate(
            "test_user".to_string(),
            CertificateType::Document,
            "content_hash".to_string(),
            None,
            None,
            None,
            Jurisdiction::Global,
            vec![],
            None,
            None,
        ).unwrap();
        
        let fingerprint = cert.fingerprint();
        assert!(fingerprint.len() == 64); // SHA256 hex string
    }
}
