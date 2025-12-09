use common::VaultAddress;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VaultMetadata {
    pub address: VaultAddress,
    pub proof_cid: String,
    pub metadata_json: String,
}

impl VaultMetadata {
    pub fn has_proof(&self) -> bool {
        !self.proof_cid.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_detection() {
        let vm = VaultMetadata {
            address: "vault::alice".into(),
            proof_cid: "ipfs://cid".into(),
            metadata_json: "{}".into(),
        };
        assert!(vm.has_proof());
    }
}
