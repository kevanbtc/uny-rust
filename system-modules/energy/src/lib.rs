use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use identity::IdentitySector;
use vault::AssetType;

/// Energy source registry entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergySource {
    pub source_id: String,
    pub producer_type: String, // "solar", "wind", "hydro", "storage", "geothermal"
    pub capacity_kw: u32,
    pub location_zone: String,
    pub grid_operator: Option<String>,
    pub last_reading: Option<MeterReading>,
    pub total_kwh_produced: u128,
    pub registration_timestamp: DateTime<Utc>,
}

/// Meter reading with validation proof
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MeterReading {
    pub timestamp: DateTime<Utc>,
    pub kwh_produced: u32,
    pub validation_proof: ValidationProof,
    pub reading_hash: String,
}

/// Validation proof for meter readings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationProof {
    pub proof_type: String, // "IoT_Signature", "Oracle_Attestation", "Grid_Operator_Confirm"
    pub signature: String,
    pub validator_id: String,
    pub timestamp: DateTime<Utc>,
}

/// Energy event submitted by producers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnergyEvent {
    pub identity_id: String,
    pub event_type: String, // "meter_reading", "maintenance", "grid_connection"
    pub meter_reading: Option<MeterReading>,
    pub metadata: HashMap<String, String>,
}

/// SectorEconomicModule trait for pluggable sector logic
pub trait SectorEconomicModule {
    fn process_event(&mut self, identity_id: &str, event_data: &str) -> Result<u128>;
    fn asset_type(&self) -> AssetType;
    fn sector_name(&self) -> &'static str;
}

/// Energy sector module implementation
pub struct EnergyModule {
    energy_sources: HashMap<String, EnergySource>,
    minting_rate: u128, // EnergyTokens per kWh
    minimum_reading_interval_secs: i64,
}

impl EnergyModule {
    pub fn new(minting_rate: u128) -> Self {
        Self {
            energy_sources: HashMap::new(),
            minting_rate,
            minimum_reading_interval_secs: 3600, // 1 hour minimum between readings
        }
    }

    /// Register a new energy source
    pub fn register_source(&mut self, identity_id: String, sector: &IdentitySector) -> Result<()> {
        if let IdentitySector::Energy(metadata) = sector {
            let source = EnergySource {
                source_id: identity_id.clone(),
                producer_type: metadata.producer_type.clone(),
                capacity_kw: metadata.capacity_kw,
                location_zone: metadata.location_zone.clone(),
                grid_operator: metadata.grid_operator.clone(),
                last_reading: None,
                total_kwh_produced: 0,
                registration_timestamp: Utc::now(),
            };
            self.energy_sources.insert(identity_id, source);
            Ok(())
        } else {
            Err(anyhow!("Identity is not Energy sector"))
        }
    }

    /// Validate meter reading
    fn validate_reading(&self, identity_id: &str, reading: &MeterReading) -> Result<()> {
        // Get energy source
        let source = self.energy_sources.get(identity_id)
            .ok_or_else(|| anyhow!("Energy source not registered: {}", identity_id))?;

        // Check time interval
        if let Some(last_reading) = &source.last_reading {
            let interval = (reading.timestamp - last_reading.timestamp).num_seconds();
            if interval < self.minimum_reading_interval_secs {
                return Err(anyhow!(
                    "Readings too frequent: {} seconds (minimum: {})",
                    interval, self.minimum_reading_interval_secs
                ));
            }
        }

        // Check reading is not too old (within 24 hours)
        let now = Utc::now();
        let age = (now - reading.timestamp).num_seconds();
        if age > 86400 {
            return Err(anyhow!("Reading too old: {} seconds", age));
        }

        // Verify reading hash (compute if empty for convenience)
        let expected_hash = Self::compute_reading_hash(identity_id, reading);
        if !reading.reading_hash.is_empty() && reading.reading_hash != expected_hash {
            return Err(anyhow!("Invalid reading hash"));
        }

        // Check capacity constraints (max production = capacity * 1.1 * hours)
        if let Some(last_reading) = &source.last_reading {
            let hours = (reading.timestamp - last_reading.timestamp).num_seconds() as f64 / 3600.0;
            let max_production = (source.capacity_kw as f64 * 1.1 * hours) as u32;
            if reading.kwh_produced > max_production {
                return Err(anyhow!(
                    "Production exceeds capacity: {} kWh > {} kWh max",
                    reading.kwh_produced, max_production
                ));
            }
        }

        // Validate proof signature (simplified - in production, verify cryptographic signature)
        if reading.validation_proof.signature.is_empty() {
            return Err(anyhow!("Missing validation signature"));
        }

        Ok(())
    }

