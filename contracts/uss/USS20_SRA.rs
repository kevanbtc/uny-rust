/// USS-20: Sovereign Registry Authority (SRA)
/// 
/// Institutional-grade entity registration and sovereign identity namespace management.
/// Replaces legacy domain concepts with compliant registry architecture.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryPricing {
    pub base_fee_usd: u128,
    pub renewal_discount_bps: u16,  // Basis points
    pub premium_multiplier: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryRecord {
    pub record_type: String,  // IPFS, DID, Contract, Oracle
    pub value: String,
    pub ttl_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SovereignRegistration {
    pub registry_id: String,
    pub entity_owner: String,
    pub registered_at: u64,
    pub expires_at: u64,
    pub pricing: RegistryPricing,
    pub records: HashMap<String, Vec<RegistryRecord>>,
    pub revenue_usd: u128,
    pub sub_registry_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS20Event {
    RegistryCreated { registry_id: String, entity_owner: String, fee_usd: u128, timestamp: u64 },
    RegistryRenewed { registry_id: String, expires_at: u64, timestamp: u64 },
    RegistryTransferred { registry_id: String, from: String, to: String, timestamp: u64 },
    RecordUpdated { registry_id: String, record_type: String, timestamp: u64 },
}

pub struct USS20Contract {
    registries: HashMap<String, SovereignRegistration>,
    events: Vec<USS20Event>,
}

impl USS20Contract {
    pub fn new() -> Self {
        USS20Contract { 
            registries: HashMap::new(), 
            events: Vec::new() 
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Register new sovereign entity in registry authority
    pub fn register_entity(&mut self, registry_id: String, entity_owner: String, years: u32, pricing: RegistryPricing) -> Result<USS20Event, String> {
        if self.registries.contains_key(&registry_id) {
            return Err("Registry ID already exists".to_string());
        }

        let now = Self::current_timestamp();
        let expires_at = now + (years as u64 * 365 * 24 * 3600);
        let fee_usd = pricing.base_fee_usd * years as u128;

        let registration = SovereignRegistration {
            registry_id: registry_id.clone(),
            entity_owner: entity_owner.clone(),
            registered_at: now,
            expires_at,
            pricing,
            records: HashMap::new(),
            revenue_usd: fee_usd,
            sub_registry_count: 0,
        };

        self.registries.insert(registry_id.clone(), registration);

        let event = USS20Event::RegistryCreated { 
            registry_id, 
            entity_owner, 
            fee_usd, 
            timestamp: now 
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Update registry record (IPFS hash, DID reference, contract address, oracle endpoint)
    pub fn update_record(&mut self, caller: &str, registry_id: &str, record_type: String, value: String, ttl_seconds: u32) -> Result<USS20Event, String> {
        let registration = self.registries.get_mut(registry_id).ok_or("Registry not found")?;
        if registration.entity_owner != caller {
            return Err("Unauthorized: caller not registry owner".to_string());
        }

        let record = RegistryRecord { record_type: record_type.clone(), value, ttl_seconds };
        registration.records.entry(record_type.clone()).or_insert_with(Vec::new).push(record);

        let event = USS20Event::RecordUpdated { 
            registry_id: registry_id.to_string(), 
            record_type, 
            timestamp: Self::current_timestamp() 
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Transfer registry ownership
    pub fn transfer_registry(&mut self, caller: &str, registry_id: &str, to: String) -> Result<USS20Event, String> {
        let registration = self.registries.get_mut(registry_id).ok_or("Registry not found")?;
        if registration.entity_owner != caller {
            return Err("Unauthorized: caller not registry owner".to_string());
        }

        let from = registration.entity_owner.clone();
        registration.entity_owner = to.clone();

        let event = USS20Event::RegistryTransferred { 
            registry_id: registry_id.to_string(), 
            from, 
            to, 
            timestamp: Self::current_timestamp() 
        };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn get_registration(&self, registry_id: &str) -> Option<&SovereignRegistration> {
        self.registries.get(registry_id)
    }

    pub fn get_events(&self) -> &[USS20Event] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_entity() {
        let mut contract = USS20Contract::new();
        
        let pricing = RegistryPricing {
            base_fee_usd: 1000,
            renewal_discount_bps: 500,
            premium_multiplier: 1.5,
        };

        let result = contract.register_entity(
            "CORP-ACME-001".to_string(),
            "0xAcmeCorp".to_string(),
            1,
            pricing
        );

        assert!(result.is_ok());
        assert!(contract.get_registration("CORP-ACME-001").is_some());
    }

    #[test]
    fn test_update_record() {
        let mut contract = USS20Contract::new();
        
        let pricing = RegistryPricing {
            base_fee_usd: 1000,
            renewal_discount_bps: 0,
            premium_multiplier: 1.0,
        };

        contract.register_entity("REG-001".to_string(), "0xOwner".to_string(), 1, pricing).unwrap();
        
        let result = contract.update_record(
            "0xOwner",
            "REG-001",
            "IPFS".to_string(),
            "ipfs://QmMetadata123".to_string(),
            3600
        );

        assert!(result.is_ok());
    }

    #[test]
    fn test_transfer_registry() {
        let mut contract = USS20Contract::new();
        
        let pricing = RegistryPricing {
            base_fee_usd: 1000,
            renewal_discount_bps: 0,
            premium_multiplier: 1.0,
        };

        contract.register_entity("REG-001".to_string(), "0xAlice".to_string(), 1, pricing).unwrap();
        
        let result = contract.transfer_registry("0xAlice", "REG-001", "0xBob".to_string());

        assert!(result.is_ok());
        assert_eq!(contract.get_registration("REG-001").unwrap().entity_owner, "0xBob");
    }
}
