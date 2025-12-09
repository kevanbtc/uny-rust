/// TLD Registry, Affiliate, RWA, and PoF API Handlers
/// Handles all unified sovereign platform endpoints

use axum::{
    extract::{Path, State as AxumState},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use crate::AppState;
use anyhow::Result;
use sqlx::Row;

// ============ TLD ENDPOINTS ============

#[derive(Debug, Serialize, Deserialize)]
pub struct MintTLDRequest {
    pub tld_name: String,
    pub owner_address: String,
    pub tier: u8, // 0=Standard, 1=Professional, 2=Premium
    pub payment_method: String, // "credits" or "stripe"
    pub referrer_address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MintTLDResponse {
    pub success: bool,
    pub tld_name: String,
    pub token_id: u64,
    pub certificate_token_id: u64,
    pub vault_account: String,
    pub subdomain_quota: u32,
    pub ipfs_hash: Option<String>,
    pub tx_hash: Option<String>,
}

pub async fn mint_tld_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<MintTLDRequest>,
) -> Result<Json<MintTLDResponse>, (StatusCode, String)> {
    tracing::info!("Minting TLD: {} for {}", req.tld_name, req.owner_address);
    
    // Validate TLD name
    if req.tld_name.len() < 2 || req.tld_name.len() > 20 {
        return Err((StatusCode::BAD_REQUEST, "TLD must be 2-20 characters".to_string()));
    }
    
    if req.tier > 2 {
        return Err((StatusCode::BAD_REQUEST, "Invalid tier (must be 0, 1, or 2)".to_string()));
    }
    
    // Check if TLD already exists
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    let exists: bool = sqlx::query("SELECT EXISTS(SELECT 1 FROM tlds WHERE tld_name = $1)")
        .bind(&req.tld_name)
        .fetch_one(pool.as_ref())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?
        .get(0);
    
    if exists {
        return Err((StatusCode::CONFLICT, "TLD already minted".to_string()));
    }
    
    // Get tier pricing
    let (subdomain_quota, price_credits) = match req.tier {
        0 => (500, 49900),    // Standard: $499
        1 => (2000, 299900),  // Professional: $2,999
        2 => (5000, 999900),  // Premium: $9,999
        _ => return Err((StatusCode::BAD_REQUEST, "Invalid tier".to_string())),
    };
    
    // Handle payment
    if req.payment_method == "credits" {
        // Consume credits
        let mut credit_ledger = app.credit_ledger.lock().await;
        credit_ledger.consume_credits(
            &req.owner_address,
            price_credits,
            "tld_mint",
            &req.tld_name,
            &format!("{{\"tier\":{}}}", req.tier),
        ).map_err(|e| (StatusCode::PAYMENT_REQUIRED, format!("Credit consumption failed: {}", e)))?;
    } else {
        // Stripe payment (handled by frontend, just verify)
        // In production, verify Stripe payment intent here
    }
    
    // Generate token IDs
    let token_id = rand::random::<u64>();
    let certificate_token_id = rand::random::<u64>();
    let vault_account = format!("0x{:040x}", rand::random::<u128>());
    
    // Generate certificate with OpenAI
    let openai = app.openai_service.lock().await;
    let cert_text = openai.generate_certificate_text(&req.tld_name, &req.owner_address, req.tier)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Certificate generation failed: {}", e)))?;
    
    // TODO: Upload certificate to IPFS and get hash
    let ipfs_hash = format!("Qm{}", "placeholder_hash");
    
    // Insert into database
    sqlx::query(
        "INSERT INTO tlds (tld_name, owner_address, tier, token_id, certificate_token_id, vault_account, subdomain_quota, subdomain_count, ipfs_hash) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, 0, $8)"
    )
    .bind(&req.tld_name)
    .bind(&req.owner_address)
    .bind(req.tier as i16)
    .bind(token_id as i64)
    .bind(certificate_token_id as i64)
    .bind(&vault_account)
    .bind(subdomain_quota as i32)
    .bind(&ipfs_hash)
    .execute(pool.as_ref())
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database insert failed: {}", e)))?;
    
    // Register affiliate purchase if referrer provided
    if let Some(ref referrer) = req.referrer_address {
        let affiliate_engine = app.affiliate_engine.lock().await;
        let price_usd = (price_credits as f64) / 100.0;
        affiliate_engine.register_purchase(
            &req.owner_address,
            referrer,
            price_usd,
            "TLD",
        ).await.ok(); // Don't fail mint if affiliate fails
    }
    
    tracing::info!("✅ TLD minted: {} (token_id: {})", req.tld_name, token_id);
    
    Ok(Json(MintTLDResponse {
        success: true,
        tld_name: req.tld_name,
        token_id,
        certificate_token_id,
        vault_account,
        subdomain_quota,
        ipfs_hash: Some(ipfs_hash),
        tx_hash: None, // Set when smart contract interaction is added
    }))
}

#[derive(Debug, Serialize)]
pub struct TLDInfo {
    pub tld_name: String,
    pub owner_address: String,
    pub tier: u8,
    pub subdomain_quota: u32,
    pub subdomain_count: u32,
    pub vault_account: String,
    pub ipfs_hash: Option<String>,
    pub fractionalized: bool,
}

pub async fn get_available_tlds_handler(
    AxumState(app): AxumState<AppState>,
) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    let pool = &app.db_pool;
    
    // Return list of popular TLDs that are still available
    let popular_tlds = vec![
        "agent", "ai", "bot", "chain", "crypto", "dao", "defi", "dev",
        "eth", "finance", "meta", "nft", "protocol", "smart", "token", "web3",
    ];
    
    let mut available = Vec::new();
    
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    
    for tld in popular_tlds {
        let exists: bool = sqlx::query("SELECT EXISTS(SELECT 1 FROM tlds WHERE tld_name = $1)")
            .bind(tld)
            .fetch_one(pool.as_ref())
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?
            .get(0);
        
        if !exists {
            available.push(tld.to_string());
        }
    }
    
    Ok(Json(available))
}

