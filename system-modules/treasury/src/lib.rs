use common::AgentId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TreasuryPolicy {
    pub spending_limit: u64,
    pub guardian: AgentId,
}

impl TreasuryPolicy {
    pub fn can_spend(&self, amount: u64) -> bool {
        amount <= self.spending_limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spending_guardrail() {
        let policy = TreasuryPolicy {
            spending_limit: 100,
            guardian: "guardian".into(),
        };
        assert!(policy.can_spend(99));
        assert!(!policy.can_spend(101));
    }
}
