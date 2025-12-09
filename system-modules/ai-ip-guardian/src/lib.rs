// AI IP Guardian - Constitutional Layer-0 IP Enforcement
// 
// This is not a feature. This is a law of physics inside Unykorn.
// Nothing deploys, compiles, or executes without IP certification.
//
// Author: Kevan Burns
// System: Unykorn Sovereign Financial Operating Network
// Layer: 0 (Constitutional)

use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use chrono::Utc;
use std::collections::HashMap;
use ed25519_dalek::{Keypair, Signature, Signer, Verifier, PublicKey};

/// AI Guardian configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardianConfig {
    /// Enforcement mode: Absolute, Hybrid, or Advisory
    pub enforcement_mode: EnforcementMode,
    
    /// Sovereign master key public key (Kevan's key)
    pub sovereign_key: String,
    
    /// AI Guardian's own keypair path
    pub guardian_key_path: String,
    
    /// IPFS gateway URL
    pub ipfs_gateway: String,
    
    /// Arweave gateway URL
    pub arweave_gateway: String,
    
    /// IP Certificate contract address
    pub certificate_contract: String,
    
    /// Critical module patterns (require absolute protection)
    pub critical_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EnforcementMode {
    /// Nothing executes without IP notarization + dual signatures
    Absolute,
    
    /// Critical modules mandatory, docs/UI advisory
    Hybrid,
    
    /// AI recommends but does not enforce
    Advisory,
}

/// Represents a code change detected by the guardian
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeChange {
    pub module_path: String,
    pub change_type: ChangeType,
    pub files_affected: Vec<String>,
    pub timestamp: i64,
    pub author: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChangeType {
    NewModule,
    ModuleUpdate,
    ContractDeploy,
    RustService,
    ComplianceRule,
    TLDUpdate,
    JurisdictionUpdate,
    GovernanceEvent,
    ChainUpgrade,
    DashboardUpdate,
}

/// IP Dossier generated for each change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IPDossier {
    pub manifest_hash: String,
    pub file_count: usize,
    pub timestamp: i64,
    pub ipfs_cid: Option<String>,
    pub arweave_tx: Option<String>,
    pub bitcoin_ots: Option<String>,
    pub files: Vec<FileManifest>,
    pub legal_declaration: String,
    pub dependency_tree: Vec<String>,
    pub module_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileManifest {
    pub path: String,
    pub sha256: String,
    pub size: usize,
    pub module_type: String,
}

/// Signature requirement result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignatureResult {
    pub sovereign_signed: bool,
    pub guardian_signed: bool,
    pub both_valid: bool,
    pub timestamp: i64,
    pub sovereign_signature: Option<String>,
    pub guardian_signature: Option<String>,
}

/// IP Certification result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IPCertification {
    pub certified: bool,
    pub reason: String,
    pub dossier: Option<IPDossier>,
    pub signatures: Option<SignatureResult>,
    pub ipfs_upload_status: UploadStatus,
    pub arweave_upload_status: UploadStatus,
    pub certificate_minted: bool,
    pub certificate_token_id: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UploadStatus {
    Pending,
    InProgress,
    Complete,
    Failed,
}

/// The AI Guardian - Layer-0 enforcement engine
pub struct AIIPGuardian {
    config: GuardianConfig,
    guardian_keypair: Keypair,
    monitored_changes: HashMap<String, CodeChange>,
    certification_log: Vec<IPCertification>,
}

impl AIIPGuardian {
    /// Create new AI Guardian instance
    pub fn new(config: GuardianConfig) -> Result<Self, String> {
        // Load or generate guardian keypair
        let guardian_keypair = Self::load_or_generate_keypair(&config.guardian_key_path)?;
        
        Ok(Self {
            config,
            guardian_keypair,
            monitored_changes: HashMap::new(),
            certification_log: Vec::new(),
        })
    }
    
