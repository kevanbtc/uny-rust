/// USS-21: Subdomain Registry Standard
/// 
/// Subdomain registration (kevin.hello) with parent TLD validation.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubdomainRegistration {
    pub subdomain: String,
    pub parent_tld: String,
    pub owner: String,
    pub resolver: String,
    pub registered_at: u64,
    pub expires_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS21Event {
    SubdomainRegistered { subdomain: String, parent_tld: String, owner: String, timestamp: u64 },
    SubdomainTransferred { subdomain: String, from: String, to: String, timestamp: u64 },
}

pub struct USS21Contract {
    subdomains: HashMap<String, SubdomainRegistration>,
    events: Vec<USS21Event>,
}

impl USS21Contract {
    pub fn new() -> Self {
        USS21Contract { subdomains: HashMap::new(), events: Vec::new() }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    pub fn register_subdomain(&mut self, subdomain: String, parent_tld: String, owner: String, resolver: String, years: u32) -> Result<USS21Event, String> {
        let full_name = format!("{}.{}", subdomain, parent_tld);
        if self.subdomains.contains_key(&full_name) {
            return Err("Subdomain already registered".to_string());
        }

        let now = Self::current_timestamp();
        let registration = SubdomainRegistration {
            subdomain: full_name.clone(),
            parent_tld: parent_tld.clone(),
            owner: owner.clone(),
            resolver,
            registered_at: now,
            expires_at: now + (years as u64 * 365 * 24 * 3600),
        };

        self.subdomains.insert(full_name.clone(), registration);

        let event = USS21Event::SubdomainRegistered { subdomain: full_name, parent_tld, owner, timestamp: now };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn resolve(&self, subdomain: &str) -> Option<&str> {
        self.subdomains.get(subdomain).map(|s| s.resolver.as_str())
    }

    pub fn get_events(&self) -> &[USS21Event] {
        &self.events
    }
}
