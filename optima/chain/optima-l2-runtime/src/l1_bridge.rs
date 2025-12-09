use crate::types::*;
use anyhow::Result;
use tracing::info;

/// Mock L1 Bridge Adapter
/// 
/// In production, this communicates with Unykorn L1 to:
/// - Fetch vault allowances
/// - Submit checkpoints
/// - Verify vault NAV updates
/// 
/// For now, provides mock data for development.
pub struct L1BridgeAdapter {
    mock_vaults: Vec<Vault>,
    mock_allowances: Vec<VaultAllowance>,
}

impl L1BridgeAdapter {
    pub fn new_mock() -> Self {
        let mock_vaults = vec![
            Vault {
                vault_id: VaultId("VAULT_001".to_string()),
                asset_type: AssetType::Gold,
                nav: 10_000_000_00, // $10M
                proof_cid: "ipfs://Qm...mock_proof".to_string(),
                appraisal_cid: "ipfs://Qm...mock_appraisal".to_string(),
                custodian: "Brink's Dubai".to_string(),
                last_audit: chrono::Utc::now().timestamp() as u64,
            },
            Vault {
                vault_id: VaultId("VAULT_002".to_string()),
                asset_type: AssetType::RealEstate,
                nav: 5_000_000_00, // $5M
                proof_cid: "ipfs://Qm...mock_proof_2".to_string(),
                appraisal_cid: "ipfs://Qm...mock_appraisal_2".to_string(),
                custodian: "Dubai Properties SPV".to_string(),
                last_audit: chrono::Utc::now().timestamp() as u64,
            },
        ];

        let mock_allowances = vec![
            VaultAllowance {
                vault_id: VaultId("VAULT_001".to_string()),
                token_symbol: "OPTUSD".to_string(),
                allowance: 7_000_000_00, // $7M for OPTUSD
                utilization: 0,
            },
            VaultAllowance {
                vault_id: VaultId("VAULT_001".to_string()),
                token_symbol: "OGLD-001".to_string(),
                allowance: 3_000_000_00, // $3M for gold shares
                utilization: 0,
            },
            VaultAllowance {
                vault_id: VaultId("VAULT_002".to_string()),
                token_symbol: "ORE-001".to_string(),
                allowance: 5_000_000_00, // $5M for real estate shares
                utilization: 0,
            },
        ];

        info!("Initialized mock L1 bridge with {} vaults", mock_vaults.len());

        Self {
            mock_vaults,
            mock_allowances,
        }
    }

    /// Fetch vault information from L1
    pub async fn get_vault(&self, vault_id: &VaultId) -> Result<Option<Vault>> {
        Ok(self.mock_vaults.iter().find(|v| &v.vault_id == vault_id).cloned())
    }

    /// Fetch all vaults from L1
    pub async fn list_vaults(&self) -> Result<Vec<Vault>> {
        Ok(self.mock_vaults.clone())
    }

    /// Fetch allowance for a specific token
    pub async fn get_allowance(&self, token_symbol: &str) -> Result<Option<VaultAllowance>> {
        Ok(self
            .mock_allowances
            .iter()
            .find(|a| a.token_symbol == token_symbol)
            .cloned())
    }

    /// Fetch all allowances for a vault
    pub async fn get_vault_allowances(&self, vault_id: &VaultId) -> Result<Vec<VaultAllowance>> {
        Ok(self
            .mock_allowances
            .iter()
            .filter(|a| &a.vault_id == vault_id)
            .cloned()
            .collect())
    }

    /// Submit L2 checkpoint to L1 (mock implementation)
    pub async fn submit_checkpoint(&self, block_height: u64, state_root: &str) -> Result<()> {
        info!(
            "Mock checkpoint submitted: block={}, root={}",
            block_height, state_root
        );
        Ok(())
    }

    /// Update allowance utilization on L1 (mock implementation)
    pub async fn update_utilization(
        &self,
        token_symbol: &str,
        new_utilization: Amount,
    ) -> Result<()> {
        info!(
            "Mock utilization update: token={}, utilization={}",
            token_symbol, new_utilization
        );
        Ok(())
    }

    /// Verify vault NAV (mock implementation - always returns true)
    pub async fn verify_vault_nav(&self, vault_id: &VaultId, expected_nav: Amount) -> Result<bool> {
        if let Some(vault) = self.get_vault(vault_id).await? {
            Ok(vault.nav == expected_nav)
        } else {
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_fetch_vault() {
        let bridge = L1BridgeAdapter::new_mock();
        let vault = bridge.get_vault(&VaultId("VAULT_001".to_string())).await.unwrap();
        
        assert!(vault.is_some());
        let vault = vault.unwrap();
        assert_eq!(vault.vault_id, VaultId("VAULT_001".to_string()));
        assert_eq!(vault.asset_type, AssetType::Gold);
    }

    #[tokio::test]
    async fn test_fetch_allowance() {
        let bridge = L1BridgeAdapter::new_mock();
        let allowance = bridge.get_allowance("OPTUSD").await.unwrap();
        
        assert!(allowance.is_some());
        let allowance = allowance.unwrap();
        assert_eq!(allowance.allowance, 7_000_000_00);
    }

    #[tokio::test]
    async fn test_list_vaults() {
        let bridge = L1BridgeAdapter::new_mock();
        let vaults = bridge.list_vaults().await.unwrap();
        
        assert_eq!(vaults.len(), 2);
    }
}