    /// Detect code changes (monitors Git, filesystem, contracts)
    pub async fn detect_change(&mut self, change: CodeChange) -> Result<(), String> {
        log::info!("🔍 AI Guardian detected change: {:?}", change.change_type);
        log::info!("   Module: {}", change.module_path);
        log::info!("   Files affected: {}", change.files_affected.len());
        
        // Determine if this is critical based on patterns
        let is_critical = self.is_critical_module(&change.module_path);
        
        // Store change for certification
        self.monitored_changes.insert(change.hash.clone(), change.clone());
        
        // Enforce based on mode
        match self.config.enforcement_mode {
            EnforcementMode::Absolute => {
                log::warn!("⚠️  ABSOLUTE MODE: Change BLOCKED until IP certified");
                Err(format!("IP certification required before proceeding: {}", change.module_path))
            }
            EnforcementMode::Hybrid => {
                if is_critical {
                    log::warn!("⚠️  HYBRID MODE: Critical module BLOCKED until IP certified");
                    Err(format!("Critical module requires IP certification: {}", change.module_path))
                } else {
                    log::info!("✓ HYBRID MODE: Non-critical change allowed (certification recommended)");
                    Ok(())
                }
            }
            EnforcementMode::Advisory => {
                log::info!("ℹ️  ADVISORY MODE: Change allowed (certification recommended)");
                Ok(())
            }
        }
    }
    
    /// Check if module matches critical patterns
    fn is_critical_module(&self, path: &str) -> bool {
        self.config.critical_patterns.iter().any(|pattern| {
            path.contains(pattern)
        })
    }
    
    /// Generate IP dossier for code change
    pub async fn generate_dossier(&self, change_hash: &str) -> Result<IPDossier, String> {
        let change = self.monitored_changes.get(change_hash)
            .ok_or("Change not found")?;
        
        log::info!("📦 Generating IP dossier for: {}", change.module_path);
        
        // Generate file manifests with SHA256 hashes
        let mut files = Vec::new();
        for file_path in &change.files_affected {
            if let Ok(content) = tokio::fs::read(file_path).await {
                let mut hasher = Sha256::new();
                hasher.update(&content);
                let hash = format!("{:x}", hasher.finalize());
                
                files.push(FileManifest {
                    path: file_path.clone(),
                    sha256: hash,
                    size: content.len(),
                    module_type: Self::detect_module_type(file_path),
                });
            }
        }
        
        // Generate manifest hash (hash of all file hashes)
        let manifest_content = files.iter()
            .map(|f| format!("{}:{}", f.path, f.sha256))
            .collect::<Vec<_>>()
            .join("\n");
        
        let mut hasher = Sha256::new();
        hasher.update(manifest_content.as_bytes());
        let manifest_hash = format!("{:X}", hasher.finalize());
        
        // Generate legal declaration
        let legal_declaration = format!(
            "SOVEREIGN IP DECLARATION\n\n\
            System: Unykorn Financial Operating Network\n\
            Author: Kevan Burns\n\
            Module: {}\n\
            Change Type: {:?}\n\
            Timestamp: {}\n\
            Manifest Hash: {}\n\n\
            This intellectual property is the original work of Kevan Burns and the Unykorn project.\n\
            All rights reserved. Cryptographically protected and notarized on Unykorn L1.\n\n\
            Hash: {}\n\
            Timestamp: {} (Unix epoch)",
            change.module_path,
            change.change_type,
            Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            manifest_hash,
            change.hash,
            change.timestamp
        );
        
        // Generate dependency tree (simplified - would parse actual imports)
        let dependency_tree = vec![
            "common".to_string(),
            "ledger".to_string(),
            "state".to_string(),
        ];
        
        // Generate module summary
        let module_summary = format!(
            "Module: {}\nType: {:?}\nFiles: {}\nAuthor: {}\nTimestamp: {}",
            change.module_path,
            change.change_type,
            files.len(),
            change.author,
            change.timestamp
        );
        
        Ok(IPDossier {
            manifest_hash,
            file_count: files.len(),
            timestamp: Utc::now().timestamp(),
            ipfs_cid: None,
            arweave_tx: None,
            bitcoin_ots: None,
            files,
            legal_declaration,
            dependency_tree,
            module_summary,
        })
    }
    
