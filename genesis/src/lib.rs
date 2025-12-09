use common::{Block, Transaction};
use state::{AgentProfile, ChainState, VaultState};

pub fn build_genesis(chain_id: u64) -> (Block, ChainState) {
    let mut state = ChainState::default();
    state.register_agent(AgentProfile {
        agent_id: "coordinator".into(),
        dna_hash: "genesis-dna".into(),
        permissions: vec!["treasury".into(), "guardian".into()],
        risk_score: 0.01,
    });
    state.upsert_vault(VaultState {
        address: "vault::coordinator".into(),
        agent_id: "coordinator".into(),
        balance: 1_000_000,
    });

    let tx = Transaction::new("coordinator", "coordinator", 0);
    let block = Block {
        id: 0,
        parent_id: 0,
        chain_id,
        transactions: vec![tx],
        events: vec![],
    };

    (block, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genesis_contains_seed_accounts() {
        let (_, state) = build_genesis(8810);
        assert!(state.agents.contains_key("coordinator"));
    }
}
