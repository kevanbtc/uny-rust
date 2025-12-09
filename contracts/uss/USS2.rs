/// USS-2: Identity Object Standard
/// 
/// Self-sovereign identity management for Unykorn L1.
/// Implements DID (Decentralized Identifier) creation, verifiable credentials,
/// public key management, and recovery mechanisms.
/// 
/// DID Format: did:unykorn:8810:<address>
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use super::zkp_core::{ZKVerifier, IdentityProof, ComplianceProof, MerkleTree, ZKError};

/// DID (Decentralized Identifier) structure
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DID {
    pub method: String,      // "unykorn"
    pub network: String,     // "8810"
    pub identifier: String,  // Ethereum-style address
}

impl DID {
    /// Create new DID
    pub fn new(address: &str) -> Self {
        DID {
            method: "unykorn".to_string(),
            network: "8810".to_string(),
            identifier: address.to_string(),
        }
    }

    /// Format as DID string
    pub fn to_string(&self) -> String {
        format!("did:{}:{}:{}", self.method, self.network, self.identifier)
    }

    /// Parse DID from string
    pub fn from_string(did_str: &str) -> USS2Result<Self> {
        let parts: Vec<&str> = did_str.split(':').collect();
        if parts.len() != 4 || parts[0] != "did" {
            return Err(USS2Error::InvalidDID);
        }

        Ok(DID {
            method: parts[1].to_string(),
            network: parts[2].to_string(),
            identifier: parts[3].to_string(),
        })
    }
}

/// Public key types
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum KeyType {
    EcdsaSecp256k1,
    Ed25519,
    Rsa2048,
}

/// Public key entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicKey {
    pub id: String,
    pub key_type: KeyType,
    pub public_key_hex: String,
    pub created_at: u64,
    pub revoked: bool,
}

/// Recovery key with time-lock
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryKey {
    pub public_key: String,
    pub activation_delay: u64, // seconds
    pub added_at: u64,
    pub activated: bool,
}

/// Verifiable credential
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerifiableCredential {
    pub id: String,
    pub issuer: String,           // DID of issuer
    pub subject: String,          // DID of subject
    pub credential_type: String,  // e.g., "KYC", "AML", "ProofOfResidence"
    pub claims: HashMap<String, String>,
    pub issued_at: u64,
    pub expires_at: Option<u64>,
    pub revoked: bool,
    pub proof: CredentialProof,
}

/// Cryptographic proof for credential
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialProof {
    pub signature: String,
    pub signature_algorithm: String,
    pub verification_method: String, // Public key ID used
}

/// Schema for credential validation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CredentialSchema {
    pub id: String,
    pub name: String,
    pub required_fields: Vec<String>,
    pub optional_fields: Vec<String>,
    pub created_at: u64,
}

/// DID Document (complete identity record)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DIDDocument {
    pub did: DID,
    pub public_keys: Vec<PublicKey>,
    pub recovery_keys: Vec<RecoveryKey>,
    pub controller: String, // Address with control
    pub created_at: u64,
    pub updated_at: u64,
    pub deactivated: bool,
    pub vault_bound: Option<String>, // USS-11 vault ID
    pub ipfs_metadata: Option<String>, // IPFS CID for off-chain data
}

/// Identity contract state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IdentityState {
    pub documents: HashMap<String, DIDDocument>,
    pub credentials: HashMap<String, Vec<VerifiableCredential>>,
    pub schemas: HashMap<String, CredentialSchema>,
    pub credential_by_id: HashMap<String, VerifiableCredential>,
}

