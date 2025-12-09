/// USS-21: Namespace Routing Engine (NRE)
/// 
/// Hierarchical entity namespace resolution for institutional identity routing.
/// Replaces legacy subdomain concepts with compliant namespace architecture.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NamespaceRegistration {
    pub namespace_path: String,
    pub parent_registry: String,
    pub entity_owner: String,
    pub resolver_address: String,
    pub registered_at: u64,
    pub expires_at: u64,
    pub metadata_ipfs: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS21Event {
    NamespaceRegistered { 
        namespace_path: String, 
        parent_registry: String, 
        entity_owner: String, 
        timestamp: u64 
    },
    NamespaceTransferred { 
        namespace_path: String, 
        from: String, 
        to: String, 
        timestamp: u64 
    },
    ResolverUpdated {
        namespace_path: String,
        resolver_address: String,
        timestamp: u64
    },
}

pub struct USS21Contract {
    namespaces: HashMap<String, NamespaceRegistration>,
    events: Vec<USS21Event>,
}

impl USS21Contract {
    pub fn new() -> Self {
        USS21Contract { 
            namespaces: HashMap::new(), 
            events: Vec::new() 
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Register new namespace under parent registry
    pub fn register_namespace(
        &mut self, 
        namespace_id: String, 
        parent_registry: String, 
        entity_owner: String, 
        resolver_address: String, 
        years: u32,
        metadata_ipfs: Option<String>
    ) -> Result<USS21Event, String> {
        let full_path = format!("{}.{}", namespace_id, parent_registry);
        
        if self.namespaces.contains_key(&full_path) {
            return Err("Namespace path already registered".to_string());
        }

        let now = Self::current_timestamp();
        let registration = NamespaceRegistration {
            namespace_path: full_path.clone(),
            parent_registry: parent_registry.clone(),
            entity_owner: entity_owner.clone(),
            resolver_address,
            registered_at: now,
            expires_at: now + (years as u64 * 365 * 24 * 3600),
            metadata_ipfs,
        };

        self.namespaces.insert(full_path.clone(), registration);

        let event = USS21Event::NamespaceRegistered { 
            namespace_path: full_path, 
            parent_registry, 
            entity_owner, 
            timestamp: now 
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Resolve namespace to contract/oracle/DID address
    pub fn resolve(&self, namespace_path: &str) -> Option<&str> {
        self.namespaces.get(namespace_path).map(|ns| ns.resolver_address.as_str())
    }

    /// Update resolver address
    pub fn update_resolver(&mut self, caller: &str, namespace_path: &str, new_resolver: String) -> Result<USS21Event, String> {
        let namespace = self.namespaces.get_mut(namespace_path).ok_or("Namespace not found")?;
        
        if namespace.entity_owner != caller {
            return Err("Unauthorized: caller not namespace owner".to_string());
        }

        namespace.resolver_address = new_resolver.clone();

        let event = USS21Event::ResolverUpdated {
            namespace_path: namespace_path.to_string(),
            resolver_address: new_resolver,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Transfer namespace ownership
    pub fn transfer_namespace(&mut self, caller: &str, namespace_path: &str, to: String) -> Result<USS21Event, String> {
        let namespace = self.namespaces.get_mut(namespace_path).ok_or("Namespace not found")?;
        
        if namespace.entity_owner != caller {
            return Err("Unauthorized: caller not namespace owner".to_string());
        }

        let from = namespace.entity_owner.clone();
        namespace.entity_owner = to.clone();

        let event = USS21Event::NamespaceTransferred { 
            namespace_path: namespace_path.to_string(), 
            from, 
            to, 
            timestamp: Self::current_timestamp() 
        };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn get_namespace(&self, namespace_path: &str) -> Option<&NamespaceRegistration> {
        self.namespaces.get(namespace_path)
    }

    pub fn get_events(&self) -> &[USS21Event] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_namespace() {
        let mut contract = USS21Contract::new();
        
        let result = contract.register_namespace(
            "acme-treasury".to_string(),
            "CORP-ACME-001".to_string(),
            "0xAcmeCorp".to_string(),
            "0xTreasuryContract".to_string(),
            1,
            Some("ipfs://QmNamespaceMetadata".to_string())
        );

        assert!(result.is_ok());
        assert!(contract.resolve("acme-treasury.CORP-ACME-001").is_some());
    }

    #[test]
    fn test_resolve_namespace() {
        let mut contract = USS21Contract::new();
        
        contract.register_namespace(
            "vault".to_string(),
            "ENTITY-001".to_string(),
            "0xOwner".to_string(),
            "0xVaultAddress".to_string(),
            1,
            None
        ).unwrap();

        let resolver = contract.resolve("vault.ENTITY-001");
        assert_eq!(resolver, Some("0xVaultAddress"));
    }

    #[test]
    fn test_update_resolver() {
        let mut contract = USS21Contract::new();
        
        contract.register_namespace(
            "oracle".to_string(),
            "SYS-001".to_string(),
            "0xOwner".to_string(),
            "0xOldOracle".to_string(),
            1,
            None
        ).unwrap();

        let result = contract.update_resolver(
            "0xOwner",
            "oracle.SYS-001",
            "0xNewOracle".to_string()
        );

        assert!(result.is_ok());
        assert_eq!(contract.resolve("oracle.SYS-001"), Some("0xNewOracle"));
    }

    #[test]
    fn test_transfer_namespace() {
        let mut contract = USS21Contract::new();
        
        contract.register_namespace(
            "identity".to_string(),
            "REG-001".to_string(),
            "0xAlice".to_string(),
            "0xResolver".to_string(),
            1,
            None
        ).unwrap();

        let result = contract.transfer_namespace(
            "0xAlice",
            "identity.REG-001",
            "0xBob".to_string()
        );

        assert!(result.is_ok());
        assert_eq!(
            contract.get_namespace("identity.REG-001").unwrap().entity_owner,
            "0xBob"
        );
    }
}
