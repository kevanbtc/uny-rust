use crate::types::*;
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn};

/// OPTUSD Stablecoin Module
/// 
/// Manages the minting, burning, and transfer of OPTUSD tokens.
/// Enforces vault allowance limits from Unykorn L1.
pub struct OptusdStablecoin {
    balances: Arc<RwLock<HashMap<Address, Amount>>>,
    total_supply: Arc<RwLock<Amount>>,
    allowance: Arc<RwLock<VaultAllowance>>,
}

impl OptusdStablecoin {
    pub fn new(vault_allowance: VaultAllowance) -> Self {
        Self {
            balances: Arc::new(RwLock::new(HashMap::new())),
            total_supply: Arc::new(RwLock::new(0)),
            allowance: Arc::new(RwLock::new(vault_allowance)),
        }
    }

    /// Mint OPTUSD tokens to an address
    /// 
    /// Checks vault allowance before minting
    pub fn mint(&self, to: Address, amount: Amount) -> Result<TxResult> {
        let mut allowance = self.allowance.write().unwrap();
        
        // Check if allowance is available
        if !allowance.is_available(amount) {
            warn!(
                "Insufficient allowance: requested {}, available {}",
                amount,
                allowance.available()
            );
            return Ok(TxResult {
                success: false,
                tx_hash: format!("mint_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
                message: format!(
                    "Insufficient vault allowance. Requested: {}, Available: {}",
                    amount, allowance.available()
                ),
            });
        }

        // Update balances
        let mut balances = self.balances.write().unwrap();
        let current_balance = balances.get(&to).copied().unwrap_or(0);
        balances.insert(to.clone(), current_balance + amount);

        // Update total supply
        let mut supply = self.total_supply.write().unwrap();
        *supply += amount;

        // Update allowance utilization
        allowance.utilization += amount;

        info!(
            "Minted {} OPTUSD to {}. Total supply: {}",
            amount, to, *supply
        );

        Ok(TxResult {
            success: true,
            tx_hash: format!("mint_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            message: format!("Minted {} OPTUSD to {}", amount, to),
        })
    }

    /// Burn OPTUSD tokens from an address
    /// 
    /// Reduces total supply and frees up vault allowance
    pub fn burn(&self, from: Address, amount: Amount) -> Result<TxResult> {
        let mut balances = self.balances.write().unwrap();
        
        let current_balance = balances.get(&from).copied().unwrap_or(0);
        if current_balance < amount {
            return Ok(TxResult {
                success: false,
                tx_hash: format!("burn_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
                message: format!(
                    "Insufficient balance. Has: {}, Requested: {}",
                    current_balance, amount
                ),
            });
        }

        // Update balance
        balances.insert(from.clone(), current_balance - amount);

        // Update total supply
        let mut supply = self.total_supply.write().unwrap();
        *supply -= amount;

        // Free up allowance
        let mut allowance = self.allowance.write().unwrap();
        allowance.utilization = allowance.utilization.saturating_sub(amount);

        info!(
            "Burned {} OPTUSD from {}. Total supply: {}",
            amount, from, *supply
        );

        Ok(TxResult {
            success: true,
            tx_hash: format!("burn_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            message: format!("Burned {} OPTUSD from {}", amount, from),
        })
    }

    /// Transfer OPTUSD between addresses
    pub fn transfer(&self, from: Address, to: Address, amount: Amount) -> Result<TxResult> {
        let mut balances = self.balances.write().unwrap();
        
        let from_balance = balances.get(&from).copied().unwrap_or(0);
        if from_balance < amount {
            return Ok(TxResult {
                success: false,
                tx_hash: format!("transfer_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
                message: format!(
                    "Insufficient balance. Has: {}, Requested: {}",
                    from_balance, amount
                ),
            });
        }

        // Update balances
        balances.insert(from.clone(), from_balance - amount);
        let to_balance = balances.get(&to).copied().unwrap_or(0);
        balances.insert(to.clone(), to_balance + amount);

        info!("Transferred {} OPTUSD from {} to {}", amount, from, to);

        Ok(TxResult {
            success: true,
            tx_hash: format!("transfer_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            message: format!("Transferred {} OPTUSD from {} to {}", amount, from, to),
        })
    }

    /// Get balance for an address
    pub fn balance_of(&self, address: &Address) -> Amount {
        self.balances.read().unwrap().get(address).copied().unwrap_or(0)
    }

    /// Get total supply
    pub fn total_supply(&self) -> Amount {
        *self.total_supply.read().unwrap()
    }

    /// Get current allowance info
    pub fn get_allowance(&self) -> VaultAllowance {
        self.allowance.read().unwrap().clone()
    }

    /// Update vault allowance (called by bridge adapter)
    pub fn update_allowance(&self, new_allowance: VaultAllowance) -> Result<()> {
        let mut allowance = self.allowance.write().unwrap();
        *allowance = new_allowance;
        info!("Updated OPTUSD vault allowance: {:?}", allowance);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_allowance() -> VaultAllowance {
        VaultAllowance {
            vault_id: VaultId("VAULT_001".to_string()),
            token_symbol: "OPTUSD".to_string(),
            allowance: 10_000_00, // $10,000.00
            utilization: 0,
        }
    }

    #[test]
    fn test_mint_within_allowance() {
        let stablecoin = OptusdStablecoin::new(create_test_allowance());
        let result = stablecoin.mint("alice".to_string(), 5_000_00).unwrap();
        
        assert!(result.success);
        assert_eq!(stablecoin.balance_of(&"alice".to_string()), 5_000_00);
        assert_eq!(stablecoin.total_supply(), 5_000_00);
    }

    #[test]
    fn test_mint_exceeds_allowance() {
        let stablecoin = OptusdStablecoin::new(create_test_allowance());
        let result = stablecoin.mint("alice".to_string(), 15_000_00).unwrap();
        
        assert!(!result.success);
        assert_eq!(stablecoin.balance_of(&"alice".to_string()), 0);
    }

    #[test]
    fn test_burn_frees_allowance() {
        let stablecoin = OptusdStablecoin::new(create_test_allowance());
        
        stablecoin.mint("alice".to_string(), 5_000_00).unwrap();
        stablecoin.burn("alice".to_string(), 2_000_00).unwrap();
        
        assert_eq!(stablecoin.balance_of(&"alice".to_string()), 3_000_00);
        assert_eq!(stablecoin.total_supply(), 3_000_00);
        
        let allowance = stablecoin.get_allowance();
        assert_eq!(allowance.utilization, 3_000_00);
        assert_eq!(allowance.available(), 7_000_00);
    }

    #[test]
    fn test_transfer() {
        let stablecoin = OptusdStablecoin::new(create_test_allowance());
        
        stablecoin.mint("alice".to_string(), 5_000_00).unwrap();
        let result = stablecoin.transfer("alice".to_string(), "bob".to_string(), 2_000_00).unwrap();
        
        assert!(result.success);
        assert_eq!(stablecoin.balance_of(&"alice".to_string()), 3_000_00);
        assert_eq!(stablecoin.balance_of(&"bob".to_string()), 2_000_00);
    }
}
