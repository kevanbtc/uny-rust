use serde::{Deserialize, Serialize};
use std::fmt;

/// Account address type
pub type Address = String;

/// Amount in smallest unit (e.g., cents for USD)
pub type Amount = u64;

/// Vault identifier
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VaultId(pub String);

impl fmt::Display for VaultId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Asset types supported by the system
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetType {
    Gold,
    RealEstate,
    Sukuk,
    Bond,
    RevenueStream,
    Other(String),
}

/// Vault information from Unykorn L1
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vault {
    pub vault_id: VaultId,
    pub asset_type: AssetType,
    pub nav: Amount, // Net Asset Value in cents
    pub proof_cid: String, // IPFS CID
    pub appraisal_cid: String, // IPFS CID
    pub custodian: String,
    pub last_audit: u64, // Unix timestamp
}

/// Allowance granted from L1 vault to L2 token
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultAllowance {
    pub vault_id: VaultId,
    pub token_symbol: String,
    pub allowance: Amount,
    pub utilization: Amount,
}

impl VaultAllowance {
    pub fn available(&self) -> Amount {
        self.allowance.saturating_sub(self.utilization)
    }

    pub fn is_available(&self, amount: Amount) -> bool {
        self.available() >= amount
    }
}

/// Token metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenMetadata {
    pub symbol: String,
    pub name: String,
    pub decimals: u8,
    pub token_type: TokenType,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TokenType {
    Stablecoin,
    RwaShare,
    Strategy,
}

/// Account balance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Balance {
    pub address: Address,
    pub token_symbol: String,
    pub amount: Amount,
}

/// Transaction result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TxResult {
    pub success: bool,
    pub tx_hash: String,
    pub message: String,
}

/// Jurisdiction codes
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Jurisdiction {
    UAE,      // Dubai
    TR,       // Turkey
    JO,       // Jordan
    BH,       // Bahrain
    Other(String),
}

impl fmt::Display for Jurisdiction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Jurisdiction::UAE => write!(f, "UAE"),
            Jurisdiction::TR => write!(f, "TR"),
            Jurisdiction::JO => write!(f, "JO"),
            Jurisdiction::BH => write!(f, "BH"),
            Jurisdiction::Other(s) => write!(f, "{}", s),
        }
    }
}

/// Compliance check result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceCheck {
    pub can_mint: bool,
    pub can_transfer: bool,
    pub can_redeem: bool,
    pub can_access_product: bool,
    pub reason: Option<String>,
}

impl ComplianceCheck {
    pub fn approved() -> Self {
        Self {
            can_mint: true,
            can_transfer: true,
            can_redeem: true,
            can_access_product: true,
            reason: None,
        }
    }

    pub fn denied(reason: &str) -> Self {
        Self {
            can_mint: false,
            can_transfer: false,
            can_redeem: false,
            can_access_product: false,
            reason: Some(reason.to_string()),
        }
    }
}
