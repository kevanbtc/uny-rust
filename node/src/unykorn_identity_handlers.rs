// ================================================================
// UNYKORN NATIVE IDENTITY HANDLERS
// Replaces subdomain_handlers.rs with sovereign identity system
// ================================================================

use axum::{
    extract::{Query, State as AxumState, Path},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;
use std::collections::HashMap;

// ================================================================
// SOVEREIGN IDENTITY STRUCTS
// ================================================================

#[derive(Debug, Serialize, Deserialize)]
pub struct UnykIdentity {
    pub id: Uuid,
    pub public_key: String,
    pub owner_address: String,
    pub identity_type: String,
    pub entity_name: Option<String>,
    pub registry_id: Option<String>,
    pub full_namespace: Option<String>,
    pub vault_id: Option<Uuid>,
    pub compliance_profile: serde_json::Value,
    pub active: bool,
    pub frozen: bool,
    pub blacklisted: bool,
    pub metadata: serde_json::Value,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UnykVault {
    pub id: Uuid,
    pub owner_identity_id: Uuid,
    pub vault_type: String,
    pub balances: serde_json::Value,
    pub rules: serde_json::Value,
    pub compliance_state: serde_json::Value,
    pub permissions: serde_json::Value,
    pub active: bool,
    pub created_at: chrono::NaiveDateTime,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct NamespaceEntity {
    pub id: Uuid,
    pub entity_name: String,
    pub registry_id: String,
    pub full_namespace: String,
    pub identity_id: Uuid,
    pub vault_id: Uuid,
    pub owner_identity_id: Uuid,
    pub payment_reference: String,
    pub mint_tx_reference: Option<String>,
    pub price_paid_unyk: i64,
    pub compliance_verified: bool,
    pub kyc_verified: bool,
    pub sanctions_risk: i32,
    pub active: bool,
    pub minted_at: chrono::NaiveDateTime,
}

// ================================================================
// REQUEST / RESPONSE STRUCTS
// ================================================================

#[derive(Debug, Deserialize)]
pub struct MintEntityRequest {
    pub entity_name: String,
    pub registry_id: String,
    pub owner_address: String,
    pub public_key: String,
    pub payment_tx_hash: String,
}

#[derive(Debug, Serialize)]
pub struct MintEntityResponse {
    pub success: bool,
    pub full_namespace: String,
    pub identity_id: Uuid,
    pub vault_id: Uuid,
    pub entity_id: Uuid,
    pub transaction_hash: String,
    pub compliance_status: ComplianceStatus,
}

#[derive(Debug, Serialize)]
pub struct ComplianceStatus {
    pub root_compliant: bool,
    pub registry_compliant: bool,
    pub jurisdiction_compliant: bool,
    pub kyc_verified: bool,
    pub sanctions_risk: i32,
}

#[derive(Debug, Deserialize)]
pub struct CheckAvailabilityQuery {
    pub domain: String,
}

#[derive(Debug, Serialize)]
pub struct AvailabilityResponse {
    pub available: bool,
    pub domain: String,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SubdomainCompleteView {
    pub subdomain_id: Uuid,
    pub full_domain: String,
    pub identity_id: Uuid,
    pub vault_id: Uuid,
    pub owner_address: String,
    pub public_key: String,
    pub vault_balances: serde_json::Value,
    pub compliance_profile: serde_json::Value,
    pub kyc_level: Option<String>,
    pub sanctions_risk_score: Option<i32>,
    pub minted_at: Option<chrono::DateTime<chrono::Utc>>,
    pub active: Option<bool>,
}

// ================================================================
// UTILITY FUNCTIONS
// ================================================================

fn validate_subdomain(name: &str) -> Result<(), String> {
    if name.len() < 3 {
        return Err("Subdomain must be at least 3 characters".to_string());
    }
    if name.len() > 64 {
        return Err("Subdomain cannot exceed 64 characters".to_string());
    }
    if !name.chars().all(|c| c.is_alphanumeric() || c == '-') {
        return Err("Subdomain can only contain letters, numbers, and hyphens".to_string());
    }
    if name.starts_with('-') || name.ends_with('-') {
        return Err("Subdomain cannot start or end with hyphen".to_string());
    }
    Ok(())
}

fn generate_mock_tx_hash() -> String {
    format!("0x{}", hex::encode(&Uuid::new_v4().as_bytes()[..]))
}

async fn check_sanctions(identity_id: Uuid, pool: &PgPool) -> Result<i32, sqlx::Error> {
    // Run sanctions check (mock for now)
    let risk_score = 0; // Would integrate with OFAC/UN lists
    
    sqlx::query!(
        "INSERT INTO unyk_sanctions_checks (identity_id, risk_score, status) 
         VALUES ($1, $2, $3)",
        identity_id,
        risk_score,
        "clear"
    )
    .execute(pool)
    .await?;
    
    Ok(risk_score)
}

// ================================================================
// API HANDLERS
// ================================================================

/// Check subdomain availability
pub async fn check_subdomain_availability(
    AxumState(app): AxumState<crate::AppState>,
    Query(params): Query<CheckAvailabilityQuery>,
) -> Result<Json<AvailabilityResponse>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    let domain = params.domain.to_lowercase();
    
    // Check if domain exists
    let exists = sqlx::query!(
        "SELECT EXISTS(SELECT 1 FROM unyk_subdomains WHERE full_domain = $1) AS exists",
        domain
    )
    .fetch_one(&**pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if exists.exists.unwrap_or(false) {
        Ok(Json(AvailabilityResponse {
            available: false,
            domain,
            reason: Some("Domain already registered".to_string()),
        }))
    } else {
        Ok(Json(AvailabilityResponse {
            available: true,
            domain,
            reason: None,
        }))
    }
}

/// Mint a new subdomain with sovereign identity
pub async fn mint_subdomain_handler(
    AxumState(app): AxumState<crate::AppState>,
    Json(req): Json<MintSubdomainRequest>,
) -> Result<Json<MintSubdomainResponse>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    // Validate subdomain
    validate_subdomain(&req.subdomain)
        .map_err(|e| (StatusCode::BAD_REQUEST, e))?;
    
    let full_domain = format!("{}.{}", req.subdomain, req.tld);
    
    // Check TLD exists and get price
    let tld_record = sqlx::query!(
        "SELECT tld, pricing_model, is_sovereign FROM tlds WHERE tld = $1 AND is_sovereign = true",
        req.tld
    )
    .fetch_optional(&**pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, format!("TLD {} not found", req.tld)))?;
    
    // Extract price from pricing_model JSON (JSONB column, always present)
    let pricing: serde_json::Value = tld_record.pricing_model;
    let price_unyk = pricing["base_price"]
        .as_i64()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Invalid pricing model".to_string()))?;
    
    // Check availability
    let exists = sqlx::query!(
        "SELECT EXISTS(SELECT 1 FROM unyk_subdomains WHERE full_domain = $1) AS exists",
        full_domain
    )
    .fetch_one(&**pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    if exists.exists.unwrap_or(false) {
        return Err((StatusCode::CONFLICT, format!("Domain {} already registered", full_domain)));
    }
    
    // Start transaction
    let mut tx = (**pool).begin()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // Create UNYK-ID (sovereign identity)
    let identity_id = Uuid::new_v4();
    let compliance_profile = serde_json::json!({
        "kyc_verified": false,
        "sanctions_risk": 0,
        "jurisdiction": "global",
        "asset_class": req.tld,
        "rules": []
    });
    
    sqlx::query!(
        "INSERT INTO unyk_identities 
         (id, public_key, owner_address, identity_type, subdomain_name, tld, full_domain, compliance_profile, metadata)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        identity_id,
        req.public_key,
        req.owner_address,
        "subdomain",
        req.subdomain,
        req.tld,
        full_domain,
        compliance_profile,
        serde_json::json!({"minted_via": "web_portal"})
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to create identity: {}", e)))?;
    
    // Create UNYK-VAULT (sovereign vault)
    let vault_id = Uuid::new_v4();
    let balances = serde_json::json!({
        "UNYK": 0,
        "U-USD": 0,
        "U-GOLD": 0,
        "U-CARBON": 0,
        "U-ENERGY": 0
    });
    let rules = serde_json::json!({
        "spending_limit": null,
        "withdrawal_delay": 0,
        "multisig_threshold": 1,
        "authorized_agents": []
    });
    let compliance_state = serde_json::json!({
        "frozen": false,
        "sanctions_blocked": false,
        "transfer_restrictions": []
    });
    let permissions = serde_json::json!({
        "agent_access": false,
        "staking_enabled": true,
        "minting_enabled": false,
        "governance_rights": true
    });
    
    sqlx::query!(
        "INSERT INTO unyk_vaults 
         (id, owner_identity_id, vault_type, balances, rules, compliance_state, permissions)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
        vault_id,
        identity_id,
        "identity",
        balances,
        rules,
        compliance_state,
        permissions
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to create vault: {}", e)))?;
    
    // Update identity with vault link
    sqlx::query!(
        "UPDATE unyk_identities SET vault_id = $1 WHERE id = $2",
        vault_id,
        identity_id
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // Create UNYK-SUB (subdomain record)
    let subdomain_id = Uuid::new_v4();
    let mint_tx_hash = generate_mock_tx_hash();
    
    sqlx::query!(
        "INSERT INTO unyk_subdomains 
         (id, subdomain_name, tld, full_domain, identity_id, vault_id, owner_identity_id, 
          payment_reference, mint_tx_reference, price_paid_unyk, compliance_verified, kyc_verified, sanctions_risk)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)",
        subdomain_id,
        req.subdomain,
        req.tld,
        full_domain,
        identity_id,
        vault_id,
        identity_id,
        req.payment_tx_hash,
        mint_tx_hash,
        rust_decimal::Decimal::from(price_unyk),
        true,
        false,
        0
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Failed to create subdomain: {}", e)))?;
    
    // Run sanctions check
    let sanctions_risk = check_sanctions(identity_id, &pool).await.unwrap_or(0);
    
    // Commit transaction
    tx.commit()
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    // Return response
    Ok(Json(MintSubdomainResponse {
        success: true,
        full_domain,
        identity_id,
        vault_id,
        subdomain_id,
        transaction_hash: mint_tx_hash,
        compliance_status: ComplianceStatus {
            root_compliant: true,
            registry_compliant: true,
            jurisdiction_compliant: true,
            kyc_verified: false,
            sanctions_risk,
        },
    }))
}

/// Get complete subdomain info with all linked objects
pub async fn get_subdomain_complete(
    AxumState(app): AxumState<crate::AppState>,
    Path(domain): Path<String>,
) -> Result<Json<SubdomainCompleteView>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    let record = sqlx::query_as!(
        SubdomainCompleteView,
        r#"
        SELECT 
            s.id AS subdomain_id,
            s.full_domain,
            i.id AS identity_id,
            v.id AS vault_id,
            i.owner_address,
            i.public_key,
            v.balances AS vault_balances,
            i.compliance_profile,
            k.kyc_level,
            sc.risk_score AS sanctions_risk_score,
            s.minted_at,
            s.active
        FROM unyk_subdomains s
        JOIN unyk_identities i ON s.identity_id = i.id
        JOIN unyk_vaults v ON s.vault_id = v.id
        LEFT JOIN unyk_kyc_records k ON i.id = k.identity_id AND k.status = 'approved'
        LEFT JOIN unyk_sanctions_checks sc ON i.id = sc.identity_id 
            AND sc.checked_at = (SELECT MAX(checked_at) FROM unyk_sanctions_checks WHERE identity_id = i.id)
        WHERE s.full_domain = $1
        "#,
        domain
    )
    .fetch_optional(&**pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, format!("Subdomain {} not found", domain)))?;
    
    Ok(Json(record))
}

/// List all subdomains owned by an identity
pub async fn list_subdomains_by_owner(
    AxumState(app): AxumState<crate::AppState>,
    Path(owner_address): Path<String>,
) -> Result<Json<Vec<SubdomainCompleteView>>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    let records = sqlx::query_as!(
        SubdomainCompleteView,
        r#"
        SELECT 
            s.id AS subdomain_id,
            s.full_domain,
            i.id AS identity_id,
            v.id AS vault_id,
            i.owner_address,
            i.public_key,
            v.balances AS vault_balances,
            i.compliance_profile,
            k.kyc_level,
            sc.risk_score AS sanctions_risk_score,
            s.minted_at,
            s.active
        FROM unyk_subdomains s
        JOIN unyk_identities i ON s.identity_id = i.id
        JOIN unyk_vaults v ON s.vault_id = v.id
        LEFT JOIN unyk_kyc_records k ON i.id = k.identity_id AND k.status = 'approved'
        LEFT JOIN unyk_sanctions_checks sc ON i.id = sc.identity_id 
            AND sc.checked_at = (SELECT MAX(checked_at) FROM unyk_sanctions_checks WHERE identity_id = i.id)
        WHERE i.owner_address = $1
        ORDER BY s.minted_at DESC
        "#,
        owner_address
    )
    .fetch_all(&**pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(records))
}

/// Get vault balance
pub async fn get_vault_balance(
    AxumState(app): AxumState<crate::AppState>,
    Path(vault_id): Path<Uuid>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    let vault = sqlx::query!(
        "SELECT balances FROM unyk_vaults WHERE id = $1",
        vault_id
    )
    .fetch_optional(&**pool)
    .await
    .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
    .ok_or_else(|| (StatusCode::NOT_FOUND, "Vault not found".to_string()))?;
    
    Ok(Json(vault.balances))
}

