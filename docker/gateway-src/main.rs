use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tracing::{info, error};
use std::sync::Arc;

#[derive(Debug, Serialize, Deserialize, Clone)]
struct StatusResponse {
    height: u64,
    protocol_revenue: u64,
    total_fees: u64,
    mempool_size: usize,
    mempool_total_value: u64,
    ai_priority_enabled: bool,
}

#[derive(Clone)]
struct GatewayState {
    node_url: String,
    client: reqwest::Client,
}

#[derive(Debug, Serialize, Deserialize)]
struct SubmitRequest {
    identity_id: String,
    sector: String,
    event_data: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct NodeSectorRequest {
    identity_id: String,
    event_data: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct SubmitResponse {
    success: bool,
    message: String,
    tokens_minted: Option<u128>,
    asset_type: Option<String>,
    new_balance: Option<u128>,
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "unykorn-gateway",
        "version": "0.1.0"
    }))
}

async fn get_status(
    axum::extract::State(state): axum::extract::State<Arc<GatewayState>>,
) -> Result<Json<StatusResponse>, StatusCode> {
    match state.client
        .get(format!("{}/status", state.node_url))
        .send()
        .await
    {
        Ok(resp) => match resp.json::<StatusResponse>().await {
            Ok(status) => {
                info!("Status query: block_height={}, protocol_revenue={}", status.height, status.protocol_revenue);
                Ok(Json(status))
            },
            Err(e) => {
                error!("Failed to parse node status response: {}", e);
                Err(StatusCode::BAD_GATEWAY)
            }
        },
        Err(e) => {
            error!("Failed to connect to node: {}", e);
            Err(StatusCode::SERVICE_UNAVAILABLE)
        }
    }
}

async fn submit_transaction(
    axum::extract::State(state): axum::extract::State<Arc<GatewayState>>,
    Json(payload): Json<SubmitRequest>,
) -> Result<Json<SubmitResponse>, StatusCode> {
    info!(
        "Forwarding sector event: identity={}, sector={}, event_data_len={}",
        payload.identity_id, payload.sector, payload.event_data.len()
    );

    let node_request = NodeSectorRequest {
        identity_id: payload.identity_id.clone(),
        event_data: payload.event_data.clone(),
    };

    let url = format!("{}/sector/{}/submit-event", state.node_url, payload.sector);
    
    match state.client
        .post(&url)
        .json(&node_request)
        .send()
        .await
    {
        Ok(resp) => match resp.json::<SubmitResponse>().await {
            Ok(submit_resp) => {
                if let (Some(tokens), Some(asset)) = (submit_resp.tokens_minted, &submit_resp.asset_type) {
                    info!("Sector event processed: {} {} minted for {}", tokens, asset, payload.identity_id);
                }
                Ok(Json(submit_resp))
            },
            Err(e) => {
                error!("Failed to parse node response: {}", e);
                Ok(Json(SubmitResponse {
                    success: false,
                    message: format!("Node response parse error: {}", e),
                    tokens_minted: None,
                    asset_type: None,
                    new_balance: None,
                }))
            }
        },
        Err(e) => {
            error!("Failed to connect to node: {}", e);
            Ok(Json(SubmitResponse {
                success: false,
                message: format!("Node connection error: {}", e),
                tokens_minted: None,
                asset_type: None,
                new_balance: None,
            }))
        }
    }
}

async fn register_identity(
    axum::extract::State(state): axum::extract::State<Arc<GatewayState>>,
    Json(payload): Json<serde_json::Value>,
) -> impl IntoResponse {
    info!("Forwarding identity registration: {:?}", payload);

    match state.client
        .post(format!("{}/identity/register", state.node_url))
        .json(&payload)
        .send()
        .await
    {
        Ok(resp) => match resp.json::<serde_json::Value>().await {
            Ok(result) => {
                info!("Identity registered: {:?}", result);
                Json(result)
            },
            Err(e) => {
                error!("Failed to parse identity registration response: {}", e);
                Json(serde_json::json!({
                    "success": false,
                    "message": format!("Parse error: {}", e)
                }))
            }
        },
        Err(e) => {
            error!("Failed to forward identity registration: {}", e);
            Json(serde_json::json!({
                "success": false,
                "message": format!("Connection error: {}", e)
            }))
        }
    }
}

async fn vault_convert(
    Path(identity_id): Path<String>,
    State(state): State<Arc<GatewayState>>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let path = format!("/vault/{}/convert", identity_id);
    info!("Proxying POST {} for identity: {}", path, identity_id);
    
    let resp = state.client
        .post(format!("{}{}", state.node_url, path))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            error!("Failed to proxy convert request: {}", e);
            StatusCode::BAD_GATEWAY
        })?;
    
    let json = resp.json::<serde_json::Value>().await
        .map_err(|e| {
            error!("Failed to parse convert response: {}", e);
            StatusCode::BAD_GATEWAY
        })?;
    
    Ok(Json(json))
}

async fn vault_redeem(
    Path(identity_id): Path<String>,
    State(state): State<Arc<GatewayState>>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let path = format!("/vault/{}/redeem", identity_id);
    info!("Proxying POST {} for identity: {}", path, identity_id);
    
    let resp = state.client
        .post(format!("{}{}", state.node_url, path))
        .header("Content-Type", "application/json")
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            error!("Failed to proxy redeem request: {}", e);
            StatusCode::BAD_GATEWAY
        })?;
    
    let json = resp.json::<serde_json::Value>().await
        .map_err(|e| {
            error!("Failed to parse redeem response: {}", e);
            StatusCode::BAD_GATEWAY
        })?;
    
    Ok(Json(json))
}

async fn identity_state(
    Path(identity_id): Path<String>,
    State(state): State<Arc<GatewayState>>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    let path = format!("/identity/{}/state", identity_id);
    info!("Proxying GET {} for identity: {}", path, identity_id);
    
    let resp = state.client
        .get(format!("{}{}", state.node_url, path))
        .send()
        .await
        .map_err(|e| {
            error!("Failed to proxy state request: {}", e);
            StatusCode::BAD_GATEWAY
        })?;
    
    let json = resp.json::<serde_json::Value>().await
        .map_err(|e| {
            error!("Failed to parse state response: {}", e);
            StatusCode::BAD_GATEWAY
        })?;
    
    Ok(Json(json))
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let node_url = std::env::var("NODE_URL")
        .unwrap_or_else(|_| "http://unykorn-node:8545".to_string());
    
    let gateway_state = Arc::new(GatewayState {
        node_url: node_url.clone(),
        client: reqwest::Client::new(),
    });

    info!("🔗 Gateway connecting to node at: {}", node_url);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/status", get(get_status))
        .route("/submit", post(submit_transaction))
        .route("/identity/register", post(register_identity))
        .route("/vault/:identity_id/convert", post(vault_convert))
        .route("/vault/:identity_id/redeem", post(vault_redeem))
        .route("/identity/:identity_id/state", get(identity_state))
        .with_state(gateway_state);

    let addr = SocketAddr::from(([0, 0, 0, 0], 3030));
    info!("🚀 Unykorn Gateway listening on {}", addr);
    info!("📊 Status endpoint: http://0.0.0.0:3030/status");
    info!("📝 Submit endpoint: http://0.0.0.0:3030/submit");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
