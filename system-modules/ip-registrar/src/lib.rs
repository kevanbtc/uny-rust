/// IP Registrar Module - Sovereign Intellectual Property Lockbox
/// 
/// This module provides on-chain intellectual property registration:
/// - Patents, Trademarks, Trade Secrets
/// - Proprietary Code & Algorithms
/// - Smart Contracts & API Designs
/// - AI Models & Training Data
/// - Brand Assets & Domain Names
/// - Database Schemas & System Architectures
/// 
/// **Core Features:**
/// 1. Permanent IP registration on-chain
/// 2. Cryptographic proof of prior art
/// 3. Chain of custody tracking
/// 4. Licensing rights management
/// 5. Derivative work permissions
/// 6. Appraisal value tracking
/// 7. Usage rights enforcement

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::Utc;
use sha2::{Sha256, Digest};
use hex;

#[cfg(feature = "persistence")]
use sqlx::{PgPool, Row};

/// Intellectual property types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum IpType {
    /// Patent claim or filing
    Patent,
    /// Registered trademark
    Trademark,
    /// Service mark
    ServiceMark,
    /// Trade secret (confidential business info)
    TradeSecret,
    /// Design document or specification
    DesignDocument,
    /// Smart contract code
    SmartContract,
    /// Algorithm or mathematical formula
    Algorithm,
    /// Brand asset (logo, identity system)
    BrandAsset,
    /// Domain name or TLD package
    DomainName,
    /// Layer-1 blockchain architecture
    BlockchainArchitecture,
    /// Tokenomics model
    TokenomicsModel,
    /// AI/ML model weights and architecture
    AIModel,
    /// Training dataset
    TrainingData,
    /// Compliance logic or regulatory system
    ComplianceSystem,
    /// Deployment script or infrastructure code
    DeploymentScript,
    /// API design or protocol specification
    APIDesign,
    /// Database schema
    DatabaseSchema,
    /// Custom IP type
    Custom(String),
}

impl IpType {
    pub fn display_name(&self) -> String {
        match self {
            IpType::Patent => "Patent".to_string(),
            IpType::Trademark => "Trademark".to_string(),
            IpType::ServiceMark => "Service Mark".to_string(),
            IpType::TradeSecret => "Trade Secret".to_string(),
            IpType::DesignDocument => "Design Document".to_string(),
            IpType::SmartContract => "Smart Contract".to_string(),
            IpType::Algorithm => "Algorithm".to_string(),
            IpType::BrandAsset => "Brand Asset".to_string(),
            IpType::DomainName => "Domain Name".to_string(),
            IpType::BlockchainArchitecture => "Blockchain Architecture".to_string(),
            IpType::TokenomicsModel => "Tokenomics Model".to_string(),
            IpType::AIModel => "AI Model".to_string(),
            IpType::TrainingData => "Training Dataset".to_string(),
            IpType::ComplianceSystem => "Compliance System".to_string(),
            IpType::DeploymentScript => "Deployment Script".to_string(),
            IpType::APIDesign => "API Design".to_string(),
            IpType::DatabaseSchema => "Database Schema".to_string(),
            IpType::Custom(name) => name.clone(),
        }
    }
}

/// IP registration status
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum IpStatus {
    /// Registered and active
    Active,
    /// Pending verification
    Pending,
    /// Transfer in progress
    Transferring,
    /// Licensed to third party
    Licensed,
    /// Registration revoked
    Revoked,
}

/// Licensing rights configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LicensingRights {
    /// Can be sublicensed
    pub sublicense_allowed: bool,
    /// Can create derivative works
    pub derivatives_allowed: bool,
    /// Commercial use allowed
    pub commercial_use: bool,
    /// Exclusive license (one licensee only)
    pub exclusive: bool,
    /// License expiration timestamp
    pub expires_at: Option<u64>,
    /// Geographic restrictions
    pub geographic_limits: Vec<String>,
}

impl Default for LicensingRights {
    fn default() -> Self {
        Self {
            sublicense_allowed: false,
            derivatives_allowed: false,
            commercial_use: false,
            exclusive: false,
            expires_at: None,
            geographic_limits: Vec::new(),
        }
    }
}

/// Chain of custody record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustodyRecord {
    /// Timestamp of custody transfer
    pub timestamp: u64,
    /// Previous owner identity ID
    pub from_owner: String,
    /// New owner identity ID
    pub to_owner: String,
    /// Transaction hash or proof
    pub tx_hash: String,
    /// Transfer notes
    pub notes: Option<String>,
}

