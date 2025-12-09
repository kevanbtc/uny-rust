use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Utc};
use vault::AssetType;
use identity::IdentitySector;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

/// Carbon project registered on the L1
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarbonProject {
    pub project_id: String,
    pub project_type: String,
    pub methodology: String,
    pub jurisdiction: String,
    pub registry: String,
    pub vintage_year: u32,
    pub credits_issued: u128,
    pub credits_retired: u128,
    pub last_mrv_time: Option<DateTime<Utc>>,
}

/// MRV report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MRVReport {
    pub timestamp: DateTime<Utc>,
    pub tons_co2_sequestered: u32,
    pub verification_body: String,
    pub audit_proof: ValidationProof,
    pub report_hash: String,
}

/// Validation proof
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationProof {
    pub proof_type: String,
    pub signature: String,
    pub validator_id: String,
    pub timestamp: DateTime<Utc>,
}

/// Carbon event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CarbonEvent {
    pub identity_id: String,
    pub event_type: String,
    pub mrv_report: Option<MRVReport>,
    pub metadata: HashMap<String, String>,
}

/// Sector module trait
pub trait SectorEconomicModule {
    fn process_event(&mut self, identity_id: &str, event_data: &str) -> Result<u128>;
    fn asset_type(&self) -> AssetType;
    fn sector_name(&self) -> &'static str;
}

/// Carbon module
pub struct CarbonModule {
    carbon_projects: HashMap<String, CarbonProject>,
    tokens_per_ton_co2: u64,
    mrv_rate_limit_hours: i64,
}

impl CarbonModule {
    pub fn new(tokens_per_ton_co2: u64) -> Self {
        Self {
            carbon_projects: HashMap::new(),
            tokens_per_ton_co2,
            mrv_rate_limit_hours: 24 * 30,
        }
    }

    pub fn register_project(&mut self, identity_id: String, sector: &IdentitySector) -> Result<()> {
        if self.carbon_projects.contains_key(&identity_id) {
            return Err(anyhow!("Carbon project already registered: {}", identity_id));
        }

        let (project_type, methodology, jurisdiction, registry) = match sector {
            IdentitySector::Carbon(metadata) => (
                metadata.project_type.clone(),
                metadata.methodology.clone(),
                metadata.jurisdiction.clone(),
                metadata.registry.clone(),
            ),
            _ => return Err(anyhow!("Invalid sector for carbon project")),
        };

        let project = CarbonProject {
            project_id: identity_id.clone(),
            project_type,
            methodology,
            jurisdiction,
            registry,
            vintage_year: Utc::now().year() as u32,
            credits_issued: 0,
            credits_retired: 0,
            last_mrv_time: None,
        };

        self.carbon_projects.insert(identity_id, project);
        Ok(())
    }

    fn process_mrv_report(&mut self, identity_id: &str, report: &MRVReport) -> Result<u128> {
        // Validate first (immutable borrow)
        {
            let project = self.carbon_projects.get(identity_id)
                .ok_or_else(|| anyhow!("Carbon project not registered: {}", identity_id))?;
            self.validate_mrv_report(identity_id, report, project)?;
        }

        // Then mutate (mutable borrow)
        let project = self.carbon_projects.get_mut(identity_id).unwrap();

        let tokens_to_mint = report.tons_co2_sequestered as u128 * self.tokens_per_ton_co2 as u128;

        project.credits_issued += tokens_to_mint;
        project.last_mrv_time = Some(report.timestamp);

        Ok(tokens_to_mint)
    }

    fn validate_mrv_report(&self, identity_id: &str, report: &MRVReport, project: &CarbonProject) -> Result<()> {
        let age = (Utc::now() - report.timestamp).num_days();
        if age > 30 {
            return Err(anyhow!("MRV report too old: {} days", age));
        }

        if let Some(last_time) = project.last_mrv_time {
            let hours_since = (report.timestamp - last_time).num_hours();
            if hours_since < self.mrv_rate_limit_hours {
                return Err(anyhow!("MRV reports too frequent. Wait {} hours", 
                    self.mrv_rate_limit_hours - hours_since));
            }
        }

        let expected_hash = Self::compute_report_hash(identity_id, report);
        if !report.report_hash.is_empty() && report.report_hash != expected_hash {
            return Err(anyhow!("Invalid report hash"));
        }

        if report.audit_proof.signature.is_empty() {
            return Err(anyhow!("Missing audit signature"));
        }

        if report.tons_co2_sequestered > 10000 {
            return Err(anyhow!("Unrealistic CO2 sequestration: {} tons", report.tons_co2_sequestered));
        }

        Ok(())
    }

