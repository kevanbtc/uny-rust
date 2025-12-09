/// USS-20: TLD Authority Standard
/// 
/// Top-level domain (.hello, .star, .self) registration and management with DNS records.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingModel {
    pub base_price: u128,
    pub renewal_discount: f32,
    pub premium_multiplier: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DNSRecord {
    pub record_type: String, // A, AAAA, TXT, MX, CNAME
    pub value: String,
    pub ttl: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TLDRegistration {
    pub tld: String,
    pub owner: String,
    pub registered_at: u64,
    pub expires_at: u64,
    pub pricing: PricingModel,
    pub dns_records: HashMap<String, Vec<DNSRecord>>,
    pub revenue: u128,
    pub subdomain_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS20Event {
    TLDRegistered { tld: String, owner: String, price: u128, timestamp: u64 },
    TLDRenewed { tld: String, expires_at: u64, timestamp: u64 },
    TLDTransferred { tld: String, from: String, to: String, timestamp: u64 },
    DNSRecordUpdated { tld: String, record_type: String, timestamp: u64 },
}

pub struct USS20Contract {
    tlds: HashMap<String, TLDRegistration>,
    events: Vec<USS20Event>,
}

impl USS20Contract {
    pub fn new() -> Self {
        USS20Contract { tlds: HashMap::new(), events: Vec::new() }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    pub fn register_tld(&mut self, tld: String, owner: String, years: u32, pricing: PricingModel) -> Result<USS20Event, String> {
        if self.tlds.contains_key(&tld) {
            return Err("TLD already registered".to_string());
        }

        let now = Self::current_timestamp();
        let expires_at = now + (years as u64 * 365 * 24 * 3600);
        let price = pricing.base_price * years as u128;

        let registration = TLDRegistration {
            tld: tld.clone(),
            owner: owner.clone(),
            registered_at: now,
            expires_at,
            pricing,
            dns_records: HashMap::new(),
            revenue: price,
            subdomain_count: 0,
        };

        self.tlds.insert(tld.clone(), registration);

        let event = USS20Event::TLDRegistered { tld, owner, price, timestamp: now };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn update_dns_record(&mut self, caller: &str, tld: &str, record_type: String, value: String, ttl: u32) -> Result<USS20Event, String> {
        let registration = self.tlds.get_mut(tld).ok_or("TLD not found")?;
        if registration.owner != caller {
            return Err("Unauthorized".to_string());
        }

        let record = DNSRecord { record_type: record_type.clone(), value, ttl };
        registration.dns_records.entry(record_type.clone()).or_insert_with(Vec::new).push(record);

        let event = USS20Event::DNSRecordUpdated { tld: tld.to_string(), record_type, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn get_tld(&self, tld: &str) -> Option<&TLDRegistration> {
        self.tlds.get(tld)
    }

    pub fn get_events(&self) -> &[USS20Event] {
        &self.events
    }
}
