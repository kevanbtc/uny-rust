use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Sector classification for sovereign identities
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum IdentitySector {
    /// Educational institutions, students, tutors
    Education(EducationMetadata),
    /// Energy producers, grid operators, prosumers
    Energy(EnergyMetadata),
    /// Carbon project developers, validators
    Carbon(CarbonMetadata),
    /// Institutional investors, funds, DAOs
    Investor(InvestorMetadata),
    /// Autonomous AI agents performing tasks
    AIAgent(AgentMetadata),
    /// Real-world asset custodians
    RWACustodian(RWAMetadata),
    /// Governance participants
    Governance,
    /// Generic sovereign identity
    Universal,
}

/// Education sector metadata (formerly StudentIdentity metadata)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EducationMetadata {
    pub age: u8,
    pub grade_level: u8,
    pub school_id: Option<String>,
    pub learning_styles: Vec<String>,
    pub active_habits: Vec<String>,
}

/// Energy sector metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct EnergyMetadata {
    pub producer_type: String, // "solar", "wind", "hydro", "storage"
    pub capacity_kw: u32,
    pub location_zone: String,
    pub grid_operator: Option<String>,
}

/// Carbon sector metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CarbonMetadata {
    pub project_type: String, // "reforestation", "renewable_energy", "direct_air_capture"
    pub methodology: String,  // "Verra VCS", "Gold Standard"
    pub jurisdiction: String,
    pub registry: String,     // "Verra", "Internal"
}

/// Investor metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct InvestorMetadata {
    pub investor_type: String, // "institutional", "sovereign_wealth", "dao"
    pub kyc_status: String,
    pub jurisdiction: String,
}

/// AI Agent metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct AgentMetadata {
    pub agent_type: String, // "mrv_validator", "energy_optimizer", "tutor"
    pub capabilities: Vec<String>,
    pub model_hash: String,
}

/// RWA Custodian metadata
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RWAMetadata {
    pub asset_classes: Vec<String>,
    pub custodian_license: String,
    pub jurisdiction: String,
}

/// Sovereign Identity (multi-sector, universal primitive)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignIdentity {
    /// Unique identity identifier (e.g., "sean.edu", "solar_farm_42.energy", "agent_alice.ai")
    pub identity_id: String,
    
    /// Associated vault account ID
    pub vault_id: String,
    
    /// Sector classification with metadata
    pub sector: IdentitySector,
    
    /// AI DNA hash (behavioral/operational model fingerprint)
    pub ai_dna_hash: String,
    
    /// AI DNA version (incremented on each update)
    pub ai_dna_version: u32,
    
    /// Guardian/controller account IDs (multi-sig authorities)
    pub guardian_ids: Vec<String>,
    
    /// Total reputation score accumulated (sector-specific)
    pub reputation_score: u128,
    
    /// Current sector token balance (in identity for fast queries)
    pub sector_token_balance: u128,
    
    /// Last sector event timestamp
    pub last_activity_timestamp: u64,
    
    /// Achievement/milestone unlocks
    pub achievements: Vec<String>,
    
    /// Registration timestamp
    pub created_at: u64,
    
    /// Jurisdiction for compliance (defaults to Global for now)
    pub jurisdiction: String,
}

/// Legacy compatibility: StudentIdentity type alias
#[deprecated(since = "0.1.0", note = "Use SovereignIdentity with IdentitySector::Education")]
pub type StudentIdentity = SovereignIdentity;

impl SovereignIdentity {
    /// Create new sovereign identity
    pub fn new(
        identity_id: String,
        vault_id: String,
        sector: IdentitySector,
        guardian_ids: Vec<String>,
    ) -> Self {
        Self {
            identity_id,
            vault_id,
            sector,
            ai_dna_hash: String::new(), // Set during AI baseline generation
            ai_dna_version: 0,
            guardian_ids,
            reputation_score: 0,
            sector_token_balance: 0,
            last_activity_timestamp: 0,
            achievements: Vec::new(),
            created_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            jurisdiction: "GLOBAL".to_string(),  // Default jurisdiction
        }
    }
    
    /// Legacy constructor for education sector (backward compatibility)
    pub fn new_student(
        student_id: String,
        vault_id: String,
        guardian_ids: Vec<String>,
        age: u8,
        grade_level: u8,
    ) -> Self {
        Self::new(
            student_id,
            vault_id,
            IdentitySector::Education(EducationMetadata {
                age,
                grade_level,
                school_id: None,
                learning_styles: Vec::new(),
                active_habits: Vec::new(),
            }),
            guardian_ids,
        )
    }
    
