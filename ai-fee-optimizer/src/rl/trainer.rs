use super::agent::QLearningAgent;
use super::state::{Action, Experience, PolicyConfig, State};
use crate::db::{MetricSnapshot, TimeSeriesDB};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use chrono::Timelike;

/// Reward function calculator
pub struct RewardCalculator {
    /// Weight for revenue reward
    revenue_weight: f64,
    
    /// Penalty weight for rejections
    rejection_penalty_weight: f64,
    
    /// Penalty weight for latency
    latency_penalty_weight: f64,
    
    /// Bonus weight for MEV extraction
    mev_bonus_weight: f64,
}

impl Default for RewardCalculator {
    fn default() -> Self {
        Self {
            revenue_weight: 1.0,
            rejection_penalty_weight: 1.0,
            latency_penalty_weight: 0.5,
            mev_bonus_weight: 0.2,
        }
    }
}

impl RewardCalculator {
    /// Calculate reward from metrics snapshot
    pub fn calculate_reward(&self, snapshot: &MetricSnapshot, prev_snapshot: &MetricSnapshot) -> f64 {
        // Primary reward: revenue increase
        let revenue_delta = snapshot.revenue_rate - prev_snapshot.revenue_rate;
        let revenue_reward = revenue_delta * self.revenue_weight;

        // Penalty for rejections (opportunity cost)
        let rejection_delta = snapshot.rejection_rate - prev_snapshot.rejection_rate;
        let rejection_penalty = -rejection_delta * self.rejection_penalty_weight;

        // Penalty for increased latency
        let latency_delta = snapshot.ai_latency_p99 - prev_snapshot.ai_latency_p99;
        let latency_penalty = -latency_delta * self.latency_penalty_weight;

        // Bonus for MEV extraction (aligned incentives)
        let mev_delta = snapshot.mev_reorder_rate - prev_snapshot.mev_reorder_rate;
        let mev_bonus = mev_delta * self.mev_bonus_weight;

        revenue_reward + rejection_penalty + latency_penalty + mev_bonus
    }

    /// Calculate normalized reward (0-100 scale)
    pub fn calculate_normalized_reward(&self, snapshot: &MetricSnapshot, prev_snapshot: &MetricSnapshot) -> f64 {
        let raw_reward = self.calculate_reward(snapshot, prev_snapshot);
        
        // Normalize to roughly 0-100 scale (adjust scaling as needed)
        let normalized = (raw_reward * 10.0) + 50.0;
        normalized.clamp(0.0, 100.0)
    }
}

/// Training pipeline for the RL agent
pub struct Trainer<'a> {
    agent: &'a mut QLearningAgent,
    reward_calculator: RewardCalculator,
    db: TimeSeriesDB,
}

impl<'a> Trainer<'a> {
    pub fn new(
        agent: &'a mut QLearningAgent,
        revenue_weight: f64,
        rejection_penalty: f64,
        latency_penalty: f64,
        mev_bonus: f64,
        db: TimeSeriesDB,
    ) -> Self {
        Self {
            agent,
            reward_calculator: RewardCalculator {
                revenue_weight,
                rejection_penalty_weight: rejection_penalty,
                latency_penalty_weight: latency_penalty,
                mev_bonus_weight: mev_bonus,
            },
            db,
        }
    }

    /// Generate experiences from historical data
    pub async fn generate_experiences(&self, hours_back: i64) -> Result<Vec<Experience>> {
        let now = chrono::Utc::now().timestamp();
        let start = now - (hours_back * 3600);
        
        // Use async database
        let snapshots = self.db.get_range(start, now).await?;
        
        if snapshots.len() < 2 {
            anyhow::bail!("Need at least 2 snapshots for experience generation");
        }

        let mut experiences = Vec::new();
        let mut policy = PolicyConfig::default();

        for i in 0..snapshots.len() - 1 {
            let current = &snapshots[i];
            let next = &snapshots[i + 1];

            // Extract state
            let datetime = chrono::DateTime::from_timestamp(current.timestamp, 0)
                .unwrap_or_else(|| chrono::Utc::now());
            let hour = datetime.hour() as u8;

            let state = State::from_metrics(
                current.mempool_size,
                current.revenue_rate,
                if i > 0 { snapshots[i - 1].revenue_rate } else { current.revenue_rate },
                current.ai_latency_p99,
                100.0, // We don't have risk counts in snapshots yet
                50.0,
                20.0,
                hour,
            );

            // Simulate action (for now, use fee multiplier changes)
            let action = self.infer_action(current, next);

            // Apply action to policy
            policy = policy.apply_action(action.clone());

            // Calculate reward
            let reward = self.reward_calculator.calculate_reward(next, current);

            // Extract next state
            let next_datetime = chrono::DateTime::from_timestamp(next.timestamp, 0)
                .unwrap_or_else(|| chrono::Utc::now());
            let next_hour = next_datetime.hour() as u8;

            let next_state = State::from_metrics(
                next.mempool_size,
                next.revenue_rate,
                current.revenue_rate,
                next.ai_latency_p99,
                100.0,
                50.0,
                20.0,
                next_hour,
            );

            experiences.push(Experience {
                state,
                action,
                reward,
                next_state,
                done: false,
            });
        }

        Ok(experiences)
    }

