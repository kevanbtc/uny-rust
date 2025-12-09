/// USS-32: AI Policy Standard
/// 
/// AI governance with parameter proposals, voting, and learning config management.

use std::collections::HashMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyProposal {
    pub proposal_id: String,
    pub parameter: String,
    pub current_value: String,
    pub proposed_value: String,
    pub proposer: String,
    pub votes_for: u128,
    pub votes_against: u128,
    pub execution_delay: u64,
    pub created_at: u64,
    pub executed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AIModel {
    pub model_id: String,
    pub version: String,
    pub learning_rate: f64,
    pub epsilon: f64,
    pub discount_factor: f64,
    pub deployed_at: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum USS32Event {
    ProposalCreated { proposal_id: String, parameter: String, timestamp: u64 },
    VoteCast { proposal_id: String, voter: String, weight: u128, support: bool, timestamp: u64 },
    ProposalExecuted { proposal_id: String, timestamp: u64 },
    ModelDeployed { model_id: String, version: String, timestamp: u64 },
}

pub struct USS32Contract {
    proposals: HashMap<String, PolicyProposal>,
    models: HashMap<String, AIModel>,
    events: Vec<USS32Event>,
}

impl USS32Contract {
    pub fn new() -> Self {
        USS32Contract {
            proposals: HashMap::new(),
            models: HashMap::new(),
            events: Vec::new(),
        }
    }

    fn current_timestamp() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    pub fn create_proposal(&mut self, proposal_id: String, parameter: String, current_value: String, proposed_value: String, proposer: String, execution_delay: u64) -> Result<USS32Event, String> {
        if self.proposals.contains_key(&proposal_id) {
            return Err("Proposal already exists".to_string());
        }

        let proposal = PolicyProposal {
            proposal_id: proposal_id.clone(),
            parameter: parameter.clone(),
            current_value,
            proposed_value,
            proposer,
            votes_for: 0,
            votes_against: 0,
            execution_delay,
            created_at: Self::current_timestamp(),
            executed: false,
        };

        self.proposals.insert(proposal_id.clone(), proposal);

        let event = USS32Event::ProposalCreated { proposal_id, parameter, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn vote(&mut self, proposal_id: &str, voter: String, weight: u128, support: bool) -> Result<USS32Event, String> {
        let proposal = self.proposals.get_mut(proposal_id).ok_or("Proposal not found")?;

        if support {
            proposal.votes_for += weight;
        } else {
            proposal.votes_against += weight;
        }

        let event = USS32Event::VoteCast { proposal_id: proposal_id.to_string(), voter, weight, support, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn deploy_model(&mut self, model_id: String, version: String, learning_rate: f64, epsilon: f64, discount_factor: f64) -> Result<USS32Event, String> {
        let model = AIModel {
            model_id: model_id.clone(),
            version: version.clone(),
            learning_rate,
            epsilon,
            discount_factor,
            deployed_at: Self::current_timestamp(),
        };

        self.models.insert(model_id.clone(), model);

        let event = USS32Event::ModelDeployed { model_id, version, timestamp: Self::current_timestamp() };
        self.events.push(event.clone());
        Ok(event)
    }

    pub fn get_model(&self, model_id: &str) -> Option<&AIModel> {
        self.models.get(model_id)
    }

    pub fn get_events(&self) -> &[USS32Event] {
        &self.events
    }
}
