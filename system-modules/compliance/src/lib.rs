//! Compliance and Regulatory Framework for Energy L1
//! 
//! Provides auditable receipts, economic classification, and jurisdiction support
//! for all transactions on the Energy L1 blockchain.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use anyhow::Result;

/// Complete compliance receipt for auditing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceReceipt {
    pub receipt_id: Uuid,
    pub tx_hash: String,
    pub identity_id: String,
    pub jurisdiction: Jurisdiction,
    pub event_type: EventType,
    pub economic_nature: EconomicNature,
    pub instrument_type: InstrumentType,
    pub risk_score: f64,
    pub decision: ComplianceDecision,
    pub tax_logic: TaxTreatment,
    pub model_version: String,
    pub metadata: serde_json::Value,
    pub timestamp: DateTime<Utc>,
}

/// Jurisdiction classification for regulatory compliance
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum Jurisdiction {
    US { state: String },
    EU { country: String },
    UAE { zone: String },  // ADGM, DIFC, etc.
    UK,
    Singapore,
    Global,  // Default for pilot programs
}

impl std::fmt::Display for Jurisdiction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Jurisdiction::US { state } => write!(f, "US_{}", state),
            Jurisdiction::EU { country } => write!(f, "EU_{}", country),
            Jurisdiction::UAE { zone } => write!(f, "UAE_{}", zone),
            Jurisdiction::UK => write!(f, "UK"),
            Jurisdiction::Singapore => write!(f, "SG"),
            Jurisdiction::Global => write!(f, "GLOBAL"),
        }
    }
}

/// Event types for compliance tracking
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EventType {
    Mint,
    Conversion,
    Transfer,
    Redemption,
    Burn,
    Reward,
}

/// Economic nature classification (SEC/ESMA compliance)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum EconomicNature {
    RewardForProduction,      // Utility token reward
    CarbonOffset,             // Environmental credit
    RenewableEnergyCertificate,  // REC
    BondConversion,           // Bond issuance
    StableRedemption,         // Cash-equivalent
    IncentivePayment,         // Programmatic reward
}

/// Instrument classification for regulatory treatment
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum InstrumentType {
    UtilityToken,      // Non-security utility token
    SecurityToken,     // Security under Howey test
    REC,              // Renewable Energy Certificate
    Bond,             // Bond instrument
    CashEquivalent,   // Stablecoin or fiat-pegged
}

/// Compliance decision outcome
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ComplianceDecision {
    Approved,
    Flagged { reason: String },
    Rejected { reason: String },
}

/// Tax treatment classification
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum TaxTreatment {
    NA,              // Not applicable (utility token)
    CapitalGains,    // Capital gains treatment
    Income,          // Income tax treatment
    Exempt,          // Tax-exempt (e.g., REC in some jurisdictions)
}

/// Client classification for KYC/AML
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClientClass {
    Retail,
    AccreditedInvestor,
    QualifiedInstitution,
    Utility,
    CorporateEntity,
    PilotParticipant,  // Special status for pilot programs
}

/// Compliance program configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceProgram {
    pub program_id: String,
    pub jurisdictions: Vec<Jurisdiction>,
    pub allowed_instruments: Vec<InstrumentType>,
    pub daily_mint_cap: u128,
    pub kyc_required: bool,
    pub aml_enabled: bool,
    pub audit_frequency: AuditFrequency,
    pub offchain_contract_hash: String,  // IPFS hash of legal agreement
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuditFrequency {
    Realtime,
    Daily,
    Weekly,
    Monthly,
}

/// Compliance engine for generating and storing receipts
pub struct ComplianceEngine {
    model_version: String,
}

impl ComplianceEngine {
    pub fn new(model_version: String) -> Self {
        Self { model_version }
    }

