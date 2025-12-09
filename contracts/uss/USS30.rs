/// USS-30: Compliance Engine Standard
/// 
/// KYC/AML/sanctions enforcement with zero-knowledge proof verification.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use super::zkp_core::{ZKVerifier, ComplianceProof};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRecord {
    pub address: String,
    pub kyc_verified: bool,
    pub kyc_provider: String,
    pub jurisdiction: String,
    pub risk_score: u8,
    pub sanctions_checked: bool,
    pub verified_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS30Event {
    EntityVerified { address: String, provider: String, timestamp: u64 },
    SanctionFlagged { address: String, reason: String, timestamp: u64 },
    ComplianceCheckPassed { address: String, timestamp: u64 },
}

pub struct USS30Contract {
    records: HashMap<String, ComplianceRecord>,
    sanctions_list: HashMap<String, bool>,
    events: Vec<USS30Event>,
    zk_verifier: ZKVerifier,
}

impl USS30Contract {
    pub fn new() -> Self {
        USS30Contract {
            records: HashMap::new(),
            sanctions_list: HashMap::new(),
            events: Vec::new(),
            zk_verifier: ZKVerifier::new(),
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    pub fn verify_entity(&mut self, address: String, provider: String, jurisdiction: String, risk_score: u8) -> Result<USS30Event, String> {
        let record = ComplianceRecord {
            address: address.clone(),
            kyc_verified: true,
            kyc_provider: provider.clone(),
            jurisdiction,
            risk_score,
            sanctions_checked: false,
            verified_at: Self::current_timestamp(),
        };

        self.records.insert(address.clone(), record);

        let event = USS30Event::EntityVerified { address, provider, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn check_compliance_zkp(&self, address: &str, proof: ComplianceProof) -> Result<bool, String> {
        self.zk_verifier.verify_compliance_proof(&proof).map_err(|e| e.to_string())
    }

    pub fn is_sanctioned(&self, address: &str) -> bool {
        self.sanctions_list.get(address).copied().unwrap_or(false)
    }

    pub fn get_compliance_record(&self, address: &str) -> Option<&ComplianceRecord> {
        self.records.get(address)
    }

    pub fn get_events(&self) -> &[USS30Event] {
        &self.events
    }
}