    /// Detect module type from file extension
    fn detect_module_type(path: &str) -> String {
        if path.ends_with(".rs") {
            "Rust".to_string()
        } else if path.ends_with(".sol") {
            "Solidity".to_string()
        } else if path.ends_with(".toml") {
            "Configuration".to_string()
        } else if path.ends_with(".md") {
            "Documentation".to_string()
        } else if path.ends_with(".html") {
            "Dashboard".to_string()
        } else {
            "Other".to_string()
        }
    }
    
    /// Guardian signs the dossier
    pub fn guardian_sign(&self, dossier: &IPDossier) -> Result<Signature, String> {
        let message = format!(
            "AI_GUARDIAN_CERTIFICATION\n\
            Manifest: {}\n\
            Files: {}\n\
            Timestamp: {}",
            dossier.manifest_hash,
            dossier.file_count,
            dossier.timestamp
        );
        
        let signature = self.guardian_keypair.sign(message.as_bytes());
        
        log::info!("🤖 AI Guardian signature generated");
        Ok(signature)
    }
    
    /// Verify sovereign master signature
    pub fn verify_sovereign_signature(
        &self,
        dossier: &IPDossier,
        signature_hex: &str,
    ) -> Result<bool, String> {
        // Decode sovereign public key
        let sovereign_pubkey_bytes = hex::decode(&self.config.sovereign_key)
            .map_err(|e| format!("Invalid sovereign key: {}", e))?;
        
        let sovereign_pubkey = PublicKey::from_bytes(&sovereign_pubkey_bytes)
            .map_err(|e| format!("Invalid public key: {}", e))?;
        
        // Decode signature
        let signature_bytes = hex::decode(signature_hex)
            .map_err(|e| format!("Invalid signature: {}", e))?;
        
        let signature = Signature::from_bytes(&signature_bytes)
            .map_err(|e| format!("Invalid signature format: {}", e))?;
        
        // Verify
        let message = format!(
            "SOVEREIGN_CERTIFICATION\n\
            Manifest: {}\n\
            Files: {}\n\
            Timestamp: {}",
            dossier.manifest_hash,
            dossier.file_count,
            dossier.timestamp
        );
        
        sovereign_pubkey.verify(message.as_bytes(), &signature)
            .map(|_| {
                log::info!("👑 Sovereign signature verified");
                true
            })
            .map_err(|e| format!("Signature verification failed: {}", e))
    }
    
    /// Check if both signatures are present and valid
    pub fn verify_dual_signature(
        &self,
        dossier: &IPDossier,
        sovereign_sig: &str,
        guardian_sig: &Signature,
    ) -> Result<SignatureResult, String> {
        let sovereign_valid = self.verify_sovereign_signature(dossier, sovereign_sig)?;
        
        // Verify guardian signature
        let message = format!(
            "AI_GUARDIAN_CERTIFICATION\n\
            Manifest: {}\n\
            Files: {}\n\
            Timestamp: {}",
            dossier.manifest_hash,
            dossier.file_count,
            dossier.timestamp
        );
        
        let guardian_valid = self.guardian_keypair.public.verify(message.as_bytes(), guardian_sig).is_ok();
        
        let both_valid = sovereign_valid && guardian_valid;
        
        if both_valid {
            log::info!("✅ DUAL SIGNATURE VERIFIED - Deployment authorized");
        } else {
            log::error!("❌ DUAL SIGNATURE FAILED - Deployment BLOCKED");
        }
        
        Ok(SignatureResult {
            sovereign_signed: sovereign_valid,
            guardian_signed: guardian_valid,
            both_valid,
            timestamp: Utc::now().timestamp(),
            sovereign_signature: Some(sovereign_sig.to_string()),
            guardian_signature: Some(hex::encode(guardian_sig.to_bytes())),
        })
    }
    
