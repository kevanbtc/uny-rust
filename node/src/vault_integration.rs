// ================================================================
// USS-11 VAULT ENGINE INTEGRATION
// Connects Rust vault engine to PostgreSQL and REST API
// ================================================================

use uss11_vault_account::{VaultEngine, VaultType, VaultRules, ComplianceState, VaultPermissions, VaultError};
use sqlx::PgPool;
use uuid::Uuid;
use std::collections::HashMap;
use serde_json::json;

// ================================================================
// DATABASE SYNC
// ================================================================

/// Sync vault state to database
pub async fn sync_vault_to_db(
    pool: &PgPool,
    vault_id: Uuid,
    engine: &VaultEngine,
) -> Result<(), sqlx::Error> {
    let vault = engine.get_vault(vault_id)
        .map_err(|e| sqlx::Error::RowNotFound)?;
    
    let vault_type_str = match vault.vault_type {
        VaultType::Identity => "identity",
        VaultType::Custody => "custody",
        VaultType::Multisig => "multisig",
        VaultType::Agent => "agent",
        VaultType::Treasury => "treasury",
    };
    
    sqlx::query!(
        r#"
        INSERT INTO unyk_vaults (
            id, 
            owner_identity_id, 
            vault_type, 
            balances, 
            programmable_rules, 
            compliance_state,
            created_at,
            updated_at,
            last_activity_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        ON CONFLICT (id) DO UPDATE SET
            balances = EXCLUDED.balances,
            programmable_rules = EXCLUDED.programmable_rules,
            compliance_state = EXCLUDED.compliance_state,
            updated_at = EXCLUDED.updated_at,
            last_activity_at = EXCLUDED.last_activity_at
        "#,
        vault.id,
        vault.owner_identity_id,
        vault_type_str,
        serde_json::to_value(&vault.balances).unwrap(),
        serde_json::to_value(&vault.rules).unwrap(),
        serde_json::to_value(&vault.compliance_state).unwrap(),
        chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(vault.created_at, chrono::Utc),
        chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(vault.updated_at, chrono::Utc),
        chrono::DateTime::<chrono::Utc>::from_naive_utc_and_offset(vault.updated_at, chrono::Utc), // last_activity_at
    )
    .execute(pool)
    .await?;
    
    Ok(())
}

/// Load vault from database into engine
pub async fn load_vault_from_db(
    pool: &PgPool,
    vault_id: Uuid,
) -> Result<serde_json::Value, sqlx::Error> {
    let record = sqlx::query!(
        r#"
        SELECT 
            id,
            owner_identity_id,
            vault_type,
            balances,
            programmable_rules,
            compliance_state,
            created_at,
            last_activity_at
        FROM unyk_vaults
        WHERE id = $1
        "#,
        vault_id
    )
    .fetch_one(pool)
    .await?;
    
    Ok(json!({
        "id": record.id,
        "owner_identity_id": record.owner_identity_id,
        "vault_type": record.vault_type,
        "balances": record.balances,
        "programmable_rules": record.programmable_rules,
        "compliance_state": record.compliance_state,
        "created_at": record.created_at,
        "last_activity_at": record.last_activity_at,
    }))
}

// ================================================================
// DEPOSIT/WITHDRAW HANDLERS
// ================================================================

/// Deposit tokens into vault (called from blockchain events)
pub async fn handle_deposit(
    pool: &PgPool,
    engine: &mut VaultEngine,
    vault_id: Uuid,
    asset_id: String,
    amount: u128,
) -> Result<Uuid, String> {
    // Execute deposit in engine
    let tx_id = engine.deposit(vault_id, asset_id.clone(), amount)
        .map_err(|e| format!("Deposit failed: {}", e))?;
    
    // Sync to database
    sync_vault_to_db(pool, vault_id, engine).await
        .map_err(|e| format!("Database sync failed: {}", e))?;
    
    // Log transaction
    log_vault_transaction(pool, vault_id, "deposit", &asset_id, amount, None).await?;
    
    Ok(tx_id)
}

/// Withdraw tokens from vault
pub async fn handle_withdrawal(
    pool: &PgPool,
    engine: &mut VaultEngine,
    vault_id: Uuid,
    asset_id: String,
    amount: u128,
) -> Result<Uuid, String> {
    // Execute withdrawal in engine
    let tx_id = engine.withdraw(vault_id, asset_id.clone(), amount)
        .map_err(|e| format!("Withdrawal failed: {}", e))?;
    
    // Sync to database
    sync_vault_to_db(pool, vault_id, engine).await
        .map_err(|e| format!("Database sync failed: {}", e))?;
    
    // Log transaction
    log_vault_transaction(pool, vault_id, "withdrawal", &asset_id, amount, None).await?;
    
    Ok(tx_id)
}

/// Transfer tokens between vaults
pub async fn handle_transfer(
    pool: &PgPool,
    engine: &mut VaultEngine,
    from_vault: Uuid,
    to_vault: Uuid,
    asset_id: String,
    amount: u128,
) -> Result<Uuid, String> {
    // Execute transfer in engine
    let tx_id = engine.transfer(from_vault, to_vault, asset_id.clone(), amount)
        .map_err(|e| format!("Transfer failed: {}", e))?;
    
    // Sync both vaults to database
    sync_vault_to_db(pool, from_vault, engine).await
        .map_err(|e| format!("Database sync failed for source vault: {}", e))?;
    
    sync_vault_to_db(pool, to_vault, engine).await
        .map_err(|e| format!("Database sync failed for destination vault: {}", e))?;
    
    // Log transaction
    log_vault_transaction(pool, from_vault, "transfer", &asset_id, amount, Some(to_vault)).await?;
    
    Ok(tx_id)
}

// ================================================================
// COMPLIANCE OPERATIONS
// ================================================================

/// Freeze vault (compliance action)
pub async fn handle_freeze_vault(
    pool: &PgPool,
    engine: &mut VaultEngine,
    vault_id: Uuid,
) -> Result<(), String> {
    // Freeze in engine
    engine.freeze_vault(vault_id)
        .map_err(|e| format!("Freeze failed: {}", e))?;
    
    // Sync to database
    sync_vault_to_db(pool, vault_id, engine).await
        .map_err(|e| format!("Database sync failed: {}", e))?;
    
    // Log compliance action
    sqlx::query!(
        r#"
        INSERT INTO compliance_events (
            vault_id,
            event_type,
            details,
            timestamp
        ) VALUES ($1, 'vault_frozen', '{"reason": "compliance_action"}', NOW())
        "#,
        vault_id
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Compliance log failed: {}", e))?;
    
    Ok(())
}

/// Unfreeze vault
pub async fn handle_unfreeze_vault(
    pool: &PgPool,
    engine: &mut VaultEngine,
    vault_id: Uuid,
) -> Result<(), String> {
    // Unfreeze in engine
    engine.unfreeze_vault(vault_id)
        .map_err(|e| format!("Unfreeze failed: {}", e))?;
    
    // Sync to database
    sync_vault_to_db(pool, vault_id, engine).await
        .map_err(|e| format!("Database sync failed: {}", e))?;
    
    // Log compliance action
    sqlx::query!(
        r#"
        INSERT INTO compliance_events (
            vault_id,
            event_type,
            details,
            timestamp
        ) VALUES ($1, 'vault_unfrozen', '{"reason": "compliance_resolved"}', NOW())
        "#,
        vault_id
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Compliance log failed: {}", e))?;
    
    Ok(())
}

// ================================================================
// QUERY OPERATIONS
// ================================================================

use axum::{
    extract::{State as AxumState, Path},
    http::StatusCode,
    Json,
};

/// Get vault balance for specific asset (Axum handler)
pub async fn get_vault_balance_handler(
    AxumState(app): AxumState<crate::AppState>,
    Path((vault_id, asset_id)): Path<(Uuid, String)>,
) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    
    match get_vault_balance(&**pool, vault_id, &asset_id).await {
        Ok(balance) => Ok(Json(serde_json::json!({ "asset": asset_id, "balance": balance }))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

/// Get vault balance (internal)
pub async fn get_vault_balance(
    pool: &PgPool,
    vault_id: Uuid,
    asset_id: &str,
) -> Result<u128, sqlx::Error> {
    let record = sqlx::query!(
        r#"
        SELECT balances
        FROM unyk_vaults
        WHERE id = $1
        "#,
        vault_id
    )
    .fetch_one(pool)
    .await?;
    
    let balances: HashMap<String, u128> = serde_json::from_value(record.balances)
        .unwrap_or_default();
    
    Ok(balances.get(asset_id).copied().unwrap_or(0))
}

/// Get all balances for vault (Axum handler)
pub async fn get_all_vault_balances_handler(
    AxumState(app): AxumState<crate::AppState>,
    Path(vault_id): Path<Uuid>,
) -> Result<Json<HashMap<String, u128>>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    
    match get_all_vault_balances(&**pool, vault_id).await {
        Ok(balances) => Ok(Json(balances)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

/// Get all balances for vault (internal)
pub async fn get_all_vault_balances(
    pool: &PgPool,
    vault_id: Uuid,
) -> Result<HashMap<String, u128>, sqlx::Error> {
    let record = sqlx::query!(
        r#"
        SELECT balances
        FROM unyk_vaults
        WHERE id = $1
        "#,
        vault_id
    )
    .fetch_one(pool)
    .await?;
    
    let balances: HashMap<String, u128> = serde_json::from_value(record.balances)
        .unwrap_or_default();
    
    Ok(balances)
}

/// Get vaults by owner identity (Axum handler)
pub async fn get_vaults_by_owner_handler(
    AxumState(app): AxumState<crate::AppState>,
    Path(owner_identity_id): Path<Uuid>,
) -> Result<Json<Vec<serde_json::Value>>, (StatusCode, String)> {
    let pool = app.db_pool.as_ref()
        .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "Database not configured".to_string()))?;
    
    match get_vaults_by_owner(&**pool, owner_identity_id).await {
        Ok(vaults) => Ok(Json(vaults)),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

/// Get vaults by owner identity (internal)
pub async fn get_vaults_by_owner(
    pool: &PgPool,
    owner_identity_id: Uuid,
) -> Result<Vec<serde_json::Value>, sqlx::Error> {
    let records = sqlx::query!(
        r#"
        SELECT 
            id,
            vault_type,
            balances,
            programmable_rules,
            compliance_state,
            created_at,
            last_activity_at
        FROM unyk_vaults
        WHERE owner_identity_id = $1
        ORDER BY created_at DESC
        "#,
        owner_identity_id
    )
    .fetch_all(pool)
    .await?;
    
    let vaults: Vec<serde_json::Value> = records.iter().map(|r| {
        json!({
            "id": r.id,
            "vault_type": r.vault_type,
            "balances": r.balances,
            "programmable_rules": r.programmable_rules,
            "compliance_state": r.compliance_state,
            "created_at": r.created_at,
            "last_activity_at": r.last_activity_at,
        })
    }).collect();
    
    Ok(vaults)
}

// ================================================================
// TRANSACTION LOGGING
// ================================================================

async fn log_vault_transaction(
    pool: &PgPool,
    vault_id: Uuid,
    tx_type: &str,
    asset_id: &str,
    amount: u128,
    counterparty: Option<Uuid>,
) -> Result<(), String> {
    // Create transaction log table if not exists
    sqlx::query!(
        r#"
        CREATE TABLE IF NOT EXISTS vault_transactions (
            id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            vault_id UUID NOT NULL,
            tx_type VARCHAR(20) NOT NULL,
            asset_id VARCHAR(10) NOT NULL,
            amount NUMERIC(78,0) NOT NULL,
            counterparty_vault_id UUID,
            timestamp TIMESTAMP NOT NULL DEFAULT NOW(),
            FOREIGN KEY (vault_id) REFERENCES unyk_vaults(id)
        )
        "#
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Table creation failed: {}", e))?;
    
    // Log transaction
    sqlx::query!(
        r#"
        INSERT INTO vault_transactions (
            vault_id,
            tx_type,
            asset_id,
            amount,
            counterparty_vault_id,
            created_at
        ) VALUES ($1, $2, $3, $4, $5, NOW())
        "#,
        vault_id,
        tx_type,
        asset_id,
        rust_decimal::Decimal::from(amount),
        counterparty
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Transaction log failed: {}", e))?;
    
    Ok(())
}

// ================================================================
// VAULT CREATION HELPER
// ================================================================

/// Create vault and sync to database atomically
pub async fn create_vault_with_db(
    pool: &PgPool,
    engine: &mut VaultEngine,
    owner_identity_id: Uuid,
    vault_type: VaultType,
) -> Result<Uuid, String> {
    // Create vault in engine
    let vault_id = engine.create_vault(owner_identity_id, vault_type)
        .map_err(|e| format!("Vault creation failed: {}", e))?;
    
    // Sync to database
    sync_vault_to_db(pool, vault_id, engine).await
        .map_err(|e| format!("Database sync failed: {}", e))?;
    
    Ok(vault_id)
}
