use anyhow::Result;
use common::{Block, BlockId};
use tracing::info;

pub trait ConsensusEngine: Send + Sync {
    fn validate_block(&self, block: &Block) -> Result<()>;
}

#[derive(Default)]
pub struct SingleNodeConsensus;

impl ConsensusEngine for SingleNodeConsensus {
    fn validate_block(&self, block: &Block) -> Result<()> {
        info!(block_id = block.id, "validating block");
        Ok(())
    }
}

pub fn next_block_id(parent: BlockId) -> BlockId {
    parent + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{Block, Transaction};

    #[test]
    fn next_id_increments() {
        assert_eq!(next_block_id(0), 1);
    }

    #[test]
    fn validation_succeeds() {
        let engine = SingleNodeConsensus::default();
        let block = Block {
            id: 1,
            parent_id: 0,
            chain_id: 8810,
            transactions: vec![Transaction::new("a", "b", 1)],
            events: vec![],
        };
        engine.validate_block(&block).unwrap();
    }
}
