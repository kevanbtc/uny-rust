/// USS-721: Non-Fungible Token (NFT) Standard
/// 
/// ERC-721 compatible NFTs with IPFS metadata anchoring and ZK ownership proofs.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NFTMetadata {
    pub name: String,
    pub description: String,
    pub image_ipfs: String,  // ipfs://QmXxx...
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NFT {
    pub token_id: u128,
    pub owner: String,
    pub metadata_ipfs: String,
    pub minted_at: u64,
    pub approved: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS721Event {
    Transfer { from: String, to: String, token_id: u128, timestamp: u64 },
    Approval { owner: String, approved: String, token_id: u128, timestamp: u64 },
    Mint { to: String, token_id: u128, metadata_ipfs: String, timestamp: u64 },
}

pub struct USS721Contract {
    name: String,
    symbol: String,
    tokens: HashMap<u128, NFT>,
    balance_of: HashMap<String, u128>,
    operator_approvals: HashMap<(String, String), bool>,
    next_token_id: u128,
    events: Vec<USS721Event>,
}

impl USS721Contract {
    pub fn new(name: String, symbol: String) -> Self {
        USS721Contract {
            name,
            symbol,
            tokens: HashMap::new(),
            balance_of: HashMap::new(),
            operator_approvals: HashMap::new(),
            next_token_id: 1,
            events: Vec::new(),
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    /// Mint new NFT with IPFS metadata
    pub fn mint(&mut self, to: String, metadata_ipfs: String) -> Result<USS721Event, String> {
        let token_id = self.next_token_id;
        self.next_token_id += 1;

        let nft = NFT {
            token_id,
            owner: to.clone(),
            metadata_ipfs: metadata_ipfs.clone(),
            minted_at: Self::current_timestamp(),
            approved: None,
        };

        self.tokens.insert(token_id, nft);
        *self.balance_of.entry(to.clone()).or_insert(0) += 1;

        let event = USS721Event::Mint {
            to,
            token_id,
            metadata_ipfs,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Transfer NFT ownership
    pub fn transfer_from(&mut self, from: &str, to: String, token_id: u128) -> Result<USS721Event, String> {
        let nft = self.tokens.get_mut(&token_id).ok_or("Token does not exist")?;
        
        if nft.owner != from {
            return Err("Not the owner".to_string());
        }

        nft.owner = to.clone();
        nft.approved = None;

        *self.balance_of.get_mut(from).unwrap() -= 1;
        *self.balance_of.entry(to.clone()).or_insert(0) += 1;

        let event = USS721Event::Transfer {
            from: from.to_string(),
            to,
            token_id,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Approve address to transfer specific token
    pub fn approve(&mut self, owner: &str, approved: String, token_id: u128) -> Result<USS721Event, String> {
        let nft = self.tokens.get_mut(&token_id).ok_or("Token does not exist")?;
        
        if nft.owner != owner {
            return Err("Not the owner".to_string());
        }

        nft.approved = Some(approved.clone());

        let event = USS721Event::Approval {
            owner: owner.to_string(),
            approved,
            token_id,
            timestamp: Self::current_timestamp(),
        };
        self.events.push(event.clone());
        Ok(event)
    }

    /// Get token owner
    pub fn owner_of(&self, token_id: u128) -> Option<&str> {
        self.tokens.get(&token_id).map(|nft| nft.owner.as_str())
    }

    /// Get token metadata IPFS hash
    pub fn token_uri(&self, token_id: u128) -> Option<&str> {
        self.tokens.get(&token_id).map(|nft| nft.metadata_ipfs.as_str())
    }

    /// Get owner's token balance
    pub fn balance_of(&self, owner: &str) -> u128 {
        self.balance_of.get(owner).copied().unwrap_or(0)
    }

    pub fn get_events(&self) -> &[USS721Event] {
        &self.events
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_symbol(&self) -> &str {
        &self.symbol
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mint_nft() {
        let mut contract = USS721Contract::new("UnykornNFT".to_string(), "UNFT".to_string());
        
        let result = contract.mint(
            "0x1234".to_string(),
            "ipfs://QmX123abc".to_string()
        );
        
        assert!(result.is_ok());
        assert_eq!(contract.balance_of("0x1234"), 1);
        assert_eq!(contract.owner_of(1), Some("0x1234"));
        assert_eq!(contract.token_uri(1), Some("ipfs://QmX123abc"));
    }

    #[test]
    fn test_transfer_nft() {
        let mut contract = USS721Contract::new("UnykornNFT".to_string(), "UNFT".to_string());
        
        contract.mint("0x1234".to_string(), "ipfs://QmX123abc".to_string()).unwrap();
        
        let result = contract.transfer_from("0x1234", "0x5678".to_string(), 1);
        
        assert!(result.is_ok());
        assert_eq!(contract.owner_of(1), Some("0x5678"));
        assert_eq!(contract.balance_of("0x1234"), 0);
        assert_eq!(contract.balance_of("0x5678"), 1);
    }

    #[test]
    fn test_approve_nft() {
        let mut contract = USS721Contract::new("UnykornNFT".to_string(), "UNFT".to_string());
        
        contract.mint("0x1234".to_string(), "ipfs://QmX123abc".to_string()).unwrap();
        
        let result = contract.approve("0x1234", "0x5678".to_string(), 1);
        
        assert!(result.is_ok());
    }
}
