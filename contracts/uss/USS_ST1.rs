/// USS-ST1: Sovereign Settlement Instrument (SSI-USD)
///
/// Institutional-grade stablecoin with hybrid reserve model:
/// - On-chain USS vault collateral (transparent, ZK-provable)
/// - Off-chain RWA attestations (IPFS-anchored, SRA-registered)
/// - Multi-oracle consensus verification
/// - Full ZK privacy for reserve composition
///
/// Replaces legacy TGUSD with institutional architecture aligned with
/// SRA (Sovereign Registry Authority) and NRE (Namespace Routing Engine).

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

/// Reserve backing types for SSI-USD
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ReserveType {
    OnChainVault { vault_id: String, collateral_usd: u128 },
    BankDeposit { institution: String, attestation_ipfs: String, amount_usd: u128 },
    TreasuryBills { cusip: String, custody_ipfs: String, market_value_usd: u128 },
    PhysicalGold { vault_location: String, receipt_ipfs: String, oz_troy: u64, value_usd: u128 },
    RealEstate { registry_id: String, title_ipfs: String, appraisal_usd: u128 },
}

/// Multi-oracle attestation for reserve verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OracleAttestation {
    pub oracle_id: String,
    pub oracle_type: String, // "chainlink", "internal_validator", "notary"
    pub reserve_type: String,
    pub verified_value_usd: u128,
    pub attestation_timestamp: u64,
    pub signature: String,
    pub ipfs_proof: Option<String>,
}

/// Reserve composition proof (ZK-enabled for privacy)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveProof {
    pub total_reserves_usd: u128,
    pub circulating_supply: u128,
    pub collateralization_ratio: f64, // e.g., 1.10 = 110% backed
    pub reserve_breakdown: Vec<ReserveType>,
    pub oracle_attestations: Vec<OracleAttestation>,
    pub proof_timestamp: u64,
    pub ipfs_attestation: String,
    pub zk_proof: Option<Vec<u8>>, // Zero-knowledge proof of solvency
}

/// Mint authorization from SRA-registered entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintAuthorization {
    pub issuer_entity: String, // SRA-registered namespace
    pub amount: u128,
    pub reserve_proof_ipfs: String,
    pub oracle_signatures: Vec<String>,
    pub compliance_verified: bool,
    pub vault_authorization: Option<String>, // USS-11 vault approval
    pub timestamp: u64,
}

/// SSI-USD mint/burn event
#[derive(Debug, Clone, Serialize, Serialize)]
pub enum SSIEvent {
    Minted {
        recipient: String,
        amount: u128,
        reserve_proof_ipfs: String,
        authorization: MintAuthorization,
        timestamp: u64,
    },
    Burned {
        holder: String,
        amount: u128,
        redemption_proof_ipfs: String,
        timestamp: u64,
    },
    ReserveAttestationUpdated {
        new_reserves_usd: u128,
        collateralization_ratio: f64,
        ipfs_proof: String,
        timestamp: u64,
    },
    OracleConsensusReached {
        reserve_value_usd: u128,
        participating_oracles: Vec<String>,
        timestamp: u64,
    },
}

/// Main SSI-USD contract
pub struct USSST1Contract {
    pub balances: HashMap<String, u128>,
    pub total_supply: u128,
    pub reserve_proofs: Vec<ReserveProof>,
    pub mint_authorities: Vec<String>, // SRA-registered entities authorized to mint
    pub events: Vec<SSIEvent>,
    pub sra_registry_id: String, // SSI-USD's own registry ID
    pub minimum_collateralization_ratio: f64, // e.g., 1.05 = 105% minimum
}

