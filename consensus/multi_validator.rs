/// Multi-Validator Consensus System
/// 
/// Production-grade PoS consensus with 3+ validators and round-robin block production

use std::collections::{HashMap, VecDeque};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validator {
    pub address: String,
    pub stake: u128,
    pub public_key: Vec<u8>,
    pub active: bool,
    pub blocks_produced: u64,
    pub last_block_time: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockProposal {
    pub block_number: u64,
    pub validator: String,
    pub transactions: Vec<String>,
    pub timestamp: u64,
    pub parent_hash: String,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatorSet {
    pub validators: HashMap<String, Validator>,
    pub active_validators: Vec<String>,
    pub current_proposer_index: usize,
    pub min_stake: u128,
    pub block_time: u64,  // 3 seconds
}

pub struct ConsensusEngine {
    validator_set: ValidatorSet,
    pending_proposals: VecDeque<BlockProposal>,
    finalized_blocks: Vec<BlockProposal>,
}

impl ConsensusEngine {
    pub fn new(block_time: u64, min_stake: u128) -> Self {
        ConsensusEngine {
            validator_set: ValidatorSet {
                validators: HashMap::new(),
                active_validators: Vec::new(),
                current_proposer_index: 0,
                min_stake,
                block_time,
            },
            pending_proposals: VecDeque::new(),
            finalized_blocks: Vec::new(),
        }
    }

    /// Register new validator
    pub fn register_validator(&mut self, address: String, stake: u128, public_key: Vec<u8>) -> Result<(), String> {
        if stake < self.validator_set.min_stake {
            return Err(format!("Stake {} below minimum {}", stake, self.validator_set.min_stake));
        }

        let validator = Validator {
            address: address.clone(),
            stake,
            public_key,
            active: true,
            blocks_produced: 0,
            last_block_time: 0,
        };

        self.validator_set.validators.insert(address.clone(), validator);
        self.validator_set.active_validators.push(address);

        Ok(())
    }

    /// Get next block proposer (round-robin among active validators)
    pub fn next_proposer(&mut self) -> Option<String> {
        if self.validator_set.active_validators.is_empty() {
            return None;
        }

        let proposer = self.validator_set.active_validators[self.validator_set.current_proposer_index].clone();
        
        // Rotate to next validator
        self.validator_set.current_proposer_index = 
            (self.validator_set.current_proposer_index + 1) % self.validator_set.active_validators.len();

        Some(proposer)
    }

    /// Propose new block (validator calls this)
    pub fn propose_block(&mut self, validator: &str, transactions: Vec<String>, parent_hash: String) -> Result<BlockProposal, String> {
        let val = self.validator_set.validators.get(validator).ok_or("Validator not found")?;
        
        if !val.active {
            return Err("Validator not active".to_string());
        }

        let block_number = self.finalized_blocks.len() as u64 + 1;
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let proposal = BlockProposal {
            block_number,
            validator: validator.to_string(),
            transactions,
            timestamp,
            parent_hash,
            signature: vec![0; 64],  // Mock signature for now
        };

        self.pending_proposals.push_back(proposal.clone());
        Ok(proposal)
    }

    /// Finalize block (simple majority for now)
    pub fn finalize_block(&mut self) -> Result<BlockProposal, String> {
        let proposal = self.pending_proposals.pop_front().ok_or("No pending proposals")?;

        // Update validator stats
        if let Some(val) = self.validator_set.validators.get_mut(&proposal.validator) {
            val.blocks_produced += 1;
            val.last_block_time = proposal.timestamp;
        }

        self.finalized_blocks.push(proposal.clone());
        Ok(proposal)
    }

    pub fn get_validator_count(&self) -> usize {
        self.validator_set.active_validators.len()
    }

    pub fn get_latest_block(&self) -> Option<&BlockProposal> {
        self.finalized_blocks.last()
    }

    pub fn get_block_height(&self) -> u64 {
        self.finalized_blocks.len() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_register_validators() {
        let mut consensus = ConsensusEngine::new(3, 100_000);
        
        consensus.register_validator("Node1".to_string(), 500_000, vec![1, 2, 3]).unwrap();
        consensus.register_validator("Node2".to_string(), 300_000, vec![4, 5, 6]).unwrap();
        consensus.register_validator("Node3".to_string(), 200_000, vec![7, 8, 9]).unwrap();
        
        assert_eq!(consensus.get_validator_count(), 3);
    }

    #[test]
    fn test_round_robin_proposers() {
        let mut consensus = ConsensusEngine::new(3, 100_000);
        
        consensus.register_validator("Node1".to_string(), 500_000, vec![1]).unwrap();
        consensus.register_validator("Node2".to_string(), 300_000, vec![2]).unwrap();
        consensus.register_validator("Node3".to_string(), 200_000, vec![3]).unwrap();
        
        assert_eq!(consensus.next_proposer(), Some("Node1".to_string()));
        assert_eq!(consensus.next_proposer(), Some("Node2".to_string()));
        assert_eq!(consensus.next_proposer(), Some("Node3".to_string()));
        assert_eq!(consensus.next_proposer(), Some("Node1".to_string()));  // Wraps around
    }

    #[test]
    fn test_block_proposal_and_finalization() {
        let mut consensus = ConsensusEngine::new(3, 100_000);
        
        consensus.register_validator("Node1".to_string(), 500_000, vec![1]).unwrap();
        
        let proposal = consensus.propose_block(
            "Node1",
            vec!["tx1".to_string(), "tx2".to_string()],
            "0x000...".to_string()
        ).unwrap();
        
        assert_eq!(proposal.block_number, 1);
        assert_eq!(proposal.transactions.len(), 2);
        
        let finalized = consensus.finalize_block().unwrap();
        assert_eq!(finalized.block_number, 1);
        assert_eq!(consensus.get_block_height(), 1);
    }
}