    /// Full IP certification flow
    pub async fn certify_change(
        &mut self,
        change_hash: &str,
        sovereign_signature: &str,
    ) -> Result<IPCertification, String> {
        log::info!("🔐 Starting IP certification for change: {}", change_hash);
        
        // 1. Generate dossier
        let dossier = self.generate_dossier(change_hash).await?;
        
        // 2. Guardian signs
        let guardian_sig = self.guardian_sign(&dossier)?;
        
        // 3. Verify dual signatures
        let signatures = self.verify_dual_signature(&dossier, sovereign_signature, &guardian_sig)?;
        
        if !signatures.both_valid {
            return Err("Dual signature verification failed - deployment BLOCKED".to_string());
        }
        
        // 4. Upload to IPFS (placeholder - would integrate actual IPFS client)
        log::info!("📤 Uploading to IPFS...");
        let ipfs_status = UploadStatus::Pending; // Would be Complete after actual upload
        
        // 5. Upload to Arweave (placeholder)
        log::info!("📤 Uploading to Arweave...");
        let arweave_status = UploadStatus::Pending;
        
        // 6. Mint IP certificate (placeholder - would call contract)
        log::info!("🎫 Minting IP certificate...");
        let certificate_minted = false; // Would be true after contract call
        
        let certification = IPCertification {
            certified: true,
            reason: "Dual signature verified, all checks passed".to_string(),
            dossier: Some(dossier),
            signatures: Some(signatures),
            ipfs_upload_status: ipfs_status,
            arweave_upload_status: arweave_status,
            certificate_minted,
            certificate_token_id: None,
        };
        
        // Store certification
        self.certification_log.push(certification.clone());
        
        log::info!("✅ IP CERTIFICATION COMPLETE");
        Ok(certification)
    }
    
    /// Load or generate guardian keypair
    fn load_or_generate_keypair(path: &str) -> Result<Keypair, String> {
        use ed25519_dalek::SecretKey;
        use rand::rngs::OsRng;
        
        // Try to load existing keypair
        if let Ok(key_bytes) = std::fs::read(path) {
            if key_bytes.len() == 64 {
                let secret = SecretKey::from_bytes(&key_bytes[..32])
                    .map_err(|e| format!("Invalid key file: {}", e))?;
                let public = PublicKey::from_bytes(&key_bytes[32..])
                    .map_err(|e| format!("Invalid key file: {}", e))?;
                return Ok(Keypair { secret, public });
            }
        }
        
        // Generate new keypair
        let mut csprng = OsRng;
        let keypair = Keypair::generate(&mut csprng);
        
        // Save keypair
        let mut key_bytes = Vec::new();
        key_bytes.extend_from_slice(keypair.secret.as_bytes());
        key_bytes.extend_from_slice(keypair.public.as_bytes());
        std::fs::write(path, key_bytes)
            .map_err(|e| format!("Failed to save keypair: {}", e))?;
        
        log::info!("🔑 Generated new AI Guardian keypair");
        Ok(keypair)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[tokio::test]
    async fn test_guardian_detects_critical_change() {
        let config = GuardianConfig {
            enforcement_mode: EnforcementMode::Absolute,
            sovereign_key: "test_key".to_string(),
            guardian_key_path: "/tmp/test_guardian.key".to_string(),
            ipfs_gateway: "http://localhost:5001".to_string(),
            arweave_gateway: "https://arweave.net".to_string(),
            certificate_contract: "0x0".to_string(),
            critical_patterns: vec!["consensus".to_string(), "vm".to_string()],
        };
        
        let mut guardian = AIIPGuardian::new(config).unwrap();
        
        let change = CodeChange {
            module_path: "consensus/src/lib.rs".to_string(),
            change_type: ChangeType::ModuleUpdate,
            files_affected: vec!["consensus/src/lib.rs".to_string()],
            timestamp: Utc::now().timestamp(),
            author: "Kevan".to_string(),
            hash: "abc123".to_string(),
        };
        
        let result = guardian.detect_change(change).await;
        assert!(result.is_err()); // Should block in absolute mode
    }
}
