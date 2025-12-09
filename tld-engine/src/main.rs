use axum::{
    extract::{Json, Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::{Serialize, Deserialize};
use sqlx::PgPool;
use std::sync::Arc;
use std::collections::HashMap;
use tracing::info;

mod models;
mod config;
mod registry;

use models::*;
use config::*;
use registry::*;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    tld_configs: HashMap<String, TLDConfig>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("tld_engine=debug,tower_http=debug")
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://unykorn:unykorn@localhost:5432/unykorn".to_string());

    info!("Connecting to database: {}", database_url);
    let db = PgPool::connect(&database_url).await?;

    // Load all TLD configurations
    info!("Loading TLD configurations...");
    let tld_configs = load_all_tld_configs().await?;
    info!("Loaded {} TLD configurations", tld_configs.len());

    let state = AppState {
        db,
        tld_configs,
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/tlds", get(list_tlds))
        .route("/api/:tld/config", get(get_tld_config))
        .route("/api/:tld/assets", get(list_assets))
        .route("/api/:tld/assets/:id", get(get_asset))
        .route("/api/:tld/mint", post(mint_asset))
        .route("/api/:tld/transfer", post(transfer_asset))
        .route("/api/:tld/search", get(search_assets))
        .route("/api/:tld/verify/:id", get(verify_asset))
        .route("/api/:tld/stats", get(get_tld_stats))
        .with_state(Arc::new(state));

    let addr = "0.0.0.0:3000";
    info!("🌐 TLD Engine API listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "tld-engine",
        "version": "0.1.0"
    }))
}

// ========== TLD MANAGEMENT ==========

async fn list_tlds(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<TLDInfo>>, StatusCode> {
    let tlds: Vec<TLDInfo> = state.tld_configs.values()
        .map(|config| TLDInfo {
            tld: config.tld.clone(),
            name: config.name.clone(),
            description: config.description.clone(),
            category: config.category.clone(),
            asset_count: 0, // Would query from DB
        })
        .collect();

    Ok(Json(tlds))
}

async fn get_tld_config(
    State(state): State<Arc<AppState>>,
    Path(tld): Path<String>,
) -> Result<Json<TLDConfig>, StatusCode> {
    let config = state.tld_configs.get(&tld)
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(config.clone()))
}

// ========== ASSET MANAGEMENT ==========

async fn list_assets(
    State(state): State<Arc<AppState>>,
    Path(tld): Path<String>,
    Query(params): Query<SearchAssetsQuery>,
) -> Result<Json<SearchAssetsResponse>, StatusCode> {
    validate_tld(&state, &tld)?;

    let assets = fetch_assets(&state.db, &tld, &params).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total = count_assets(&state.db, &tld, &params).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SearchAssetsResponse {
        assets,
        total,
        limit: params.limit.unwrap_or(50),
        offset: params.offset.unwrap_or(0),
    }))
}

async fn get_asset(
    State(state): State<Arc<AppState>>,
    Path((tld, asset_id)): Path<(String, String)>,
) -> Result<Json<Asset>, StatusCode> {
    validate_tld(&state, &tld)?;

    let asset = fetch_asset_by_id(&state.db, &tld, &asset_id).await
        .map_err(|_| StatusCode::NOT_FOUND)?;

    Ok(Json(asset))
}

async fn mint_asset(
    State(state): State<Arc<AppState>>,
    Path(tld): Path<String>,
    Json(req): Json<MintAssetRequest>,
) -> Result<Json<MintAssetResponse>, StatusCode> {
    let config = validate_tld(&state, &tld)?;

    // Validate metadata against schema
    validate_metadata(&config, &req.metadata)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    // Check compliance rules
    check_compliance(&config, &req.owner)
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?;

    // Mint the asset
    let asset_id = create_asset(&state.db, &tld, &req).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    info!("Minted asset {} in TLD {}", asset_id, tld);

    Ok(Json(MintAssetResponse {
        asset_id,
        tld: tld.clone(),
        owner: req.owner,
        status: AssetStatus::Active,
        transaction_hash: None,
    }))
}

async fn transfer_asset(
    State(state): State<Arc<AppState>>,
    Path(tld): Path<String>,
    Json(req): Json<TransferAssetRequest>,
) -> Result<Json<TransferAssetResponse>, StatusCode> {
    let config = validate_tld(&state, &tld)?;

    // Verify signature
    verify_signature(&req.from, &req.signature)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // Check transfer restrictions
    check_transfer_allowed(&config, &req.from, &req.to)
        .await
        .map_err(|_| StatusCode::FORBIDDEN)?;

    // Execute transfer
    let tx_hash = execute_transfer(&state.db, &tld, &req).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    info!("Transferred asset {} from {} to {}", req.asset_id, req.from, req.to);

    Ok(Json(TransferAssetResponse {
        asset_id: req.asset_id,
        from: req.from,
        to: req.to,
        transaction_hash: tx_hash,
        timestamp: chrono::Utc::now(),
    }))
}

async fn search_assets(
    State(state): State<Arc<AppState>>,
    Path(tld): Path<String>,
    Query(params): Query<SearchAssetsQuery>,
) -> Result<Json<SearchAssetsResponse>, StatusCode> {
    validate_tld(&state, &tld)?;

    let assets = search_assets_db(&state.db, &tld, &params).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let total = count_search_results(&state.db, &tld, &params).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SearchAssetsResponse {
        assets,
        total,
        limit: params.limit.unwrap_or(50),
        offset: params.offset.unwrap_or(0),
    }))
}

async fn verify_asset(
    State(state): State<Arc<AppState>>,
    Path((tld, asset_id)): Path<(String, String)>,
) -> Result<Json<AssetVerification>, StatusCode> {
    validate_tld(&state, &tld)?;

    let verification = verify_asset_authenticity(&state.db, &tld, &asset_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(verification))
}

async fn get_tld_stats(
    State(state): State<Arc<AppState>>,
    Path(tld): Path<String>,
) -> Result<Json<TLDStats>, StatusCode> {
    validate_tld(&state, &tld)?;

    let stats = fetch_tld_stats(&state.db, &tld).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(stats))
}

// ========== HELPER FUNCTIONS ==========

fn validate_tld<'a>(state: &'a AppState, tld: &str) -> Result<&'a TLDConfig, StatusCode> {
    state.tld_configs.get(tld)
        .ok_or(StatusCode::NOT_FOUND)
}

fn validate_metadata(config: &TLDConfig, metadata: &serde_json::Value) -> anyhow::Result<()> {
    // TODO: Implement schema validation
    Ok(())
}

async fn check_compliance(config: &TLDConfig, owner: &str) -> anyhow::Result<()> {
    // TODO: Implement compliance checks
    Ok(())
}

async fn check_transfer_allowed(config: &TLDConfig, from: &str, to: &str) -> anyhow::Result<()> {
    // TODO: Implement transfer restriction checks
    Ok(())
}

fn verify_signature(address: &str, signature: &str) -> anyhow::Result<()> {
    // TODO: Implement signature verification
    Ok(())
}

#[derive(Debug, Serialize)]
struct TLDInfo {
    tld: String,
    name: String,
    description: String,
    category: TLDCategory,
    asset_count: i64,
}