    /// Credit sector tokens to identity (after minting/earning)
    pub fn credit_tokens(&mut self, amount: u128, reputation_points: u128, timestamp: u64) {
        self.sector_token_balance += amount;
        self.reputation_score += reputation_points;
        self.last_activity_timestamp = timestamp;
    }
    
    /// Debit sector tokens from identity (transfers, conversions)
    pub fn debit_tokens(&mut self, amount: u128) -> Result<(), String> {
        if self.sector_token_balance < amount {
            return Err(format!(
                "Insufficient token balance: {} < {}",
                self.sector_token_balance, amount
            ));
        }
        self.sector_token_balance -= amount;
        Ok(())
    }
    
    /// Update AI DNA hash (requires guardian approval)
    pub fn update_ai_dna(&mut self, new_hash: String) {
        self.ai_dna_hash = new_hash;
        self.ai_dna_version += 1;
    }
    
    /// Add achievement milestone
    pub fn unlock_achievement(&mut self, achievement_id: String) {
        if !self.achievements.contains(&achievement_id) {
            self.achievements.push(achievement_id);
        }
    }
    
    /// Check if guardian can authorize actions
    pub fn has_guardian(&self, guardian_id: &str) -> bool {
        self.guardian_ids.contains(&guardian_id.to_string())
    }
    
    /// Get sector name as string
    pub fn sector_name(&self) -> &'static str {
        match self.sector {
            IdentitySector::Education(_) => "Education",
            IdentitySector::Energy(_) => "Energy",
            IdentitySector::Carbon(_) => "Carbon",
            IdentitySector::Investor(_) => "Investor",
            IdentitySector::AIAgent(_) => "AIAgent",
            IdentitySector::RWACustodian(_) => "RWACustodian",
            IdentitySector::Governance => "Governance",
            IdentitySector::Universal => "Universal",
        }
    }
    
    // Legacy method aliases for backward compatibility
    #[deprecated(since = "0.1.0", note = "Use credit_tokens")]
    pub fn credit_learncoin(&mut self, amount: u128, effort_points: u128, timestamp: u64) {
        self.credit_tokens(amount, effort_points, timestamp);
    }
    
    #[deprecated(since = "0.1.0", note = "Use debit_tokens")]
    pub fn debit_learncoin(&mut self, amount: u128) -> Result<(), String> {
        self.debit_tokens(amount)
    }
}

/// Legacy agent identity (Phase 1 - deprecated, kept for compatibility)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct IdentityRecord {
    pub agent_id: String,
    pub dna_hash: String,
    pub lineage_hash: String,
    pub risk_level: u8,
}

impl IdentityRecord {
    pub fn high_risk(&self) -> bool {
        self.risk_level > 7
    }
}

/// Identity registry (in-memory for now, will become on-chain state)
pub struct IdentityRegistry {
    identities: HashMap<String, SovereignIdentity>,
    legacy_agents: HashMap<String, IdentityRecord>,
}

impl IdentityRegistry {
    pub fn new() -> Self {
        Self {
            identities: HashMap::new(),
            legacy_agents: HashMap::new(),
        }
    }
    
    /// Register new sovereign identity
    pub fn register_identity(&mut self, identity: SovereignIdentity) -> Result<(), String> {
        if self.identities.contains_key(&identity.identity_id) {
            return Err(format!("Identity ID {} already exists", identity.identity_id));
        }
        self.identities.insert(identity.identity_id.clone(), identity);
        Ok(())
    }
    
    /// Get sovereign identity
    pub fn get_identity(&self, identity_id: &str) -> Option<&SovereignIdentity> {
        self.identities.get(identity_id)
    }
    
    /// Get mutable sovereign identity
    pub fn get_identity_mut(&mut self, identity_id: &str) -> Option<&mut SovereignIdentity> {
        self.identities.get_mut(identity_id)
    }
    
    /// List all identities
    pub fn list_identities(&self) -> Vec<&SovereignIdentity> {
        self.identities.values().collect()
    }
    
    /// List identities by sector
    pub fn list_by_sector(&self, sector_name: &str) -> Vec<&SovereignIdentity> {
        self.identities
            .values()
            .filter(|id| id.sector_name() == sector_name)
            .collect()
    }
    
