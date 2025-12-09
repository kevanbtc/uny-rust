/// Integration Layer - Multi-Sector Economic Orchestrator
/// 
/// This module creates closed economic loops for ANY sector:
/// 1. Sector event submitted → Sector tokens minted
/// 2. Tokens credited → Identity balance updated
/// 3. Vault allocation → Treasury management
/// 4. AI DNA triggers → Behavioral/operational analysis
/// 
/// **Universal Flow:**
/// ```
/// submit_sector_event() → route to sector module → validate → mint tokens
///                                                         ↓
///                                              update identity.balance
///                                                         ↓
///                                                  credit vault
///                                                         ↓
///                                         trigger AI DNA analysis (optional)
/// ```
/// 
/// **Sector Modules:**
/// - Education: LearnCoin (effort → LRN)
/// - Energy: EnergyToken (kWh production → EGY)
/// - Carbon: CarbonCredit (MRV verification → CO2e)
/// - AI Agents: TaskToken (task completion → TASK)
/// - Custom: Pluggable via SectorEconomicModule trait

use anyhow::{Result, bail};
use identity::{SovereignIdentity, IdentityRegistry, IdentitySector};
use learncoin::{LearnCoinEngine, EffortSubmission, EffortType};
use vault::{VaultRegistry, AssetType};
use energy::{EnergyModule, SectorEconomicModule};
use std::time::{SystemTime, UNIX_EPOCH};
use std::collections::HashMap;

/// Integrated multi-sector economic engine
pub struct EconomicEngine {
    identity_registry: IdentityRegistry,
    pub vault_registry: VaultRegistry,  // Public for balance queries
    
    /// Legacy: Education sector module (LearnCoin)
    learncoin_engine: LearnCoinEngine,
    
    /// Energy sector module
    pub energy_module: EnergyModule,
    
    /// AI DNA analyzer (placeholder for now)
    ai_dna_pending_updates: Vec<PendingDNAUpdate>,
}

#[derive(Debug, Clone)]
pub struct PendingDNAUpdate {
    pub identity_id: String,
    pub new_dna_hash: String,
    pub activity_count_since_last: u32,
    pub timestamp: u64,
    pub controller_approvals: Vec<String>,
    pub required_approvals: usize,
}

impl EconomicEngine {
    /// Create new economic engine
    pub fn new(learncoin_config: learncoin::MintingConfig) -> Self {
        Self {
            identity_registry: IdentityRegistry::new(),
            learncoin_engine: LearnCoinEngine::new(learncoin_config),
            vault_registry: VaultRegistry::new(),
            energy_module: EnergyModule::new(1000), // 1000 tokens per kWh
            ai_dna_pending_updates: Vec::new(),
        }
    }
    
    /// Register new sovereign identity (creates Identity + Vault)
    pub fn register_identity(
        &mut self,
        identity_id: String,
        sector: IdentitySector,
        controller_ids: Vec<String>,
        age_restricted: bool,
    ) -> Result<()> {
        // Create vault only if it doesn't exist (in-memory check only for non-persistent mode)
        // For persistent mode, vault should be loaded before registration
        // This check prevents overwriting vaults loaded from database
        if self.vault_registry.get_vault(&identity_id).is_none() {
            self.vault_registry.create_vault(identity_id.clone(), !age_restricted)?;
        }
        
        // Create identity with vault reference
        let identity = SovereignIdentity::new(
            identity_id.clone(),
            identity_id.clone(), // vault_id same as identity_id for now
            sector.clone(),
            controller_ids.clone(),
        );
        
        self.identity_registry.register_identity(identity)
            .map_err(|e| anyhow::anyhow!(e))?;
        
        // Register with sector-specific module if applicable
        match &sector {
            IdentitySector::Energy(_) => {
                self.energy_module.register_source(identity_id.clone(), &sector)?;
            }
            _ => {}
        }
        
        // Add controllers to vault with default permissions
        if let Some(vault) = self.vault_registry.get_vault_mut(&identity_id) {
            for controller_id in controller_ids {
                #[allow(deprecated)]
                vault.add_controller(
                    controller_id,
                    vault::ControllerPermissions {
                        daily_limits: HashMap::new(), // Configured per asset
                        can_approve_large_tx: true,
                        can_convert_assets: true,
                        can_redeem_stable: false, // Require explicit approval
                    },
                );
            }
        }
        
        Ok(())
    }
    