/// Intellectual property registration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpRegistration {
    /// Unique registration ID
    pub id: u64,
    
    /// Current owner identity ID
    pub owner: String,
    
    /// IP type
    pub ip_type: IpType,
    
    /// Content hash (SHA256 of IP content)
    pub content_hash: String,
    
    /// Human-readable description
    pub description: String,
    
    /// Registration timestamp (prior art proof)
    pub registered_at: u64,
    
    /// Permanent storage references
    pub arweave_tx: Option<String>,
    pub bundlr_tx: Option<String>,
    pub ipfs_cid: Option<String>,
    
    /// Appraisal value (USD cents)
    pub appraisal_value: Option<u128>,
    
    /// Licensing rights configuration
    pub licensing: LicensingRights,
    
    /// Chain of custody (ownership history)
    pub custody_chain: Vec<CustodyRecord>,
    
    /// Registration status
    pub status: IpStatus,
    
    /// Optional metadata JSON
    pub metadata_json: Option<String>,
    
    /// Related IP registrations (derivatives, versions)
    pub related_ips: Vec<u64>,
}

impl IpRegistration {
    /// Verify content integrity
    pub fn verify_content(&self, expected_hash: &str) -> bool {
        self.content_hash == expected_hash
    }
    
    /// Check if registration is active
    pub fn is_active(&self) -> bool {
        matches!(self.status, IpStatus::Active | IpStatus::Licensed)
    }
    
    /// Check if license is expired
    pub fn license_expired(&self) -> bool {
        if let Some(expiry) = self.licensing.expires_at {
            let now = Utc::now().timestamp() as u64;
            now > expiry
        } else {
            false
        }
    }
    
    /// Generate unique IP fingerprint
    pub fn fingerprint(&self) -> String {
        let data = format!(
            "{}:{}:{}:{}",
            self.id,
            self.owner,
            self.content_hash,
            self.registered_at
        );
        
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        hex::encode(hasher.finalize())
    }
    
    /// Add custody record (ownership transfer)
    pub fn transfer_ownership(&mut self, new_owner: String, tx_hash: String, notes: Option<String>) {
        let custody = CustodyRecord {
            timestamp: Utc::now().timestamp() as u64,
            from_owner: self.owner.clone(),
            to_owner: new_owner.clone(),
            tx_hash,
            notes,
        };
        
        self.custody_chain.push(custody);
        self.owner = new_owner;
    }
}

/// IP Registrar - Sovereign intellectual property registry
pub struct IpRegistrar {
    registrations: HashMap<u64, IpRegistration>,
    next_id: u64,
    owner_index: HashMap<String, Vec<u64>>,     // owner -> ip_ids
    type_index: HashMap<String, Vec<u64>>,       // ip_type -> ip_ids
    content_hash_index: HashMap<String, u64>,    // content_hash -> ip_id (uniqueness)
}

impl IpRegistrar {
    pub fn new() -> Self {
        Self {
            registrations: HashMap::new(),
            next_id: 1,
            owner_index: HashMap::new(),
            type_index: HashMap::new(),
            content_hash_index: HashMap::new(),
        }
    }
    
    /// Register new intellectual property
    pub fn register_ip(
        &mut self,
        owner: String,
        ip_type: IpType,
        content_hash: String,
        description: String,
        arweave_tx: Option<String>,
        bundlr_tx: Option<String>,
        ipfs_cid: Option<String>,
        appraisal_value: Option<u128>,
        licensing: LicensingRights,
        metadata_json: Option<String>,
    ) -> Result<IpRegistration> {
        // Check for duplicate content hash (prior art)
        if self.content_hash_index.contains_key(&content_hash) {
            bail!("IP already registered with this content hash (prior art exists)");
        }
        
        let ip_id = self.next_id;
        self.next_id += 1;
        
        let registered_at = Utc::now().timestamp() as u64;
        
        let registration = IpRegistration {
            id: ip_id,
            owner: owner.clone(),
            ip_type: ip_type.clone(),
            content_hash: content_hash.clone(),
            description,
            registered_at,
            arweave_tx,
            bundlr_tx,
            ipfs_cid,
            appraisal_value,
            licensing,
            custody_chain: Vec::new(),
            status: IpStatus::Active,
            metadata_json,
            related_ips: Vec::new(),
        };
        
        // Store registration
        self.registrations.insert(ip_id, registration.clone());
        
        // Update owner index
        self.owner_index
            .entry(owner)
            .or_insert_with(Vec::new)
            .push(ip_id);
        
        // Update type index
        let type_key = format!("{:?}", ip_type);
        self.type_index
            .entry(type_key)
            .or_insert_with(Vec::new)
            .push(ip_id);
        
        // Update content hash index
        self.content_hash_index.insert(content_hash, ip_id);
        
        Ok(registration)
    }
    
