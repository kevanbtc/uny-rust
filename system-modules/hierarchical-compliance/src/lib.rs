use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Neural Network Architecture for Financial Compliance
/// 
/// Root → TLD → Jurisdiction → SubAuthority (fractal)
/// 
/// Each layer adds rules, each transaction must pass ALL layers

// ============================================
// LAYER 1: ROOT COMPLIANCE
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootCompliance {
    pub contract_address: String,
    pub global_rules: Vec<GlobalRule>,
    pub sanctioned_entities: Vec<String>,
    pub approved_kyc_providers: Vec<String>,
    pub approved_tld_authorities: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalRule {
    pub rule_id: String,
    pub category: RuleCategory,
    pub description: String,
    pub mandatory: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RuleCategory {
    KYC,
    AML,
    Sanctions,
    DataPrivacy,
    Capital,
    Recordkeeping,
}

// ============================================
// LAYER 2: TLD AUTHORITY
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TLDAuthority {
    pub contract_address: String,
    pub tld_name: String,
    pub asset_class: AssetClass,
    pub tld_rules: Vec<TLDRule>,
    pub required_proofs: Vec<RequiredProof>,
    pub min_asset_value: u64,
    pub max_asset_value: u64,
    pub fractional_ownership_allowed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AssetClass {
    PreciousMetals,     // .gold
    RealEstate,         // .reit
    EnergyCredits,      // .energy
    Custody,            // .vault
    Banking,            // .bank
    Identity,           // .id
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TLDRule {
    pub rule_id: String,
    pub category: String,
    pub description: String,
    pub mandatory: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequiredProof {
    pub proof_type: ProofType,
    pub verifier_contract: String,
    pub required: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProofType {
    AssayCertificate,   // For .gold
    Deed,               // For .reit
    Appraisal,          // For .reit
    MeterReading,       // For .energy
    CarbonIntensity,    // For .energy
    CustodyReceipt,     // For .vault
    Insurance,          // Various
}

// ============================================
// LAYER 3: JURISDICTION SHELL
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JurisdictionShell {
    pub contract_address: String,
    pub jurisdiction_name: String,
    pub client_type: ClientType,
    pub local_rules: Vec<LocalRule>,
    pub sub_authorities: Vec<String>,
    pub max_transaction_size: u64,
    pub kyc_refresh_period_days: u32,
    pub require_accredited_investor: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ClientType {
    Bank,
    Fund,
    Nation,
    Corporation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalRule {
    pub rule_id: String,
    pub category: String,
    pub description: String,
    pub mandatory: bool,
    pub active: bool,
}

// ============================================
// COMPLIANCE CHECK ENGINE
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceCheckRequest {
    pub entity_address: String,
    pub transaction_type: TransactionType,
    pub amount: u64,
    pub from_address: String,
    pub to_address: String,
    pub jurisdiction_shell: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TransactionType {
    Mint,
    Transfer,
    Burn,
    Conversion,
    Redemption,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceCheckResult {
    pub passed: bool,
    pub layer_results: LayerResults,
    pub reason: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerResults {
    pub root_passed: bool,
    pub root_reason: String,
    pub tld_passed: bool,
    pub tld_reason: String,
    pub jurisdiction_passed: bool,
    pub jurisdiction_reason: String,
}

// ============================================
// NEURAL NETWORK: SIGNAL PROPAGATION
// ============================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceSignal {
    pub signal_id: String,
    pub signal_type: SignalType,
    pub origin_layer: Layer,
    pub origin_address: String,
    pub target_entity: String,
    pub severity: u8,          // 1-10
    pub metadata: HashMap<String, String>,
    pub timestamp: u64,
    pub propagated_to: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SignalType {
    SanctionHit,
    FraudDetected,
    RiskAlert,
    ComplianceViolation,
    AMLSuspicious,
    KYCExpired,
    CapitalShortfall,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Layer {
    Root,
    TLD,
    Jurisdiction,
    SubAuthority,
}

// ============================================
// HIERARCHICAL COMPLIANCE ENGINE
// ============================================

pub struct HierarchicalComplianceEngine {
    pub root_registry: RootCompliance,
    pub tld_authorities: HashMap<String, TLDAuthority>,
    pub jurisdiction_shells: HashMap<String, JurisdictionShell>,
    pub signal_history: Vec<ComplianceSignal>,
}

impl HierarchicalComplianceEngine {
    pub fn new(root_address: String) -> Self {
        HierarchicalComplianceEngine {
            root_registry: RootCompliance {
                contract_address: root_address,
                global_rules: Self::initialize_global_rules(),
                sanctioned_entities: Vec::new(),
                approved_kyc_providers: Vec::new(),
                approved_tld_authorities: Vec::new(),
            },
            tld_authorities: HashMap::new(),
            jurisdiction_shells: HashMap::new(),
            signal_history: Vec::new(),
        }
    }
    
    fn initialize_global_rules() -> Vec<GlobalRule> {
        vec![
            GlobalRule {
                rule_id: "FATF-R16".to_string(),
                category: RuleCategory::AML,
                description: "Wire transfer information requirements".to_string(),
                mandatory: true,
                active: true,
            },
            GlobalRule {
                rule_id: "SEC-17a-4".to_string(),
                category: RuleCategory::Recordkeeping,
                description: "Maintain records for 6 years".to_string(),
                mandatory: true,
                active: true,
            },
            GlobalRule {
                rule_id: "GLOBAL-KYC".to_string(),
                category: RuleCategory::KYC,
                description: "Identity verification required".to_string(),
                mandatory: true,
                active: true,
            },
        ]
    }
    
    /// Check compliance at ALL layers (Root → TLD → Jurisdiction)
    pub fn check_full_hierarchical_compliance(
        &self,
        request: &ComplianceCheckRequest,
    ) -> ComplianceCheckResult {
        let mut layer_results = LayerResults {
            root_passed: false,
            root_reason: String::new(),
            tld_passed: false,
            tld_reason: String::new(),
            jurisdiction_passed: false,
            jurisdiction_reason: String::new(),
        };
        
        // LAYER 1: Root compliance
        let root_check = self.check_root_compliance(&request.entity_address);
        layer_results.root_passed = root_check.0;
        layer_results.root_reason = root_check.1.clone();
        
        if !root_check.0 {
            return ComplianceCheckResult {
                passed: false,
                layer_results,
                reason: format!("Root layer failed: {}", root_check.1),
                timestamp: Self::current_timestamp(),
            };
        }
        
        // LAYER 2: TLD compliance
        if let Some(tld) = self.tld_authorities.values().next() {
            let tld_check = self.check_tld_compliance(tld, &request.entity_address, request.amount);
            layer_results.tld_passed = tld_check.0;
            layer_results.tld_reason = tld_check.1.clone();
            
            if !tld_check.0 {
                return ComplianceCheckResult {
                    passed: false,
                    layer_results,
                    reason: format!("TLD layer failed: {}", tld_check.1),
                    timestamp: Self::current_timestamp(),
                };
            }
        }
        
        // LAYER 3: Jurisdiction compliance
        if let Some(jurisdiction) = self.jurisdiction_shells.get(&request.jurisdiction_shell) {
            let jurisdiction_check = self.check_jurisdiction_compliance(
                jurisdiction,
                &request.entity_address,
                request.amount,
            );
            layer_results.jurisdiction_passed = jurisdiction_check.0;
            layer_results.jurisdiction_reason = jurisdiction_check.1.clone();
            
            if !jurisdiction_check.0 {
                return ComplianceCheckResult {
                    passed: false,
                    layer_results,
                    reason: format!("Jurisdiction layer failed: {}", jurisdiction_check.1),
                    timestamp: Self::current_timestamp(),
                };
            }
        }
        
        // All layers passed
        ComplianceCheckResult {
            passed: true,
            layer_results,
            reason: "Passed all hierarchical compliance checks".to_string(),
            timestamp: Self::current_timestamp(),
        }
    }
    
    fn check_root_compliance(&self, entity: &str) -> (bool, String) {
        // Check sanctions
        if self.root_registry.sanctioned_entities.contains(&entity.to_string()) {
            return (false, "Entity is sanctioned".to_string());
        }
        
        // Check mandatory global rules
        for rule in &self.root_registry.global_rules {
            if rule.mandatory && !rule.active {
                return (false, format!("Global rule {} not satisfied", rule.rule_id));
            }
        }
        
        (true, "Root compliance passed".to_string())
    }
    
    fn check_tld_compliance(&self, tld: &TLDAuthority, entity: &str, amount: u64) -> (bool, String) {
        // Check asset value bounds
        if amount < tld.min_asset_value {
            return (false, format!("Below minimum asset value: {}", tld.min_asset_value));
        }
        
        if tld.max_asset_value > 0 && amount > tld.max_asset_value {
            return (false, format!("Exceeds maximum asset value: {}", tld.max_asset_value));
        }
        
        // Check mandatory TLD rules
        for rule in &tld.tld_rules {
            if rule.mandatory && !rule.active {
                return (false, format!("TLD rule {} not satisfied", rule.rule_id));
            }
        }
        
        (true, "TLD compliance passed".to_string())
    }
    
    fn check_jurisdiction_compliance(
        &self,
        jurisdiction: &JurisdictionShell,
        entity: &str,
        amount: u64,
    ) -> (bool, String) {
        // Check transaction size limits
        if jurisdiction.max_transaction_size > 0 && amount > jurisdiction.max_transaction_size {
            return (false, format!("Exceeds max transaction size: {}", jurisdiction.max_transaction_size));
        }
        
        // Check accredited investor requirement
        if jurisdiction.require_accredited_investor {
            // In production, check actual accreditation status
            // For now, pass
        }
        
        // Check mandatory local rules
        for rule in &jurisdiction.local_rules {
            if rule.mandatory && !rule.active {
                return (false, format!("Local rule {} not satisfied", rule.rule_id));
            }
        }
        
        (true, "Jurisdiction compliance passed".to_string())
    }
    
    /// Propagate signal through the neural network
    pub fn propagate_signal(&mut self, signal: ComplianceSignal) {
        // Store signal in history
        self.signal_history.push(signal.clone());
        
        // If severity is critical (9-10), auto-sanction
        if signal.severity >= 9 {
            self.root_registry.sanctioned_entities.push(signal.target_entity.clone());
        }
        
        // In production, this would:
        // 1. Broadcast to all TLD authorities
        // 2. Cascade to all jurisdiction shells
        // 3. Trigger alerts in monitoring systems
        // 4. Update risk scores across the network
    }
    
    fn current_timestamp() -> u64 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }
    
    /// Register a new TLD authority
    pub fn register_tld_authority(&mut self, tld: TLDAuthority) {
        self.root_registry.approved_tld_authorities.push(tld.contract_address.clone());
        self.tld_authorities.insert(tld.tld_name.clone(), tld);
    }
    
    /// Register a new jurisdiction shell
    pub fn register_jurisdiction_shell(&mut self, jurisdiction: JurisdictionShell) {
        self.jurisdiction_shells.insert(jurisdiction.contract_address.clone(), jurisdiction);
    }
    
    /// Get network topology (for visualization)
    pub fn get_network_topology(&self) -> NetworkTopology {
        NetworkTopology {
            root: self.root_registry.contract_address.clone(),
            tld_count: self.tld_authorities.len(),
            jurisdiction_count: self.jurisdiction_shells.len(),
            total_rules: self.root_registry.global_rules.len()
                + self.tld_authorities.values().map(|t| t.tld_rules.len()).sum::<usize>()
                + self.jurisdiction_shells.values().map(|j| j.local_rules.len()).sum::<usize>(),
            signal_count: self.signal_history.len(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkTopology {
    pub root: String,
    pub tld_count: usize,
    pub jurisdiction_count: usize,
    pub total_rules: usize,
    pub signal_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hierarchical_compliance() {
        let mut engine = HierarchicalComplianceEngine::new("0xROOT".to_string());
        
        // Register .gold TLD
        let gold_tld = TLDAuthority {
            contract_address: "0xGOLD".to_string(),
            tld_name: "gold".to_string(),
            asset_class: AssetClass::PreciousMetals,
            tld_rules: vec![],
            required_proofs: vec![],
            min_asset_value: 1000,
            max_asset_value: 0,
            fractional_ownership_allowed: true,
        };
        engine.register_tld_authority(gold_tld);
        
        // Register UAE jurisdiction
        let uae_jurisdiction = JurisdictionShell {
            contract_address: "0xUAE".to_string(),
            jurisdiction_name: "UAE-DMCC".to_string(),
            client_type: ClientType::Bank,
            local_rules: vec![],
            sub_authorities: vec![],
            max_transaction_size: 1000000,
            kyc_refresh_period_days: 365,
            require_accredited_investor: false,
        };
        engine.register_jurisdiction_shell(uae_jurisdiction);
        
        // Test compliance check
        let request = ComplianceCheckRequest {
            entity_address: "0xUSER".to_string(),
            transaction_type: TransactionType::Mint,
            amount: 5000,
            from_address: "0xUSER".to_string(),
            to_address: "0xVAULT".to_string(),
            jurisdiction_shell: "0xUAE".to_string(),
        };
        
        let result = engine.check_full_hierarchical_compliance(&request);
        assert!(result.passed, "Compliance check should pass");
    }
}