    /// Legacy: Register student (backward compatibility)
    #[deprecated(since = "0.1.0", note = "Use register_identity with IdentitySector::Education")]
    pub fn register_student(
        &mut self,
        student_id: String,
        guardian_ids: Vec<String>,
        age: u8,
        grade_level: u8,
    ) -> Result<()> {
        use identity::EducationMetadata;
        self.register_identity(
            student_id,
            IdentitySector::Education(EducationMetadata {
                age,
                grade_level,
                school_id: None,
                learning_styles: vec![],
                active_habits: vec![],
            }),
            guardian_ids,
            true, // Age-restricted
        )
    }
    
    /// Universal sector event submission (routes to appropriate sector module)
    pub fn submit_sector_event(
        &mut self,
        identity_id: String,
        sector: &str,
        event_data: &str,
    ) -> Result<SectorEventResult> {
        // Get identity sector
        let identity = self.identity_registry.get_identity(&identity_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found: {}", identity_id))?;
        
        // Verify sector matches
        let identity_sector_name = match &identity.sector {
            IdentitySector::Education(_) => "Education",
            IdentitySector::Energy(_) => "Energy",
            IdentitySector::Carbon(_) => "Carbon",
            IdentitySector::Investor(_) => "Investor",
            IdentitySector::AIAgent(_) => "AIAgent",
            IdentitySector::RWACustodian(_) => "RWACustodian",
            IdentitySector::Governance => "Governance",
            IdentitySector::Universal => "Universal",
        };
        
        if identity_sector_name != sector {
            bail!("Identity sector mismatch: expected {}, got {}", identity_sector_name, sector);
        }
        
        // Route to sector module
        let (tokens_minted, asset_type) = match sector {
            "Energy" => {
                let tokens = SectorEconomicModule::process_event(&mut self.energy_module, &identity_id, event_data)?;
                (tokens, SectorEconomicModule::asset_type(&self.energy_module))
            }
            _ => bail!("Sector module not implemented: {}", sector),
        };
        
        // Credit vault
        let new_vault_balance = {
            let vault = self.vault_registry.get_vault_mut(&identity_id)
                .ok_or_else(|| anyhow::anyhow!("Vault not found for identity: {}", identity_id))?;
            vault.credit_asset(asset_type.clone(), tokens_minted);
            vault.get_balance(&asset_type)
        };
        
        // Update identity balance
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        {
            let identity_mut = self.identity_registry.get_identity_mut(&identity_id)
                .ok_or_else(|| anyhow::anyhow!("Identity not found: {}", identity_id))?;
            identity_mut.sector_token_balance = new_vault_balance;
            identity_mut.last_activity_timestamp = timestamp;
        }
        
        Ok(SectorEventResult {
            tokens_minted,
            asset_type,
            new_vault_balance,
        })
    }
    
    /// Submit sector event with database persistence
    pub async fn submit_sector_event_persistent(
        &mut self,
        identity_id: String,
        sector: &str,
        event_data: &str,
        db_pool: &sqlx::PgPool,
    ) -> Result<SectorEventResult> {
        // Load vault from database if not in memory
        self.vault_registry.load_vault(&identity_id, db_pool).await?;
        
        let result = self.submit_sector_event(identity_id.clone(), sector, event_data)?;
        
        // Save vault to database after event
        self.vault_registry.save_vault(&identity_id, db_pool).await?;
        
        Ok(result)
    }
    
    /// Submit effort and trigger full economic loop
    pub fn submit_effort(&mut self, submission: EffortSubmission) -> Result<EffortResult> {
        let student_id = submission.identity_id.clone();
        
        // 1. Mint LearnCoin through engine
        let lrn_minted = self.learncoin_engine.submit_effort(submission.clone())?;
        
        // 2. Calculate effort points (for reputation score)
        let effort_points = self.calculate_effort_points(&submission.effort);
        
        // 3. Get current timestamp
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        // 4. Credit vault (primary storage location)
        let new_vault_balance = {
            let vault = self.vault_registry.get_vault_mut(&student_id)
                .ok_or_else(|| anyhow::anyhow!("Vault not found for identity: {}", student_id))?;
            
            #[allow(deprecated)]
            vault.credit_learncoin(lrn_minted as u128);
            vault.get_balance(&AssetType::LearnCoin)
        };
        
        // 5. Update identity metadata (balance = vault balance, effort tracking)
        let (new_identity_balance, effort_score_total) = {
            let identity = self.identity_registry.get_identity_mut(&student_id)
                .ok_or_else(|| anyhow::anyhow!("Identity not found: {}", student_id))?;
            
            // Identity balance tracks vault balance (no separate credit)
            identity.sector_token_balance = new_vault_balance;
            identity.reputation_score += effort_points as u128;
            identity.last_activity_timestamp = timestamp;
            (identity.sector_token_balance, identity.reputation_score)
        };
        
        // 6. Check AI DNA update threshold
        let dna_update_pending = self.check_ai_dna_threshold(&student_id, effort_score_total)?;
        
        Ok(EffortResult {
            lrn_minted,
            effort_points,
            new_identity_balance,
            new_vault_balance,
            ai_dna_update_pending: dna_update_pending,
        })
    }
    
    /// Calculate effort points (non-monetary reputation)
    fn calculate_effort_points(&self, effort: &EffortType) -> u64 {
        match effort {
            EffortType::Academic { duration_minutes, .. } => *duration_minutes as u64,
            EffortType::Creative { duration_minutes, .. } => (*duration_minutes as f64 * 1.2) as u64, // Bonus for creativity
            EffortType::Physical { duration_minutes, .. } => *duration_minutes as u64,
            EffortType::Social { impact_score, .. } => (*impact_score as u64) * 10,
            EffortType::Milestone { difficulty, .. } => (*difficulty as u64) * 50,
            EffortType::Habit { streak_days, .. } => (*streak_days as u64) * 5,
        }
    }
    
    /// Check if AI DNA update threshold reached
    fn check_ai_dna_threshold(&mut self, identity_id: &str, reputation_score: u128) -> Result<bool> {
        // Threshold: Every 1000 reputation points triggers DNA recalculation
        const DNA_UPDATE_THRESHOLD: u128 = 1000;
        
        let identity = self.identity_registry.get_identity(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
        
        // Check if crossed threshold since last DNA update
        let score_since_last_dna = reputation_score % DNA_UPDATE_THRESHOLD;
        
        if score_since_last_dna < 100 && reputation_score >= DNA_UPDATE_THRESHOLD {
            // Trigger DNA update (requires controller approval)
            let new_dna_hash = self.compute_ai_dna_hash(identity_id)?;
            
            self.ai_dna_pending_updates.push(PendingDNAUpdate {
                identity_id: identity_id.to_string(),
                new_dna_hash,
                activity_count_since_last: (reputation_score / DNA_UPDATE_THRESHOLD) as u32,
                timestamp: SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs(),
                controller_approvals: Vec::new(),
                required_approvals: identity.guardian_ids.len(),
            });
            
            return Ok(true);
        }
        
        Ok(false)
    }
    
    /// Compute new AI DNA hash (placeholder - will integrate with AI behavioral analysis)
    fn compute_ai_dna_hash(&self, identity_id: &str) -> Result<String> {
        // TODO: Integrate with AI behavioral fingerprinting
        // For now, generate placeholder hash based on activity history
        
        let activity_history = self.learncoin_engine.effort_history(identity_id);
        
        // Simple hash: concat all activity types and hash
        let activity_types: Vec<String> = activity_history.iter()
            .map(|e| format!("{:?}", e.effort))
            .collect();
        
        let hash_input = activity_types.join("|");
        
        // Mock Poseidon hash (in reality, use proper cryptographic hash)
        Ok(format!("DNA_v1_{}", hash_input.len()))
    }
    
    /// Controller approves pending AI DNA update
    pub fn approve_ai_dna_update(
        &mut self,
        identity_id: &str,
        controller_id: &str,
    ) -> Result<bool> {
        // Find pending update
        let update = self.ai_dna_pending_updates.iter_mut()
            .find(|u| u.identity_id == identity_id)
            .ok_or_else(|| anyhow::anyhow!("No pending DNA update for identity {}", identity_id))?;
        
        // Check controller authorization
        let identity = self.identity_registry.get_identity(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
        
        if !identity.has_guardian(controller_id) {
            bail!("Controller {} not authorized for identity {}", controller_id, identity_id);
        }
        
        // Add approval if not already present
        if !update.controller_approvals.contains(&controller_id.to_string()) {
            update.controller_approvals.push(controller_id.to_string());
        }
        
        // Check if threshold met
        if update.controller_approvals.len() >= update.required_approvals {
            // Apply DNA update
            let identity = self.identity_registry.get_identity_mut(identity_id)
                .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
            
            identity.update_ai_dna(update.new_dna_hash.clone());
            
            // Remove from pending
            self.ai_dna_pending_updates.retain(|u| u.identity_id != identity_id);
            
            return Ok(true); // DNA updated
        }
        
        Ok(false) // Still waiting for more approvals
    }
    
    /// Convert asset to bonds in vault (universal) with optional DB persistence
    pub fn convert_to_bonds(
        &mut self,
        identity_id: &str,
        from_asset: &AssetType,
        amount: u128,
        conversion_rate: f64,
        bond_sector: String,
    ) -> Result<u128> {
        // Convert in vault (vault holds the actual assets)
        eprintln!("🔍 Looking up vault for {} in convert_to_bonds...", identity_id);
        let vault = self.vault_registry.get_vault_mut(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Vault not found for identity: {}", identity_id))?;
        
        eprintln!("🔍 Found vault! Assets before conversion: {:?}", vault.assets);
        eprintln!("🔍 Balance of {:?} = {}", from_asset, vault.get_balance(from_asset));
        
        let bonds_received = vault.convert_to_bonds(from_asset, amount, conversion_rate, bond_sector)?;
        
        // Sync identity balance with vault
        let identity = self.identity_registry.get_identity_mut(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
        
        identity.sector_token_balance = vault.get_balance(from_asset);
        
        Ok(bonds_received)
    }
    
    /// Convert asset to bonds with database persistence
    pub async fn convert_to_bonds_persistent(
        &mut self,
        identity_id: &str,
        from_asset: &AssetType,
        amount: u128,
        conversion_rate: f64,
        bond_sector: String,
        db_pool: &sqlx::PgPool,
    ) -> Result<u128> {
        // Force reload from database (clear cache first to ensure we get latest data)
        eprintln!("📥 Force reloading vault for {} from database...", identity_id);
        self.vault_registry.remove_from_cache(identity_id);
        self.vault_registry.load_vault(identity_id, db_pool).await?;
        eprintln!("✅ Vault loaded from database");
        
        let bonds_received = self.convert_to_bonds(identity_id, from_asset, amount, conversion_rate, bond_sector)?;
        
        // Save vault to database
        eprintln!("💾 Saving vault for {} to database...", identity_id);
        self.vault_registry.save_vault(identity_id, db_pool).await?;
        eprintln!("✅ Vault for {} saved successfully", identity_id);
        
        Ok(bonds_received)
    }
    
    /// Redeem asset for stablecoins (daily cap enforced) with optional DB persistence
    pub fn redeem_for_stable(
        &mut self,
        identity_id: &str,
        from_asset: &AssetType,
        amount: u128,
        redemption_rate: f64,
        stable_name: String,
    ) -> Result<u128> {
        let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        
        // Redeem in vault (enforces daily limits, holds actual assets)
        let vault = self.vault_registry.get_vault_mut(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Vault not found for identity: {}", identity_id))?;
        
        let stable_received = vault.redeem_for_stable(from_asset, amount, redemption_rate, stable_name, timestamp)?;
        
        // Sync identity balance with vault
        let identity = self.identity_registry.get_identity_mut(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
        
        identity.sector_token_balance = vault.get_balance(from_asset);
        
        Ok(stable_received)
    }
    
    /// Redeem asset for stablecoins with database persistence
    pub async fn redeem_for_stable_persistent(
        &mut self,
        identity_id: &str,
        from_asset: &AssetType,
        amount: u128,
        redemption_rate: f64,
        stable_name: String,
        db_pool: &sqlx::PgPool,
    ) -> Result<u128> {
        // Load vault from database if not in memory
        self.vault_registry.load_vault(identity_id, db_pool).await?;
        
        let stable_received = self.redeem_for_stable(identity_id, from_asset, amount, redemption_rate, stable_name)?;
        
        // Save vault to database
        self.vault_registry.save_vault(identity_id, db_pool).await?;
        
        Ok(stable_received)
    }
    
    // Legacy method aliases
    #[deprecated(since = "0.1.0", note = "Use convert_to_bonds")]
    pub fn convert_lrn_to_bonds(
        &mut self,
        student_id: &str,
        lrn_amount: u128,
        conversion_rate: f64,
    ) -> Result<u128> {
        self.convert_to_bonds(student_id, &AssetType::LearnCoin, lrn_amount, conversion_rate, "Education".to_string())
    }
    
    #[deprecated(since = "0.1.0", note = "Use redeem_for_stable")]
    pub fn redeem_lrn_for_stable(
        &mut self,
        student_id: &str,
        lrn_amount: u128,
        redemption_rate: f64,
    ) -> Result<u128> {
        self.redeem_for_stable(student_id, &AssetType::LearnCoin, lrn_amount, redemption_rate, "USDC".to_string())
    }
    
    /// Get identity economic state (identity + vault balances)
    pub fn get_identity_state(&self, identity_id: &str) -> Result<IdentityState> {
        let identity = self.identity_registry.get_identity(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
        
        let vault = self.vault_registry.get_vault(identity_id)
            .ok_or_else(|| anyhow::anyhow!("Vault not found"))?;
        
        Ok(IdentityState {
            identity_id: identity_id.to_string(),
            sector: identity.sector_name().to_string(),
            token_balance: identity.sector_token_balance,
            reputation_score: identity.reputation_score,
            vault_assets: vault.assets.clone(),
            ai_dna_version: identity.ai_dna_version,
            ai_dna_hash: identity.ai_dna_hash.clone(),
            pending_dna_update: self.ai_dna_pending_updates.iter()
                .any(|u| u.identity_id == identity_id),
        })
    }
    
    /// Legacy: Get student state
    #[deprecated(since = "0.1.0", note = "Use get_identity_state")]
    pub fn get_student_state(&self, student_id: &str) -> Result<StudentState> {
        let identity = self.identity_registry.get_identity(student_id)
            .ok_or_else(|| anyhow::anyhow!("Identity not found"))?;
        
        let vault = self.vault_registry.get_vault(student_id)
            .ok_or_else(|| anyhow::anyhow!("Vault not found"))?;
        
        Ok(StudentState {
            student_id: student_id.to_string(),
            learncoin_balance: identity.sector_token_balance,
            effort_score_total: identity.reputation_score,
            vault_lrn: vault.get_balance(&AssetType::LearnCoin),
            vault_bonds: vault.get_balance(&AssetType::Bond("Education".to_string())),
            vault_stable: vault.get_balance(&AssetType::Stable("USDC".to_string())),
            ai_dna_version: identity.ai_dna_version,
            ai_dna_hash: identity.ai_dna_hash.clone(),
            pending_dna_update: self.ai_dna_pending_updates.iter()
                .any(|u| u.identity_id == student_id),
        })
    }
    
    /// Access identity registry
    pub fn identity_registry(&self) -> &IdentityRegistry {
        &self.identity_registry
    }
    
    /// Access vault registry
    pub fn vault_registry(&self) -> &VaultRegistry {
        &self.vault_registry
    }
    
    /// Access learncoin engine
    pub fn learncoin_engine(&self) -> &LearnCoinEngine {
        &self.learncoin_engine
    }
}

/// Result of sector event submission
#[derive(Debug, Clone)]
pub struct SectorEventResult {
    pub tokens_minted: u128,
    pub asset_type: AssetType,
    pub new_vault_balance: u128,
}

/// Result of effort submission
#[derive(Debug, Clone)]
pub struct EffortResult {
    pub lrn_minted: u64,
    pub effort_points: u64,
    pub new_identity_balance: u128,
    pub new_vault_balance: u128,
    pub ai_dna_update_pending: bool,
}

/// Identity economic state snapshot (multi-sector)
#[derive(Debug, Clone)]
pub struct IdentityState {
    pub identity_id: String,
    pub sector: String,
    pub token_balance: u128,
    pub reputation_score: u128,
    pub vault_assets: HashMap<AssetType, u128>,
    pub ai_dna_version: u32,
    pub ai_dna_hash: String,
    pub pending_dna_update: bool,
}

/// Legacy: Student economic state snapshot
#[derive(Debug, Clone)]
#[deprecated(since = "0.1.0", note = "Use IdentityState")]
pub struct StudentState {
    pub student_id: String,
    pub learncoin_balance: u128,
    pub effort_score_total: u128,
    pub vault_lrn: u128,
    pub vault_bonds: u128,
    pub vault_stable: u128,
    pub ai_dna_version: u32,
    pub ai_dna_hash: String,
    pub pending_dna_update: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use learncoin::{MintingConfig, EffortType, ValidationProof, RewardMultipliers};
    use chrono::Utc;
    
    #[test]
    fn test_full_economic_loop() {
        let mut engine = EconomicEngine::new(MintingConfig::default());
        
        // Register student
        #[allow(deprecated)]
        engine.register_student(
            "alice.edu".to_string(),
            vec!["parent1".to_string()],
            14,
            9,
        ).unwrap();
        
        // Submit effort
        let submission = EffortSubmission {
            identity_id: "alice.edu".to_string(),
            effort: EffortType::Academic {
                subject: "Math".to_string(),
                duration_minutes: 60,
            },
            timestamp: Utc::now(),
            validation_proof: ValidationProof::TimeLog {
                start: Utc::now(),
                end: Utc::now(),
                device_id: "device1".to_string(),
            },
            multipliers: RewardMultipliers::default(),
        };
        
        let result = engine.submit_effort(submission).unwrap();
        
        // Check balances updated
        assert_eq!(result.lrn_minted, 240); // 60 min × 2 LRN/min × 2x
        assert_eq!(result.effort_points, 60); // 60 min
        assert_eq!(result.new_identity_balance, 240);
        assert_eq!(result.new_vault_balance, 240);
    }
    
    #[test]
    fn test_vault_conversion() {
        let mut engine = EconomicEngine::new(MintingConfig::default());
        
        // Setup
        #[allow(deprecated)]
        engine.register_student("bob.edu".to_string(), vec!["parent1".to_string()], 16, 11).unwrap();
        
        // Mint some LRN first (difficulty 4 = 400 LRN, capped at 500)
        let submission = EffortSubmission {
            identity_id: "bob.edu".to_string(),
            effort: EffortType::Milestone {
                achievement_id: "algebra_mastery".to_string(),
                difficulty: 4,  // Lower difficulty to stay under cap
            },
            timestamp: Utc::now(),
            validation_proof: ValidationProof::GuardianAttestaton {
                guardian_id: "parent1".to_string(),
                notes: "Passed exam".to_string(),
            },
            multipliers: RewardMultipliers::default(),
        };
        
        let result = engine.submit_effort(submission).unwrap();
        
        // Minted 400 LRN (4 × 50 × 2x), capped at 500
        // Convert 200 LRN to bonds
        #[allow(deprecated)]
        let bonds = engine.convert_lrn_to_bonds("bob.edu", 200, 10.0).unwrap();
        
        assert_eq!(bonds, 20); // 200 LRN / 10 = 20 EDB
        
        #[allow(deprecated)]
        let state = engine.get_student_state("bob.edu").unwrap();
        assert_eq!(state.vault_bonds, 20);
    }
}
