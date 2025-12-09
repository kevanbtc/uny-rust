use anyhow::Result;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::analyzer::{ComprehensiveAnalysis, CorrelationAnalysis, ElasticityAnalysis, TimePatternAnalysis};
use crate::rl::{QLearningAgent, Trainer, State as RLState, PolicyConfig, TrainingReport, EvaluationReport};
use crate::db::TimeSeriesDB;

/// API server for the AI Fee Optimizer
pub struct ApiServer {
    rl_agent: Arc<RwLock<QLearningAgent>>,
    db: TimeSeriesDB,
}

impl ApiServer {
    pub fn new(db: TimeSeriesDB) -> Self {
        // Initialize RL agent with default hyperparameters
        let rl_agent = QLearningAgent::new(0.01, 0.95, 0.1, 10000, 32);
        
        Self { 
            rl_agent: Arc::new(RwLock::new(rl_agent)),
            db,
        }
    }

    /// Create the Axum router
    pub fn router(self) -> Router {
        let state = Arc::new(self);

        Router::new()
            .route("/health", get(health))
            .route("/stats", get(stats))
            .route("/analyze/correlations", get(analyze_correlations))
            .route("/analyze/elasticity", get(analyze_elasticity))
            .route("/analyze/time-patterns", get(analyze_time_patterns))
            .route("/analyze/comprehensive", get(analyze_comprehensive))
            // RL endpoints
            .route("/rl/train", post(rl_train))
            .route("/rl/recommend", get(rl_recommend))
            .route("/rl/agent/stats", get(rl_agent_stats))
            .route("/rl/agent/save", post(rl_agent_save))
            .route("/rl/agent/load", post(rl_agent_load))
            .route("/rl/evaluate", get(rl_evaluate))
            .with_state(state)
    }
}

/// Query parameters for analysis endpoints
#[derive(Debug, Deserialize)]
struct AnalysisQuery {
    #[serde(default = "default_hours")]
    hours: i64,
}

fn default_hours() -> i64 {
    24
}

/// Health check endpoint
async fn health() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "ai-fee-optimizer",
        "version": "0.1.0"
    }))
}

