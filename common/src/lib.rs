use rand::{distributions::Alphanumeric, Rng};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type BlockId = u64;
pub type ChainId = u64;
pub type AgentId = String;
pub type VaultAddress = String;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct Transaction {
    pub tx_hash: String,
    pub from: AgentId,
    pub to: AgentId,
    pub amount: u64,
    pub fee: u64,
    pub metadata: BTreeMap<String, String>,
}

impl Transaction {
    pub fn new(from: impl Into<AgentId>, to: impl Into<AgentId>, amount: u64) -> Self {
        let tx_hash = Self::random_hash();
        Self {
            tx_hash,
            from: from.into(),
            to: to.into(),
            amount,
            fee: 0,
            metadata: BTreeMap::new(),
        }
    }

    pub fn with_fee(mut self, fee: u64) -> Self {
        self.fee = fee;
        self
    }

    fn random_hash() -> String {
        rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(32)
            .map(char::from)
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub tx_hash: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Block {
    pub id: BlockId,
    pub parent_id: BlockId,
    pub chain_id: ChainId,
    pub transactions: Vec<Transaction>,
    pub events: Vec<Event>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
}

impl Default for RiskLevel {
    fn default() -> Self {
        Self::Low
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PolicyDecision {
    pub tx_hash: String,
    pub risk: RiskLevel,
    pub fee_multiplier: f32,
    pub notes: String,
}

impl Default for PolicyDecision {
    fn default() -> Self {
        Self {
            tx_hash: String::new(),
            risk: RiskLevel::Low,
            fee_multiplier: 1.0,
            notes: String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transaction_hashes_are_unique() {
        let tx_a = Transaction::new("agent_a", "agent_b", 10);
        let tx_b = Transaction::new("agent_a", "agent_b", 10);
        assert_ne!(tx_a.tx_hash, tx_b.tx_hash);
    }
}
