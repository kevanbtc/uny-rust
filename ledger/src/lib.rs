use std::collections::VecDeque;

use anyhow::Result;
use common::{Block, BlockId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Ledger {
    blocks: VecDeque<Block>,
}

impl Ledger {
    pub fn new() -> Self {
        Self {
            blocks: VecDeque::new(),
        }
    }

    pub fn push_block(&mut self, block: Block) -> Result<()> {
        if let Some(tail) = self.blocks.back() {
            if tail.id != block.parent_id {
                anyhow::bail!(
                    "parent mismatch: tail={} parent={}",
                    tail.id,
                    block.parent_id
                );
            }
        }
        self.blocks.push_back(block);
        Ok(())
    }

    pub fn latest_block(&self) -> Option<&Block> {
        self.blocks.back()
    }

    pub fn height(&self) -> usize {
        self.blocks.len()
    }

    pub fn block_ids(&self) -> Vec<BlockId> {
        self.blocks.iter().map(|b| b.id).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{Block, Transaction};

    fn make_block(id: BlockId, parent_id: BlockId) -> Block {
        Block {
            id,
            parent_id,
            chain_id: 8810,
            transactions: vec![Transaction::new("a", "b", 1)],
            events: vec![],
        }
    }

    #[test]
    fn append_chain() {
        let mut ledger = Ledger::new();
        ledger
            .push_block(make_block(0, 0))
            .expect("should insert genesis");
        ledger
            .push_block(make_block(1, 0))
            .expect("should append child");
        assert_eq!(ledger.height(), 2);
    }

    #[test]
    fn rejects_bad_parent() {
        let mut ledger = Ledger::new();
        ledger
            .push_block(make_block(0, 0))
            .expect("should insert genesis");
        let err = ledger.push_block(make_block(2, 999)).unwrap_err();
        assert!(err.to_string().contains("parent mismatch"));
    }
}