    /// Generate a compliance receipt for a transaction
    pub fn generate_receipt(
        &self,
        tx_hash: String,
        identity_id: String,
        jurisdiction: Jurisdiction,
        event_type: EventType,
        amount: u128,
        metadata: serde_json::Value,
    ) -> Result<ComplianceReceipt> {
        // Classify economic nature based on event type
        let economic_nature = self.classify_economic_nature(&event_type, amount);
        
        // Determine instrument type based on economic nature
        let instrument_type = self.classify_instrument(&economic_nature);
        
        // Calculate risk score (basic implementation)
        let risk_score = self.calculate_risk_score(&event_type, amount);
        
        // Make compliance decision
        let decision = self.make_decision(risk_score, &economic_nature);
        
        // Determine tax treatment
        let tax_logic = self.determine_tax_treatment(&economic_nature, &jurisdiction);

        Ok(ComplianceReceipt {
            receipt_id: Uuid::new_v4(),
            tx_hash,
            identity_id,
            jurisdiction,
            event_type,
            economic_nature,
            instrument_type,
            risk_score,
            decision,
            tax_logic,
            model_version: self.model_version.clone(),
            metadata,
            timestamp: Utc::now(),
        })
    }

    /// Classify economic nature of transaction
    fn classify_economic_nature(&self, event_type: &EventType, amount: u128) -> EconomicNature {
        match event_type {
            EventType::Mint => {
                if amount > 1_000_000 {
                    EconomicNature::RenewableEnergyCertificate
                } else {
                    EconomicNature::RewardForProduction
                }
            }
            EventType::Conversion => EconomicNature::BondConversion,
            EventType::Redemption => EconomicNature::StableRedemption,
            EventType::Reward => EconomicNature::IncentivePayment,
            _ => EconomicNature::RewardForProduction,
        }
    }

    /// Classify instrument type for regulatory treatment
    fn classify_instrument(&self, nature: &EconomicNature) -> InstrumentType {
        match nature {
            EconomicNature::RewardForProduction => InstrumentType::UtilityToken,
            EconomicNature::RenewableEnergyCertificate => InstrumentType::REC,
            EconomicNature::BondConversion => InstrumentType::Bond,
            EconomicNature::StableRedemption => InstrumentType::CashEquivalent,
            EconomicNature::CarbonOffset => InstrumentType::REC,
            EconomicNature::IncentivePayment => InstrumentType::UtilityToken,
        }
    }

    /// Calculate risk score (0.0 - 1.0)
    fn calculate_risk_score(&self, event_type: &EventType, amount: u128) -> f64 {
        let mut risk: f64 = 0.0;

        // Amount-based risk
        if amount > 1_000_000 {
            risk += 0.3;
        } else if amount > 100_000 {
            risk += 0.1;
        }

        // Event type risk
        match event_type {
            EventType::Redemption => risk += 0.2,
            EventType::Transfer => risk += 0.15,
            _ => risk += 0.05,
        }

        risk.min(1.0_f64)
    }

    /// Make compliance decision based on risk score
    fn make_decision(&self, risk_score: f64, nature: &EconomicNature) -> ComplianceDecision {
        if risk_score > 0.7 {
            ComplianceDecision::Flagged {
                reason: "High risk score requires manual review".to_string(),
            }
        } else if matches!(nature, EconomicNature::RewardForProduction | EconomicNature::IncentivePayment) {
            ComplianceDecision::Approved
        } else if risk_score > 0.4 {
            ComplianceDecision::Flagged {
                reason: "Medium risk requires monitoring".to_string(),
            }
        } else {
            ComplianceDecision::Approved
        }
    }

    /// Determine tax treatment based on economic nature and jurisdiction
    fn determine_tax_treatment(
        &self,
        nature: &EconomicNature,
        jurisdiction: &Jurisdiction,
    ) -> TaxTreatment {
        match (nature, jurisdiction) {
            (EconomicNature::RewardForProduction, _) => TaxTreatment::NA,
            (EconomicNature::RenewableEnergyCertificate, Jurisdiction::US { .. }) => TaxTreatment::Exempt,
            (EconomicNature::BondConversion, _) => TaxTreatment::CapitalGains,
            (EconomicNature::StableRedemption, _) => TaxTreatment::Income,
            _ => TaxTreatment::NA,
        }
    }

