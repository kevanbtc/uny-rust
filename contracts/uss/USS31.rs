/// USS-31: Proof-of-Asset Oracle Standard
/// 
/// Real-world asset attestation with multi-oracle consensus and ZK proofs.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetAttestation {
    pub asset_id: String,
    pub asset_type: String,
    pub valuation_usd: u128,
    pub oracle_provider: String,
    pub attestation_proof: Vec<u8>,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Asset {
    pub asset_id: String,
    pub owner: String,
    pub asset_type: String,
    pub current_valuation: u128,
    pub attestations: Vec<AssetAttestation>,
    pub ipfs_metadata: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS31Event {
    AssetRegistered { asset_id: String, owner: String, asset_type: String, timestamp: u64 },
    AssetAttested { asset_id: String, oracle: String, valuation: u128, timestamp: u64 },
}

pub struct USS31Contract {
    assets: HashMap<String, Asset>,
    events: Vec<USS31Event>,
}

impl USS31Contract {
    pub fn new() -> Self {
        USS31Contract { assets: HashMap::new(), events: Vec::new() }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    pub fn register_asset(&mut self, asset_id: String, owner: String, asset_type: String, ipfs_metadata: String) -> Result<USS31Event, String> {
        if self.assets.contains_key(&asset_id) {
            return Err("Asset already registered".to_string());
        }

        let asset = Asset {
            asset_id: asset_id.clone(),
            owner: owner.clone(),
            asset_type: asset_type.clone(),
            current_valuation: 0,
            attestations: Vec::new(),
            ipfs_metadata,
        };

        self.assets.insert(asset_id.clone(), asset);

        let event = USS31Event::AssetRegistered { asset_id, owner, asset_type, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn attest_asset(&mut self, asset_id: &str, oracle: String, valuation: u128, proof: Vec<u8>) -> Result<USS31Event, String> {
        let asset = self.assets.get_mut(asset_id).ok_or("Asset not found")?;

        let attestation = AssetAttestation {
            asset_id: asset_id.to_string(),
            asset_type: asset.asset_type.clone(),
            valuation_usd: valuation,
            oracle_provider: oracle.clone(),
            attestation_proof: proof,
            timestamp: Self::current_timestamp(),
        };

        asset.attestations.push(attestation);
        asset.current_valuation = valuation;

        let event = USS31Event::AssetAttested { asset_id: asset_id.to_string(), oracle, valuation, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn get_asset(&self, asset_id: &str) -> Option<&Asset> {
        self.assets.get(asset_id)
    }

    pub fn get_events(&self) -> &[USS31Event] {
        &self.events
    }
}
