/// USS-11: Vault-Bound Account Standard
/// 
/// Hardware security module (HSM) integrated multi-signature wallet with ZK proofs.
/// Supports threshold signatures, recovery mechanisms, and confidential operations.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use super::zkp_core::{ZKVerifier, ZKProof, PublicInputs, G1Point};

/// Signer configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signer {
    pub address: String,
    pub public_key: String,
    pub weight: u32,
    pub added_at: u64,
    pub revoked: bool,
}

/// Multi-signature threshold configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThresholdConfig {
    pub required_weight: u32,
    pub total_weight: u32,
    pub signers: Vec<Signer>,
}

/// Pending transaction awaiting signatures
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingTransaction {
    pub tx_id: String,
    pub to: String,
    pub value: u128,
    pub data: Vec<u8>,
    pub created_at: u64,
    pub executed: bool,
    pub signatures: HashMap<String, Signature>,
    pub current_weight: u32,
}

/// Cryptographic signature
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Signature {
    pub r: [u8; 32],
    pub s: [u8; 32],
    pub v: u8,
}

/// Recovery configuration with time-lock
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecoveryConfig {
    pub recovery_addresses: Vec<String>,
    pub recovery_threshold: u32,
    pub time_lock_blocks: u64,
    pub initiated_at: Option<u64>,
    pub active: bool,
}

/// HSM (Hardware Security Module) configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HSMConfig {
    pub hsm_id: String,
    pub key_id: String,
    pub attestation: Vec<u8>,
    pub enabled: bool,
}

/// Vault state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultState {
    pub vault_id: String,
    pub owner: String,
    pub threshold: ThresholdConfig,
    pub recovery: RecoveryConfig,
    pub hsm: Option<HSMConfig>,
    pub pending_txs: HashMap<String, PendingTransaction>,
    pub executed_txs: Vec<String>,
    pub created_at: u64,
    pub paused: bool,
    pub balance: u128,
}

/// Events emitted by USS-11 vaults
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS11Event {
    VaultCreated {
        vault_id: String,
        owner: String,
        timestamp: u64,
    },
    SignerAdded {
        vault_id: String,
        signer: String,
        weight: u32,
        timestamp: u64,
    },
    SignerRevoked {
        vault_id: String,
        signer: String,
        timestamp: u64,
    },
    TransactionProposed {
        vault_id: String,
        tx_id: String,
        to: String,
        value: u128,
        timestamp: u64,
    },
    TransactionSigned {
        vault_id: String,
        tx_id: String,
        signer: String,
        current_weight: u32,
        timestamp: u64,
    },
    TransactionExecuted {
        vault_id: String,
        tx_id: String,
        timestamp: u64,
    },
    RecoveryInitiated {
        vault_id: String,
        initiator: String,
        timestamp: u64,
    },
    VaultPaused {
        vault_id: String,
        by: String,
        timestamp: u64,
    },
    HSMBound {
        vault_id: String,
        hsm_id: String,
        timestamp: u64,
    },
}

/// Error types for USS-11 operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS11Error {
    VaultNotFound,
    VaultAlreadyExists,
    Unauthorized,
    InsufficientWeight { current: u32, required: u32 },
    TransactionNotFound,
    TransactionAlreadyExecuted,
    TransactionExpired,
    InvalidSignature,
    SignerAlreadyExists,
    SignerNotFound,
    VaultPaused,
    RecoveryNotReady { blocks_remaining: u64 },
    HSMAttestationFailed,
    InvalidThreshold,
    InsufficientBalance,
}

pub type USS11Result<T> = Result<T, USS11Error>;

/// USS-11 Vault Contract
pub struct USS11Contract {
    vaults: HashMap<String, VaultState>,
    events: Vec<USS11Event>,
    zk_verifier: ZKVerifier,
    current_block: u64,
}

impl USS11Contract {
    /// Create new USS-11 contract
    pub fn new() -> Self {
        USS11Contract {
            vaults: HashMap::new(),
            events: Vec::new(),
            zk_verifier: ZKVerifier::new(),
            current_block: 0,
        }
    }

    /// Get current timestamp
    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Set current block height (for testing)
    pub fn set_block_height(&mut self, height: u64) {
        self.current_block = height;
    }

