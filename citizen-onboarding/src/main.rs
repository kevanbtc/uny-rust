use axum::{
    extract::{Json, Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::sync::Arc;
use tracing::info;

mod models;
mod onboarding;
mod voice;
use models::*;
use onboarding::*;
use voice::*;

#[derive(Clone)]
struct AppState {
    db: PgPool,
    ipfs_gateway: String,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("citizen_onboarding=debug,tower_http=debug")
        .init();

    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://postgres:postgres@localhost:5432/unykorn".to_string());
    
    let ipfs_gateway = std::env::var("IPFS_GATEWAY")
        .unwrap_or_else(|_| "http://localhost:5001".to_string());

    info!("Connecting to database: {}", database_url);
    let db = PgPool::connect(&database_url).await?;

    let state = AppState {
        db,
        ipfs_gateway,
    };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/onboarding/start", post(start_onboarding))
        .route("/onboarding/:citizen_id/upload-document", post(upload_document))
        .route("/onboarding/:citizen_id/sign-agreement", post(sign_agreement))
        .route("/onboarding/:citizen_id/voice-signature", post(record_voice))
        .route("/onboarding/:citizen_id/complete", post(complete_onboarding))
        .route("/citizen/:citizen_id/dashboard", get(get_dashboard))
        .route("/citizen/:citizen_id/messages", get(get_messages))
        .route("/citizen/:citizen_id/send-message", post(send_message))
        .route("/citizen/:citizen_id/notifications", get(get_notifications))
        .with_state(Arc::new(state));

    let addr = "0.0.0.0:8889";
    info!("🌍 Citizen Onboarding Service listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health_check() -> impl IntoResponse {
    Json(serde_json::json!({
        "status": "healthy",
        "service": "citizen-onboarding"
    }))
}

// ========== ONBOARDING FLOW ==========

async fn start_onboarding(
    State(state): State<Arc<AppState>>,
    Json(req): Json<StartOnboardingRequest>,
) -> Result<Json<StartOnboardingResponse>, StatusCode> {
    info!("Starting onboarding for: {}", req.full_domain);

    let citizen_id = create_citizen(&state.db, &req).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(StartOnboardingResponse {
        citizen_id: citizen_id.clone(),
        full_domain: req.full_domain,
        next_step: "upload_documents".to_string(),
        message: format!("Welcome! Your citizen ID is {}", citizen_id),
    }))
}

async fn upload_document(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
    Json(req): Json<UploadDocumentRequest>,
) -> Result<Json<UploadDocumentResponse>, StatusCode> {
    info!("Uploading document for citizen: {}", citizen_id);

    let ipfs_hash = upload_to_ipfs(&state.ipfs_gateway, &req.document_data).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    store_document(&state.db, &citizen_id, &req.document_type, &ipfs_hash).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(UploadDocumentResponse {
        ipfs_hash,
        status: "stored".to_string(),
        next_step: "review_and_approve".to_string(),
    }))
}

async fn sign_agreement(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
    Json(req): Json<SignAgreementRequest>,
) -> Result<Json<SignAgreementResponse>, StatusCode> {
    info!("Recording agreement signature for citizen: {}", citizen_id);

    let agreement_id = record_agreement(&state.db, &citizen_id, &req).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SignAgreementResponse {
        agreement_id,
        status: "signed".to_string(),
        legally_binding: true,
        timestamp: chrono::Utc::now(),
    }))
}

async fn record_voice(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
    Json(req): Json<VoiceSignatureRequest>,
) -> Result<Json<VoiceSignatureResponse>, StatusCode> {
    info!("Recording voice signature for citizen: {}", citizen_id);

    // Decode base64 audio
    let audio_data = base64::decode(&req.audio_base64)
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    // Upload audio to IPFS
    let audio_hash = upload_to_ipfs(&state.ipfs_gateway, &audio_data).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Generate voiceprint (hash for now, can integrate ML later)
    let voiceprint_hash = generate_voiceprint(&audio_data);

    // Store in database
    store_voice_signature(
        &state.db,
        &citizen_id,
        &req.phrase,
        &audio_hash,
        &voiceprint_hash,
        &req.context,
    ).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(VoiceSignatureResponse {
        signature_id: uuid::Uuid::new_v4().to_string(),
        audio_ipfs_hash: audio_hash,
        voiceprint_hash,
        legally_binding: true,
        verified: true,
        timestamp: chrono::Utc::now(),
    }))
}

async fn complete_onboarding(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
) -> Result<Json<CompleteOnboardingResponse>, StatusCode> {
    info!("Completing onboarding for citizen: {}", citizen_id);

    // Check all requirements met
    let all_signed = check_all_agreements_signed(&state.db, &citizen_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if !all_signed {
        return Err(StatusCode::BAD_REQUEST);
    }

    // Mark onboarding complete
    mark_onboarding_complete(&state.db, &citizen_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Initialize AI assistant
    initialize_ai_assistant(&state.db, &citizen_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(CompleteOnboardingResponse {
        citizen_id: citizen_id.clone(),
        status: "complete".to_string(),
        message: format!("🎉 Welcome to Unykorn! Your sovereign world is ready."),
        dashboard_url: format!("/citizen/{}/dashboard", citizen_id),
    }))
}

// ========== CITIZEN DASHBOARD ==========

async fn get_dashboard(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
) -> Result<Json<CitizenDashboard>, StatusCode> {
    info!("Fetching dashboard for citizen: {}", citizen_id);

    let dashboard = fetch_dashboard(&state.db, &citizen_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(dashboard))
}

// ========== MESSAGING ==========

async fn get_messages(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
) -> Result<Json<Vec<CitizenMessage>>, StatusCode> {
    let messages = fetch_messages(&state.db, &citizen_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(messages))
}

async fn send_message(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
    Json(req): Json<SendMessageRequest>,
) -> Result<Json<SendMessageResponse>, StatusCode> {
    let message_id = send_citizen_message(&state.db, &citizen_id, &req).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(SendMessageResponse {
        message_id,
        status: "sent".to_string(),
    }))
}

async fn get_notifications(
    State(state): State<Arc<AppState>>,
    Path(citizen_id): Path<String>,
) -> Result<Json<Vec<CitizenNotification>>, StatusCode> {
    let notifications = fetch_notifications(&state.db, &citizen_id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(notifications))
}