    /// Count identities by sector
    pub fn count_by_sector(&self, sector_name: &str) -> usize {
        self.identities
            .values()
            .filter(|id| id.sector_name() == sector_name)
            .count()
    }
    
    // Legacy method aliases for backward compatibility
    #[deprecated(since = "0.1.0", note = "Use register_identity")]
    pub fn register_student(&mut self, identity: SovereignIdentity) -> Result<(), String> {
        self.register_identity(identity)
    }
    
    #[deprecated(since = "0.1.0", note = "Use get_identity")]
    pub fn get_student(&self, student_id: &str) -> Option<&SovereignIdentity> {
        self.get_identity(student_id)
    }
    
    #[deprecated(since = "0.1.0", note = "Use get_identity_mut")]
    pub fn get_student_mut(&mut self, student_id: &str) -> Option<&mut SovereignIdentity> {
        self.get_identity_mut(student_id)
    }
    
    #[deprecated(since = "0.1.0", note = "Use list_identities or list_by_sector")]
    pub fn list_students(&self) -> Vec<&SovereignIdentity> {
        self.list_by_sector("Education")
    }
    
    /// Register legacy agent (Phase 1 compatibility)
    pub fn register_agent(&mut self, agent_id: String, record: IdentityRecord) {
        self.legacy_agents.insert(agent_id, record);
    }
    
    /// Get legacy agent record
    pub fn get_agent(&self, agent_id: &str) -> Option<&IdentityRecord> {
        self.legacy_agents.get(agent_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_high_risk() {
        let record = IdentityRecord {
            agent_id: "agent".into(),
            dna_hash: String::new(),
            lineage_hash: String::new(),
            risk_level: 9,
        };
        assert!(record.high_risk());
    }
    
    #[test]
    fn creates_sovereign_identity() {
        let identity = SovereignIdentity::new(
            "alice.edu".to_string(),
            "vault_alice".to_string(),
            IdentitySector::Education(EducationMetadata {
                age: 15,
                grade_level: 10,
                school_id: None,
                learning_styles: vec![],
                active_habits: vec![],
            }),
            vec!["guardian_1".to_string()],
        );
        assert_eq!(identity.identity_id, "alice.edu");
        assert_eq!(identity.sector_name(), "Education");
        assert_eq!(identity.reputation_score, 0);
    }
    
    #[test]
    fn credits_and_debits_tokens() {
        let mut identity = SovereignIdentity::new(
            "producer_1.energy".to_string(),
            "vault_producer".to_string(),
            IdentitySector::Energy(EnergyMetadata {
                producer_type: "solar".to_string(),
                capacity_kw: 100,
                location_zone: "US-CA-1".to_string(),
                grid_operator: None,
            }),
            vec![],
        );
        
        identity.credit_tokens(1000, 50, 12345);
        assert_eq!(identity.sector_token_balance, 1000);
        assert_eq!(identity.reputation_score, 50);
        
        assert!(identity.debit_tokens(500).is_ok());
        assert_eq!(identity.sector_token_balance, 500);
        
        assert!(identity.debit_tokens(600).is_err()); // Insufficient balance
    }
    
    #[test]
    fn backward_compatible_student_constructor() {
        let student = SovereignIdentity::new_student(
            "bob.edu".to_string(),
            "vault_bob".to_string(),
            vec!["parent_1".to_string()],
            14,
            9,
        );
        assert_eq!(student.identity_id, "bob.edu");
        assert_eq!(student.sector_name(), "Education");
    }
    
    #[test]
    fn registry_filters_by_sector() {
        let mut registry = IdentityRegistry::new();
        
        let edu = SovereignIdentity::new_student("alice.edu".to_string(), "v1".to_string(), vec![], 15, 10);
        let energy = SovereignIdentity::new(
            "solar_1.energy".to_string(),
            "v2".to_string(),
            IdentitySector::Energy(EnergyMetadata {
                producer_type: "solar".to_string(),
                capacity_kw: 50,
                location_zone: "US-TX-1".to_string(),
                grid_operator: None,
            }),
            vec![],
        );
        
        registry.register_identity(edu).unwrap();
        registry.register_identity(energy).unwrap();
        
        assert_eq!(registry.count_by_sector("Education"), 1);
        assert_eq!(registry.count_by_sector("Energy"), 1);
        assert_eq!(registry.count_by_sector("Carbon"), 0);
    }
}
