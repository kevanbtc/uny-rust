use anyhow::Result;
use common::{PolicyDecision, Transaction};
use policy::PolicyEngine;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{info, warn};

pub struct AutomationController {
    engine: Arc<dyn PolicyEngine>,
    poll_interval: Duration,
}

impl AutomationController {
    pub fn new(engine: Arc<dyn PolicyEngine>, poll_interval: Duration) -> Self {
        Self {
            engine,
            poll_interval,
        }
    }

    pub async fn run(&self) {
        loop {
            if let Err(err) = self.sample().await {
                warn!(%err, "automation tick failed");
            }
            sleep(self.poll_interval).await;
        }
    }

    async fn sample(&self) -> Result<()> {
        let tx = Transaction::new("oracle", "vault", 0);
        let decision = self.engine.evaluate(&tx).await?;
        self.emit(decision).await;
        Ok(())
    }

    async fn emit(&self, decision: PolicyDecision) {
        info!(?decision, "automation generated policy decision");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use identity::IdentityRecord;
    use policy::LocalRulesEngine;
    use std::sync::Arc;

    #[tokio::test]
    async fn automation_can_sample_policy() {
        let engine = Arc::new(LocalRulesEngine::new(vec![IdentityRecord {
            agent_id: "oracle".into(),
            dna_hash: String::new(),
            lineage_hash: String::new(),
            risk_level: 1,
        }]));
        let controller = AutomationController::new(engine, Duration::from_millis(1));
        controller.sample().await.expect("sample");
    }
}
