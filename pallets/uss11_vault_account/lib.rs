// ================================================================
// USS-11: VAULT-BOUND ACCOUNT ENGINE
// Replaces ERC-6551 with sovereign vault primitives
// ================================================================

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

// ================================================================
// TYPES
// ================================================================

pub type VaultId = Uuid;
pub type UnykId = Uuid;
pub type AssetId = String;
pub type Balance = u128;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VaultType {
    Identity,    // Personal vault
    Custody,     // Third-party custody
    Multisig,    // Multi-signature vault
    Agent,       // AI agent vault
    Treasury,    // Protocol treasury
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultRules {
    pub spending_limit: Option<Balance>,
    pub withdrawal_delay: u64, // seconds
    pub multisig_threshold: u8,
    pub authorized_agents: Vec<UnykId>,
    pub daily_limit: Option<Balance>,
    pub whitelist_only: bool,
    pub require_2fa: bool,
}

impl Default for VaultRules {
    fn default() -> Self {
        Self {
            spending_limit: None,
            withdrawal_delay: 0,
            multisig_threshold: 1,
            authorized_agents: vec![],
            daily_limit: None,
            whitelist_only: false,
            require_2fa: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceState {
    pub frozen: bool,
    pub sanctions_blocked: bool,
    pub transfer_restrictions: Vec<String>,
    pub jurisdiction: String,
    pub kyc_required: bool,
}

impl Default for ComplianceState {
    fn default() -> Self {
        Self {
            frozen: false,
            sanctions_blocked: false,
            transfer_restrictions: vec![],
            jurisdiction: "global".to_string(),
            kyc_required: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultPermissions {
    pub agent_access: bool,
    pub staking_enabled: bool,
    pub minting_enabled: bool,
    pub governance_rights: bool,
    pub lending_enabled: bool,
    pub derivatives_enabled: bool,
}

impl Default for VaultPermissions {
    fn default() -> Self {
        Self {
            agent_access: false,
            staking_enabled: true,
            minting_enabled: false,
            governance_rights: true,
            lending_enabled: false,
            derivatives_enabled: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vault {
    pub id: VaultId,
    pub owner_identity_id: UnykId,
    pub vault_type: VaultType,
    
    // Multi-asset balances
    pub balances: HashMap<AssetId, Balance>,
    
    // Programmable rules
    pub rules: VaultRules,
    
    // Compliance state
    pub compliance_state: ComplianceState,
    
    // Permissions
    pub permissions: VaultPermissions,
    
    // Status
    pub active: bool,
    
    // Timestamps
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}

// ================================================================
// ERRORS
// ================================================================

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error("Vault not found: {0}")]
    NotFound(VaultId),
    
    #[error("Vault is frozen: {0}")]
    Frozen(VaultId),
    
    #[error("Vault is sanctions blocked: {0}")]
    SanctionsBlocked(VaultId),
    
    #[error("Insufficient balance: asset {0}, required {1}, available {2}")]
    InsufficientBalance(AssetId, Balance, Balance),
    
    #[error("Spending limit exceeded: limit {0}, attempted {1}")]
    SpendingLimitExceeded(Balance, Balance),
    
    #[error("Withdrawal delay not met: required {0} seconds")]
    WithdrawalDelayNotMet(u64),
    
    #[error("Unauthorized operation")]
    Unauthorized,
    
    #[error("Multisig threshold not met: required {0}, provided {1}")]
    MultisigThresholdNotMet(u8, u8),
    
    #[error("Transfer restricted: {0}")]
    TransferRestricted(String),
    
    #[error("Database error: {0}")]
    DatabaseError(String),
}

pub type Result<T> = std::result::Result<T, VaultError>;

// ================================================================
// TRANSACTION TYPES
// ================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultTransaction {
    pub id: Uuid,
    pub vault_id: VaultId,
    pub tx_type: TransactionType,
    pub asset_id: AssetId,
    pub amount: Balance,
    pub counterparty: Option<VaultId>,
    pub status: TransactionStatus,
    pub initiated_at: chrono::NaiveDateTime,
    pub completed_at: Option<chrono::NaiveDateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TransactionType {
    Deposit,
    Withdrawal,
    Transfer,
    Stake,
    Unstake,
    Mint,
    Burn,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TransactionStatus {
    Pending,
    Delayed,
    RequiresApproval,
    Approved,
    Completed,
    Failed,
    Cancelled,
}

// ================================================================
// USS-11 VAULT ENGINE
// ================================================================

pub struct VaultEngine {
    vaults: HashMap<VaultId, Vault>,
    pending_transactions: HashMap<Uuid, VaultTransaction>,
}

impl VaultEngine {
    pub fn new() -> Self {
        Self {
            vaults: HashMap::new(),
            pending_transactions: HashMap::new(),
        }
    }
    
    // ================================================================
    // VAULT CREATION & MANAGEMENT
    // ================================================================
    
    /// Create a new sovereign vault
    pub fn create_vault(
        &mut self,
        owner_identity_id: UnykId,
        vault_type: VaultType,
    ) -> Result<VaultId> {
        let vault_id = Uuid::new_v4();
        
        let vault = Vault {
            id: vault_id,
            owner_identity_id,
            vault_type,
            balances: HashMap::new(),
            rules: VaultRules::default(),
            compliance_state: ComplianceState::default(),
            permissions: VaultPermissions::default(),
            active: true,
            created_at: chrono::Utc::now().naive_utc(),
            updated_at: chrono::Utc::now().naive_utc(),
        };
        
        self.vaults.insert(vault_id, vault);
        
        Ok(vault_id)
    }
    
    /// Update vault rules
    pub fn update_rules(
        &mut self,
        vault_id: VaultId,
        rules: VaultRules,
    ) -> Result<()> {
        let vault = self.vaults.get_mut(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))?;
        
        vault.rules = rules;
        vault.updated_at = chrono::Utc::now().naive_utc();
        
        Ok(())
    }
    
    /// Update compliance state
    pub fn update_compliance_state(
        &mut self,
        vault_id: VaultId,
        compliance_state: ComplianceState,
    ) -> Result<()> {
        let vault = self.vaults.get_mut(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))?;
        
        vault.compliance_state = compliance_state;
        vault.updated_at = chrono::Utc::now().naive_utc();
        
        Ok(())
    }
    
    /// Freeze vault
    pub fn freeze_vault(&mut self, vault_id: VaultId) -> Result<()> {
        let vault = self.vaults.get_mut(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))?;
        
        vault.compliance_state.frozen = true;
        vault.updated_at = chrono::Utc::now().naive_utc();
        
        Ok(())
    }
    
    /// Unfreeze vault
    pub fn unfreeze_vault(&mut self, vault_id: VaultId) -> Result<()> {
        let vault = self.vaults.get_mut(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))?;
        
        vault.compliance_state.frozen = false;
        vault.updated_at = chrono::Utc::now().naive_utc();
        
        Ok(())
    }
    
    // ================================================================
    // BALANCE OPERATIONS
    // ================================================================
    
    /// Deposit assets into vault
    pub fn deposit(
        &mut self,
        vault_id: VaultId,
        asset_id: AssetId,
        amount: Balance,
    ) -> Result<Uuid> {
        // Check compliance first (before any borrows)
        self.check_compliance(vault_id)?;
        
        let vault = self.vaults.get_mut(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))?;
        
        // Update balance
        *vault.balances.entry(asset_id.clone()).or_insert(0) += amount;
        vault.updated_at = chrono::Utc::now().naive_utc();
        
        // Create transaction record
        let tx = VaultTransaction {
            id: Uuid::new_v4(),
            vault_id,
            tx_type: TransactionType::Deposit,
            asset_id,
            amount,
            counterparty: None,
            status: TransactionStatus::Completed,
            initiated_at: chrono::Utc::now().naive_utc(),
            completed_at: Some(chrono::Utc::now().naive_utc()),
        };
        
        let tx_id = tx.id;
        self.pending_transactions.insert(tx_id, tx);
        
        Ok(tx_id)
    }
    
    /// Withdraw assets from vault
    pub fn withdraw(
        &mut self,
        vault_id: VaultId,
        asset_id: AssetId,
        amount: Balance,
    ) -> Result<Uuid> {
        let vault = self.vaults.get(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))?;
        
        // Check compliance
        self.check_compliance(vault_id)?;
        
        // Check balance
        let current_balance = vault.balances.get(&asset_id).copied().unwrap_or(0);
        if current_balance < amount {
            return Err(VaultError::InsufficientBalance(
                asset_id,
                amount,
                current_balance,
            ));
        }
        
        // Check spending limit
        if let Some(limit) = vault.rules.spending_limit {
            if amount > limit {
                return Err(VaultError::SpendingLimitExceeded(limit, amount));
            }
        }
        
        // Create transaction
        let tx = VaultTransaction {
            id: Uuid::new_v4(),
            vault_id,
            tx_type: TransactionType::Withdrawal,
            asset_id: asset_id.clone(),
            amount,
            counterparty: None,
            status: if vault.rules.withdrawal_delay > 0 {
                TransactionStatus::Delayed
            } else {
                TransactionStatus::Pending
            },
            initiated_at: chrono::Utc::now().naive_utc(),
            completed_at: None,
        };
        
        let tx_id = tx.id;
        self.pending_transactions.insert(tx_id, tx);
        
        // If no delay, execute immediately
        if vault.rules.withdrawal_delay == 0 {
            self.execute_withdrawal(tx_id)?;
        }
        
        Ok(tx_id)
    }
    
    /// Execute pending withdrawal
    fn execute_withdrawal(&mut self, tx_id: Uuid) -> Result<()> {
        let tx = self.pending_transactions.get_mut(&tx_id)
            .ok_or(VaultError::DatabaseError("Transaction not found".to_string()))?;
        
        let vault = self.vaults.get_mut(&tx.vault_id)
            .ok_or(VaultError::NotFound(tx.vault_id))?;
        
        // Deduct balance
        let balance = vault.balances.entry(tx.asset_id.clone()).or_insert(0);
        *balance -= tx.amount;
        
        // Update transaction
        tx.status = TransactionStatus::Completed;
        tx.completed_at = Some(chrono::Utc::now().naive_utc());
        
        vault.updated_at = chrono::Utc::now().naive_utc();
        
        Ok(())
    }
    
    /// Transfer assets between vaults
    pub fn transfer(
        &mut self,
        from_vault: VaultId,
        to_vault: VaultId,
        asset_id: AssetId,
        amount: Balance,
    ) -> Result<Uuid> {
        // Check both vaults exist
        let _from = self.vaults.get(&from_vault)
            .ok_or(VaultError::NotFound(from_vault))?;
        let _to = self.vaults.get(&to_vault)
            .ok_or(VaultError::NotFound(to_vault))?;
        
        // Check compliance for both
        self.check_compliance(from_vault)?;
        self.check_compliance(to_vault)?;
        
        // Check balance
        let from_balance = _from.balances.get(&asset_id).copied().unwrap_or(0);
        if from_balance < amount {
            return Err(VaultError::InsufficientBalance(
                asset_id.clone(),
                amount,
                from_balance,
            ));
        }
        
        // Execute transfer
        let from_vault_mut = self.vaults.get_mut(&from_vault).unwrap();
        *from_vault_mut.balances.get_mut(&asset_id).unwrap() -= amount;
        from_vault_mut.updated_at = chrono::Utc::now().naive_utc();
        
        let to_vault_mut = self.vaults.get_mut(&to_vault).unwrap();
        *to_vault_mut.balances.entry(asset_id.clone()).or_insert(0) += amount;
        to_vault_mut.updated_at = chrono::Utc::now().naive_utc();
        
        // Create transaction record
        let tx = VaultTransaction {
            id: Uuid::new_v4(),
            vault_id: from_vault,
            tx_type: TransactionType::Transfer,
            asset_id,
            amount,
            counterparty: Some(to_vault),
            status: TransactionStatus::Completed,
            initiated_at: chrono::Utc::now().naive_utc(),
            completed_at: Some(chrono::Utc::now().naive_utc()),
        };
        
        let tx_id = tx.id;
        self.pending_transactions.insert(tx_id, tx);
        
        Ok(tx_id)
    }
    
    // ================================================================
    // QUERY OPERATIONS
    // ================================================================
    
    /// Get vault by ID
    pub fn get_vault(&self, vault_id: VaultId) -> Result<&Vault> {
        self.vaults.get(&vault_id)
            .ok_or(VaultError::NotFound(vault_id))
    }
    
    /// Get vault balance for specific asset
    pub fn get_balance(&self, vault_id: VaultId, asset_id: &str) -> Result<Balance> {
        let vault = self.get_vault(vault_id)?;
        Ok(vault.balances.get(asset_id).copied().unwrap_or(0))
    }
    
    /// Get all balances for vault
    pub fn get_all_balances(&self, vault_id: VaultId) -> Result<HashMap<AssetId, Balance>> {
        let vault = self.get_vault(vault_id)?;
        Ok(vault.balances.clone())
    }
    
    /// Get vaults by owner identity
    pub fn get_vaults_by_owner(&self, owner_identity_id: UnykId) -> Vec<&Vault> {
        self.vaults.values()
            .filter(|v| v.owner_identity_id == owner_identity_id)
            .collect()
    }
    
    // ================================================================
    // COMPLIANCE CHECKS
    // ================================================================
    
    fn check_compliance(&self, vault_id: VaultId) -> Result<()> {
        let vault = self.get_vault(vault_id)?;
        
        if vault.compliance_state.frozen {
            return Err(VaultError::Frozen(vault_id));
        }
        
        if vault.compliance_state.sanctions_blocked {
            return Err(VaultError::SanctionsBlocked(vault_id));
        }
        
        Ok(())
    }
}

impl Default for VaultEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ================================================================
// TESTS
// ================================================================

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_vault() {
        let mut engine = VaultEngine::new();
        let owner_id = Uuid::new_v4();
        
        let vault_id = engine.create_vault(owner_id, VaultType::Identity).unwrap();
        
        let vault = engine.get_vault(vault_id).unwrap();
        assert_eq!(vault.vault_type, VaultType::Identity);
        assert_eq!(vault.owner_identity_id, owner_id);
        assert!(vault.active);
    }
    
    #[test]
    fn test_deposit() {
        let mut engine = VaultEngine::new();
        let owner_id = Uuid::new_v4();
        let vault_id = engine.create_vault(owner_id, VaultType::Identity).unwrap();
        
        engine.deposit(vault_id, "UNYK".to_string(), 1000).unwrap();
        
        let balance = engine.get_balance(vault_id, "UNYK").unwrap();
        assert_eq!(balance, 1000);
    }
    
    #[test]
    fn test_withdraw() {
        let mut engine = VaultEngine::new();
        let owner_id = Uuid::new_v4();
        let vault_id = engine.create_vault(owner_id, VaultType::Identity).unwrap();
        
        engine.deposit(vault_id, "UNYK".to_string(), 1000).unwrap();
        engine.withdraw(vault_id, "UNYK".to_string(), 300).unwrap();
        
        let balance = engine.get_balance(vault_id, "UNYK").unwrap();
        assert_eq!(balance, 700);
    }
    
    #[test]
    fn test_insufficient_balance() {
        let mut engine = VaultEngine::new();
        let owner_id = Uuid::new_v4();
        let vault_id = engine.create_vault(owner_id, VaultType::Identity).unwrap();
        
        engine.deposit(vault_id, "UNYK".to_string(), 100).unwrap();
        
        let result = engine.withdraw(vault_id, "UNYK".to_string(), 200);
        assert!(result.is_err());
    }
    
    #[test]
    fn test_transfer() {
        let mut engine = VaultEngine::new();
        let owner1 = Uuid::new_v4();
        let owner2 = Uuid::new_v4();
        
        let vault1 = engine.create_vault(owner1, VaultType::Identity).unwrap();
        let vault2 = engine.create_vault(owner2, VaultType::Identity).unwrap();
        
        engine.deposit(vault1, "UNYK".to_string(), 1000).unwrap();
        engine.transfer(vault1, vault2, "UNYK".to_string(), 400).unwrap();
        
        assert_eq!(engine.get_balance(vault1, "UNYK").unwrap(), 600);
        assert_eq!(engine.get_balance(vault2, "UNYK").unwrap(), 400);
    }
    
    #[test]
    fn test_freeze_vault() {
        let mut engine = VaultEngine::new();
        let owner_id = Uuid::new_v4();
        let vault_id = engine.create_vault(owner_id, VaultType::Identity).unwrap();
        
        engine.deposit(vault_id, "UNYK".to_string(), 1000).unwrap();
        engine.freeze_vault(vault_id).unwrap();
        
        let result = engine.withdraw(vault_id, "UNYK".to_string(), 100);
        assert!(result.is_err());
    }
}
