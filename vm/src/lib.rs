use anyhow::Result;
use common::{Event, Transaction};
use state::ChainState;

pub struct ExecutionResult {
    pub events: Vec<Event>,
}

pub struct VirtualMachine;

impl VirtualMachine {
    pub fn new() -> Self {
        Self
    }

    pub fn execute_block(
        &self,
        state: &mut ChainState,
        txs: &[Transaction],
    ) -> Result<ExecutionResult> {
        let mut events = Vec::with_capacity(txs.len());
        for tx in txs {
            state.apply_transaction(tx);
            events.push(Event {
                tx_hash: tx.tx_hash.clone(),
                description: format!("transfer {} -> {}", tx.from, tx.to),
            });
        }
        Ok(ExecutionResult { events })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use state::VaultState;

    #[test]
    fn vm_executes_transfers() {
        let mut state = ChainState::default();
        state.upsert_vault(VaultState {
            address: "vault::alice".into(),
            agent_id: "alice".into(),
            balance: 50,
        });
        state.upsert_vault(VaultState {
            address: "vault::bob".into(),
            agent_id: "bob".into(),
            balance: 0,
        });
        let vm = VirtualMachine::new();
        let tx = Transaction::new("alice", "bob", 25);
        let res = vm.execute_block(&mut state, &[tx]).expect("exec");
        assert_eq!(res.events.len(), 1);
        assert_eq!(state.vaults["vault::alice"].balance, 25);
    }
}