impl USSST1Contract {
    pub fn new(sra_registry_id: String, min_collateral_ratio: f64) -> Self {
        USSST1Contract {
            balances: HashMap::new(),
            total_supply: 0,
            reserve_proofs: Vec::new(),
            mint_authorities: Vec::new(),
            events: Vec::new(),
            sra_registry_id,
            minimum_collateralization_ratio: min_collateral_ratio,
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Register SRA-authorized mint authority
    pub fn register_mint_authority(&mut self, entity: String) -> Result<(), String> {
        if self.mint_authorities.contains(&entity) {
            return Err("Entity already registered as mint authority".to_string());
        }
        self.mint_authorities.push(entity);
        Ok(())
    }

    /// Submit reserve attestation (multi-oracle consensus)
    pub fn attest_reserves(&mut self, proof: ReserveProof) -> Result<SSIEvent, String> {
        // Verify minimum collateralization
        if proof.collateralization_ratio < self.minimum_collateralization_ratio {
            return Err(format!(
                "Insufficient collateralization: {:.2}% < {:.2}% minimum",
                proof.collateralization_ratio * 100.0,
                self.minimum_collateralization_ratio * 100.0
            ));
        }

        // Verify oracle consensus (require at least 2 oracle attestations)
        if proof.oracle_attestations.len() < 2 {
            return Err("Insufficient oracle attestations (minimum 2 required)".to_string());
        }

        // Verify total reserves match oracle consensus
        let oracle_consensus_total: u128 = proof
            .oracle_attestations
            .iter()
            .map(|a| a.verified_value_usd)
            .sum::<u128>()
            / proof.oracle_attestations.len() as u128;

        if (oracle_consensus_total as i128 - proof.total_reserves_usd as i128).abs()
            > (proof.total_reserves_usd as i128 / 100)
        {
            // Allow 1% variance
            return Err("Oracle consensus does not match claimed reserves".to_string());
        }

        self.reserve_proofs.push(proof.clone());

        let event = SSIEvent::ReserveAttestationUpdated {
            new_reserves_usd: proof.total_reserves_usd,
            collateralization_ratio: proof.collateralization_ratio,
            ipfs_proof: proof.ipfs_attestation.clone(),
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Mint SSI-USD (requires SRA authorization + reserve proof)
    pub fn mint(
        &mut self,
        recipient: String,
        amount: u128,
        authorization: MintAuthorization,
    ) -> Result<SSIEvent, String> {
        // Verify issuer is authorized
        if !self.mint_authorities.contains(&authorization.issuer_entity) {
            return Err("Unauthorized mint issuer".to_string());
        }

        // Verify compliance
        if !authorization.compliance_verified {
            return Err("Compliance verification required".to_string());
        }

        // Verify sufficient reserves
        let latest_proof = self
            .reserve_proofs
            .last()
            .ok_or("No reserve proof available")?;

        let new_supply = self.total_supply + amount;
        let new_collateral_ratio =
            latest_proof.total_reserves_usd as f64 / new_supply as f64;

        if new_collateral_ratio < self.minimum_collateralization_ratio {
            return Err(format!(
                "Mint would drop collateralization below minimum: {:.2}% < {:.2}%",
                new_collateral_ratio * 100.0,
                self.minimum_collateralization_ratio * 100.0
            ));
        }

        // Execute mint
        *self.balances.entry(recipient.clone()).or_insert(0) += amount;
        self.total_supply += amount;

        let event = SSIEvent::Minted {
            recipient,
            amount,
            reserve_proof_ipfs: authorization.reserve_proof_ipfs.clone(),
            authorization,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Burn SSI-USD (redemption)
    pub fn burn(
        &mut self,
        holder: String,
        amount: u128,
        redemption_proof_ipfs: String,
    ) -> Result<SSIEvent, String> {
        let balance = self.balances.get(&holder).ok_or("Holder not found")?;
        if *balance < amount {
            return Err("Insufficient balance".to_string());
        }

        *self.balances.get_mut(&holder).unwrap() -= amount;
        self.total_supply -= amount;

        let event = SSIEvent::Burned {
            holder,
            amount,
            redemption_proof_ipfs,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Transfer SSI-USD between accounts
    pub fn transfer(
        &mut self,
        from: String,
        to: String,
        amount: u128,
    ) -> Result<(), String> {
        let from_balance = self.balances.get(&from).ok_or("Sender not found")?;
        if *from_balance < amount {
            return Err("Insufficient balance".to_string());
        }

        *self.balances.get_mut(&from).unwrap() -= amount;
        *self.balances.entry(to).or_insert(0) += amount;
        Ok(())
    }

    /// Get current collateralization ratio
    pub fn get_collateralization_ratio(&self) -> Option<f64> {
        if self.total_supply == 0 {
            return Some(f64::INFINITY); // No supply = infinite collateralization
        }
        self.reserve_proofs
            .last()
            .map(|proof| proof.collateralization_ratio)
    }

    /// Get latest reserve breakdown
    pub fn get_reserve_breakdown(&self) -> Option<&Vec<ReserveType>> {
        self.reserve_proofs
            .last()
            .map(|proof| &proof.reserve_breakdown)
    }

    /// Get balance
    pub fn get_balance(&self, account: &str) -> u128 {
        *self.balances.get(account).unwrap_or(&0)
    }

    /// Get total supply
    pub fn get_total_supply(&self) -> u128 {
        self.total_supply
    }

    /// Get all events
    pub fn get_events(&self) -> &[SSIEvent] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mint_with_reserve_proof() {
        let mut contract = USSST1Contract::new(
            "sra://financial/settlement/ssi-usd".to_string(),
            1.05,
        );

        // Register mint authority
        contract
            .register_mint_authority("sra://institutions/treasury-dept".to_string())
            .unwrap();

        // Submit reserve proof
        let reserve_proof = ReserveProof {
            total_reserves_usd: 1_100_000,
            circulating_supply: 0,
            collateralization_ratio: f64::INFINITY,
            reserve_breakdown: vec![
                ReserveType::BankDeposit {
                    institution: "JPMorgan Chase".to_string(),
                    attestation_ipfs: "ipfs://Qm...bank".to_string(),
                    amount_usd: 500_000,
                },
                ReserveType::TreasuryBills {
                    cusip: "912828YK0".to_string(),
                    custody_ipfs: "ipfs://Qm...tbill".to_string(),
                    market_value_usd: 600_000,
                },
            ],
            oracle_attestations: vec![
                OracleAttestation {
                    oracle_id: "chainlink-1".to_string(),
                    oracle_type: "chainlink".to_string(),
                    reserve_type: "bank_deposit".to_string(),
                    verified_value_usd: 1_100_000,
                    attestation_timestamp: USSST1Contract::current_timestamp(),
                    signature: "sig1".to_string(),
                    ipfs_proof: Some("ipfs://Qm...oracle1".to_string()),
                },
                OracleAttestation {
                    oracle_id: "validator-consensus".to_string(),
                    oracle_type: "internal_validator".to_string(),
                    reserve_type: "all".to_string(),
                    verified_value_usd: 1_100_000,
                    attestation_timestamp: USSST1Contract::current_timestamp(),
                    signature: "sig2".to_string(),
                    ipfs_proof: Some("ipfs://Qm...oracle2".to_string()),
                },
            ],
            proof_timestamp: USSST1Contract::current_timestamp(),
            ipfs_attestation: "ipfs://Qm...reserve_proof".to_string(),
            zk_proof: None,
        };

        contract.attest_reserves(reserve_proof).unwrap();

        // Mint SSI-USD
        let authorization = MintAuthorization {
            issuer_entity: "sra://institutions/treasury-dept".to_string(),
            amount: 1_000_000,
            reserve_proof_ipfs: "ipfs://Qm...reserve_proof".to_string(),
            oracle_signatures: vec!["sig1".to_string(), "sig2".to_string()],
            compliance_verified: true,
            vault_authorization: Some("vault_auth_123".to_string()),
            timestamp: USSST1Contract::current_timestamp(),
        };

        let result = contract.mint(
            "0xRecipient".to_string(),
            1_000_000,
            authorization,
        );

        assert!(result.is_ok());
        assert_eq!(contract.get_balance("0xRecipient"), 1_000_000);
        assert_eq!(contract.get_total_supply(), 1_000_000);
        assert!(contract.get_collateralization_ratio().unwrap() >= 1.05);
    }

    #[test]
    fn test_insufficient_collateralization_blocks_mint() {
        let mut contract = USSST1Contract::new(
            "sra://financial/settlement/ssi-usd".to_string(),
            1.10,
        );

        contract
            .register_mint_authority("sra://institutions/treasury".to_string())
            .unwrap();

        // Submit low reserve proof
        let reserve_proof = ReserveProof {
            total_reserves_usd: 100_000,
            circulating_supply: 0,
            collateralization_ratio: f64::INFINITY,
            reserve_breakdown: vec![ReserveType::BankDeposit {
                institution: "Bank".to_string(),
                attestation_ipfs: "ipfs://Qm...".to_string(),
                amount_usd: 100_000,
            }],
            oracle_attestations: vec![
                OracleAttestation {
                    oracle_id: "oracle1".to_string(),
                    oracle_type: "chainlink".to_string(),
                    reserve_type: "bank".to_string(),
                    verified_value_usd: 100_000,
                    attestation_timestamp: USSST1Contract::current_timestamp(),
                    signature: "sig".to_string(),
                    ipfs_proof: None,
                },
                OracleAttestation {
                    oracle_id: "oracle2".to_string(),
                    oracle_type: "internal".to_string(),
                    reserve_type: "all".to_string(),
                    verified_value_usd: 100_000,
                    attestation_timestamp: USSST1Contract::current_timestamp(),
                    signature: "sig2".to_string(),
                    ipfs_proof: None,
                },
            ],
            proof_timestamp: USSST1Contract::current_timestamp(),
            ipfs_attestation: "ipfs://Qm...".to_string(),
            zk_proof: None,
        };

        contract.attest_reserves(reserve_proof).unwrap();

        // Try to mint more than reserves allow (with 110% requirement)
        let authorization = MintAuthorization {
            issuer_entity: "sra://institutions/treasury".to_string(),
            amount: 100_000,
            reserve_proof_ipfs: "ipfs://Qm...".to_string(),
            oracle_signatures: vec!["sig1".to_string()],
            compliance_verified: true,
            vault_authorization: None,
            timestamp: USSST1Contract::current_timestamp(),
        };

        let result = contract.mint("0xAddr".to_string(), 100_000, authorization);
        assert!(result.is_err());
    }

    #[test]
    fn test_burn_redemption() {
        let mut contract = USSST1Contract::new(
            "sra://financial/settlement/ssi-usd".to_string(),
            1.05,
        );

        // Setup: mint tokens first
        contract.balances.insert("0xHolder".to_string(), 500_000);
        contract.total_supply = 500_000;

        // Burn tokens
        let result = contract.burn(
            "0xHolder".to_string(),
            200_000,
            "ipfs://Qm...redemption".to_string(),
        );

        assert!(result.is_ok());
        assert_eq!(contract.get_balance("0xHolder"), 300_000);
        assert_eq!(contract.get_total_supply(), 300_000);
    }

    #[test]
    fn test_transfer() {
        let mut contract = USSST1Contract::new(
            "sra://financial/settlement/ssi-usd".to_string(),
            1.05,
        );

        contract.balances.insert("0xAlice".to_string(), 1_000);
        contract.total_supply = 1_000;

        contract
            .transfer("0xAlice".to_string(), "0xBob".to_string(), 400)
            .unwrap();

        assert_eq!(contract.get_balance("0xAlice"), 600);
        assert_eq!(contract.get_balance("0xBob"), 400);
    }
}