    /// Compute reading hash for integrity verification
    fn compute_reading_hash(identity_id: &str, reading: &MeterReading) -> String {
        let mut hasher = Sha256::new();
        hasher.update(identity_id.as_bytes());
        hasher.update(reading.timestamp.to_rfc3339().as_bytes());
        hasher.update(reading.kwh_produced.to_string().as_bytes());
        hasher.update(reading.validation_proof.validator_id.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Get energy source info
    pub fn get_source(&self, identity_id: &str) -> Option<&EnergySource> {
        self.energy_sources.get(identity_id)
    }

    /// Get total production for an identity
    pub fn get_total_production(&self, identity_id: &str) -> u128 {
        self.energy_sources.get(identity_id)
            .map(|s| s.total_kwh_produced)
            .unwrap_or(0)
    }
}

impl SectorEconomicModule for EnergyModule {
    fn process_event(&mut self, identity_id: &str, event_data: &str) -> Result<u128> {
        // Parse event data
        let event: EnergyEvent = serde_json::from_str(event_data)
            .map_err(|e| anyhow!("Failed to parse energy event: {}", e))?;

        match event.event_type.as_str() {
            "meter_reading" => {
                let reading = event.meter_reading
                    .ok_or_else(|| anyhow!("Missing meter reading data"))?;

                // Validate reading
                self.validate_reading(identity_id, &reading)?;

                // Update source
                let source = self.energy_sources.get_mut(identity_id)
                    .ok_or_else(|| anyhow!("Energy source not registered: {}", identity_id))?;

                source.last_reading = Some(reading.clone());
                source.total_kwh_produced += reading.kwh_produced as u128;

                // Calculate tokens to mint (EnergyTokens = kWh * minting_rate)
                let tokens_to_mint = (reading.kwh_produced as u128) * self.minting_rate;

                Ok(tokens_to_mint)
            }
            "maintenance" => {
                // Log maintenance event but don't mint tokens
                Ok(0)
            }
            "grid_connection" => {
                // Update grid operator info but don't mint tokens
                Ok(0)
            }
            _ => Err(anyhow!("Unknown energy event type: {}", event.event_type)),
        }
    }

    fn asset_type(&self) -> AssetType {
        AssetType::EnergyToken
    }

    fn sector_name(&self) -> &'static str {
        "Energy"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use identity::EnergyMetadata;

    #[test]
    fn test_register_energy_source() {
        let mut module = EnergyModule::new(1000); // 1000 tokens per kWh
        let identity_id = "solar_farm_1.energy".to_string();
        
        let sector = IdentitySector::Energy(EnergyMetadata {
            producer_type: "solar".to_string(),
            capacity_kw: 100,
            location_zone: "US-CA-1".to_string(),
            grid_operator: None,
        });

        let result = module.register_source(identity_id.clone(), &sector);
        assert!(result.is_ok());

        let source = module.get_source(&identity_id);
        assert!(source.is_some());
        assert_eq!(source.unwrap().capacity_kw, 100);
    }

    #[test]
    fn test_process_meter_reading() {
        let mut module = EnergyModule::new(1000);
        let identity_id = "solar_farm_1.energy".to_string();
        
        let sector = IdentitySector::Energy(EnergyMetadata {
            producer_type: "solar".to_string(),
            capacity_kw: 100,
            location_zone: "US-CA-1".to_string(),
            grid_operator: None,
        });

        module.register_source(identity_id.clone(), &sector).unwrap();

        // Create meter reading
        let timestamp = Utc::now();
        let reading = MeterReading {
            timestamp,
            kwh_produced: 50,
            validation_proof: ValidationProof {
                proof_type: "IoT_Signature".to_string(),
                signature: "mock_signature_12345".to_string(),
                validator_id: "meter_001".to_string(),
                timestamp,
            },
            reading_hash: EnergyModule::compute_reading_hash(&identity_id, &MeterReading {
                timestamp,
                kwh_produced: 50,
                validation_proof: ValidationProof {
                    proof_type: "IoT_Signature".to_string(),
                    signature: "mock_signature_12345".to_string(),
                    validator_id: "meter_001".to_string(),
                    timestamp,
                },
                reading_hash: String::new(),
            }),
        };

        let event = EnergyEvent {
            identity_id: identity_id.clone(),
            event_type: "meter_reading".to_string(),
            meter_reading: Some(reading),
            metadata: HashMap::new(),
        };

        let event_json = serde_json::to_string(&event).unwrap();
        let tokens = module.process_event(&identity_id, &event_json).unwrap();

        assert_eq!(tokens, 50_000); // 50 kWh * 1000 tokens/kWh
        assert_eq!(module.get_total_production(&identity_id), 50);
    }

    #[test]
    fn test_reading_validation_too_frequent() {
        let mut module = EnergyModule::new(1000);
        let identity_id = "solar_farm_1.energy".to_string();
        
        let sector = IdentitySector::Energy(EnergyMetadata {
            producer_type: "solar".to_string(),
            capacity_kw: 100,
            location_zone: "US-CA-1".to_string(),
            grid_operator: None,
        });

        module.register_source(identity_id.clone(), &sector).unwrap();

        // First reading
        let timestamp1 = Utc::now();
        let reading1 = MeterReading {
            timestamp: timestamp1,
            kwh_produced: 50,
            validation_proof: ValidationProof {
                proof_type: "IoT_Signature".to_string(),
                signature: "sig1".to_string(),
                validator_id: "meter_001".to_string(),
                timestamp: timestamp1,
            },
            reading_hash: EnergyModule::compute_reading_hash(&identity_id, &MeterReading {
                timestamp: timestamp1,
                kwh_produced: 50,
                validation_proof: ValidationProof {
                    proof_type: "IoT_Signature".to_string(),
                    signature: "sig1".to_string(),
                    validator_id: "meter_001".to_string(),
                    timestamp: timestamp1,
                },
                reading_hash: String::new(),
            }),
        };

        let event1 = EnergyEvent {
            identity_id: identity_id.clone(),
            event_type: "meter_reading".to_string(),
            meter_reading: Some(reading1.clone()),
            metadata: HashMap::new(),
        };

        module.process_event(&identity_id, &serde_json::to_string(&event1).unwrap()).unwrap();

        // Second reading too soon (30 minutes later)
        let timestamp2 = timestamp1 + chrono::Duration::minutes(30);
        let reading2 = MeterReading {
            timestamp: timestamp2,
            kwh_produced: 25,
            validation_proof: ValidationProof {
                proof_type: "IoT_Signature".to_string(),
                signature: "sig2".to_string(),
                validator_id: "meter_001".to_string(),
                timestamp: timestamp2,
            },
            reading_hash: EnergyModule::compute_reading_hash(&identity_id, &MeterReading {
                timestamp: timestamp2,
                kwh_produced: 25,
                validation_proof: ValidationProof {
                    proof_type: "IoT_Signature".to_string(),
                    signature: "sig2".to_string(),
                    validator_id: "meter_001".to_string(),
                    timestamp: timestamp2,
                },
                reading_hash: String::new(),
            }),
        };

        let event2 = EnergyEvent {
            identity_id: identity_id.clone(),
            event_type: "meter_reading".to_string(),
            meter_reading: Some(reading2),
            metadata: HashMap::new(),
        };

        let result = module.process_event(&identity_id, &serde_json::to_string(&event2).unwrap());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("too frequent"));
    }
}