pub async fn get_tld_config_handler(
    AxumState(app): AxumState<AppState>,
    Path(tld_name): Path<String>,
) -> Result<Json<TLDInfo>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    
    let row = sqlx::query(
        "SELECT tld_name, owner_address, tier, subdomain_quota, subdomain_count, vault_account, ipfs_hash, fractionalized 
         FROM tlds WHERE tld_name = $1"
    )
    .bind(&tld_name)
    .fetch_one(pool.as_ref())
    .await
    .map_err(|_| (StatusCode::NOT_FOUND, "TLD not found".to_string()))?;
    
    Ok(Json(TLDInfo {
        tld_name: row.get("tld_name"),
        owner_address: row.get("owner_address"),
        tier: row.get::<i16, _>("tier") as u8,
        subdomain_quota: row.get::<i32, _>("subdomain_quota") as u32,
        subdomain_count: row.get::<i32, _>("subdomain_count") as u32,
        vault_account: row.get("vault_account"),
        ipfs_hash: row.get("ipfs_hash"),
        fractionalized: row.get("fractionalized"),
    }))
}

// ============ AFFILIATE ENDPOINTS ============

#[derive(Debug, Serialize)]
pub struct AffiliateStats {
    pub address: String,
    pub total_referrals: u32,
    pub total_earnings: f64,
    pub pending_payout: f64,
    pub rank: String,
    pub level: u8,
}

pub async fn get_affiliate_stats_handler(
    AxumState(app): AxumState<AppState>,
    Path(address): Path<String>,
) -> Result<Json<AffiliateStats>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    
    let row = sqlx::query(
        "SELECT address, total_referrals, total_earnings, pending_payout, rank, level 
         FROM affiliates WHERE address = $1"
    )
    .bind(&address)
    .fetch_one(pool.as_ref())
    .await
    .map_err(|_| (StatusCode::NOT_FOUND, "Affiliate not found".to_string()))?;
    
    Ok(Json(AffiliateStats {
        address: row.get("address"),
        total_referrals: row.get::<i32, _>("total_referrals") as u32,
        total_earnings: row.get::<rust_decimal::Decimal, _>("total_earnings").to_string().parse().unwrap_or(0.0),
        pending_payout: row.get::<rust_decimal::Decimal, _>("pending_payout").to_string().parse().unwrap_or(0.0),
        rank: row.get("rank"),
        level: row.get::<i32, _>("level") as u8,
    }))
}

// ============ RWA ENDPOINTS ============

#[derive(Debug, Serialize, Deserialize)]
pub struct MintRWARequest {
    pub owner_address: String,
    pub asset_type: String, // RealEstate, IntellectualProperty, Commodity, BusinessEquity, Art
    pub name: String,
    pub description: String,
    pub estimated_value: f64,
    pub document_paths: Vec<String>, // Paths to uploaded files
}

#[derive(Debug, Serialize)]
pub struct MintRWAResponse {
    pub success: bool,
    pub token_id: u64,
    pub ipfs_documents: Vec<String>,
    pub verified: bool,
}