    /// Save receipt to database
    pub async fn save_receipt(
        &self,
        receipt: &ComplianceReceipt,
        db_pool: &sqlx::PgPool,
    ) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO compliance_receipts 
            (receipt_id, tx_hash, identity_id, jurisdiction, event_type, 
             economic_nature, instrument_type, risk_score, decision, 
             tax_logic, model_version, metadata, timestamp)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
            "#,
        )
        .bind(&receipt.receipt_id)
        .bind(&receipt.tx_hash)
        .bind(&receipt.identity_id)
        .bind(receipt.jurisdiction.to_string())
        .bind(serde_json::to_string(&receipt.event_type)?)
        .bind(serde_json::to_string(&receipt.economic_nature)?)
        .bind(serde_json::to_string(&receipt.instrument_type)?)
        .bind(receipt.risk_score)
        .bind(serde_json::to_string(&receipt.decision)?)
        .bind(serde_json::to_string(&receipt.tax_logic)?)
        .bind(&receipt.model_version)
        .bind(&receipt.metadata)
        .bind(receipt.timestamp)
        .execute(db_pool)
        .await?;

        eprintln!("📋 Compliance receipt saved: {}", receipt.receipt_id);
        Ok(())
    }

    /// Retrieve receipts for an identity
    pub async fn get_receipts_for_identity(
        &self,
        identity_id: &str,
        db_pool: &sqlx::PgPool,
    ) -> Result<Vec<ComplianceReceipt>> {
        let rows = sqlx::query(
            r#"
            SELECT receipt_id, tx_hash, identity_id, jurisdiction, event_type,
                   economic_nature, instrument_type, risk_score, decision,
                   tax_logic, model_version, metadata, timestamp
            FROM compliance_receipts
            WHERE identity_id = $1
            ORDER BY timestamp DESC
            LIMIT 100
            "#,
        )
        .bind(identity_id)
        .fetch_all(db_pool)
        .await?;

        use sqlx::Row;
        
        let receipts = rows
            .into_iter()
            .filter_map(|row| {
                // Parse jurisdiction
                let j: String = row.get("jurisdiction");
                let jurisdiction = if j.starts_with("US_") {
                    Jurisdiction::US { state: j.strip_prefix("US_").unwrap().to_string() }
                } else if j == "GLOBAL" {
                    Jurisdiction::Global
                } else {
                    Jurisdiction::Global
                };

                Some(ComplianceReceipt {
                    receipt_id: row.get("receipt_id"),
                    tx_hash: row.get("tx_hash"),
                    identity_id: row.get("identity_id"),
                    jurisdiction,
                    event_type: serde_json::from_str(&row.get::<String, _>("event_type")).ok()?,
                    economic_nature: serde_json::from_str(&row.get::<String, _>("economic_nature")).ok()?,
                    instrument_type: serde_json::from_str(&row.get::<String, _>("instrument_type")).ok()?,
                    risk_score: row.get("risk_score"),
                    decision: serde_json::from_str(&row.get::<String, _>("decision")).ok()?,
                    tax_logic: serde_json::from_str(&row.get::<String, _>("tax_logic")).ok()?,
                    model_version: row.get("model_version"),
                    metadata: row.get("metadata"),
                    timestamp: row.get("timestamp"),
                })
            })
            .collect();

        Ok(receipts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compliance_receipt_generation() {
        let engine = ComplianceEngine::new("test_v0.1.0".to_string());
        
        let receipt = engine.generate_receipt(
            "test_tx_hash".to_string(),
            "testfinal.energy".to_string(),
            Jurisdiction::US { state: "GA".to_string() },
            EventType::Conversion,
            100_000,
            serde_json::json!({"amount": 100000}),
        ).unwrap();

        assert_eq!(receipt.identity_id, "testfinal.energy");
        assert_eq!(receipt.event_type, EventType::Conversion);
        assert_eq!(receipt.economic_nature, EconomicNature::BondConversion);
        assert_eq!(receipt.instrument_type, InstrumentType::Bond);
        assert!(matches!(receipt.decision, ComplianceDecision::Approved));
    }

    #[test]
    fn test_risk_score_calculation() {
        let engine = ComplianceEngine::new("test_v0.1.0".to_string());
        
        let low_risk = engine.calculate_risk_score(&EventType::Mint, 1000);
        let high_risk = engine.calculate_risk_score(&EventType::Redemption, 2_000_000);
        
        assert!(low_risk < 0.3);
        assert!(high_risk > 0.4);
    }

    #[test]
    fn test_jurisdiction_display() {
        let us = Jurisdiction::US { state: "GA".to_string() };
        let eu = Jurisdiction::EU { country: "DE".to_string() };
        
        assert_eq!(us.to_string(), "US_GA");
        assert_eq!(eu.to_string(), "EU_DE");
    }
}