    fn compute_report_hash(identity_id: &str, report: &MRVReport) -> String {
        let mut hasher = Sha256::new();
        hasher.update(identity_id.as_bytes());
        hasher.update(report.timestamp.to_rfc3339().as_bytes());
        hasher.update(report.tons_co2_sequestered.to_string().as_bytes());
        hasher.update(report.verification_body.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn get_project(&self, identity_id: &str) -> Option<&CarbonProject> {
        self.carbon_projects.get(identity_id)
    }

    pub fn get_total_credits(&self, identity_id: &str) -> u128 {
        self.carbon_projects.get(identity_id).map(|p| p.credits_issued).unwrap_or(0)
    }
}

impl SectorEconomicModule for CarbonModule {
    fn process_event(&mut self, identity_id: &str, event_data: &str) -> Result<u128> {
        let event: CarbonEvent = serde_json::from_str(event_data)
            .map_err(|e| anyhow!("Failed to parse carbon event: {}", e))?;

        match event.event_type.as_str() {
            "mrv_report" => {
                let report = event.mrv_report.ok_or_else(|| anyhow!("Missing MRV report in event"))?;
                self.process_mrv_report(identity_id, &report)
            }
            _ => Err(anyhow!("Unknown carbon event type: {}", event.event_type)),
        }
    }

    fn asset_type(&self) -> AssetType {
        AssetType::CarbonCredit
    }

    fn sector_name(&self) -> &'static str {
        "Carbon"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use identity::CarbonMetadata;

    #[test]
    fn test_register_carbon_project() {
        let mut module = CarbonModule::new(1000);
        let identity_id = "reforestation_001.carbon".to_string();
        
        let sector = IdentitySector::Carbon(CarbonMetadata {
            project_type: "reforestation".to_string(),
            methodology: "VCS".to_string(),
            jurisdiction: "Brazil".to_string(),
            registry: "Verra".to_string(),
        });

        let result = module.register_project(identity_id.clone(), &sector);
        assert!(result.is_ok());

        let project = module.get_project(&identity_id);
        assert!(project.is_some());
        assert_eq!(project.unwrap().project_type, "reforestation");
    }

    #[test]
    fn test_process_mrv_report() {
        let mut module = CarbonModule::new(1000);
        let identity_id = "reforestation_001.carbon".to_string();
        
        let sector = IdentitySector::Carbon(CarbonMetadata {
            project_type: "reforestation".to_string(),
            methodology: "VCS".to_string(),
            jurisdiction: "Brazil".to_string(),
            registry: "Verra".to_string(),
        });

        module.register_project(identity_id.clone(), &sector).unwrap();

        let timestamp = Utc::now();
        let report = MRVReport {
            timestamp,
            tons_co2_sequestered: 500,
            verification_body: "TUV_SUD".to_string(),
            audit_proof: ValidationProof {
                proof_type: "Third_Party_Audit".to_string(),
                signature: "audit_sig_12345".to_string(),
                validator_id: "tuv_sud_001".to_string(),
                timestamp,
            },
            report_hash: String::new(),
        };

        let event = CarbonEvent {
            identity_id: identity_id.clone(),
            event_type: "mrv_report".to_string(),
            mrv_report: Some(report),
            metadata: HashMap::new(),
        };

        let event_json = serde_json::to_string(&event).unwrap();
        let tokens = module.process_event(&identity_id, &event_json).unwrap();

        assert_eq!(tokens, 500_000);
        assert_eq!(module.get_total_credits(&identity_id), 500_000);
    }

    #[test]
    fn test_mrv_rate_limiting() {
        let mut module = CarbonModule::new(1000);
        let identity_id = "reforestation_001.carbon".to_string();
        
        let sector = IdentitySector::Carbon(CarbonMetadata {
            project_type: "reforestation".to_string(),
            methodology: "VCS".to_string(),
            jurisdiction: "Brazil".to_string(),
            registry: "Verra".to_string(),
        });

        module.register_project(identity_id.clone(), &sector).unwrap();

        let timestamp1 = Utc::now() - chrono::Duration::days(10);
        let report1 = MRVReport {
            timestamp: timestamp1,
            tons_co2_sequestered: 100,
            verification_body: "TUV_SUD".to_string(),
            audit_proof: ValidationProof {
                proof_type: "Third_Party_Audit".to_string(),
                signature: "sig_1".to_string(),
                validator_id: "tuv_sud_001".to_string(),
                timestamp: timestamp1,
            },
            report_hash: String::new(),
        };

        let event1 = CarbonEvent {
            identity_id: identity_id.clone(),
            event_type: "mrv_report".to_string(),
            mrv_report: Some(report1),
            metadata: HashMap::new(),
        };

        module.process_event(&identity_id, &serde_json::to_string(&event1).unwrap()).unwrap();

        let timestamp2 = Utc::now();
        let report2 = MRVReport {
            timestamp: timestamp2,
            tons_co2_sequestered: 200,
            verification_body: "TUV_SUD".to_string(),
            audit_proof: ValidationProof {
                proof_type: "Third_Party_Audit".to_string(),
                signature: "sig_2".to_string(),
                validator_id: "tuv_sud_001".to_string(),
                timestamp: timestamp2,
            },
            report_hash: String::new(),
        };

        let event2 = CarbonEvent {
            identity_id: identity_id.clone(),
            event_type: "mrv_report".to_string(),
            mrv_report: Some(report2),
            metadata: HashMap::new(),
        };

        let result = module.process_event(&identity_id, &serde_json::to_string(&event2).unwrap());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("too frequent"));
    }
}
