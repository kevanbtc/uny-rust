/// Vault - Universal multi-asset treasury for sovereign identities
/// 
/// Each identity has one vault that holds:
/// - Sector tokens (LRN, EnergyToken, CarbonCredit, etc.)
/// - Bonds (sector-specific bond instruments)
/// - Stablecoins (USDC/DAI/protocol stables)
/// - RWA tokens (tokenized real-world assets)
/// 
/// Vault operations require:
/// - Identity signature OR
/// - Controller approval (for restricted identities) OR
/// - Multi-sig (identity + controller)

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use sqlx::Row;

/// Asset type classification for multi-sector vaults
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AssetType {
    /// Education sector token (LearnCoin)
    LearnCoin,
    /// Energy sector token (kWh credits)
    EnergyToken,
    /// Carbon sector token (CO2e credits)
    CarbonCredit,
    /// Gold-backed tokens
    GoldToken,
    /// Sector-specific bonds
    Bond(String), // e.g., Bond("Education"), Bond("Energy")
    /// Protocol stablecoins
    Stable(String), // e.g., Stable("USDC"), Stable("DAI")
    /// Generic sector token
    SectorToken(String),
    /// Real-world asset token
    RWAToken(String),
}

impl AssetType {
    pub fn display_name(&self) -> String {
        match self {
            AssetType::LearnCoin => "LearnCoin".to_string(),
            AssetType::EnergyToken => "EnergyToken".to_string(),
            AssetType::CarbonCredit => "CarbonCredit".to_string(),
            AssetType::GoldToken => "GoldToken".to_string(),
            AssetType::Bond(sector) => format!("{} Bond", sector),
            AssetType::Stable(name) => name.clone(),
            AssetType::SectorToken(sector) => format!("{} Token", sector),
            AssetType::RWAToken(asset) => format!("RWA: {}", asset),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Vault {
    /// Vault owner (identity ID)
    pub owner_id: String,
    
    /// Multi-asset balances
    /// Note: Serialized as array of [key, value] pairs for JSON compatibility
    #[serde(with = "tuple_vec_map")]
    pub assets: HashMap<AssetType, u128>,
    
    /// Withdrawal schedule (age/time-based unlocks)
    pub withdraw_locks: WithdrawSchedule,
    
    /// Controller account IDs with spending limits
    pub controllers: HashMap<String, ControllerPermissions>,
    
    /// Pending rewards per asset type (not yet claimed)
    #[serde(with = "tuple_vec_map")]
    pub pending_rewards: HashMap<AssetType, u128>,
    
    /// Daily redemption tracking per asset type
    #[serde(with = "tuple_vec_map")]
    pub daily_redemptions: HashMap<AssetType, DailyRedemptionTracker>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WithdrawSchedule {
    /// Minimum age/time to withdraw without controller approval
    pub min_age_full_control: u8,
    
    /// Age-based unlock percentages (for age-restricted identities)
    pub unlock_schedule: Vec<(u8, f64)>, // (age, percentage)
}

impl Default for WithdrawSchedule {
    fn default() -> Self {
        Self {
            min_age_full_control: 18,
            unlock_schedule: vec![
                (13, 0.10), // 10% at age 13
                (15, 0.25), // 25% at age 15
                (17, 0.50), // 50% at age 17
                (18, 1.00), // 100% at age 18
            ],
        }
    }
}

impl WithdrawSchedule {
    /// Create unrestricted schedule (for non-age-gated identities)
    pub fn unrestricted() -> Self {
        Self {
            min_age_full_control: 0,
            unlock_schedule: vec![(0, 1.0)],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControllerPermissions {
    /// Daily spending limits per asset type
    pub daily_limits: HashMap<AssetType, u128>,
    
    /// Can approve large transactions
    pub can_approve_large_tx: bool,
    
    /// Can convert between asset types
    pub can_convert_assets: bool,
    
    /// Can redeem for stablecoins
    pub can_redeem_stable: bool,
}

/// Legacy type alias
#[deprecated(since = "0.1.0", note = "Use ControllerPermissions")]
pub type GuardianPermissions = ControllerPermissions;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyRedemptionTracker {
    /// Amount redeemed today
    pub redeemed_today: u128,
    
    /// Daily limit (reset at midnight UTC)
    pub daily_limit: u128,
    
    /// Last redemption timestamp
    pub last_redemption_time: u64,
}

impl Default for DailyRedemptionTracker {
    fn default() -> Self {
        Self {
            redeemed_today: 0,
            daily_limit: 500, // 500 LRN per day default
            last_redemption_time: 0,
        }
    }
}

impl Vault {
    /// Create new vault for identity
    pub fn new(owner_id: String) -> Self {
        Self {
            owner_id,
            assets: HashMap::new(),
            withdraw_locks: WithdrawSchedule::default(),
            controllers: HashMap::new(),
            pending_rewards: HashMap::new(),
            daily_redemptions: HashMap::new(),
        }
    }
    
    /// Create unrestricted vault (for non-age-gated identities)
    pub fn new_unrestricted(owner_id: String) -> Self {
        Self {
            owner_id,
            assets: HashMap::new(),
            withdraw_locks: WithdrawSchedule::unrestricted(),
            controllers: HashMap::new(),
            pending_rewards: HashMap::new(),
            daily_redemptions: HashMap::new(),
        }
    }
    
    /// Legacy constructor for student vaults
    #[deprecated(since = "0.1.0", note = "Use new() or new_unrestricted()")]
    pub fn new_student(student_id: String) -> Self {
        Self::new(student_id)
    }
    
    /// Add controller with permissions
    pub fn add_controller(&mut self, controller_id: String, permissions: ControllerPermissions) {
        self.controllers.insert(controller_id, permissions);
    }
    
    /// Get asset balance
    pub fn get_balance(&self, asset_type: &AssetType) -> u128 {
        *self.assets.get(asset_type).unwrap_or(&0)
    }
    
    /// Credit asset (from minting/earning)
    pub fn credit_asset(&mut self, asset_type: AssetType, amount: u128) {
        *self.assets.entry(asset_type).or_insert(0) += amount;
    }
    
    /// Debit asset (for transfers/conversions)
    pub fn debit_asset(&mut self, asset_type: &AssetType, amount: u128) -> Result<()> {
        let balance = self.get_balance(asset_type);
        if balance < amount {
            bail!("Insufficient {} balance: {} < {}", asset_type.display_name(), balance, amount);
        }
        *self.assets.get_mut(asset_type).unwrap() -= amount;
        Ok(())
    }
    
    /// Credit pending rewards (awaiting controller approval)
    pub fn credit_pending_rewards(&mut self, asset_type: AssetType, amount: u128) {
        *self.pending_rewards.entry(asset_type).or_insert(0) += amount;
    }
    
    /// Claim pending rewards (move to active balance)
    pub fn claim_pending_rewards(&mut self, asset_type: &AssetType) -> u128 {
        let amount = self.pending_rewards.remove(asset_type).unwrap_or(0);
        self.credit_asset(asset_type.clone(), amount);
        amount
    }
    
    // Legacy method aliases for backward compatibility
    #[deprecated(since = "0.1.0", note = "Use credit_asset(AssetType::LearnCoin, amount)")]
    pub fn credit_learncoin(&mut self, amount: u128) {
        self.credit_asset(AssetType::LearnCoin, amount);
    }
    
    /// Convert asset to bonds (universal asset conversion)
    pub fn convert_to_bonds(
        &mut self,
        from_asset: &AssetType,
        amount: u128,
        conversion_rate: f64, // from_asset per bond
        bond_sector: String,
    ) -> Result<u128> {
        self.debit_asset(from_asset, amount)?;
        
        let bond_amount = (amount as f64 / conversion_rate) as u128;
        let bond_asset = AssetType::Bond(bond_sector);
        self.credit_asset(bond_asset, bond_amount);
        
        Ok(bond_amount)
    }
    
    /// Redeem asset for stablecoins (capped daily)
    pub fn redeem_for_stable(
        &mut self,
        from_asset: &AssetType,
        amount: u128,
        redemption_rate: f64, // from_asset per USD
        stable_name: String,
        current_timestamp: u64,
    ) -> Result<u128> {
        // Check daily limit (borrow tracker immutably first)
        {
            let tracker = self.daily_redemptions
                .entry(from_asset.clone())
                .or_insert_with(DailyRedemptionTracker::default);
            
            // Check daily limit reset
            let should_reset = should_reset_daily_limit(tracker, current_timestamp);
            let current_redeemed = if should_reset { 0 } else { tracker.redeemed_today };
            let daily_limit = tracker.daily_limit;
            
            if current_redeemed + amount > daily_limit {
                bail!(
                    "Daily redemption limit exceeded: {} + {} > {}",
                    current_redeemed,
                    amount,
                    daily_limit
                );
            }
        }
        
        // Debit source asset
        self.debit_asset(from_asset, amount)?;
        
        // Credit stable
        let stable_amount = (amount as f64 / redemption_rate) as u128;
        let stable_asset = AssetType::Stable(stable_name);
        self.credit_asset(stable_asset, stable_amount);
        
        // Update redemption tracking
        let tracker = self.daily_redemptions.get_mut(from_asset).unwrap();
        if should_reset_daily_limit(tracker, current_timestamp) {
            tracker.redeemed_today = amount;
        } else {
            tracker.redeemed_today += amount;
        }
        tracker.last_redemption_time = current_timestamp;
        
        Ok(stable_amount)
    }
    
    /// Transfer asset to another vault
    pub fn transfer_asset(
        &mut self,
        asset_type: &AssetType,
        amount: u128,
        to_vault: &mut Vault,
    ) -> Result<()> {
        self.debit_asset(asset_type, amount)?;
        to_vault.credit_asset(asset_type.clone(), amount);
        Ok(())
    }
    
    /// Get total value in reference asset
    pub fn total_value_in_asset(
        &self,
        reference_asset: &AssetType,
        exchange_rates: &HashMap<AssetType, f64>,
    ) -> u128 {
        let mut total = 0u128;
        for (asset, balance) in &self.assets {
            if asset == reference_asset {
                total += balance;
            } else if let Some(rate) = exchange_rates.get(asset) {
                total += (*balance as f64 * rate) as u128;
            }
        }
        total
    }
    
    // Legacy method aliases
    #[deprecated(since = "0.1.0", note = "Use convert_to_bonds")]
    pub fn convert_lrn_to_bonds(&mut self, lrn_amount: u128, conversion_rate: f64) -> Result<u128> {
        self.convert_to_bonds(&AssetType::LearnCoin, lrn_amount, conversion_rate, "Education".to_string())
    }
    
    #[deprecated(since = "0.1.0", note = "Use redeem_for_stable")]
    pub fn redeem_lrn_for_stable(
        &mut self,
        lrn_amount: u128,
        redemption_rate: f64,
        current_timestamp: u64,
    ) -> Result<u128> {
        self.redeem_for_stable(&AssetType::LearnCoin, lrn_amount, redemption_rate, "USDC".to_string(), current_timestamp)
    }
    
    #[deprecated(since = "0.1.0", note = "Use transfer_asset")]
    pub fn transfer_lrn(&mut self, amount: u128, to_vault: &mut Vault) -> Result<()> {
        self.transfer_asset(&AssetType::LearnCoin, amount, to_vault)
    }
    
    /// Calculate unlocked percentage based on age
    pub fn unlocked_percentage(&self, age: u8) -> f64 {
        if age >= self.withdraw_locks.min_age_full_control {
            return 1.0;
        }
        
        // Find the highest unlock percentage for the given age
        let mut max_percentage = 0.0;
        for (unlock_age, percentage) in &self.withdraw_locks.unlock_schedule {
            if age >= *unlock_age && *percentage > max_percentage {
                max_percentage = *percentage;
            }
        }
        
        max_percentage
    }
    
    /// Get available balance for withdrawal based on age
    pub fn available_balance(&self, asset_type: &AssetType, age: u8) -> u128 {
        let unlock_pct = self.unlocked_percentage(age);
        let balance = self.get_balance(asset_type);
        (balance as f64 * unlock_pct) as u128
    }
}

/// Helper function for daily limit reset check
fn should_reset_daily_limit(tracker: &DailyRedemptionTracker, current_timestamp: u64) -> bool {
    const ONE_DAY: u64 = 86400;
    current_timestamp - tracker.last_redemption_time >= ONE_DAY
}

/// Vault registry (manages all identity vaults with Postgres persistence)
pub struct VaultRegistry {
    vaults: HashMap<String, Vault>,
}

impl VaultRegistry {
    pub fn new() -> Self {
        Self {
            vaults: HashMap::new(),
        }
    }
    
    /// Create vault for identity
    pub fn create_vault(&mut self, owner_id: String, unrestricted: bool) -> Result<()> {
        if self.vaults.contains_key(&owner_id) {
            bail!("Vault already exists for identity {}", owner_id);
        }
        let vault = if unrestricted {
            Vault::new_unrestricted(owner_id.clone())
        } else {
            Vault::new(owner_id.clone())
        };
        self.vaults.insert(owner_id, vault);
        Ok(())
    }
    
    /// Save vault to Postgres database
    pub async fn save_vault(
        &self,
        identity_id: &str,
        db_pool: &sqlx::PgPool,
    ) -> Result<()> {
        let vault = self.vaults.get(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Vault not found: {}", identity_id))?;
        
        let vault_json = serde_json::to_value(vault)?;
        
        sqlx::query(
            "INSERT INTO vaults (identity_id, vault_data, updated_at) 
             VALUES ($1, $2, NOW()) 
             ON CONFLICT (identity_id) 
             DO UPDATE SET vault_data = $2, updated_at = NOW()"
        )
        .bind(identity_id)
        .bind(vault_json)
        .execute(db_pool)
        .await?;
        
        Ok(())
    }
    
    /// Load vault from Postgres database
    /// Remove vault from cache (forces reload on next access)
    pub fn remove_from_cache(&mut self, identity_id: &str) {
        self.vaults.remove(identity_id);
    }
    
    pub async fn load_vault(
        &mut self,
        identity_id: &str,
        db_pool: &sqlx::PgPool,
    ) -> Result<Option<Vault>> {
        // Check cache first
        if let Some(vault) = self.vaults.get(identity_id) {
            return Ok(Some(vault.clone()));
        }
        
        // Load from database
        let result = sqlx::query(
            "SELECT vault_data FROM vaults WHERE identity_id = $1"
        )
        .bind(identity_id)
        .fetch_optional(db_pool)
        .await?;
        
        if let Some(row) = result {
            let vault_json: serde_json::Value = row.try_get("vault_data")?;
            eprintln!("📋 Vault JSON from database: {}", serde_json::to_string_pretty(&vault_json).unwrap_or_else(|_| "Error".to_string()));
            
            let vault: Vault = serde_json::from_value(vault_json)?;
            eprintln!("💰 Deserialized vault assets: {:?}", vault.assets);
            
            self.vaults.insert(identity_id.to_string(), vault.clone());
            Ok(Some(vault))
        } else {
            Ok(None)
        }
    }
    
    /// Get vault (loads from DB if not in cache)
    pub async fn get_vault_with_db(
        &mut self,
        identity_id: &str,
        db_pool: &sqlx::PgPool,
    ) -> Result<Option<Vault>> {
        self.load_vault(identity_id, db_pool).await
    }
    
    /// Get vault (in-memory only)
    pub fn get_vault(&self, owner_id: &str) -> Option<&Vault> {
        self.vaults.get(owner_id)
    }
    
    /// Get mutable vault (in-memory only)
    pub fn get_vault_mut(&mut self, owner_id: &str) -> Option<&mut Vault> {
        self.vaults.get_mut(owner_id)
    }
    
    /// List all vaults
    pub fn list_vaults(&self) -> Vec<&Vault> {
        self.vaults.values().collect()
    }
    
    /// Get total balance across all vaults for specific asset
    pub fn total_supply(&self, asset_type: &AssetType) -> u128 {
        self.vaults
            .values()
            .map(|v| v.get_balance(asset_type))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_multi_asset_vault() {
        let mut vault = Vault::new_unrestricted("identity1".to_string());
        
        vault.credit_asset(AssetType::LearnCoin, 1000);
        vault.credit_asset(AssetType::EnergyToken, 500);
        vault.credit_asset(AssetType::CarbonCredit, 250);
        
        assert_eq!(vault.get_balance(&AssetType::LearnCoin), 1000);
        assert_eq!(vault.get_balance(&AssetType::EnergyToken), 500);
        assert_eq!(vault.get_balance(&AssetType::CarbonCredit), 250);
    }
    
    #[test]
    fn test_asset_to_bond_conversion() {
        let mut vault = Vault::new("identity1".to_string());
        vault.credit_asset(AssetType::LearnCoin, 1000);
        
        let bonds = vault.convert_to_bonds(&AssetType::LearnCoin, 500, 10.0, "Education".to_string()).unwrap();
        
        assert_eq!(vault.get_balance(&AssetType::LearnCoin), 500);
        assert_eq!(vault.get_balance(&AssetType::Bond("Education".to_string())), 50);
        assert_eq!(bonds, 50);
    }
    
    #[test]
    fn test_daily_redemption_limit() {
        let mut vault = Vault::new("identity1".to_string());
        vault.credit_asset(AssetType::EnergyToken, 1000);
        
        // Set daily limit
        vault.daily_redemptions.insert(
            AssetType::EnergyToken,
            DailyRedemptionTracker {
                redeemed_today: 0,
                daily_limit: 200,
                last_redemption_time: 0,
            },
        );
        
        // First redemption succeeds
        let stable1 = vault.redeem_for_stable(&AssetType::EnergyToken, 150, 1.0, "USDC".to_string(), 1000).unwrap();
        assert_eq!(stable1, 150);
        
        // Second redemption within limit succeeds
        let stable2 = vault.redeem_for_stable(&AssetType::EnergyToken, 50, 1.0, "USDC".to_string(), 1100).unwrap();
        assert_eq!(stable2, 50);
        
        // Third redemption exceeds limit
        assert!(vault.redeem_for_stable(&AssetType::EnergyToken, 1, 1.0, "USDC".to_string(), 1200).is_err());
    }
    
    #[test]
    fn test_age_based_unlocks() {
        let vault = Vault::new("student1".to_string());
        
        assert_eq!(vault.unlocked_percentage(12), 0.0);  // Too young
        assert_eq!(vault.unlocked_percentage(13), 0.10); // 10% at age 13
        assert_eq!(vault.unlocked_percentage(15), 0.25); // 25% at age 15
        assert_eq!(vault.unlocked_percentage(18), 1.0);  // 100% at 18
    }
    
    #[test]
    fn test_unrestricted_vault() {
        let vault = Vault::new_unrestricted("energy_producer_1".to_string());
        
        // Unrestricted vaults have full access at any age
        assert_eq!(vault.unlocked_percentage(0), 1.0);
        assert_eq!(vault.unlocked_percentage(10), 1.0);
    }
    
    #[test]
    fn test_asset_transfer() {
        let mut vault1 = Vault::new_unrestricted("identity1".to_string());
        let mut vault2 = Vault::new_unrestricted("identity2".to_string());
        
        vault1.credit_asset(AssetType::CarbonCredit, 1000);
        
        vault1.transfer_asset(&AssetType::CarbonCredit, 300, &mut vault2).unwrap();
        
        assert_eq!(vault1.get_balance(&AssetType::CarbonCredit), 700);
        assert_eq!(vault2.get_balance(&AssetType::CarbonCredit), 300);
    }
    
    #[test]
    fn test_backward_compatible_student_vault() {
        #[allow(deprecated)]
        let mut vault = Vault::new_student("bob.edu".to_string());
        
        #[allow(deprecated)]
        vault.credit_learncoin(1000);
        
        assert_eq!(vault.get_balance(&AssetType::LearnCoin), 1000);
    }
    
    #[test]
    fn test_vault_registry_total_supply() {
        let mut registry = VaultRegistry::new();
        
        registry.create_vault("id1".to_string(), true).unwrap();
        registry.create_vault("id2".to_string(), true).unwrap();
        
        registry.get_vault_mut("id1").unwrap().credit_asset(AssetType::GoldToken, 100);
        registry.get_vault_mut("id2").unwrap().credit_asset(AssetType::GoldToken, 200);
        
        assert_eq!(registry.total_supply(&AssetType::GoldToken), 300);
    }
}

/// Custom serialization module for HashMap with enum keys
/// Serializes as array of [key, value] tuples for JSON compatibility
mod tuple_vec_map {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};
    use std::collections::HashMap;
    use std::hash::Hash;
    use std::fmt;

    pub fn serialize<S, K, V>(map: &HashMap<K, V>, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
        K: Serialize + Eq + Hash,
        V: Serialize,
    {
        serializer.collect_seq(map.iter())
    }

    pub fn deserialize<'de, D, K, V>(deserializer: D) -> Result<HashMap<K, V>, D::Error>
    where
        D: Deserializer<'de>,
        K: Deserialize<'de> + Eq + Hash + fmt::Debug,
        V: Deserialize<'de>,
    {
        let vec: Vec<(K, V)> = Vec::deserialize(deserializer)?;
        Ok(vec.into_iter().collect())
    }
}
