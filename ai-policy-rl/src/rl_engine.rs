use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;
use chrono::Timelike;

// ===== REINFORCEMENT LEARNING STATE =====

#[derive(Clone, Debug)]
struct RLState {
    // Q-table: (state, action) -> expected reward
    q_table: HashMap<StateKey, HashMap<Action, f64>>,
    
    // Learning parameters
    learning_rate: f64,    // Alpha: 0.1
    discount_factor: f64,  // Gamma: 0.95
    exploration_rate: f64, // Epsilon: 0.1 (decreases over time)
    
    // State tracking
    total_episodes: u64,
    total_reward: f64,
    
    // Performance metrics
    avg_block_time: f64,
    avg_gas_used: f64,
    fraud_detected: u64,
    false_positives: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct StateKey {
    mempool_size: u8,      // Bucketed: 0-10, 11-50, 51-100, 100+
    network_load: u8,      // 0=low, 1=medium, 2=high, 3=critical
    avg_tx_value: u8,      // Bucketed by log scale
    time_of_day: u8,       // 0-23 hours
    recent_fraud: bool,    // Last 100 blocks had fraud
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
enum Action {
    SetFeeMultiplier(u8),  // 0-20 (maps to 1.0-3.0)
    RejectHighRisk,
    AcceptAll,
    PriorityReorder,
}

// ===== API TYPES =====

#[derive(Debug, Deserialize)]
struct PolicyRequest {
    mempool_size: usize,
    mempool_total_value: u64,
    network_load: f64,
    recent_blocks: Vec<BlockInfo>,
    pending_transactions: Vec<TransactionInfo>,
}

#[derive(Debug, Deserialize)]
struct BlockInfo {
    height: u64,
    tx_count: usize,
    total_fees: u64,
    fraud_detected: bool,
}

#[derive(Debug, Deserialize)]
struct TransactionInfo {
    amount: u64,
    gas_limit: u64,
    from: String,
    to: String,
    age_seconds: f64,
}

#[derive(Debug, Serialize)]
struct PolicyResponse {
    recommended_fee_multiplier: f64,
    reject_high_risk: bool,
    enable_priority_reorder: bool,
    confidence: f64,
    reasoning: String,
    state_value: f64,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    uptime_seconds: u64,
    total_episodes: u64,
    avg_reward: f64,
    exploration_rate: f64,
}

#[derive(Debug, Deserialize)]
struct FeedbackRequest {
    block_height: u64,
    applied_multiplier: f64,
    actual_block_time: f64,
    actual_gas_used: u64,
    fraud_detected: bool,
    tx_count: usize,
}

// ===== RL ENGINE =====

impl RLState {
    fn new() -> Self {
        Self {
            q_table: HashMap::new(),
            learning_rate: 0.1,
            discount_factor: 0.95,
            exploration_rate: 0.3, // Start with higher exploration
            total_episodes: 0,
            total_reward: 0.0,
            avg_block_time: 3.0,
            avg_gas_used: 21000.0,
            fraud_detected: 0,
            false_positives: 0,
        }
    }

    fn encode_state(&self, req: &PolicyRequest) -> StateKey {
        let mempool_bucket = match req.mempool_size {
            0..=10 => 0,
            11..=50 => 1,
            51..=100 => 2,
            _ => 3,
        };

        let load_bucket = if req.network_load < 0.3 {
            0
        } else if req.network_load < 0.6 {
            1
        } else if req.network_load < 0.85 {
            2
        } else {
            3
        };

        let avg_value = if req.mempool_total_value > 0 && req.mempool_size > 0 {
            (req.mempool_total_value / req.mempool_size as u64).min(10000)
        } else {
            0
        };
        
        let value_bucket = match avg_value {
            0..=100 => 0,
            101..=1000 => 1,
            1001..=5000 => 2,
            _ => 3,
        };

        let recent_fraud = req.recent_blocks.iter()
            .rev()
            .take(10)
            .any(|b| b.fraud_detected);

        let hour = (chrono::Utc::now().hour() % 24) as u8;

        StateKey {
            mempool_size: mempool_bucket,
            network_load: load_bucket,
            avg_tx_value: value_bucket,
            time_of_day: hour,
            recent_fraud,
        }
    }

    fn select_action(&mut self, state: &StateKey) -> Action {
        // Epsilon-greedy policy
        if rand::random::<f64>() < self.exploration_rate {
            // Explore: random action
            self.random_action()
        } else {
            // Exploit: best known action
            self.best_action(state)
        }
    }

    fn random_action(&self) -> Action {
        let actions = vec![
            Action::SetFeeMultiplier(rand::random::<u8>() % 20),
            Action::RejectHighRisk,
            Action::AcceptAll,
            Action::PriorityReorder,
        ];
        actions[rand::random::<usize>() % actions.len()].clone()
    }

    fn best_action(&self, state: &StateKey) -> Action {
        if let Some(actions) = self.q_table.get(state) {
            actions.iter()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
                .map(|(action, _)| action.clone())
                .unwrap_or_else(|| Action::SetFeeMultiplier(10))
        } else {
            // Default conservative action
            Action::SetFeeMultiplier(10)
        }
    }

    fn update_q_value(
        &mut self,
        state: StateKey,
        action: Action,
        reward: f64,
        next_state: StateKey,
    ) {
        // Get max Q-value for next state first
        let max_next_q = self.q_table
            .get(&next_state)
            .and_then(|actions| actions.values().copied().max_by(|a, b| a.partial_cmp(b).unwrap()))
            .unwrap_or(0.0);

        // Now update current Q-value
        let current_q = self.q_table
            .entry(state.clone())
            .or_insert_with(HashMap::new)
            .entry(action.clone())
            .or_insert(0.0);

        // Q-learning update rule
        *current_q += self.learning_rate * (reward + self.discount_factor * max_next_q - *current_q);

        self.total_episodes += 1;
        self.total_reward += reward;

        // Decay exploration rate
        if self.exploration_rate > 0.01 {
            self.exploration_rate *= 0.9995;
        }
    }

    fn calculate_reward(&self, feedback: &FeedbackRequest) -> f64 {
        let mut reward = 0.0;

        // Reward for maintaining target block time (3 seconds)
        let time_diff = (feedback.actual_block_time - 3.0).abs();
        reward += if time_diff < 0.5 {
            10.0
        } else if time_diff < 1.0 {
            5.0
        } else {
            -5.0 * time_diff
        };

        // Reward for gas utilization (target 80%)
        let gas_ratio = feedback.actual_gas_used as f64 / (21000.0 * feedback.tx_count as f64);
        reward += if gas_ratio > 0.7 && gas_ratio < 0.9 {
            15.0
        } else {
            -10.0
        };

        // Massive penalty for fraud
        if feedback.fraud_detected {
            reward -= 100.0;
        }

        // Reward for throughput
        reward += (feedback.tx_count as f64 * 0.5).min(20.0);

        reward
    }

    fn action_to_policy(&self, action: &Action) -> PolicyResponse {
        match action {
            Action::SetFeeMultiplier(level) => {
                let multiplier = 1.0 + (*level as f64 * 0.1);
                PolicyResponse {
                    recommended_fee_multiplier: multiplier,
                    reject_high_risk: false,
                    enable_priority_reorder: true,
                    confidence: 1.0 - self.exploration_rate,
                    reasoning: format!("RL recommends multiplier {:.2} based on learned policy", multiplier),
                    state_value: self.get_state_value(&self.encode_state_internal()),
                }
            }
            Action::RejectHighRisk => PolicyResponse {
                recommended_fee_multiplier: 1.5,
                reject_high_risk: true,
                enable_priority_reorder: true,
                confidence: 1.0 - self.exploration_rate,
                reasoning: "High fraud risk detected - rejecting risky transactions".to_string(),
                state_value: self.get_state_value(&self.encode_state_internal()),
            },
            Action::AcceptAll => PolicyResponse {
                recommended_fee_multiplier: 1.0,
                reject_high_risk: false,
                enable_priority_reorder: false,
                confidence: 1.0 - self.exploration_rate,
                reasoning: "Low load - accepting all transactions with base fees".to_string(),
                state_value: self.get_state_value(&self.encode_state_internal()),
            },
            Action::PriorityReorder => PolicyResponse {
                recommended_fee_multiplier: 1.2,
                reject_high_risk: false,
                enable_priority_reorder: true,
                confidence: 1.0 - self.exploration_rate,
                reasoning: "Medium load - aggressive MEV reordering enabled".to_string(),
                state_value: self.get_state_value(&self.encode_state_internal()),
            },
        }
    }

    fn encode_state_internal(&self) -> StateKey {
        StateKey {
            mempool_size: 1,
            network_load: 1,
            avg_tx_value: 1,
            time_of_day: (chrono::Utc::now().hour() % 24) as u8,
            recent_fraud: false,
        }
    }

    fn get_state_value(&self, state: &StateKey) -> f64 {
        self.q_table
            .get(state)
            .and_then(|actions| actions.values().copied().max_by(|a, b| a.partial_cmp(b).unwrap()))
            .unwrap_or(0.0)
    }
}

// ===== HTTP HANDLERS =====

async fn recommend_policy(
    State(state): State<Arc<RwLock<RLState>>>,
    Json(req): Json<PolicyRequest>,
) -> Json<PolicyResponse> {
    let mut rl = state.write().await;
    
    let current_state = rl.encode_state(&req);
    let action = rl.select_action(&current_state);
    let response = rl.action_to_policy(&action);
    
    info!(
        "Policy recommendation: multiplier={:.2}, confidence={:.2}, exploration={:.3}",
        response.recommended_fee_multiplier,
        response.confidence,
        rl.exploration_rate
    );
    
    Json(response)
}

async fn feedback(
    State(state): State<Arc<RwLock<RLState>>>,
    Json(req): Json<FeedbackRequest>,
) -> Json<serde_json::Value> {
    let mut rl = state.write().await;
    
    let reward = rl.calculate_reward(&req);
    
    // Update Q-table based on feedback
    // Note: This is simplified - in production we'd store the actual state/action
    let dummy_state = rl.encode_state_internal();
    let action = Action::SetFeeMultiplier((req.applied_multiplier * 10.0) as u8);
    rl.update_q_value(dummy_state.clone(), action, reward, dummy_state);
    
    info!(
        "Received feedback: block={}, reward={:.2}, episodes={}",
        req.block_height, reward, rl.total_episodes
    );
    
    Json(serde_json::json!({
        "status": "ok",
        "reward": reward,
        "total_episodes": rl.total_episodes,
        "avg_reward": rl.total_reward / rl.total_episodes.max(1) as f64,
    }))
}

async fn health(
    State(state): State<Arc<RwLock<RLState>>>,
) -> Json<HealthResponse> {
    let rl = state.read().await;
    
    Json(HealthResponse {
        status: "healthy".to_string(),
        uptime_seconds: rl.total_episodes * 3, // Approximate
        total_episodes: rl.total_episodes,
        avg_reward: rl.total_reward / rl.total_episodes.max(1) as f64,
        exploration_rate: rl.exploration_rate,
    })
}

// ===== MAIN =====

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let rl_state = Arc::new(RwLock::new(RLState::new()));

    let app = Router::new()
        .route("/rl/recommend", post(recommend_policy))
        .route("/rl/feedback", post(feedback))
        .route("/health", get(health))
        .with_state(rl_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8788));
    info!("🧠 AI Policy Advisor with RL Engine starting on {}", addr);
    info!("📊 Reinforcement Learning: Q-Learning with ε-greedy exploration");
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