/// Database statistics endpoint
async fn stats(
    State(api): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let count = match api.db.count().await {
        Ok(c) => c,
        Err(e) => {
            tracing::error!("Failed to count snapshots: {}", e);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    
    let latest = match api.db.get_latest().await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Failed to get latest snapshot: {}", e);
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    
    let stats = crate::collector::DatabaseStats {
        total_snapshots: count,
        latest_timestamp: latest.map(|s| s.timestamp),
    };
    
    (StatusCode::OK, Json(stats)).into_response()
}

/// Correlation analysis endpoint
async fn analyze_correlations(
    State(_api): State<Arc<ApiServer>>,
    Query(_query): Query<AnalysisQuery>,
) -> Result<Json<CorrelationAnalysis>, StatusCode> {
    // Analyzer needs owned TimeSeriesDB; since SQLite is not Send, we need to handle this
    // For now, return an error - proper fix requires refactoring Analyzer
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// Elasticity analysis endpoint
async fn analyze_elasticity(
    State(_api): State<Arc<ApiServer>>,
    Query(_query): Query<AnalysisQuery>,
) -> Result<Json<ElasticityAnalysis>, StatusCode> {
    // Analyzer needs refactoring to work with Arc<RwLock<TimeSeriesDB>>
    // For now, return NOT_IMPLEMENTED
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// Time pattern analysis endpoint
async fn analyze_time_patterns(
    State(_api): State<Arc<ApiServer>>,
    Query(_query): Query<AnalysisQuery>,
) -> Result<Json<TimePatternAnalysis>, StatusCode> {
    // Analyzer needs refactoring to work with Arc<RwLock<TimeSeriesDB>>
    // For now, return NOT_IMPLEMENTED
    Err(StatusCode::NOT_IMPLEMENTED)
}

/// Comprehensive analysis endpoint
async fn analyze_comprehensive(
    State(_api): State<Arc<ApiServer>>,
    Query(_query): Query<AnalysisQuery>,
) -> Result<Json<ComprehensiveAnalysis>, StatusCode> {
    // Analyzer needs refactoring to work with Arc<RwLock<TimeSeriesDB>>
    // For now, return NOT_IMPLEMENTED
    Err(StatusCode::NOT_IMPLEMENTED)
}

// ============================================================================
// RL Endpoints
// ============================================================================

/// Request body for training
#[derive(Debug, Deserialize)]
struct TrainRequest {
    #[serde(default = "default_train_hours")]
    hours: i64,
    #[serde(default = "default_epochs")]
    epochs: usize,
    #[serde(default = "default_batch_size")]
    batch_size: usize,
}

fn default_train_hours() -> i64 { 168 } // 7 days
fn default_epochs() -> usize { 10 }
fn default_batch_size() -> usize { 32 }

/// Train the RL agent on historical data
async fn rl_train(
    State(api): State<Arc<ApiServer>>,
    Json(req): Json<TrainRequest>,
) -> Result<Json<TrainingReport>, StatusCode> {
    tracing::info!("Starting RL training: hours={}, epochs={}, batch_size={}", 
        req.hours, req.epochs, req.batch_size);

    let mut agent_lock = api.rl_agent.write().await;
    
    let mut trainer = Trainer::new(
        &mut *agent_lock,
        1.0,   // revenue_weight
        -1.0,  // rejection_penalty
        -0.5,  // latency_penalty
        0.2,   // mev_bonus
        api.db.clone(),
    );

    let report = trainer
        .train_on_history(req.hours, req.epochs, req.batch_size)
        .await
        .map_err(|e| {
            tracing::error!("Training failed: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Training completed: {} experiences, {} epochs, Q-table size: {}, final epsilon: {:.3}",
        report.experiences_generated, report.epochs_completed, report.q_table_size, report.final_epsilon);

    Ok(Json(report))
}

/// Fee policy recommendation from RL agent
#[derive(Debug, Serialize)]
struct FeeRecommendation {
    base_fee_multiplier: f64,
    surge_pricing_enabled: bool,
    surge_threshold: usize,
    surge_multiplier: f64,
    risk_premiums: RiskPremiums,
    min_fee_threshold: u64,
    confidence_score: f64,
    reasoning: String,
    current_state: StateSnapshot,
    recommended_action: String,
}

#[derive(Debug, Serialize)]
struct RiskPremiums {
    low: f64,
    medium: f64,
    high: f64,
}

#[derive(Debug, Serialize)]
struct StateSnapshot {
    mempool_pressure: String,
    revenue_trend: String,
    ai_latency: String,
    risk_distribution: String,
    time_bucket: u8,
}

/// Get policy recommendation for current state
async fn rl_recommend(
    State(api): State<Arc<ApiServer>>,
) -> Result<Json<FeeRecommendation>, StatusCode> {
    // Get latest metrics from shared database
    let latest = api.db.get_latest()
        .await
        .map_err(|e| {
            tracing::error!("Failed to get latest metrics: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or_else(|| {
            tracing::error!("No metrics available");
            StatusCode::NOT_FOUND
        })?;

    // Construct current state
    let current_state = RLState::from_snapshot(&latest);
    
    // Get agent's best action
    let agent_lock = api.rl_agent.read().await;
    let best_action = agent_lock.best_action(&current_state);
    let q_value = agent_lock.get_q_value(&current_state, &best_action);
    
    // Get current policy config
    let mut policy = PolicyConfig::default();
    
    // Apply recommended action
    policy = policy.apply_action(best_action.clone());
    
    // Calculate confidence score based on Q-value and Q-table size
    let stats = agent_lock.stats();
    let confidence_score = if stats.q_table_size > 100 {
        // Normalize Q-value to 0-1 range (assuming Q-values typically in -10 to +10 range)
        ((q_value + 10.0) / 20.0).clamp(0.0, 1.0)
    } else {
        0.3 // Low confidence if agent hasn't trained much
    };

    // Generate reasoning
    let reasoning = format!(
        "Based on {} training steps and Q-table size of {}, recommend {:?} with Q-value {:.2}. \
         Current state: pressure={:?}, trend={:?}, latency={:?}, risk={:?}, hour={}",
        stats.training_steps,
        stats.q_table_size,
        best_action,
        q_value,
        current_state.mempool_pressure,
        current_state.revenue_trend,
        current_state.ai_latency,
        current_state.risk_distribution,
        current_state.time_bucket
    );

    let recommendation = FeeRecommendation {
        base_fee_multiplier: policy.base_fee_multiplier,
        surge_pricing_enabled: policy.surge_pricing_enabled,
        surge_threshold: policy.surge_threshold,
        surge_multiplier: policy.surge_multiplier,
        risk_premiums: RiskPremiums {
            low: policy.risk_premiums.low,
            medium: policy.risk_premiums.medium,
            high: policy.risk_premiums.high,
        },
        min_fee_threshold: policy.min_fee_threshold,
        confidence_score,
        reasoning,
        current_state: StateSnapshot {
            mempool_pressure: format!("{:?}", current_state.mempool_pressure),
            revenue_trend: format!("{:?}", current_state.revenue_trend),
            ai_latency: format!("{:?}", current_state.ai_latency),
            risk_distribution: format!("{:?}", current_state.risk_distribution),
            time_bucket: current_state.time_bucket,
        },
        recommended_action: format!("{:?}", best_action),
    };

    tracing::info!("Generated recommendation: action={:?}, confidence={:.2}", 
        best_action, confidence_score);

    Ok(Json(recommendation))
}

/// Get agent statistics
async fn rl_agent_stats(
    State(api): State<Arc<ApiServer>>,
) -> impl IntoResponse {
    let agent_lock = api.rl_agent.read().await;
    let stats = agent_lock.stats();
    
    Json(serde_json::json!({
        "q_table_size": stats.q_table_size,
        "training_steps": stats.training_steps,
        "epsilon": stats.epsilon,
        "learning_rate": stats.learning_rate,
        "discount_factor": stats.discount_factor,
        "replay_buffer_size": stats.replay_buffer_size,
    }))
}

/// Save agent to file
#[derive(Debug, Deserialize)]
struct SaveLoadRequest {
    path: String,
}

async fn rl_agent_save(
    State(api): State<Arc<ApiServer>>,
    Json(req): Json<SaveLoadRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    let agent_lock = api.rl_agent.read().await;
    
    agent_lock.save(&req.path)
        .map_err(|e| {
            tracing::error!("Failed to save agent: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Agent saved to {}", req.path);

    Ok(Json(serde_json::json!({
        "status": "saved",
        "path": req.path
    })))
}

/// Load agent from file
async fn rl_agent_load(
    State(api): State<Arc<ApiServer>>,
    Json(req): Json<SaveLoadRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    let mut agent_lock = api.rl_agent.write().await;
    
    *agent_lock = QLearningAgent::load(&req.path)
        .map_err(|e| {
            tracing::error!("Failed to load agent: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Agent loaded from {}", req.path);

    let stats = agent_lock.stats();

    Ok(Json(serde_json::json!({
        "status": "loaded",
        "path": req.path,
        "q_table_size": stats.q_table_size,
        "training_steps": stats.training_steps,
    })))
}

/// Evaluate agent on historical data
#[derive(Debug, Deserialize)]
struct EvaluateRequest {
    #[serde(default = "default_eval_hours")]
    hours: i64,
}

fn default_eval_hours() -> i64 { 48 } // 2 days

async fn rl_evaluate(
    State(api): State<Arc<ApiServer>>,
    Query(req): Query<EvaluateRequest>,
) -> Result<Json<EvaluationReport>, StatusCode> {
    tracing::info!("Starting RL evaluation on {} hours of data", req.hours);

    let mut agent_lock = api.rl_agent.write().await;
    
    let trainer = Trainer::new(
        &mut *agent_lock,
        1.0,   // revenue_weight
        -1.0,  // rejection_penalty
        -0.5,  // latency_penalty
        0.2,   // mev_bonus
        api.db.clone(),
    );

    let report = trainer
        .evaluate(req.hours)
        .await
        .map_err(|e| {
            tracing::error!("Evaluation failed: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    tracing::info!("Evaluation completed: {} experiences, total reward: {:.2}, average reward: {:.2}, accuracy: {:.1}%",
        report.total_experiences, report.total_reward, report.average_reward, report.action_accuracy * 100.0);

    Ok(Json(report))
}
