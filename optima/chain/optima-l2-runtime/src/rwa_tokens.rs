use crate::types::*;
use anyhow::{anyhow, Result};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use tracing::{info, warn};

/// RWA Token Module
/// 
/// Manages tokenized real-world assets like gold, real estate, etc.
/// Each RWA token is backed by a specific Unykorn L1 vault.
pub struct RwaTokenRegistry {
    /// Token balances: token_symbol -> (address -> amount)
    balances: Arc<RwLock<HashMap<String, HashMap<Address, Amount>>>>,
    
    /// Token metadata
    tokens: Arc<RwLock<HashMap<String, TokenMetadata>>>,
    
    /// Vault allowances per token
    allowances: Arc<RwLock<HashMap<String, VaultAllowance>>>,
    
    /// Total supply per token
    supplies: Arc<RwLock<HashMap<String, Amount>>>,
}

impl RwaTokenRegistry {
    pub fn new() -> Self {
        Self {
            balances: Arc::new(RwLock::new(HashMap::new())),
            tokens: Arc::new(RwLock::new(HashMap::new())),
            allowances: Arc::new(RwLock::new(HashMap::new())),
            supplies: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a new RWA token backed by a vault
    pub fn register_token(
        &self,
        metadata: TokenMetadata,
        allowance: VaultAllowance,
    ) -> Result<()> {
        let symbol = metadata.symbol.clone();
        
        let mut tokens = self.tokens.write().unwrap();
        if tokens.contains_key(&symbol) {
            return Err(anyhow!("Token {} already registered", symbol));
        }
        
        tokens.insert(symbol.clone(), metadata.clone());
        
        let mut allowances = self.allowances.write().unwrap();
        allowances.insert(symbol.clone(), allowance);
        
        let mut supplies = self.supplies.write().unwrap();
        supplies.insert(symbol.clone(), 0);
        
        let mut balances = self.balances.write().unwrap();
        balances.insert(symbol.clone(), HashMap::new());
        
        info!(
            "Registered RWA token: {} ({})",
            metadata.name, metadata.symbol
        );
        
        Ok(())
    }

    /// Mint RWA tokens to an address
    pub fn mint(&self, token_symbol: &str, to: Address, amount: Amount) -> Result<TxResult> {
        // Check if token exists
        {
            let tokens = self.tokens.read().unwrap();
            if !tokens.contains_key(token_symbol) {
                return Ok(TxResult {
                    success: false,
                    tx_hash: format!("mint_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
                    message: format!("Token {} not found", token_symbol),
                });
            }
        }

        // Check allowance
        let mut allowances = self.allowances.write().unwrap();
        let allowance = allowances.get_mut(token_symbol).unwrap();
        
        if !allowance.is_available(amount) {
            warn!(
                "Insufficient allowance for {}: requested {}, available {}",
                token_symbol,
                amount,
                allowance.available()
            );
            return Ok(TxResult {
                success: false,
                tx_hash: format!("mint_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
                message: format!(
                    "Insufficient vault allowance for {}. Requested: {}, Available: {}",
                    token_symbol, amount, allowance.available()
                ),
            });
        }

        // Update balances
        let mut balances = self.balances.write().unwrap();
        let token_balances = balances.get_mut(token_symbol).unwrap();
        let current_balance = token_balances.get(&to).copied().unwrap_or(0);
        token_balances.insert(to.clone(), current_balance + amount);

        // Update supply
        let mut supplies = self.supplies.write().unwrap();
        let supply = supplies.get_mut(token_symbol).unwrap();
        *supply += amount;

        // Update allowance
        allowance.utilization += amount;

        info!(
            "Minted {} {} to {}. Total supply: {}",
            amount, token_symbol, to, *supply
        );

        Ok(TxResult {
            success: true,
            tx_hash: format!("mint_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            message: format!("Minted {} {} to {}", amount, token_symbol, to),
        })
    }

    /// Burn RWA tokens from an address
    pub fn burn(&self, token_symbol: &str, from: Address, amount: Amount) -> Result<TxResult> {
        let mut balances = self.balances.write().unwrap();
        let token_balances = balances.get_mut(token_symbol).ok_or_else(|| {
            anyhow!("Token {} not found", token_symbol)
        })?;
        
        let current_balance = token_balances.get(&from).copied().unwrap_or(0);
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
        token_balances.insert(from.clone(), current_balance - amount);

        // Update supply
        let mut supplies = self.supplies.write().unwrap();
        let supply = supplies.get_mut(token_symbol).unwrap();
        *supply -= amount;

        // Free up allowance
        let mut allowances = self.allowances.write().unwrap();
        let allowance = allowances.get_mut(token_symbol).unwrap();
        allowance.utilization = allowance.utilization.saturating_sub(amount);

        info!(
            "Burned {} {} from {}. Total supply: {}",
            amount, token_symbol, from, *supply
        );

        Ok(TxResult {
            success: true,
            tx_hash: format!("burn_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            message: format!("Burned {} {} from {}", amount, token_symbol, from),
        })
    }

    /// Transfer RWA tokens between addresses
    pub fn transfer(
        &self,
        token_symbol: &str,
        from: Address,
        to: Address,
        amount: Amount,
    ) -> Result<TxResult> {
        let mut balances = self.balances.write().unwrap();
        let token_balances = balances.get_mut(token_symbol).ok_or_else(|| {
            anyhow!("Token {} not found", token_symbol)
        })?;
        
        let from_balance = token_balances.get(&from).copied().unwrap_or(0);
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
        token_balances.insert(from.clone(), from_balance - amount);
        let to_balance = token_balances.get(&to).copied().unwrap_or(0);
        token_balances.insert(to.clone(), to_balance + amount);

        info!("Transferred {} {} from {} to {}", amount, token_symbol, from, to);

        Ok(TxResult {
            success: true,
            tx_hash: format!("transfer_{}", chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)),
            message: format!("Transferred {} {} from {} to {}", amount, token_symbol, from, to),
        })
    }

    /// Get balance for a specific token and address
    pub fn balance_of(&self, token_symbol: &str, address: &Address) -> Amount {
        self.balances
            .read()
            .unwrap()
            .get(token_symbol)
            .and_then(|balances| balances.get(address).copied())
            .unwrap_or(0)
    }

    /// Get total supply for a token
    pub fn total_supply(&self, token_symbol: &str) -> Amount {
        self.supplies
            .read()
            .unwrap()
            .get(token_symbol)
            .copied()
            .unwrap_or(0)
    }

    /// Get token metadata
    pub fn get_token(&self, token_symbol: &str) -> Option<TokenMetadata> {
        self.tokens.read().unwrap().get(token_symbol).cloned()
    }

    /// List all registered tokens
    pub fn list_tokens(&self) -> Vec<TokenMetadata> {
        self.tokens.read().unwrap().values().cloned().collect()
    }

    /// Get allowance for a token
    pub fn get_allowance(&self, token_symbol: &str) -> Option<VaultAllowance> {
        self.allowances.read().unwrap().get(token_symbol).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_metadata() -> TokenMetadata {
        TokenMetadata {
            symbol: "OGLD-001".to_string(),
            name: "Optima Gold Vault 1".to_string(),
            decimals: 2,
            token_type: TokenType::RwaShare,
        }
    }

    fn create_test_allowance() -> VaultAllowance {
        VaultAllowance {
            vault_id: VaultId("VAULT_GOLD_001".to_string()),
            token_symbol: "OGLD-001".to_string(),
            allowance: 1_000_000_00, // $1,000,000
            utilization: 0,
        }
    }

    #[test]
    fn test_register_token() {
        let registry = RwaTokenRegistry::new();
        let result = registry.register_token(create_test_metadata(), create_test_allowance());
        
        assert!(result.is_ok());
        assert!(registry.get_token("OGLD-001").is_some());
    }

    #[test]
    fn test_mint_rwa_token() {
        let registry = RwaTokenRegistry::new();
        registry.register_token(create_test_metadata(), create_test_allowance()).unwrap();
        
        let result = registry.mint("OGLD-001", "alice".to_string(), 10_000_00).unwrap();
        
        assert!(result.success);
        assert_eq!(registry.balance_of("OGLD-001", &"alice".to_string()), 10_000_00);
        assert_eq!(registry.total_supply("OGLD-001"), 10_000_00);
    }

    #[test]
    fn test_transfer_rwa_token() {
        let registry = RwaTokenRegistry::new();
        registry.register_token(create_test_metadata(), create_test_allowance()).unwrap();
        
        registry.mint("OGLD-001", "alice".to_string(), 10_000_00).unwrap();
        let result = registry.transfer("OGLD-001", "alice".to_string(), "bob".to_string(), 3_000_00).unwrap();
        
        assert!(result.success);
        assert_eq!(registry.balance_of("OGLD-001", &"alice".to_string()), 7_000_00);
        assert_eq!(registry.balance_of("OGLD-001", &"bob".to_string()), 3_000_00);
    }
}