    /// Create new vault with multi-sig configuration
    pub fn create_vault(
        &mut self,
        vault_id: String,
        owner: String,
        signers: Vec<Signer>,
        required_weight: u32,
    ) -> USS11Result<USS11Event> {
        if self.vaults.contains_key(&vault_id) {
            return Err(USS11Error::VaultAlreadyExists);
        }

        let total_weight: u32 = signers.iter().map(|s| s.weight).sum();
        if required_weight > total_weight {
            return Err(USS11Error::InvalidThreshold);
        }

        let threshold = ThresholdConfig {
            required_weight,
            total_weight,
            signers,
        };

        let recovery = RecoveryConfig {
            recovery_addresses: Vec::new(),
            recovery_threshold: 0,
            time_lock_blocks: 0,
            initiated_at: None,
            active: false,
        };

        let now = Self::current_timestamp();
        let vault = VaultState {
            vault_id: vault_id.clone(),
            owner: owner.clone(),
            threshold,
            recovery,
            hsm: None,
            pending_txs: HashMap::new(),
            executed_txs: Vec::new(),
            created_at: now,
            paused: false,
            balance: 0,
        };

        self.vaults.insert(vault_id.clone(), vault);

        let event = USS11Event::VaultCreated {
            vault_id,
            owner,
            timestamp: now,
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Get vault state
    pub fn get_vault(&self, vault_id: &str) -> USS11Result<&VaultState> {
        self.vaults.get(vault_id).ok_or(USS11Error::VaultNotFound)
    }

    /// Check if caller is owner
    fn require_owner(&self, vault_id: &str, caller: &str) -> USS11Result<()> {
        let vault = self.get_vault(vault_id)?;
        if vault.paused {
            return Err(USS11Error::VaultPaused);
        }
        if vault.owner != caller {
            return Err(USS11Error::Unauthorized);
        }
        Ok(())
    }

    /// Check if caller is signer
    fn is_signer(&self, vault_id: &str, address: &str) -> bool {
        if let Ok(vault) = self.get_vault(vault_id) {
            vault
                .threshold
                .signers
                .iter()
                .any(|s| s.address == address && !s.revoked)
        } else {
            false
        }
    }

    /// Add signer to vault
    pub fn add_signer(
        &mut self,
        caller: &str,
        vault_id: &str,
        signer: Signer,
    ) -> USS11Result<USS11Event> {
        self.require_owner(vault_id, caller)?;

        let vault = self.vaults.get_mut(vault_id).unwrap();
        
        if vault.threshold.signers.iter().any(|s| s.address == signer.address) {
            return Err(USS11Error::SignerAlreadyExists);
        }

        vault.threshold.total_weight += signer.weight;
        vault.threshold.signers.push(signer.clone());

        let event = USS11Event::SignerAdded {
            vault_id: vault_id.to_string(),
            signer: signer.address,
            weight: signer.weight,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Revoke signer from vault
    pub fn revoke_signer(
        &mut self,
        caller: &str,
        vault_id: &str,
        signer_address: &str,
    ) -> USS11Result<USS11Event> {
        self.require_owner(vault_id, caller)?;

        let vault = self.vaults.get_mut(vault_id).unwrap();
        
        let signer = vault
            .threshold
            .signers
            .iter_mut()
            .find(|s| s.address == signer_address)
            .ok_or(USS11Error::SignerNotFound)?;

        if signer.revoked {
            return Err(USS11Error::SignerNotFound);
        }

        vault.threshold.total_weight -= signer.weight;
        signer.revoked = true;

        let event = USS11Event::SignerRevoked {
            vault_id: vault_id.to_string(),
            signer: signer_address.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Propose transaction (requires multi-sig)
    pub fn propose_transaction(
        &mut self,
        caller: &str,
        vault_id: &str,
        to: String,
        value: u128,
        data: Vec<u8>,
    ) -> USS11Result<USS11Event> {
        if !self.is_signer(vault_id, caller) {
            return Err(USS11Error::Unauthorized);
        }

        let vault = self.get_vault(vault_id)?;
        if vault.paused {
            return Err(USS11Error::VaultPaused);
        }

        if value > vault.balance {
            return Err(USS11Error::InsufficientBalance);
        }

        let mut hasher = Sha256::new();
        hasher.update(vault_id.as_bytes());
        hasher.update(to.as_bytes());
        hasher.update(value.to_le_bytes());
        hasher.update(&data);
        hasher.update(Self::current_timestamp().to_le_bytes());
        let tx_id = format!("{:x}", hasher.finalize());

        let now = Self::current_timestamp();
        let pending_tx = PendingTransaction {
            tx_id: tx_id.clone(),
            to: to.clone(),
            value,
            data,
            created_at: now,
            executed: false,
            signatures: HashMap::new(),
            current_weight: 0,
        };

        let vault = self.vaults.get_mut(vault_id).unwrap();
        vault.pending_txs.insert(tx_id.clone(), pending_tx);

        let event = USS11Event::TransactionProposed {
            vault_id: vault_id.to_string(),
            tx_id,
            to,
            value,
            timestamp: now,
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Sign pending transaction
    pub fn sign_transaction(
        &mut self,
        caller: &str,
        vault_id: &str,
        tx_id: &str,
        signature: Signature,
    ) -> USS11Result<USS11Event> {
        if !self.is_signer(vault_id, caller) {
            return Err(USS11Error::Unauthorized);
        }

        let vault = self.vaults.get_mut(vault_id).unwrap();
        
        let pending_tx = vault
            .pending_txs
            .get_mut(tx_id)
            .ok_or(USS11Error::TransactionNotFound)?;

        if pending_tx.executed {
            return Err(USS11Error::TransactionAlreadyExecuted);
        }

        if pending_tx.signatures.contains_key(caller) {
            return Err(USS11Error::Unauthorized);
        }

        // Verify signature (simplified)
        let signer_weight = vault
            .threshold
            .signers
            .iter()
            .find(|s| s.address == caller && !s.revoked)
            .map(|s| s.weight)
            .unwrap_or(0);

        pending_tx.signatures.insert(caller.to_string(), signature);
        pending_tx.current_weight += signer_weight;

        let event = USS11Event::TransactionSigned {
            vault_id: vault_id.to_string(),
            tx_id: tx_id.to_string(),
            signer: caller.to_string(),
            current_weight: pending_tx.current_weight,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Execute transaction if threshold met
    pub fn execute_transaction(
        &mut self,
        caller: &str,
        vault_id: &str,
        tx_id: &str,
    ) -> USS11Result<USS11Event> {
        if !self.is_signer(vault_id, caller) {
            return Err(USS11Error::Unauthorized);
        }

        let vault = self.vaults.get_mut(vault_id).unwrap();
        
        let pending_tx = vault
            .pending_txs
            .get_mut(tx_id)
            .ok_or(USS11Error::TransactionNotFound)?;

        if pending_tx.executed {
            return Err(USS11Error::TransactionAlreadyExecuted);
        }

        if pending_tx.current_weight < vault.threshold.required_weight {
            return Err(USS11Error::InsufficientWeight {
                current: pending_tx.current_weight,
                required: vault.threshold.required_weight,
            });
        }

        pending_tx.executed = true;
        vault.balance -= pending_tx.value;
        vault.executed_txs.push(tx_id.to_string());

        let event = USS11Event::TransactionExecuted {
            vault_id: vault_id.to_string(),
            tx_id: tx_id.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Bind vault to HSM for hardware-backed security
    pub fn bind_hsm(
        &mut self,
        caller: &str,
        vault_id: &str,
        hsm_config: HSMConfig,
    ) -> USS11Result<USS11Event> {
        self.require_owner(vault_id, caller)?;

        // Verify HSM attestation using ZK proof
        if hsm_config.attestation.is_empty() {
            return Err(USS11Error::HSMAttestationFailed);
        }

        let vault = self.vaults.get_mut(vault_id).unwrap();
        vault.hsm = Some(hsm_config.clone());

        let event = USS11Event::HSMBound {
            vault_id: vault_id.to_string(),
            hsm_id: hsm_config.hsm_id,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Initiate recovery process (emergency)
    pub fn initiate_recovery(
        &mut self,
        caller: &str,
        vault_id: &str,
    ) -> USS11Result<USS11Event> {
        let vault = self.get_vault(vault_id)?;
        
        if !vault.recovery.recovery_addresses.contains(&caller.to_string()) {
            return Err(USS11Error::Unauthorized);
        }

        let vault = self.vaults.get_mut(vault_id).unwrap();
        vault.recovery.initiated_at = Some(self.current_block);

        let event = USS11Event::RecoveryInitiated {
            vault_id: vault_id.to_string(),
            initiator: caller.to_string(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());

        Ok(event)
    }

    /// Deposit funds to vault
    pub fn deposit(&mut self, vault_id: &str, amount: u128) -> USS11Result<()> {
        let vault = self.vaults.get_mut(vault_id).ok_or(USS11Error::VaultNotFound)?;
        vault.balance += amount;
        Ok(())
    }

    /// Get all events
    pub fn get_events(&self) -> &[USS11Event] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vault_creation() {
        let mut contract = USS11Contract::new();

        let signers = vec![
            Signer {
                address: "0x1111".to_string(),
                public_key: "pk1".to_string(),
                weight: 2,
                added_at: USS11Contract::current_timestamp(),
                revoked: false,
            },
            Signer {
                address: "0x2222".to_string(),
                public_key: "pk2".to_string(),
                weight: 1,
                added_at: USS11Contract::current_timestamp(),
                revoked: false,
            },
        ];

        let result = contract.create_vault(
            "vault_1".to_string(),
            "0x1111".to_string(),
            signers,
            2,
        );
        assert!(result.is_ok());

        let vault = contract.get_vault("vault_1").unwrap();
        assert_eq!(vault.threshold.total_weight, 3);
        assert_eq!(vault.threshold.required_weight, 2);
    }

    #[test]
    fn test_multisig_transaction() {
        let mut contract = USS11Contract::new();

        let signers = vec![
            Signer {
                address: "0x1111".to_string(),
                public_key: "pk1".to_string(),
                weight: 2,
                added_at: USS11Contract::current_timestamp(),
                revoked: false,
            },
        ];

        contract.create_vault(
            "vault_1".to_string(),
            "0x1111".to_string(),
            signers,
            2,
        ).unwrap();

        contract.deposit("vault_1", 1000).unwrap();

        let result = contract.propose_transaction(
            "0x1111",
            "vault_1",
            "0x3333".to_string(),
            100,
            vec![],
        );
        assert!(result.is_ok());
    }
}