    /// Infer what action was taken between two snapshots
    fn infer_action(&self, current: &MetricSnapshot, next: &MetricSnapshot) -> Action {
        let fee_delta = next.avg_fee_multiplier - current.avg_fee_multiplier;

        if fee_delta > 0.15 {
            Action::IncreaseFees(0.2)
        } else if fee_delta > 0.05 {
            Action::IncreaseFees(0.1)
        } else if fee_delta < -0.15 {
            Action::DecreaseFees(0.2)
        } else if fee_delta < -0.05 {
            Action::DecreaseFees(0.1)
        } else {
            Action::NoChange
        }
    }

    /// Train agent on historical data
    pub async fn train_on_history(&mut self, hours_back: i64, epochs: usize, batch_size: usize) -> Result<TrainingReport> {
        let mut report = TrainingReport::default();

        tracing::info!("Generating experiences from last {} hours", hours_back);
        let experiences = self.generate_experiences(hours_back).await?;
        report.experiences_generated = experiences.len();

        tracing::info!("Generated {} experiences", experiences.len());

        // Store all experiences in replay buffer
        for exp in &experiences {
            self.agent.store_experience(exp.clone());
        }

        // Training loop
        for epoch in 0..epochs {
            let mut epoch_loss = 0.0;
            let batches = (experiences.len() / batch_size).max(1);

            for _ in 0..batches {
                let trained = self.agent.train_batch();
                epoch_loss += trained as f64;
            }

            // Decay epsilon
            self.agent.decay_epsilon(0.995, 0.01);

            if epoch % 10 == 0 {
                let stats = self.agent.stats();
                tracing::info!(
                    "Epoch {}/{}: trained {} steps, epsilon={:.3}, q_table_size={}",
                    epoch + 1,
                    epochs,
                    stats.training_steps,
                    stats.epsilon,
                    stats.q_table_size
                );
            }

            report.epochs_completed = epoch + 1;
        }

        let final_stats = self.agent.stats();
        report.q_table_size = final_stats.q_table_size;
        report.final_epsilon = final_stats.epsilon;
        report.total_training_steps = final_stats.training_steps;

        Ok(report)
    }

    /// Evaluate agent performance on historical data
    pub async fn evaluate(&self, hours_back: i64) -> Result<EvaluationReport> {
        let experiences = self.generate_experiences(hours_back).await?;
        
        let mut total_reward = 0.0;
        let mut correct_actions = 0;
        let mut total_actions = 0;

        for exp in &experiences {
            // Get agent's action
            let agent_action = self.agent.best_action(&exp.state);
            
            // Check if it matches the historical action
            if std::mem::discriminant(&agent_action) == std::mem::discriminant(&exp.action) {
                correct_actions += 1;
            }
            
            total_reward += exp.reward;
            total_actions += 1;
        }

        Ok(EvaluationReport {
            total_experiences: experiences.len(),
            total_reward,
            average_reward: total_reward / experiences.len() as f64,
            action_accuracy: correct_actions as f64 / total_actions as f64,
        })
    }


}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TrainingReport {
    pub experiences_generated: usize,
    pub epochs_completed: usize,
    pub q_table_size: usize,
    pub final_epsilon: f64,
    pub total_training_steps: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluationReport {
    pub total_experiences: usize,
    pub total_reward: f64,
    pub average_reward: f64,
    pub action_accuracy: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reward_calculation() {
        let calc = RewardCalculator::default();
        
        let prev = MetricSnapshot {
            timestamp: 1000,
            protocol_revenue: 100.0,
            revenue_rate: 5.0,
            avg_fee_multiplier: 1.5,
            mempool_size: 10.0,
            rejection_rate: 0.1,
            ai_latency_p99: 0.3,
            mev_reorder_rate: 0.05,
        };

        let current = MetricSnapshot {
            timestamp: 1060,
            protocol_revenue: 110.0,
            revenue_rate: 6.0,
            avg_fee_multiplier: 1.6,
            mempool_size: 12.0,
            rejection_rate: 0.12,
            ai_latency_p99: 0.32,
            mev_reorder_rate: 0.06,
        };

        let reward = calc.calculate_reward(&current, &prev);
        
        // Revenue increased (+1.0), rejection increased (-0.02), latency increased (-0.02), MEV increased (+0.01)
        // reward ≈ 1.0 - 0.02 - 0.01 + 0.002 ≈ 0.97
        assert!(reward > 0.9 && reward < 1.1);
    }
}
