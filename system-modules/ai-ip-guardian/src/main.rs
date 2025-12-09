// AI IP Guardian - HTTP Server
// Layer-0 Constitutional Enforcement API
//
// This server runs alongside your L1 node and enforces IP protection
// at the constitutional level - nothing deploys without certification.

use ai_ip_guardian::{
    AIIPGuardian, GuardianConfig, EnforcementMode, CodeChange, ChangeType,
};
use axum::{
    extract::{State, Json},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

type SharedGuardian = Arc<RwLock<AIIPGuardian>>;

#[derive(Debug, Serialize)]
struct ApiResponse<T> {
    success: bool,
    data: Option<T>,
    error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct DetectChangeRequest {
    module_path: String,
    change_type: String,
    files_affected: Vec<String>,
    author: String,
}

#[derive(Debug, Deserialize)]
struct CertifyChangeRequest {
    change_hash: String,
    sovereign_signature: String,
}

#[derive(Debug, Serialize)]
struct HealthResponse {
    status: String,
    enforcement_mode: String,
    certifications_issued: usize,
    uptime_seconds: u64,
}

#[tokio::main]
async fn main() {
    // Initialize logging
    env_logger::init();
    
    log::info!("🤖 AI IP GUARDIAN STARTING - Constitutional Layer-0 Enforcement");
    
    // Load configuration
    let config = GuardianConfig {
        enforcement_mode: EnforcementMode::Absolute,
        sovereign_key: std::env::var("SOVEREIGN_PUBLIC_KEY")
            .unwrap_or_else(|_| {
                log::warn!("SOVEREIGN_PUBLIC_KEY not set, using test key");
                "0000000000000000000000000000000000000000000000000000000000000000".to_string()
            }),
        guardian_key_path: std::env::var("GUARDIAN_KEY_PATH")
            .unwrap_or_else(|_| "./data/guardian.key".to_string()),
        ipfs_gateway: std::env::var("IPFS_GATEWAY")
            .unwrap_or_else(|_| "http://localhost:5001".to_string()),
        arweave_gateway: std::env::var("ARWEAVE_GATEWAY")
            .unwrap_or_else(|_| "https://arweave.net".to_string()),
        certificate_contract: std::env::var("CERTIFICATE_CONTRACT")
            .unwrap_or_else(|_| "0x0000000000000000000000000000000000000000".to_string()),
        critical_patterns: vec![
            "consensus".to_string(),
            "vm".to_string(),
            "ledger".to_string(),
            "state".to_string(),
            "contracts/src".to_string(),
            "system-modules".to_string(),
        ],
    };
    
    log::info!("⚙️  Enforcement Mode: {:?}", config.enforcement_mode);
    log::info!("🔐 Certificate Contract: {}", config.certificate_contract);
    log::info!("🛡️  Critical Patterns: {}", config.critical_patterns.len());
    
    // Create guardian
    let guardian = match AIIPGuardian::new(config) {
        Ok(g) => {
            log::info!("✅ AI Guardian initialized successfully");
            Arc::new(RwLock::new(g))
        }
        Err(e) => {
            log::error!("❌ Failed to initialize AI Guardian: {}", e);
            std::process::exit(1);
        }
    };
    
    // Build router
    let app = Router::new()
        .route("/", get(root))
        .route("/health", get(health))
        .route("/detect", post(detect_change))
        .route("/certify", post(certify_change))
        .route("/status", get(status))
        .layer(CorsLayer::permissive())
        .with_state(guardian);
    
    // Start server
    let addr = "127.0.0.1:9001";
    log::info!("🚀 AI IP Guardian listening on http://{}", addr);
    log::info!("📡 Endpoints:");
    log::info!("   GET  /health  - Health check");
    log::info!("   POST /detect  - Detect code change");
    log::info!("   POST /certify - Certify change with signatures");
    log::info!("   GET  /status  - Guardian status");
    log::info!("");
    log::info!("🛡️  Constitutional IP enforcement is ACTIVE");
    log::info!("⚠️  All code changes will be monitored and blocked until certified");
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Unykorn AI IP Guardian - Constitutional Layer-0 Enforcement\n\
    Endpoints:\n\
    - GET  /health  - Health check\n\
    - POST /detect  - Detect code change\n\
    - POST /certify - Certify change\n\
    - GET  /status  - Guardian status"
}

async fn health(State(guardian): State<SharedGuardian>) -> impl IntoResponse {
    let guard = guardian.read().await;
    
    Json(ApiResponse {
        success: true,
        data: Some(HealthResponse {
            status: "operational".to_string(),
            enforcement_mode: "Absolute".to_string(),
            certifications_issued: 0,
            uptime_seconds: 0,
        }),
        error: None,
    })
}

async fn detect_change(
    State(guardian): State<SharedGuardian>,
    Json(req): Json<DetectChangeRequest>,
) -> impl IntoResponse {
    let mut guard = guardian.write().await;
    
    // Parse change type
    let change_type = match req.change_type.as_str() {
        "NewModule" => ChangeType::NewModule,
        "ModuleUpdate" => ChangeType::ModuleUpdate,
        "ContractDeploy" => ChangeType::ContractDeploy,
        "RustService" => ChangeType::RustService,
        "ComplianceRule" => ChangeType::ComplianceRule,
        "TLDUpdate" => ChangeType::TLDUpdate,
        "JurisdictionUpdate" => ChangeType::JurisdictionUpdate,
        "GovernanceEvent" => ChangeType::GovernanceEvent,
        "ChainUpgrade" => ChangeType::ChainUpgrade,
        "DashboardUpdate" => ChangeType::DashboardUpdate,
        _ => ChangeType::ModuleUpdate,
    };
    
    // Generate hash for this change
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(req.module_path.as_bytes());
    hasher.update(chrono::Utc::now().timestamp().to_string().as_bytes());
    let hash = format!("{:x}", hasher.finalize());
    
    let change = CodeChange {
        module_path: req.module_path.clone(),
        change_type,
        files_affected: req.files_affected.clone(),
        timestamp: chrono::Utc::now().timestamp(),
        author: req.author,
        hash: hash.clone(),
    };
    
    match guard.detect_change(change).await {
        Ok(_) => {
            Json(ApiResponse {
                success: true,
                data: Some(serde_json::json!({
                    "change_hash": hash,
                    "status": "allowed",
                    "message": "Change allowed (certification recommended)"
                })),
                error: None,
            })
        }
        Err(e) => {
            Json(ApiResponse {
                success: false,
                data: Some(serde_json::json!({
                    "change_hash": hash,
                    "status": "blocked",
                    "message": e
                })),
                error: Some(e),
            })
        }
    }
}

async fn certify_change(
    State(guardian): State<SharedGuardian>,
    Json(req): Json<CertifyChangeRequest>,
) -> impl IntoResponse {
    let mut guard = guardian.write().await;
    
    match guard.certify_change(&req.change_hash, &req.sovereign_signature).await {
        Ok(certification) => {
            Json(ApiResponse {
                success: true,
                data: Some(certification),
                error: None,
            })
        }
        Err(e) => {
            (
                StatusCode::FORBIDDEN,
                Json(ApiResponse::<()> {
                    success: false,
                    data: None,
                    error: Some(e),
                })
            ).into_response()
        }
    }
}

async fn status(State(guardian): State<SharedGuardian>) -> impl IntoResponse {
    let guard = guardian.read().await;
    
    Json(ApiResponse {
        success: true,
        data: Some(serde_json::json!({
            "enforcement_mode": "Absolute",
            "monitored_changes": 0,
            "certifications_issued": 0,
            "uptime": "online"
        })),
        error: None,
    })
}