    /// Get IP registration by ID
    pub fn get_ip(&self, id: u64) -> Option<&IpRegistration> {
        self.registrations.get(&id)
    }
    
    /// Get mutable IP registration
    pub fn get_ip_mut(&mut self, id: u64) -> Option<&mut IpRegistration> {
        self.registrations.get_mut(&id)
    }
    
    /// List IPs by owner
    pub fn get_ips_by_owner(&self, owner: &str) -> Vec<&IpRegistration> {
        if let Some(ip_ids) = self.owner_index.get(owner) {
            ip_ids
                .iter()
                .filter_map(|id| self.registrations.get(id))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// List IPs by type
    pub fn get_ips_by_type(&self, ip_type: &IpType) -> Vec<&IpRegistration> {
        let type_key = format!("{:?}", ip_type);
        if let Some(ip_ids) = self.type_index.get(&type_key) {
            ip_ids
                .iter()
                .filter_map(|id| self.registrations.get(id))
                .collect()
        } else {
            Vec::new()
        }
    }
    
    /// Check if content already registered (prior art check)
    pub fn check_prior_art(&self, content_hash: &str) -> Option<u64> {
        self.content_hash_index.get(content_hash).copied()
    }
    
    /// Transfer IP ownership
    pub fn transfer_ip(&mut self, ip_id: u64, new_owner: String, tx_hash: String, notes: Option<String>) -> Result<()> {
        let ip = self.registrations.get_mut(&ip_id)
            .ok_or_else(|| anyhow::anyhow!("IP registration {} not found", ip_id))?;
        
        let old_owner = ip.owner.clone();
        ip.transfer_ownership(new_owner.clone(), tx_hash, notes);
        
        // Update owner index
        if let Some(old_owner_ips) = self.owner_index.get_mut(&old_owner) {
            old_owner_ips.retain(|id| *id != ip_id);
        }
        
        self.owner_index
            .entry(new_owner)
            .or_insert_with(Vec::new)
            .push(ip_id);
        
        Ok(())
    }
    
    /// Link related IPs (versions, derivatives)
    pub fn link_related_ips(&mut self, ip_id: u64, related_id: u64) -> Result<()> {
        let ip = self.registrations.get_mut(&ip_id)
            .ok_or_else(|| anyhow::anyhow!("IP registration {} not found", ip_id))?;
        
        if !ip.related_ips.contains(&related_id) {
            ip.related_ips.push(related_id);
        }
        
        Ok(())
    }
    
    /// Revoke IP registration
    pub fn revoke_ip(&mut self, ip_id: u64) -> Result<()> {
        let ip = self.registrations.get_mut(&ip_id)
            .ok_or_else(|| anyhow::anyhow!("IP registration {} not found", ip_id))?;
        
        ip.status = IpStatus::Revoked;
        Ok(())
    }
    
    /// Total IPs registered
    pub fn total_registrations(&self) -> u64 {
        self.registrations.len() as u64
    }
    
    /// Calculate total portfolio value for owner
    pub fn portfolio_value(&self, owner: &str) -> u128 {
        self.get_ips_by_owner(owner)
            .iter()
            .filter_map(|ip| ip.appraisal_value)
            .sum()
    }
}

// ===== Database Persistence (Optional) =====

#[cfg(feature = "persistence")]
impl IpRegistrar {
    /// Save IP registration to Postgres
    pub async fn save_ip(
        &self,
        ip_id: u64,
        db_pool: &PgPool,
    ) -> Result<()> {
        let ip = self.get_ip(ip_id)
            .ok_or_else(|| anyhow::anyhow!("IP registration {} not found", ip_id))?;
        
        let ip_json = serde_json::to_value(ip)?;
        
        sqlx::query(
            "INSERT INTO ip_registrations (ip_id, owner, ip_type, content_hash, description, registered_at, appraisal_value, status, ip_data, updated_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW())
             ON CONFLICT (ip_id)
             DO UPDATE SET owner = $2, status = $8, ip_data = $9, updated_at = NOW()"
        )
        .bind(ip.id as i64)
        .bind(&ip.owner)
        .bind(format!("{:?}", ip.ip_type))
        .bind(&ip.content_hash)
        .bind(&ip.description)
        .bind(ip.registered_at as i64)
        .bind(ip.appraisal_value.map(|v| v as i64))
        .bind(format!("{:?}", ip.status))
        .bind(ip_json)
        .execute(db_pool)
        .await?;
        
        Ok(())
    }
    
    /// Load IP registration from Postgres
    pub async fn load_ip(
        &mut self,
        ip_id: u64,
        db_pool: &PgPool,
    ) -> Result<Option<IpRegistration>> {
        let row = sqlx::query(
            "SELECT ip_data FROM ip_registrations WHERE ip_id = $1"
        )
        .bind(ip_id as i64)
        .fetch_optional(db_pool)
        .await?;
        
        if let Some(row) = row {
            let ip_data: serde_json::Value = row.try_get("ip_data")?;
            let ip: IpRegistration = serde_json::from_value(ip_data)?;
            
            self.registrations.insert(ip_id, ip.clone());
            Ok(Some(ip))
        } else {
            Ok(None)
        }
    }
}

impl Default for IpRegistrar {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_register_patent() {
        let mut registrar = IpRegistrar::new();
        
        let ip = registrar.register_ip(
            "inventor_001".to_string(),
            IpType::Patent,
            "patent_content_hash_abc123".to_string(),
            "Quantum entanglement communication protocol".to_string(),
            Some("arweave_patent_001".to_string()),
            None,
            None,
            Some(5_000_000_00), // $5M USD
            LicensingRights::default(),
            None,
        ).unwrap();
        
        assert_eq!(ip.id, 1);
        assert_eq!(ip.owner, "inventor_001");
        assert!(matches!(ip.ip_type, IpType::Patent));
        assert!(ip.is_active());
    }
    
    #[test]
    fn test_prior_art_check() {
        let mut registrar = IpRegistrar::new();
        
        let content_hash = "unique_algorithm_hash".to_string();
        
        registrar.register_ip(
            "creator_1".to_string(),
            IpType::Algorithm,
            content_hash.clone(),
            "Proprietary sorting algorithm".to_string(),
            None,
            None,
            None,
            None,
            LicensingRights::default(),
            None,
        ).unwrap();
        
        // Attempt to register same content
        let result = registrar.register_ip(
            "creator_2".to_string(),
            IpType::Algorithm,
            content_hash.clone(),
            "Different description".to_string(),
            None,
            None,
            None,
            None,
            LicensingRights::default(),
            None,
        );
        
        assert!(result.is_err());
        
        let prior_art_id = registrar.check_prior_art(&content_hash);
        assert_eq!(prior_art_id, Some(1));
    }
    
    #[test]
    fn test_ip_ownership_transfer() {
        let mut registrar = IpRegistrar::new();
        
        let ip = registrar.register_ip(
            "alice".to_string(),
            IpType::TradeSecret,
            "secret_formula_hash".to_string(),
            "Secret sauce recipe".to_string(),
            None,
            None,
            None,
            Some(1_000_000_00), // $1M
            LicensingRights::default(),
            None,
        ).unwrap();
        
        registrar.transfer_ip(
            ip.id,
            "bob".to_string(),
            "tx_hash_001".to_string(),
            Some("Asset acquisition".to_string()),
        ).unwrap();
        
        let transferred_ip = registrar.get_ip(ip.id).unwrap();
        assert_eq!(transferred_ip.owner, "bob");
        assert_eq!(transferred_ip.custody_chain.len(), 1);
        assert_eq!(transferred_ip.custody_chain[0].from_owner, "alice");
        assert_eq!(transferred_ip.custody_chain[0].to_owner, "bob");
    }
    
    #[test]
    fn test_portfolio_value_calculation() {
        let mut registrar = IpRegistrar::new();
        
        registrar.register_ip(
            "company_x".to_string(),
            IpType::Patent,
            "patent1".to_string(),
            "Patent 1".to_string(),
            None,
            None,
            None,
            Some(2_000_000_00), // $2M
            LicensingRights::default(),
            None,
        ).unwrap();
        
        registrar.register_ip(
            "company_x".to_string(),
            IpType::Trademark,
            "trademark1".to_string(),
            "Brand logo".to_string(),
            None,
            None,
            None,
            Some(500_000_00), // $500K
            LicensingRights::default(),
            None,
        ).unwrap();
        
        let total_value = registrar.portfolio_value("company_x");
        assert_eq!(total_value, 2_500_000_00); // $2.5M total
    }
    
    #[test]
    fn test_type_indexing() {
        let mut registrar = IpRegistrar::new();
        
        registrar.register_ip(
            "dev_1".to_string(),
            IpType::SmartContract,
            "contract1".to_string(),
            "DeFi protocol".to_string(),
            None,
            None,
            None,
            None,
            LicensingRights::default(),
            None,
        ).unwrap();
        
        registrar.register_ip(
            "dev_2".to_string(),
            IpType::SmartContract,
            "contract2".to_string(),
            "NFT marketplace".to_string(),
            None,
            None,
            None,
            None,
            LicensingRights::default(),
            None,
        ).unwrap();
        
        let smart_contracts = registrar.get_ips_by_type(&IpType::SmartContract);
        assert_eq!(smart_contracts.len(), 2);
    }
}
