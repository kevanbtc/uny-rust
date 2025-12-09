use common::{AgentId, Transaction, VaultAddress};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentProfile {
    pub agent_id: AgentId,
    pub dna_hash: String,
    pub permissions: Vec<String>,
    pub risk_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultState {
    pub address: VaultAddress,
    pub agent_id: AgentId,
    pub balance: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ChainState {
    pub agents: BTreeMap<AgentId, AgentProfile>,
    pub vaults: BTreeMap<VaultAddress, VaultState>,
    pub protocol_revenue: u64,
    pub total_fees_collected: u64,
}

impl ChainState {
    pub fn register_agent(&mut self, profile: AgentProfile) {
        self.agents.insert(profile.agent_id.clone(), profile);
    }

    pub fn upsert_vault(&mut self, vault: VaultState) {
        self.vaults.insert(vault.address.clone(), vault);
    }

    pub fn apply_transaction(&mut self, tx: &Transaction) {
        let from = self.derive_vault(&tx.from);
        let to = self.derive_vault(&tx.to);
        
        // Deduct amount + fee from sender
        if let Some(v) = self.vaults.get_mut(&from) {
            v.balance = v.balance.saturating_sub(tx.amount + tx.fee);
        }
        
        // Credit receiver with amount only
        if let Some(v) = self.vaults.get_mut(&to) {
            v.balance = v.balance.saturating_add(tx.amount);
        }
        
        // Collect fee as protocol revenue
        self.protocol_revenue = self.protocol_revenue.saturating_add(tx.fee);
        self.total_fees_collected = self.total_fees_collected.saturating_add(tx.fee);
    }

    fn derive_vault(&self, agent_id: &AgentId) -> VaultAddress {
        format!("vault::{agent_id}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_balances_update() {
        let mut state = ChainState::default();
        state.upsert_vault(VaultState {
            address: "vault::alice".into(),
            agent_id: "alice".into(),
            balance: 100,
        });
        state.upsert_vault(VaultState {
            address: "vault::bob".into(),
            agent_id: "bob".into(),
            balance: 0,
        });
        let tx = Transaction::new("alice", "bob", 40);
        state.apply_transaction(&tx);
        assert_eq!(state.vaults["vault::alice"].balance, 60);
        assert_eq!(state.vaults["vault::bob"].balance, 40);
    }
}
