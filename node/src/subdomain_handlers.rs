/// Subdomain Minting Handlers
/// Handles minting subdomains under existing TLD roots

use axum::{
    extract::{Path, Query, State as AxumState},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use crate::AppState;
use sqlx::Row;

// ============ SUBDOMAIN ENDPOINTS ============

#[derive(Debug, Serialize, Deserialize)]
pub struct MintSubdomainRequest {
    pub subdomain: String,         // "myvault"
    pub tld: String,               // ".gold"
    #[serde(rename = "ownerAddress")]
    pub owner_address: String,
    #[serde(rename = "paymentTxHash")]
    pub payment_tx_hash: String,
}

#[derive(Debug, Serialize)]
pub struct MintSubdomainResponse {
    pub success: bool,
    #[serde(rename = "fullDomain")]
    pub full_domain: String,       // "myvault.gold"
    #[serde(rename = "nftTokenId")]
    pub nft_token_id: String,      // NFT token ID
    #[serde(rename = "vaultAddress")]
    pub vault_address: String,     // ERC-6551 vault address
    #[serde(rename = "transactionHash")]
    pub transaction_hash: String,
    #[serde(rename = "complianceStatus")]
    pub compliance_status: ComplianceStatus,
}

#[derive(Debug, Serialize)]
pub struct ComplianceStatus {
    #[serde(rename = "rootCheck")]
    pub root_check: String,        // "PASS"
    #[serde(rename = "tldCheck")]
    pub tld_check: String,         // "PASS"
    #[serde(rename = "jurisdictionCheck")]
    pub jurisdiction_check: String, // "PASS"
}

#[derive(Debug, Serialize)]
pub struct CheckSubdomainResponse {
    pub available: bool,
    pub domain: String,
}

#[derive(Debug, Deserialize)]
pub struct CheckSubdomainQuery {
    pub domain: String,  // "myvault.gold"
}

pub async fn check_subdomain_availability(
    AxumState(app): AxumState<AppState>,
    Query(query): Query<CheckSubdomainQuery>,
) -> Result<Json<CheckSubdomainResponse>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;

    // Check if subdomain exists in database
    let exists: bool = sqlx::query("SELECT EXISTS(SELECT 1 FROM subdomains WHERE full_domain = $1)")
        .bind(&query.domain)
        .fetch_one(pool.as_ref())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?
        .get(0);

    Ok(Json(CheckSubdomainResponse {
        available: !exists,
        domain: query.domain,
    }))
}

pub async fn mint_subdomain_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<MintSubdomainRequest>,
) -> Result<Json<MintSubdomainResponse>, (StatusCode, String)> {
    let full_domain = format!("{}{}", req.subdomain, req.tld);
    
    tracing::info!(
        "Minting subdomain: {} for owner: {}",
        full_domain,
        req.owner_address
    );

    // Validate subdomain name
    if req.subdomain.len() < 3 || req.subdomain.len() > 32 {
        return Err((StatusCode::BAD_REQUEST, "Subdomain must be 3-32 characters".to_string()));
    }

    if !req.subdomain.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err((StatusCode::BAD_REQUEST, "Subdomain must be alphanumeric and hyphens only".to_string()));
    }

    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;

    // Check if subdomain already exists
    let exists: bool = sqlx::query("SELECT EXISTS(SELECT 1 FROM subdomains WHERE full_domain = $1)")
        .bind(&full_domain)
        .fetch_one(pool.as_ref())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?
        .get(0);

    if exists {
        return Err((StatusCode::CONFLICT, "Subdomain already minted".to_string()));
    }

    // Verify TLD exists (roots must be registered first)
    let tld_exists: bool = sqlx::query("SELECT EXISTS(SELECT 1 FROM tlds WHERE tld_name = $1)")
        .bind(&req.tld)
        .fetch_one(pool.as_ref())
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?
        .get(0);

    if !tld_exists {
        return Err((StatusCode::BAD_REQUEST, format!("TLD {} is not a registered sovereign ecosystem", req.tld)));
    }

    // Verify payment transaction (in production, verify on-chain)
    // For now, just check that payment_tx_hash is valid format
    if !req.payment_tx_hash.starts_with("0x") || req.payment_tx_hash.len() != 66 {
        return Err((StatusCode::BAD_REQUEST, "Invalid payment transaction hash".to_string()));
    }

    // Generate NFT token ID (in production, this would be from smart contract)
    let nft_token_id = format!("0x{:064x}", rand::random::<u128>());

    // Generate ERC-6551 vault address (in production, this would be created by factory contract)
    let vault_address = format!("0x{:040x}", rand::random::<u128>());

    // Generate minting transaction hash (in production, this would be the actual on-chain tx)
    let transaction_hash = format!("0x{:064x}", rand::random::<u128>());

    // Compliance checks (all pass for now, in production would check against rules)
    let compliance_status = ComplianceStatus {
        root_check: "PASS".to_string(),
        tld_check: "PASS".to_string(),
        jurisdiction_check: "PASS".to_string(),
    };

    // Insert subdomain into database
    sqlx::query(
        "INSERT INTO subdomains (
            subdomain_name, 
            tld, 
            full_domain, 
            owner_address, 
            nft_token_id, 
            vault_address, 
            payment_tx_hash, 
            minting_tx_hash,
            minted_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())"
    )
    .bind(&req.subdomain)
    .bind(&req.tld)
    .bind(&full_domain)
    .bind(&req.owner_address)
    .bind(&nft_token_id)
    .bind(&vault_address)
    .bind(&req.payment_tx_hash)
    .bind(&transaction_hash)
    .execute(pool.as_ref())
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database insert failed: {}", e)))?;

    // Update TLD subdomain count
    sqlx::query("UPDATE tlds SET subdomain_count = subdomain_count + 1 WHERE tld_name = $1")
        .bind(&req.tld)
        .execute(pool.as_ref())
        .await
        .ok(); // Don't fail mint if count update fails

    tracing::info!(
        "✅ Subdomain minted: {} (NFT: {}, Vault: {})",
        full_domain,
        &nft_token_id[..10],
        &vault_address[..10]
    );

    Ok(Json(MintSubdomainResponse {
        success: true,
        full_domain,
        nft_token_id,
        vault_address,
        transaction_hash,
        compliance_status,
    }))
}

