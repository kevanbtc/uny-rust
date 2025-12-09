use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Proposal {
    pub title: String,
    pub description: String,
    pub approvals: u32,
}

impl Proposal {
    pub fn approve(&mut self) {
        self.approvals += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approvals_increment() {
        let mut proposal = Proposal::default();
        proposal.approve();
        assert_eq!(proposal.approvals, 1);
    }
}
