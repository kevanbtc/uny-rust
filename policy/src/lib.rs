use anyhow::Result;
use async_trait::async_trait;
use common::{PolicyDecision, RiskLevel, Transaction};
use identity::IdentityRecord;
use std::collections::HashMap;
use tracing::info;
#[cfg(feature = "ai-policy")]
use tracing::warn;

#[async_trait]
pub trait PolicyEngine: Send + Sync {
    async fn evaluate(&self, tx: &Transaction) -> Result<PolicyDecision>;
}

pub struct LocalRulesEngine {
    pub identities: HashMap<String, IdentityRecord>,
}

impl LocalRulesEngine {
    pub fn new(records: Vec<IdentityRecord>) -> Self {
        Self {
            identities: records
                .into_iter()
                .map(|rec| (rec.agent_id.clone(), rec))
                .collect(),
        }
    }

    fn risk_for(&self, agent: &str) -> RiskLevel {
        self.identities
            .get(agent)
            .map(|rec| {
                if rec.high_risk() {
                    RiskLevel::High
                } else {
                    RiskLevel::Low
                }
            })
            .unwrap_or(RiskLevel::Medium)
    }
}

#[async_trait]
impl PolicyEngine for LocalRulesEngine {
    async fn evaluate(&self, tx: &Transaction) -> Result<PolicyDecision> {
        let risk_from = self.risk_for(&tx.from);
        let risk_to = self.risk_for(&tx.to);
        let worst = match (risk_from, risk_to) {
            (RiskLevel::High, _) | (_, RiskLevel::High) => RiskLevel::High,
            (RiskLevel::Medium, _) | (_, RiskLevel::Medium) => RiskLevel::Medium,
            _ => RiskLevel::Low,
        };
        let fee_multiplier = match worst {
            RiskLevel::High => 1.5,
            RiskLevel::Medium => 1.1,
            RiskLevel::Low => 1.0,
        };
        let decision = PolicyDecision {
            tx_hash: tx.tx_hash.clone(),
            risk: worst,
            fee_multiplier,
            notes: "local rules".into(),
        };
        info!(tx_hash = %tx.tx_hash, ?decision, "policy decision");
        Ok(decision)
    }
}

#[cfg(feature = "ai-policy")]
pub struct HttpPolicyClient {
    client: reqwest::Client,
    endpoint: String,
}

#[cfg(feature = "ai-policy")]
impl HttpPolicyClient {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            client: reqwest::Client::new(),
            endpoint: endpoint.into(),
        }
    }
}

#[cfg(feature = "ai-policy")]
#[async_trait]
impl PolicyEngine for HttpPolicyClient {
    async fn evaluate(&self, tx: &Transaction) -> Result<PolicyDecision> {
        let response = match self
            .client
            .post(&self.endpoint)
            .json(tx)
            .send()
            .await
        {
            Ok(resp) => resp,
            Err(err) => {
                warn!(%err, "remote policy request failed");
                return Ok(fallback_decision(tx, "remote policy unreachable"));
            }
        };

        if response.status().is_success() {
            match response.json::<PolicyDecision>().await {
                Ok(decision) => Ok(decision),
                Err(err) => {
                    warn!(%err, "remote policy decode failure");
                    Ok(fallback_decision(tx, "remote policy decode failure"))
                }
            }
        } else {
            let status = response.status();
            warn!(?status, "remote policy returned non-success status");
            Ok(fallback_decision(
                tx,
                &format!("remote policy fallback ({status})"),
            ))
        }
    }
}

#[cfg(feature = "ai-policy")]
fn fallback_decision(tx: &Transaction, note: &str) -> PolicyDecision {
    PolicyDecision {
        tx_hash: tx.tx_hash.clone(),
        risk: RiskLevel::Medium,
        fee_multiplier: 1.0,
        notes: note.into(),
    }
}

#[cfg(feature = "ai-policy")]
pub struct AiPolicyAdapter;

#[cfg(feature = "ai-policy")]
#[async_trait]
impl PolicyEngine for AiPolicyAdapter {
    async fn evaluate(&self, tx: &Transaction) -> Result<PolicyDecision> {
        let mut decision = PolicyDecision::default();
        decision.tx_hash = tx.tx_hash.clone();
        decision.notes = "ai backend (mocked)".into();
        Ok(decision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn high_risk_agents_raise_multiplier() {
        let engine = LocalRulesEngine::new(vec![IdentityRecord {
            agent_id: "alice".into(),
            dna_hash: String::new(),
            lineage_hash: String::new(),
            risk_level: 9,
        }]);
        let tx = Transaction::new("alice", "bob", 10);
        let decision = engine.evaluate(&tx).await.unwrap();
        assert_eq!(decision.risk, RiskLevel::High);
        assert!(decision.fee_multiplier > 1.0);
    }
}
