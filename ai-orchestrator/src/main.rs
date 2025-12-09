use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::{collections::HashMap, net::SocketAddr, sync::Arc};
use tokio::sync::RwLock;
use tracing::{error, info, warn};

// ===== AI ORCHESTRATOR - CENTRAL COORDINATOR =====
// Purpose: Manage all AI services, coordinate learning, persist session state

#[derive(Clone)]
struct AppState {
    db: PgPool,
    redis: redis::aio::ConnectionManager,
    services: Arc<RwLock<ServiceRegistry>>,
    session_state: Arc<RwLock<SessionState>>,
}

#[derive(Debug, Clone)]
struct ServiceRegistry {
    services: HashMap<String, ServiceInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct ServiceInfo {
    name: String,
    url: String,
    health_endpoint: String,
    last_health_check: Option<chrono::DateTime<chrono::Utc>>,
    is_healthy: bool,
    version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionState {
    session_id: String,
    created_at: chrono::DateTime<chrono::Utc>,
    last_updated: chrono::DateTime<chrono::Utc>,
    phase: String,
    blockchain_state: BlockchainState,
    completed_tasks: Vec<String>,
    active_issues: Vec<Issue>,
    ai_learning_state: AILearningState,
    deployment_status: DeploymentStatus,
    next_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BlockchainState {
    block_height: u64,
    revenue_unyk: f64,
    tld_count: i32,
    mempool_size: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Issue {
    issue_id: String,
    description: String,
    status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AILearningState {
    policy_rl_episodes: u64,
    fee_optimizer_last_analysis: Option<chrono::DateTime<chrono::Utc>>,
    total_reward_accumulated: f64,
    exploration_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct DeploymentStatus {
    services_running: Vec<String>,
    services_pending: Vec<String>,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    services: Vec<ServiceHealthStatus>,
    overall_healthy: bool,
}

#[derive(Debug, Serialize)]
struct ServiceHealthStatus {
    name: String,
    url: String,
    is_healthy: bool,
    last_check: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SaveSessionRequest {
    reason: Option<String>,
}

#[derive(Debug, Serialize)]
struct SaveSessionResponse {
    success: bool,
    session_id: String,
    saved_at: String,
}

#[derive(Debug, Serialize)]
struct CopilotContext {
    session_state: SessionState,
    service_health: Vec<ServiceHealthStatus>,
    system_summary: String,
}

// ===== HANDLERS =====

async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    let registry = state.services.read().await;
    
    let mut service_statuses = Vec::new();
    let mut all_healthy = true;

    for service in registry.services.values() {
        service_statuses.push(ServiceHealthStatus {
            name: service.name.clone(),
            url: service.url.clone(),
            is_healthy: service.is_healthy,
            last_check: service.last_health_check.map(|dt| dt.to_rfc3339()),
        });
        if !service.is_healthy {
            all_healthy = false;
        }
    }

    Json(HealthResponse {
        status: if all_healthy { "healthy".to_string() } else { "degraded".to_string() },
        services: service_statuses,
        overall_healthy: all_healthy,
    })
}

async fn get_session(State(state): State<AppState>) -> Json<SessionState> {
    let session = state.session_state.read().await;
    Json(session.clone())
}

async fn save_session(
    State(state): State<AppState>,
    Json(req): Json<SaveSessionRequest>,
) -> Result<Json<SaveSessionResponse>, StatusCode> {
    let mut session = state.session_state.write().await;
    session.last_updated = chrono::Utc::now();

    // Save to database
    match sqlx::query!(
        r#"
        INSERT INTO ai_session_state (session_key, state_data, updated_at)
        VALUES ($1, $2, $3)
        ON CONFLICT (session_key) DO UPDATE
        SET state_data = EXCLUDED.state_data, updated_at = EXCLUDED.updated_at
        "#,
        session.session_id,
        serde_json::to_value(&*session).unwrap(),
        session.last_updated
    )
    .execute(&state.db)
    .await
    {
        Ok(_) => {
            info!(
                "Session saved: {} (reason: {})",
                session.session_id,
                req.reason.unwrap_or_else(|| "manual".to_string())
            );
            Ok(Json(SaveSessionResponse {
                success: true,
                session_id: session.session_id.clone(),
                saved_at: session.last_updated.to_rfc3339(),
            }))
        }
        Err(e) => {
            error!("Failed to save session: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn restore_session(State(state): State<AppState>) -> Result<Json<SessionState>, StatusCode> {
    let session_guard = state.session_state.read().await;
    let session_id = session_guard.session_id.clone();
    drop(session_guard);

    match sqlx::query!(
        r#"
        SELECT state_data FROM ai_session_state WHERE session_key = $1
        "#,
        session_id
    )
    .fetch_optional(&state.db)
    .await
    {
        Ok(Some(row)) => {
            let restored: SessionState = serde_json::from_value(row.state_data).unwrap();
            let mut session = state.session_state.write().await;
            *session = restored.clone();
            info!("Session restored: {}", session_id);
            Ok(Json(restored))
        }
        Ok(None) => {
            warn!("No saved session found for: {}", session_id);
            Err(StatusCode::NOT_FOUND)
        }
        Err(e) => {
            error!("Failed to restore session: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

async fn copilot_context(State(state): State<AppState>) -> Json<CopilotContext> {
    let session = state.session_state.read().await.clone();
    let registry = state.services.read().await;

    let service_health: Vec<ServiceHealthStatus> = registry
        .services
        .values()
        .map(|s| ServiceHealthStatus {
            name: s.name.clone(),
            url: s.url.clone(),
            is_healthy: s.is_healthy,
            last_check: s.last_health_check.map(|dt| dt.to_rfc3339()),
        })
        .collect();

    let system_summary = format!(
        "Unykorn Sovereign L1 (Chain ID: 8810) | Block: {} | Revenue: {:.2} UNYK | TLDs: {} | Phase: {} | AI Services: {} healthy / {} total",
        session.blockchain_state.block_height,
        session.blockchain_state.revenue_unyk,
        session.blockchain_state.tld_count,
        session.phase,
        service_health.iter().filter(|s| s.is_healthy).count(),
        service_health.len()
    );

    Json(CopilotContext {
        session_state: session,
        service_health,
        system_summary,
    })
}

async fn check_service_health(service: &ServiceInfo, client: &reqwest::Client) -> bool {
    match client
        .get(&format!("{}{}", service.url, service.health_endpoint))
        .timeout(std::time::Duration::from_secs(3))
        .send()
        .await
    {
        Ok(resp) => resp.status().is_success(),
        Err(_) => false,
    }
}

async fn health_check_loop(state: AppState) {
    let client = reqwest::Client::new();
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));

    loop {
        interval.tick().await;

        let mut registry = state.services.write().await;
        for service in registry.services.values_mut() {
            let is_healthy = check_service_health(service, &client).await;
            service.is_healthy = is_healthy;
            service.last_health_check = Some(chrono::Utc::now());

            if !is_healthy {
                warn!("Service unhealthy: {}", service.name);
            }
        }
    }
}

async fn auto_save_loop(state: AppState) {
    let mut interval = tokio::time::interval(std::time::Duration::from_secs(300)); // 5 minutes

    loop {
        interval.tick().await;

        let mut session = state.session_state.write().await;
        session.last_updated = chrono::Utc::now();

        match sqlx::query!(
            r#"
            INSERT INTO ai_session_state (session_key, state_data, updated_at)
            VALUES ($1, $2, $3)
            ON CONFLICT (session_key) DO UPDATE
            SET state_data = EXCLUDED.state_data, updated_at = EXCLUDED.updated_at
            "#,
            session.session_id,
            serde_json::to_value(&*session).unwrap(),
            session.last_updated
        )
        .execute(&state.db)
        .await
        {
            Ok(_) => info!("Auto-saved session: {}", session.session_id),
            Err(e) => error!("Failed to auto-save session: {}", e),
        }
    }
}

// ===== MAIN =====

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info,ai_orchestrator=debug")
        .init();

    info!("🧠 AI Orchestrator starting...");

    // Database connection
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://unykorn:dev_password@localhost:5432/unykorn".to_string());
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await?;

    info!("✅ Connected to PostgreSQL");

    // Redis connection
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let redis_client = redis::Client::open(redis_url)?;
    let redis_conn = redis::aio::ConnectionManager::new(redis_client).await?;

    info!("✅ Connected to Redis");

    // Initialize service registry
    let mut services = HashMap::new();
    services.insert(
        "ai-policy-rl".to_string(),
        ServiceInfo {
            name: "ai-policy-rl".to_string(),
            url: "http://unykorn-ai-policy:8788".to_string(),
            health_endpoint: "/health".to_string(),
            last_health_check: None,
            is_healthy: false,
            version: None,
        },
    );
    services.insert(
        "ai-fee-optimizer".to_string(),
        ServiceInfo {
            name: "ai-fee-optimizer".to_string(),
            url: "http://unykorn-ai-fee-optimizer:8789".to_string(),
            health_endpoint: "/health".to_string(),
            last_health_check: None,
            is_healthy: false,
            version: None,
        },
    );
    services.insert(
        "node".to_string(),
        ServiceInfo {
            name: "node".to_string(),
            url: "http://unykorn-node:3030".to_string(),
            health_endpoint: "/status".to_string(),
            last_health_check: None,
            is_healthy: false,
            version: None,
        },
    );

    let service_registry = Arc::new(RwLock::new(ServiceRegistry { services }));

    // Initialize session state
    let session_state = Arc::new(RwLock::new(SessionState {
        session_id: format!("2025-12-09_{}", uuid::Uuid::new_v4()),
        created_at: chrono::Utc::now(),
        last_updated: chrono::Utc::now(),
        phase: "docker_integration".to_string(),
        blockchain_state: BlockchainState {
            block_height: 0,
            revenue_unyk: 0.0,
            tld_count: 0,
            mempool_size: 0,
        },
        completed_tasks: vec![],
        active_issues: vec![],
        ai_learning_state: AILearningState {
            policy_rl_episodes: 0,
            fee_optimizer_last_analysis: None,
            total_reward_accumulated: 0.0,
            exploration_rate: 0.3,
        },
        deployment_status: DeploymentStatus {
            services_running: vec![],
            services_pending: vec![],
        },
        next_steps: vec![],
    }));

    let state = AppState {
        db,
        redis: redis_conn,
        services: service_registry,
        session_state,
    };

    // Start background tasks
    tokio::spawn(health_check_loop(state.clone()));
    tokio::spawn(auto_save_loop(state.clone()));

    // Build router
    let app = Router::new()
        .route("/health", get(health))
        .route("/ai/session", get(get_session))
        .route("/ai/session/save", post(save_session))
        .route("/ai/session/restore", post(restore_session))
        .route("/ai/context/copilot", get(copilot_context))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8790));
    info!("🚀 AI Orchestrator listening on {}", addr);
    info!("📡 Endpoints:");
    info!("   GET  /health - All AI service health");
    info!("   GET  /ai/session - Current session state");
    info!("   POST /ai/session/save - Save session state");
    info!("   POST /ai/session/restore - Restore session state");
    info!("   GET  /ai/context/copilot - Full system context for Copilot");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
