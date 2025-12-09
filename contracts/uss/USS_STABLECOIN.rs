/// USS-STABLECOIN: Fiat-backed stablecoin with proof-of-reserve
/// 
/// TGUSD implementation with real-time reserve verification and IPFS attestations.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReserveAttestation {
    pub attestation_id: String,
    pub reserve_amount_usd: u128,
    pub ipfs_proof: String,  // ipfs://QmReserveProof...
    pub auditor: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StablecoinState {
    pub total_supply: u128,
    pub reserve_usd: u128,
    pub balances: HashMap<String, u128>,
    pub allowances: HashMap<(String, String), u128>,
    pub reserve_attestations: Vec<ReserveAttestation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StablecoinEvent {
    Mint { to: String, amount: u128, reserve_proof: String, timestamp: u64 },
    Burn { from: String, amount: u128, timestamp: u64 },
    Transfer { from: String, to: String, amount: u128, timestamp: u64 },
    ReserveAttested { reserve_usd: u128, ipfs_proof: String, auditor: String, timestamp: u64 },
}

pub struct USSStablecoinContract {
    name: String,
    symbol: String,
    decimals: u8,
    state: StablecoinState,
    events: Vec<StablecoinEvent>,
}

impl USSStablecoinContract {
    pub fn new(name: String, symbol: String, decimals: u8) -> Self {
        USSStablecoinContract {
            name,
            symbol,
            decimals,
            state: StablecoinState {
                total_supply: 0,
                reserve_usd: 0,
                balances: HashMap::new(),
                allowances: HashMap::new(),
                reserve_attestations: Vec::new(),
            },
            events: Vec::new(),
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Mint stablecoins with reserve proof
    pub fn mint(&mut self, to: String, amount: u128, reserve_proof_ipfs: String) -> Result<StablecoinEvent, String> {
        if amount == 0 {
            return Err("Amount must be positive".to_string());
        }

        // Check reserve ratio (must be >= 100%)
        let new_supply = self.state.total_supply + amount;
        if self.state.reserve_usd < new_supply {
            return Err("Insufficient reserves".to_string());
        }

        *self.state.balances.entry(to.clone()).or_insert(0) += amount;
        self.state.total_supply += amount;

        let event = StablecoinEvent::Mint {
            to,
            amount,
            reserve_proof: reserve_proof_ipfs,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Burn stablecoins
    pub fn burn(&mut self, from: String, amount: u128) -> Result<StablecoinEvent, String> {
        let balance = self.state.balances.get(&from).copied().unwrap_or(0);
        if balance < amount {
            return Err("Insufficient balance".to_string());
        }

        *self.state.balances.get_mut(&from).unwrap() -= amount;
        self.state.total_supply -= amount;
        self.state.reserve_usd -= amount;

        let event = StablecoinEvent::Burn {
            from,
            amount,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Transfer stablecoins
    pub fn transfer(&mut self, from: String, to: String, amount: u128) -> Result<StablecoinEvent, String> {
        let from_balance = self.state.balances.get(&from).copied().unwrap_or(0);
        if from_balance < amount {
            return Err("Insufficient balance".to_string());
        }

        *self.state.balances.get_mut(&from).unwrap() -= amount;
        *self.state.balances.entry(to.clone()).or_insert(0) += amount;

        let event = StablecoinEvent::Transfer {
            from,
            to,
            amount,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Attest reserves with IPFS proof
    pub fn attest_reserves(&mut self, auditor: String, reserve_amount_usd: u128, ipfs_proof: String) -> Result<StablecoinEvent, String> {
        let attestation = ReserveAttestation {
            attestation_id: format!("ATT-{}", self.state.reserve_attestations.len() + 1),
            reserve_amount_usd,
            ipfs_proof: ipfs_proof.clone(),
            auditor: auditor.clone(),
            timestamp: Self::current_timestamp(),
        };

        self.state.reserve_attestations.push(attestation);
        self.state.reserve_usd = reserve_amount_usd;

        let event = StablecoinEvent::ReserveAttested {
            reserve_usd: reserve_amount_usd,
            ipfs_proof,
            auditor,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Get reserve ratio (reserve / supply)
    pub fn reserve_ratio(&self) -> f64 {
        if self.state.total_supply == 0 {
            return 0.0;
        }
        (self.state.reserve_usd as f64) / (self.state.total_supply as f64)
    }

    pub fn balance_of(&self, address: &str) -> u128 {
        self.state.balances.get(address).copied().unwrap_or(0)
    }

    pub fn total_supply(&self) -> u128 {
        self.state.total_supply
    }

    pub fn get_events(&self) -> &[StablecoinEvent] {
        &self.events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mint_with_reserves() {
        let mut contract = USSStablecoinContract::new("TGUSD".to_string(), "TGUSD".to_string(), 18);
        
        // Attest reserves first
        contract.attest_reserves(
            "Auditor1".to_string(),
            1_000_000,
            "ipfs://QmReserveProof123".to_string()
        ).unwrap();
        
        let result = contract.mint(
            "0x1234".to_string(),
            500_000,
            "ipfs://QmMintProof456".to_string()
        );
        
        assert!(result.is_ok());
        assert_eq!(contract.balance_of("0x1234"), 500_000);
        assert_eq!(contract.total_supply(), 500_000);
        assert!(contract.reserve_ratio() >= 1.0);
    }

    #[test]
    fn test_mint_without_reserves_fails() {
        let mut contract = USSStablecoinContract::new("TGUSD".to_string(), "TGUSD".to_string(), 18);
        
        let result = contract.mint(
            "0x1234".to_string(),
            500_000,
            "ipfs://QmMintProof456".to_string()
        );
        
        assert!(result.is_err());
    }

    #[test]
    fn test_transfer() {
        let mut contract = USSStablecoinContract::new("TGUSD".to_string(), "TGUSD".to_string(), 18);
        
        contract.attest_reserves("Auditor1".to_string(), 1_000_000, "ipfs://QmReserve".to_string()).unwrap();
        contract.mint("0x1234".to_string(), 500_000, "ipfs://QmMint".to_string()).unwrap();
        
        let result = contract.transfer("0x1234".to_string(), "0x5678".to_string(), 100_000);
        
        assert!(result.is_ok());
        assert_eq!(contract.balance_of("0x1234"), 400_000);
        assert_eq!(contract.balance_of("0x5678"), 100_000);
    }
}