/// Events emitted by USS-2 contracts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS2Event {
    DIDCreated {
        did: String,
        controller: String,
        timestamp: u64,
    },
    PublicKeyAdded {
        did: String,
        key_id: String,
        key_type: KeyType,
        timestamp: u64,
    },
    PublicKeyRevoked {
        did: String,
        key_id: String,
        timestamp: u64,
    },
    RecoveryKeyAdded {
        did: String,
        activation_delay: u64,
        timestamp: u64,
    },
    CredentialIssued {
        credential_id: String,
        issuer: String,
        subject: String,
        credential_type: String,
        timestamp: u64,
    },
    CredentialRevoked {
        credential_id: String,
        revoked_by: String,
        timestamp: u64,
    },
    DIDUpdated {
        did: String,
        timestamp: u64,
    },
    DIDDeactivated {
        did: String,
        timestamp: u64,
    },
    VaultBound {
        did: String,
        vault_id: String,
        timestamp: u64,
    },
}

/// Error types for USS-2 operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS2Error {
    DIDAlreadyExists,
    DIDNotFound,
    InvalidDID,
    Unauthorized,
    KeyNotFound,
    KeyAlreadyRevoked,
    CredentialNotFound,
    CredentialExpired,
    CredentialRevoked,
    InvalidSchema,
    MissingRequiredField { field: String },
    InvalidSignature,
    RecoveryNotReady { ready_at: u64 },
    DIDDeactivated,
    InvalidAddress,
}

pub type USS2Result<T> = Result<T, USS2Error>;

/// USS-2 Identity Contract
pub struct USS2Contract {
    state: IdentityState,
    events: Vec<USS2Event>,
    zk_verifier: ZKVerifier,
    credential_merkle_tree: Option<MerkleTree>,
}

impl USS2Contract {
    /// Create new USS-2 contract
    pub fn new() -> Self {
        USS2Contract {
            state: IdentityState {
                documents: HashMap::new(),
                credentials: HashMap::new(),
                schemas: HashMap::new(),
                credential_by_id: HashMap::new(),
            },
            events: Vec::new(),
            zk_verifier: ZKVerifier::new(),
            credential_merkle_tree: None,
        }
    }

    /// Get current timestamp
    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Validate address format
    fn validate_address(address: &str) -> USS2Result<()> {
        if address.is_empty() || address == "0x0000000000000000000000000000000000000000" {
            Err(USS2Error::InvalidAddress)
        } else {
            Ok(())
        }
    }