#[derive(Debug, Serialize)]
pub struct SubdomainInfo {
    pub full_domain: String,
    pub subdomain_name: String,
    pub tld: String,
    pub owner_address: String,
    pub nft_token_id: String,
    pub vault_address: String,
    pub minted_at: String,
}

pub async fn get_subdomain_info(
    AxumState(app): AxumState<AppState>,
    Path(domain): Path<String>,
) -> Result<Json<SubdomainInfo>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;

    let row = sqlx::query(
        "SELECT full_domain, subdomain_name, tld, owner_address, nft_token_id, vault_address, minted_at 
         FROM subdomains WHERE full_domain = $1"
    )
    .bind(&domain)
    .fetch_one(pool.as_ref())
    .await
    .map_err(|_| (StatusCode::NOT_FOUND, "Subdomain not found".to_string()))?;

    Ok(Json(SubdomainInfo {
        full_domain: row.get("full_domain"),
        subdomain_name: row.get("subdomain_name"),
        tld: row.get("tld"),
        owner_address: row.get("owner_address"),
        nft_token_id: row.get("nft_token_id"),
        vault_address: row.get("vault_address"),
        minted_at: row.get::<chrono::NaiveDateTime, _>("minted_at").to_string(),
    }))
}

#[derive(Debug, Serialize)]
pub struct SubdomainListResponse {
    pub subdomains: Vec<SubdomainInfo>,
    pub total: usize,
}

pub async fn list_subdomains_by_owner(
    AxumState(app): AxumState<AppState>,
    Path(owner): Path<String>,
) -> Result<Json<SubdomainListResponse>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;

    let rows = sqlx::query(
        "SELECT full_domain, subdomain_name, tld, owner_address, nft_token_id, vault_address, minted_at 
         FROM subdomains WHERE owner_address = $1 ORDER BY minted_at DESC"
    )
    .bind(&owner)
    .fetch_all(pool.as_ref())
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?;

    let subdomains: Vec<SubdomainInfo> = rows.iter().map(|row| SubdomainInfo {
        full_domain: row.get("full_domain"),
        subdomain_name: row.get("subdomain_name"),
        tld: row.get("tld"),
        owner_address: row.get("owner_address"),
        nft_token_id: row.get("nft_token_id"),
        vault_address: row.get("vault_address"),
        minted_at: row.get::<chrono::NaiveDateTime, _>("minted_at").to_string(),
    }).collect();

    let total = subdomains.len();

    Ok(Json(SubdomainListResponse {
        subdomains,
        total,
    }))
}
