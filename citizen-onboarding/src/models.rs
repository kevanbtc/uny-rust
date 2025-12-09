use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

// ========== ONBOARDING MODELS ==========

#[derive(Debug, Deserialize)]
pub struct StartOnboardingRequest {
    pub full_domain: String,         // bob.land
    pub wallet_address: String,      // 0xBob123...
    pub erc6551_vault: String,       // ERC-6551 vault address
    pub jurisdiction: String,        // New York, Dubai, etc.
    pub email: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct StartOnboardingResponse {
    pub citizen_id: String,
    pub full_domain: String,
    pub next_step: String,
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct UploadDocumentRequest {
    pub document_type: String,       // deed, appraisal, kyc, etc.
    pub document_data: Vec<u8>,      // Raw file data
    pub description: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UploadDocumentResponse {
    pub ipfs_hash: String,
    pub status: String,
    pub next_step: String,
}

#[derive(Debug, Deserialize)]
pub struct SignAgreementRequest {
    pub agreement_type: String,      // TOS, RWA_TOKENIZATION, etc.
    pub signature_type: String,      // digital, voice, biometric
    pub signature_data: Vec<u8>,     // Signature bytes or voice hash
    pub ip_address: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SignAgreementResponse {
    pub agreement_id: i32,
    pub status: String,
    pub legally_binding: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct VoiceSignatureRequest {
    pub phrase: String,              // What they said
    pub audio_base64: String,        // Base64-encoded audio file
    pub context: String,             // What they're signing
}

#[derive(Debug, Serialize)]
pub struct VoiceSignatureResponse {
    pub signature_id: String,
    pub audio_ipfs_hash: String,
    pub voiceprint_hash: String,
    pub legally_binding: bool,
    pub verified: bool,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CompleteOnboardingResponse {
    pub citizen_id: String,
    pub status: String,
    pub message: String,
    pub dashboard_url: String,
}

// ========== DASHBOARD MODELS ==========

#[derive(Debug, Serialize)]
pub struct CitizenDashboard {
    pub citizen_id: String,
    pub full_domain: String,
    pub wallet_address: String,
    pub erc6551_vault: String,
    pub total_assets_usd: i64,
    pub balances: Vec<TokenBalance>,
    pub assets: Vec<CitizenAsset>,
    pub recent_revenue: Vec<RevenueEntry>,
    pub unread_messages: i32,
    pub unread_notifications: i32,
    pub ai_assistant: AIAssistantInfo,
}

#[derive(Debug, Serialize)]
pub struct TokenBalance {
    pub symbol: String,
    pub balance: i64,
    pub value_usd: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct CitizenAsset {
    pub asset_id: i32,
    pub asset_type: String,
    pub asset_identifier: String,
    pub quantity: i64,
    pub current_value_usd: i64,
    pub ipfs_documentation: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct RevenueEntry {
    pub source: String,
    pub amount: i64,
    pub currency: String,
    pub period_end: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct AIAssistantInfo {
    pub assistant_name: String,
    pub status: String,
    pub last_interaction: Option<DateTime<Utc>>,
}

// ========== MESSAGING MODELS ==========

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct CitizenMessage {
    pub message_id: i32,
    pub from_citizen: String,
    pub to_citizen: String,
    pub subject: Option<String>,
    pub body: String,
    pub read_status: bool,
    pub sent_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    pub to_citizen: String,
    pub subject: Option<String>,
    pub body: String,
    pub attachments: Option<Vec<String>>,  // IPFS hashes
}

#[derive(Debug, Serialize)]
pub struct SendMessageResponse {
    pub message_id: i32,
    pub status: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct CitizenNotification {
    pub notification_id: i32,
    pub notification_type: String,
    pub title: String,
    pub body: String,
    pub action_url: Option<String>,
    pub read_status: bool,
    pub created_at: DateTime<Utc>,
}