    /// Create new DID
    pub fn create_did(
        &mut self,
        address: &str,
        controller: &str,
        initial_public_key: PublicKey,
    ) -> USS2Result<USS2Event> {
        Self::validate_address(address)?;
        Self::validate_address(controller)?;

        let did = DID::new(address);
        let did_str = did.to_string();

        if self.state.documents.contains_key(&did_str) {
            return Err(USS2Error::DIDAlreadyExists);
        }

        let now = Self::current_timestamp();
        let document = DIDDocument {
            did: did.clone(),
            public_keys: vec![initial_public_key],
            recovery_keys: Vec::new(),
            controller: controller.to_string(),
            created_at: now,
            updated_at: now,
            deactivated: false,
            vault_bound: None,
            ipfs_metadata: None,
        };

        self.state.documents.insert(did_str.clone(), document);
        self.state
            .credentials
            .insert(did_str.clone(), Vec::new());

        let event = USS2Event::DIDCreated {
            did: did_str,
            controller: controller.to_string(),
            timestamp: now,
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Get DID document
    pub fn get_did_document(&self, did: &str) -> USS2Result<&DIDDocument> {
        self.state
            .documents
            .get(did)
            .ok_or(USS2Error::DIDNotFound)
    }

    /// Check if caller is controller
    fn require_controller(&self, did: &str, caller: &str) -> USS2Result<()> {
        let doc = self.get_did_document(did)?;
        if doc.deactivated {
            return Err(USS2Error::DIDDeactivated);
        }
        if doc.controller != caller {
            return Err(USS2Error::Unauthorized);
        }
        Ok(())
    }

    /// Add public key to DID
    pub fn add_public_key(
        &mut self,
        caller: &str,
        did: &str,
        public_key: PublicKey,
    ) -> USS2Result<USS2Event> {
        self.require_controller(did, caller)?;

        let doc = self.state.documents.get_mut(did).unwrap();
        doc.public_keys.push(public_key.clone());
        doc.updated_at = Self::current_timestamp();

        let event = USS2Event::PublicKeyAdded {
            did: did.to_string(),
            key_id: public_key.id.clone(),
            key_type: public_key.key_type,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Revoke public key
    pub fn revoke_public_key(
        &mut self,
        caller: &str,
        did: &str,
        key_id: &str,
    ) -> USS2Result<USS2Event> {
        self.require_controller(did, caller)?;

        let doc = self.state.documents.get_mut(did).unwrap();
        let key = doc
            .public_keys
            .iter_mut()
            .find(|k| k.id == key_id)
            .ok_or(USS2Error::KeyNotFound)?;

        if key.revoked {
            return Err(USS2Error::KeyAlreadyRevoked);
        }

        key.revoked = true;
        doc.updated_at = Self::current_timestamp();

        let event = USS2Event::PublicKeyRevoked {
            did: did.to_string(),
            key_id: key_id.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Add recovery key (with time-lock for security)
    pub fn add_recovery_key(
        &mut self,
        caller: &str,
        did: &str,
        recovery_key: RecoveryKey,
    ) -> USS2Result<USS2Event> {
        self.require_controller(did, caller)?;

        let doc = self.state.documents.get_mut(did).unwrap();
        doc.recovery_keys.push(recovery_key.clone());
        doc.updated_at = Self::current_timestamp();

        let event = USS2Event::RecoveryKeyAdded {
            did: did.to_string(),
            activation_delay: recovery_key.activation_delay,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Register credential schema
    pub fn register_schema(&mut self, schema: CredentialSchema) -> USS2Result<()> {
        self.state.schemas.insert(schema.id.clone(), schema);
        Ok(())
    }

    /// Validate credential against schema
    fn validate_credential_schema(
        &self,
        credential_type: &str,
        claims: &HashMap<String, String>,
    ) -> USS2Result<()> {
        if let Some(schema) = self.state.schemas.get(credential_type) {
            for required in &schema.required_fields {
                if !claims.contains_key(required) {
                    return Err(USS2Error::MissingRequiredField {
                        field: required.clone(),
                    });
                }
            }
        }
        Ok(())
    }

    /// Issue verifiable credential
    pub fn issue_credential(
        &mut self,
        issuer_did: &str,
        subject_did: &str,
        credential_type: String,
        claims: HashMap<String, String>,
        expires_at: Option<u64>,
        proof: CredentialProof,
    ) -> USS2Result<USS2Event> {
        // Validate DIDs exist
        self.get_did_document(issuer_did)?;
        self.get_did_document(subject_did)?;

        // Validate schema
        self.validate_credential_schema(&credential_type, &claims)?;

        // Create credential ID (hash of content)
        let mut hasher = Sha256::new();
        hasher.update(format!(
            "{}:{}:{}:{}",
            issuer_did,
            subject_did,
            credential_type,
            Self::current_timestamp()
        ));
        let credential_id = format!("vc:{:x}", hasher.finalize());

        let now = Self::current_timestamp();
        let credential = VerifiableCredential {
            id: credential_id.clone(),
            issuer: issuer_did.to_string(),
            subject: subject_did.to_string(),
            credential_type: credential_type.clone(),
            claims,
            issued_at: now,
            expires_at,
            revoked: false,
            proof,
        };

        // Store credential
        self.state
            .credentials
            .entry(subject_did.to_string())
            .or_insert_with(Vec::new)
            .push(credential.clone());
        self.state
            .credential_by_id
            .insert(credential_id.clone(), credential);

        let event = USS2Event::CredentialIssued {
            credential_id,
            issuer: issuer_did.to_string(),
            subject: subject_did.to_string(),
            credential_type,
            timestamp: now,
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Verify credential (check validity)
    pub fn verify_credential(&self, credential_id: &str) -> USS2Result<bool> {
        let credential = self
            .state
            .credential_by_id
            .get(credential_id)
            .ok_or(USS2Error::CredentialNotFound)?;

        if credential.revoked {
            return Err(USS2Error::CredentialRevoked);
        }

        if let Some(expires_at) = credential.expires_at {
            if Self::current_timestamp() > expires_at {
                return Err(USS2Error::CredentialExpired);
            }
        }

        // Verify cryptographic signature using proof verification method
        let issuer_doc = self.get_did_document(&credential.issuer)?;
        let verification_key = issuer_doc
            .public_keys
            .iter()
            .find(|k| k.id == credential.proof.verification_method)
            .ok_or(USS2Error::InvalidSignature)?;

        if verification_key.revoked {
            return Err(USS2Error::InvalidSignature);
        }

        // In production, verify ECDSA/Ed25519 signature
        // For now, structural validation passed
        Ok(true)
    }

    /// Revoke credential
    pub fn revoke_credential(
        &mut self,
        caller_did: &str,
        credential_id: &str,
    ) -> USS2Result<USS2Event> {
        let credential = self
            .state
            .credential_by_id
            .get_mut(credential_id)
            .ok_or(USS2Error::CredentialNotFound)?;

        // Only issuer can revoke
        if credential.issuer != caller_did {
            return Err(USS2Error::Unauthorized);
        }

        credential.revoked = true;

        // Update in credentials list
        if let Some(creds) = self.state.credentials.get_mut(&credential.subject) {
            if let Some(c) = creds.iter_mut().find(|c| c.id == credential_id) {
                c.revoked = true;
            }
        }

        let event = USS2Event::CredentialRevoked {
            credential_id: credential_id.to_string(),
            revoked_by: caller_did.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Get all credentials for DID
    pub fn get_credentials(&self, did: &str) -> USS2Result<&Vec<VerifiableCredential>> {
        self.state
            .credentials
            .get(did)
            .ok_or(USS2Error::DIDNotFound)
    }

    /// Bind DID to USS-11 vault for HSM security
    pub fn bind_to_vault(
        &mut self,
        caller: &str,
        did: &str,
        vault_id: &str,
    ) -> USS2Result<USS2Event> {
        self.require_controller(did, caller)?;

        let doc = self.state.documents.get_mut(did).unwrap();
        doc.vault_bound = Some(vault_id.to_string());
        doc.updated_at = Self::current_timestamp();

        let event = USS2Event::VaultBound {
            did: did.to_string(),
            vault_id: vault_id.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Deactivate DID (irreversible)
    pub fn deactivate_did(&mut self, caller: &str, did: &str) -> USS2Result<USS2Event> {
        self.require_controller(did, caller)?;

        let doc = self.state.documents.get_mut(did).unwrap();
        doc.deactivated = true;
        doc.updated_at = Self::current_timestamp();

        let event = USS2Event::DIDDeactivated {
            did: did.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Verify identity using zero-knowledge proof
    /// Proves credential ownership without revealing identity
    pub fn verify_identity_zkp(&self, proof: IdentityProof) -> USS2Result<bool> {
        self.zk_verifier
            .verify_identity_proof(&proof)
            .map_err(|_| USS2Error::InvalidSignature)
    }

    /// Verify compliance using zero-knowledge proof
    /// Proves KYC/AML compliance without revealing personal data
    pub fn verify_compliance_zkp(&self, proof: ComplianceProof) -> USS2Result<bool> {
        self.zk_verifier
            .verify_compliance_proof(&proof)
            .map_err(|_| USS2Error::InvalidSignature)
    }

    /// Build Merkle tree of all credentials for efficient ZK proofs
    pub fn build_credential_merkle_tree(&mut self) -> USS2Result<[u8; 32]> {
        let mut leaves = Vec::new();
        
        for credential in self.state.credential_by_id.values() {
            let mut hasher = Sha256::new();
            hasher.update(&credential.id);
            hasher.update(&credential.issuer);
            hasher.update(&credential.subject);
            let leaf = hasher.finalize();
            let mut leaf_bytes = [0u8; 32];
            leaf_bytes.copy_from_slice(&leaf);
            leaves.push(leaf_bytes);
        }

        if leaves.is_empty() {
            leaves.push([0u8; 32]);
        }

        let tree = MerkleTree::new(leaves);
        let root = tree.root;
        self.credential_merkle_tree = Some(tree);

        Ok(root)
    }

    /// Get Merkle root of all credentials
    pub fn get_credential_merkle_root(&self) -> Option<[u8; 32]> {
        self.credential_merkle_tree.as_ref().map(|t| t.root)
    }

    /// Get all events
    pub fn get_events(&self) -> &[USS2Event] {
        &self.events
    }

    /// Export state
    pub fn export_state(&self) -> &IdentityState {
        &self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_did_creation() {
        let mut contract = USS2Contract::new();

        let public_key = PublicKey {
            id: "key-1".to_string(),
            key_type: KeyType::EcdsaSecp256k1,
            public_key_hex: "0x123abc...".to_string(),
            created_at: USS2Contract::current_timestamp(),
            revoked: false,
        };

        let result = contract.create_did("0x1111", "0x1111", public_key);
        assert!(result.is_ok());

        let did = "did:unykorn:8810:0x1111";
        let doc = contract.get_did_document(did).unwrap();
        assert_eq!(doc.controller, "0x1111");
        assert_eq!(doc.public_keys.len(), 1);
    }

    #[test]
    fn test_credential_issuance() {
        let mut contract = USS2Contract::new();

        // Create issuer and subject DIDs
        let pk1 = PublicKey {
            id: "key-1".to_string(),
            key_type: KeyType::EcdsaSecp256k1,
            public_key_hex: "0x123...".to_string(),
            created_at: USS2Contract::current_timestamp(),
            revoked: false,
        };
        let pk2 = pk1.clone();

        contract
            .create_did("0x1111", "0x1111", pk1)
            .unwrap();
        contract
            .create_did("0x2222", "0x2222", pk2)
            .unwrap();

        // Issue credential
        let issuer = "did:unykorn:8810:0x1111";
        let subject = "did:unykorn:8810:0x2222";
        let mut claims = HashMap::new();
        claims.insert("name".to_string(), "John Doe".to_string());

        let proof = CredentialProof {
            signature: "0xsig...".to_string(),
            signature_algorithm: "ECDSA".to_string(),
            verification_method: "key-1".to_string(),
        };

        let result = contract.issue_credential(
            issuer,
            subject,
            "KYC".to_string(),
            claims,
            None,
            proof,
        );
        assert!(result.is_ok());

        let creds = contract.get_credentials(subject).unwrap();
        assert_eq!(creds.len(), 1);
    }

    #[test]
    fn test_key_management() {
        let mut contract = USS2Contract::new();

        let pk = PublicKey {
            id: "key-1".to_string(),
            key_type: KeyType::EcdsaSecp256k1,
            public_key_hex: "0x123...".to_string(),
            created_at: USS2Contract::current_timestamp(),
            revoked: false,
        };

        contract
            .create_did("0x1111", "0x1111", pk.clone())
            .unwrap();

        let did = "did:unykorn:8810:0x1111";

        // Add key
        let pk2 = PublicKey {
            id: "key-2".to_string(),
            key_type: KeyType::Ed25519,
            public_key_hex: "0x456...".to_string(),
            created_at: USS2Contract::current_timestamp(),
            revoked: false,
        };
        contract
            .add_public_key("0x1111", did, pk2)
            .unwrap();

        let doc = contract.get_did_document(did).unwrap();
        assert_eq!(doc.public_keys.len(), 2);

        // Revoke key
        contract
            .revoke_public_key("0x1111", did, "key-1")
            .unwrap();
        let doc = contract.get_did_document(did).unwrap();
        assert!(doc.public_keys[0].revoked);
    }
}
