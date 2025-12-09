use ledger::Ledger;
use serde::Serialize;

#[derive(Serialize)]
pub struct StatusResponse {
    pub height: usize,
    pub latest_block: Option<u64>,
}

pub fn status(ledger: &Ledger) -> StatusResponse {
    StatusResponse {
        height: ledger.height(),
        latest_block: ledger.latest_block().map(|b| b.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{Block, Transaction};

    #[test]
    fn status_reports_height() {
        let mut ledger = Ledger::new();
        ledger
            .push_block(Block {
                id: 0,
                parent_id: 0,
                chain_id: 8810,
                transactions: vec![Transaction::new("a", "b", 1)],
                events: vec![],
            })
            .unwrap();
        let res = status(&ledger);
        assert_eq!(res.height, 1);
    }
}
