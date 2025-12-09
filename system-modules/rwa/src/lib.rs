use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RwaAsset {
    pub asset_id: String,
    pub agent_id: String,
    pub backing_vault_address: String,
}

impl RwaAsset {
    pub fn is_linked_to_vault(&self) -> bool {
        !self.backing_vault_address.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_requirement() {
        let asset = RwaAsset {
            asset_id: "rwa-1".into(),
            agent_id: "agent".into(),
            backing_vault_address: "vault::agent".into(),
        };
        assert!(asset.is_linked_to_vault());
    }
}