pub async fn mint_rwa_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<MintRWARequest>,
) -> Result<Json<MintRWAResponse>, (StatusCode, String)> {
    tracing::info!("Minting RWA: {} for {}", req.name, req.owner_address);
    
    // Consume credits (4,900 credits = $49)
    let mut credit_ledger = app.credit_ledger.lock().await;
    credit_ledger.consume_credits(
        &req.owner_address,
        4900,
        "rwa_mint",
        &req.name,
        &format!("{{\"asset_type\":\"{}\"}}", req.asset_type),
    ).map_err(|e| (StatusCode::PAYMENT_REQUIRED, format!("Credit consumption failed: {}", e)))?;
    
    // TODO: Upload documents to IPFS
    let ipfs_documents = vec![format!("Qm{}", "placeholder_doc_hash")];
    
    // Generate token ID
    let token_id = rand::random::<u64>();
    
    // Insert into database
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    sqlx::query(
        "INSERT INTO rwa_assets (token_id, owner_address, asset_type, name, description, estimated_value, ipfs_documents, verified) 
         VALUES ($1, $2, $3, $4, $5, $6, $7, false)"
    )
    .bind(token_id as i64)
    .bind(&req.owner_address)
    .bind(&req.asset_type)
    .bind(&req.name)
    .bind(&req.description)
    .bind(req.estimated_value)
    .bind(serde_json::to_value(&ipfs_documents).unwrap())
    .execute(pool.as_ref())
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database insert failed: {}", e)))?;
    
    tracing::info!("✅ RWA minted: {} (token_id: {})", req.name, token_id);
    
    Ok(Json(MintRWAResponse {
        success: true,
        token_id,
        ipfs_documents,
        verified: false,
    }))
}

// ============ PoF ENDPOINTS ============

#[derive(Debug, Serialize, Deserialize)]
pub struct GeneratePoFRequest {
    pub owner_address: String,
    pub amount_usd: f64,
    pub asset_type: String,
    pub validity_hours: u32, // 1, 24, or 168 (7 days)
}

#[derive(Debug, Serialize)]
pub struct GeneratePoFResponse {
    pub success: bool,
    pub cert_id: String,
    pub flash_wallet_address: String,
    pub ipfs_hash: String,
    pub expires_at: String,
    pub pdf_url: Option<String>,
}

pub async fn generate_pof_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<GeneratePoFRequest>,
) -> Result<Json<GeneratePoFResponse>, (StatusCode, String)> {
    tracing::info!("Generating PoF: ${} for {}", req.amount_usd, req.owner_address);
    
    // Consume credits (4,900 credits = $49)
    let mut credit_ledger = app.credit_ledger.lock().await;
    credit_ledger.consume_credits(
        &req.owner_address,
        4900,
        "pof_generate",
        &format!("${}", req.amount_usd),
        &format!("{{\"asset_type\":\"{}\",\"validity_hours\":{}}}", req.asset_type, req.validity_hours),
    ).map_err(|e| (StatusCode::PAYMENT_REQUIRED, format!("Credit consumption failed: {}", e)))?;
    
    // Generate cert ID and flash wallet
    let cert_id = format!("POF-{:016x}", rand::random::<u64>());
    let flash_wallet = format!("0x{:040x}", rand::random::<u128>());
    
    // Calculate expiry
    let expires_at = chrono::Utc::now() + chrono::Duration::hours(req.validity_hours as i64);
    
    // Generate certificate description with OpenAI
    let openai = app.openai_service.lock().await;
    let description = openai.generate_pof_description(req.amount_usd, &req.asset_type)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Certificate generation failed: {}", e)))?;
    
    // TODO: Generate PDF and upload to IPFS
    let ipfs_hash = format!("Qm{}", "placeholder_pof_hash");
    
    // Insert into database
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    sqlx::query(
        "INSERT INTO pof_certificates (cert_id, owner_address, flash_wallet_address, amount_usd, asset_type, expires_at, ipfs_hash) 
         VALUES ($1, $2, $3, $4, $5, $6, $7)"
    )
    .bind(&cert_id)
    .bind(&req.owner_address)
    .bind(&flash_wallet)
    .bind(req.amount_usd)
    .bind(&req.asset_type)
    .bind(expires_at.naive_utc())
    .bind(&ipfs_hash)
    .execute(pool.as_ref())
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database insert failed: {}", e)))?;
    
    tracing::info!("✅ PoF generated: {} (expires: {})", cert_id, expires_at);
    
    Ok(Json(GeneratePoFResponse {
        success: true,
        cert_id,
        flash_wallet_address: flash_wallet,
        ipfs_hash,
        expires_at: expires_at.to_rfc3339(),
        pdf_url: None, // TODO: Return IPFS gateway URL
    }))
}
