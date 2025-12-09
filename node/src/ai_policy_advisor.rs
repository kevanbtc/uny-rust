use anyhow::Result;
use common::PolicyDecision;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::fs::{OpenOptions, create_dir_all};
use std::io::Write;
use std::time::Instant;
use tracing::{info, warn};

/// AI-recommended fee policy from optimizer (RL engine response)
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FeeRecommendation {
    pub recommended_fee_multiplier: f64,
    pub reject_high_risk: bool,
    pub enable_priority_reorder: bool,
    pub confidence: f64,
    pub reasoning: String,
    pub state_value: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RiskPremiums {
    pub low: f64,
    pub medium: f64,
    pub high: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct StateSnapshot {
    pub mempool_pressure: String,
    pub revenue_trend: String,
    pub ai_latency: String,
    pub risk_distribution: String,
    pub time_bucket: u8,
}

/// Comparison between current policy and AI recommendation
#[derive(Debug, Clone)]
pub struct PolicyComparison {
    pub block_height: u64,
    pub timestamp: Instant,
    pub current_multiplier: f32,
    pub ai_recommended_multiplier: f64,
    pub delta_multiplier: f64,
    pub confidence_score: f64,
    pub reasoning: String,
    pub state: StateSnapshot,
}

/// Advisory service that polls AI optimizer for recommendations
pub struct PolicyAdvisor {
    optimizer_url: String,
    http_client: Client,
    poll_interval_blocks: u64,
    last_poll_block: u64,
    last_recommendation: Option<FeeRecommendation>,
}

impl PolicyAdvisor {
    /// Create new policy advisor
    pub fn new(optimizer_url: String, poll_interval_blocks: u64) -> Self {
        // Ensure logs directory exists
        let _ = create_dir_all("logs");
        
        Self {
            optimizer_url,
            http_client: Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("Failed to create HTTP client"),
            poll_interval_blocks,
            last_poll_block: 0,
            last_recommendation: None,
        }
    }

    /// Check if we should poll for recommendations this block
    pub fn should_poll(&self, current_block: u64) -> bool {
        current_block - self.last_poll_block >= self.poll_interval_blocks
    }

    /// Poll optimizer for fee recommendation (async)
    pub async fn poll_recommendation(
        &mut self,
        current_block: u64,
        current_multiplier: f32,
    ) -> Result<PolicyComparison> {
        let poll_start = Instant::now();
        
        let url = format!("{}/rl/recommend", self.optimizer_url);
        
        // Send minimal request body (AI service will use defaults for missing fields)
        let request_body = serde_json::json!({
            "mempool_size": 0,
            "mempool_total_value": 0,
            "network_load": 0.5,
            "recent_blocks": [],
            "pending_transactions": []
        });
        
        match self.http_client.post(&url).json(&request_body).send().await {
            Ok(response) => {
                if response.status().is_success() {
                    match response.json::<FeeRecommendation>().await {
                        Ok(recommendation) => {
                            let delta = recommendation.recommended_fee_multiplier - current_multiplier as f64;
                            
                            info!(
                                block = current_block,
                                current = current_multiplier,
                                recommended = recommendation.recommended_fee_multiplier,
                                delta = delta,
                                confidence = recommendation.confidence,
                                reasoning = %recommendation.reasoning,
                                latency_ms = poll_start.elapsed().as_millis(),
                                "AI policy recommendation received"
                            );

                            // Log to disk for persistence
                            Self::log_advisory(
                                current_block,
                                current_multiplier,
                                recommendation.recommended_fee_multiplier,
                                delta,
                                recommendation.confidence,
                                &recommendation.reasoning,
                            );

                            let comparison = PolicyComparison {
                                block_height: current_block,
                                timestamp: Instant::now(),
                                current_multiplier,
                                ai_recommended_multiplier: recommendation.recommended_fee_multiplier,
                                delta_multiplier: delta,
                                confidence_score: recommendation.confidence,
                                reasoning: recommendation.reasoning.clone(),
                                state: StateSnapshot {
                                    mempool_pressure: "normal".to_string(),
                                    revenue_trend: "stable".to_string(),
                                    ai_latency: "low".to_string(),
                                    risk_distribution: "medium".to_string(),
                                    time_bucket: 12,
                                },
                            };

                            self.last_recommendation = Some(recommendation);
                            self.last_poll_block = current_block;

                            Ok(comparison)
                        }
                        Err(e) => {
                            warn!(
                                block = current_block,
                                error = %e,
                                "Failed to parse AI recommendation response"
                            );
                            anyhow::bail!("Failed to parse recommendation: {}", e)
                        }
                    }
                } else {
                    warn!(
                        block = current_block,
                        status = response.status().as_u16(),
                        "AI optimizer returned error status"
                    );
                    anyhow::bail!("Optimizer returned status: {}", response.status())
                }
            }
            Err(e) => {
                warn!(
                    block = current_block,
                    error = %e,
                    "Failed to connect to AI optimizer"
                );
                anyhow::bail!("Failed to connect to optimizer: {}", e)
            }
        }
    }

    /// Get the last recommendation (if any)
    pub fn last_recommendation(&self) -> Option<&FeeRecommendation> {
        self.last_recommendation.as_ref()
    }

    /// Get divergence percentage between current and recommended multiplier
    pub fn divergence_percentage(&self, current_multiplier: f32) -> Option<f64> {
        self.last_recommendation.as_ref().map(|rec| {
            let delta = (rec.recommended_fee_multiplier - current_multiplier as f64).abs();
            (delta / current_multiplier as f64) * 100.0
        })
    }

    /// Log AI advisory to disk (persistent logging)
    fn log_advisory(
        block: u64,
        current: f32,
        recommended: f64,
        delta: f64,
        confidence: f64,
        action: &str,
    ) {
        let log_path = "logs/node.log";

        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log_path)
        {
            let timestamp = chrono::Utc::now().to_rfc3339();
            let entry = format!(
                "[{}] 📊 AI POLICY ADVISORY | block={} | current={:.3} | recommended={:.3} | delta={:.3} | confidence={:.3} | action={}\n",
                timestamp, block, current, recommended, delta, confidence, action
            );
            let _ = file.write_all(entry.as_bytes());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_poll() {
        let advisor = PolicyAdvisor::new("http://localhost:8788".to_string(), 10);
        assert!(advisor.should_poll(10)); // First poll
        
        let mut advisor = PolicyAdvisor::new("http://localhost:8788".to_string(), 10);
        advisor.last_poll_block = 5;
        assert!(!advisor.should_poll(10)); // Too soon
        assert!(advisor.should_poll(15)); // Ready
    }

    #[test]
    fn test_divergence_calculation() {
        let mut advisor = PolicyAdvisor::new("http://localhost:8788".to_string(), 10);
        
        // No recommendation yet
        assert!(advisor.divergence_percentage(1.0).is_none());
        
        // Simulate recommendation
        advisor.last_recommendation = Some(FeeRecommendation {
            recommended_fee_multiplier: 1.5,
            reject_high_risk: false,
            enable_priority_reorder: true,
            confidence: 0.85,
            reasoning: "Test".to_string(),
            state_value: 0.0,
        });
        
        // Current = 1.0, Recommended = 1.5, Delta = +50%
        let divergence = advisor.divergence_percentage(1.0).unwrap();
        assert!((divergence - 50.0).abs() < 0.01);
    }
}
