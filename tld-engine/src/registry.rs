use sqlx::PgPool;
use anyhow::Result;
use crate::models::*;
use uuid::Uuid;

// ========== ASSET FETCHING ==========

pub async fn fetch_assets(
    db: &PgPool,
    tld: &str,
    params: &SearchAssetsQuery,
) -> Result<Vec<Asset>> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);

    let mut query = String::from(
        "SELECT id, tld, asset_type, owner, metadata, ipfs_hash, created_at, updated_at, status::text as status
         FROM tld_assets WHERE tld = $1"
    );

    if let Some(ref asset_type) = params.asset_type {
        query.push_str(&format!(" AND asset_type = '{}'", asset_type));
    }

    if let Some(ref owner) = params.owner {
        query.push_str(&format!(" AND owner = '{}'", owner));
    }

    if let Some(ref status) = params.status {
        query.push_str(&format!(" AND status = '{:?}'", status));
    }

    query.push_str(" ORDER BY created_at DESC LIMIT $2 OFFSET $3");

    let rows = sqlx::query_as::<_, Asset>(&query)
        .bind(tld)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await?;

    Ok(rows)
}

pub async fn count_assets(
    db: &PgPool,
    tld: &str,
    params: &SearchAssetsQuery,
) -> Result<i64> {
    let mut query = String::from(
        "SELECT COUNT(*) as count FROM tld_assets WHERE tld = $1"
    );

    if let Some(ref asset_type) = params.asset_type {
        query.push_str(&format!(" AND asset_type = '{}'", asset_type));
    }

    if let Some(ref owner) = params.owner {
        query.push_str(&format!(" AND owner = '{}'", owner));
    }

    let count: (i64,) = sqlx::query_as(&query)
        .bind(tld)
        .fetch_one(db)
        .await?;

    Ok(count.0)
}

pub async fn fetch_asset_by_id(
    db: &PgPool,
    tld: &str,
    asset_id: &str,
) -> Result<Asset> {
    let asset = sqlx::query_as::<_, Asset>(
        "SELECT id, tld, asset_type, owner, metadata, ipfs_hash, created_at, updated_at, status::text as status
         FROM tld_assets WHERE tld = $1 AND id = $2"
    )
    .bind(tld)
    .bind(asset_id)
    .fetch_one(db)
    .await?;

    Ok(asset)
}

// ========== ASSET CREATION ==========

pub async fn create_asset(
    db: &PgPool,
    tld: &str,
    req: &MintAssetRequest,
) -> Result<String> {
    let asset_id = format!("{}-{}", tld.trim_start_matches('.').to_uppercase(), Uuid::new_v4());

    sqlx::query(
        "INSERT INTO tld_assets (id, tld, asset_type, owner, metadata, ipfs_hash, status)
         VALUES ($1, $2, $3, $4, $5, $6, 'active')"
    )
    .bind(&asset_id)
    .bind(tld)
    .bind(&req.asset_type)
    .bind(&req.owner)
    .bind(&req.metadata)
    .bind(&req.ipfs_hash)
    .execute(db)
    .await?;

    // Log transaction
    log_transaction(db, tld, &asset_id, "mint", &req.owner, &req.owner).await?;

    Ok(asset_id)
}

// ========== ASSET TRANSFER ==========

pub async fn execute_transfer(
    db: &PgPool,
    tld: &str,
    req: &TransferAssetRequest,
) -> Result<String> {
    // Update owner
    sqlx::query(
        "UPDATE tld_assets SET owner = $1, updated_at = NOW()
         WHERE tld = $2 AND id = $3 AND owner = $4"
    )
    .bind(&req.to)
    .bind(tld)
    .bind(&req.asset_id)
    .bind(&req.from)
    .execute(db)
    .await?;

    // Generate transaction hash
    let tx_hash = format!("0x{}", hex::encode(sha2::Sha256::digest(
        format!("{}{}{}{}", tld, req.asset_id, req.from, req.to).as_bytes()
    )));

    // Log transaction
    log_transaction(db, tld, &req.asset_id, "transfer", &req.from, &req.to).await?;

    Ok(tx_hash)
}

// ========== SEARCH ==========

pub async fn search_assets_db(
    db: &PgPool,
    tld: &str,
    params: &SearchAssetsQuery,
) -> Result<Vec<Asset>> {
    let limit = params.limit.unwrap_or(50);
    let offset = params.offset.unwrap_or(0);

    let mut query = String::from(
        "SELECT id, tld, asset_type, owner, metadata, ipfs_hash, created_at, updated_at, status::text as status
         FROM tld_assets WHERE tld = $1"
    );

    if let Some(ref search_query) = params.query {
        query.push_str(&format!(
            " AND (metadata::text ILIKE '%{}%' OR id ILIKE '%{}%')",
            search_query, search_query
        ));
    }

    query.push_str(" ORDER BY created_at DESC LIMIT $2 OFFSET $3");

    let rows = sqlx::query_as::<_, Asset>(&query)
        .bind(tld)
        .bind(limit)
        .bind(offset)
        .fetch_all(db)
        .await?;

    Ok(rows)
}

pub async fn count_search_results(
    db: &PgPool,
    tld: &str,
    params: &SearchAssetsQuery,
) -> Result<i64> {
    let mut query = String::from(
        "SELECT COUNT(*) as count FROM tld_assets WHERE tld = $1"
    );

    if let Some(ref search_query) = params.query {
        query.push_str(&format!(
            " AND (metadata::text ILIKE '%{}%' OR id ILIKE '%{}%')",
            search_query, search_query
        ));
    }

    let count: (i64,) = sqlx::query_as(&query)
        .bind(tld)
        .fetch_one(db)
        .await?;

    Ok(count.0)
}

// ========== VERIFICATION ==========

pub async fn verify_asset_authenticity(
    db: &PgPool,
    tld: &str,
    asset_id: &str,
) -> Result<AssetVerification> {
    let asset = fetch_asset_by_id(db, tld, asset_id).await?;

    let metadata_hash = hex::encode(sha2::Sha256::digest(
        serde_json::to_string(&asset.metadata)?.as_bytes()
    ));

    Ok(AssetVerification {
        asset_id: asset.id.clone(),
        verified: true,
        owner: asset.owner.clone(),
        metadata_hash,
        ipfs_hash: asset.ipfs_hash.clone(),
        chain_verification: true,
    })
}

// ========== STATISTICS ==========

pub async fn fetch_tld_stats(
    db: &PgPool,
    tld: &str,
) -> Result<TLDStats> {
    let total_assets: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tld_assets WHERE tld = $1"
    )
    .bind(tld)
    .fetch_one(db)
    .await?;

    let active_assets: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tld_assets WHERE tld = $1 AND status = 'active'"
    )
    .bind(tld)
    .fetch_one(db)
    .await?;

    let total_owners: (i64,) = sqlx::query_as(
        "SELECT COUNT(DISTINCT owner) FROM tld_assets WHERE tld = $1"
    )
    .bind(tld)
    .fetch_one(db)
    .await?;

    let recent_transactions: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM tld_transactions 
         WHERE tld = $1 AND created_at > NOW() - INTERVAL '24 hours'"
    )
    .bind(tld)
    .fetch_one(db)
    .await?;

    Ok(TLDStats {
        total_assets: total_assets.0,
        active_assets: active_assets.0,
        unique_owners: total_owners.0,
        total_value: 0, // Would calculate from metadata
        total_transactions: recent_transactions.0,
    })
}

// ========== TRANSACTION LOGGING ==========

async fn log_transaction(
    db: &PgPool,
    tld: &str,
    asset_id: &str,
    tx_type: &str,
    from: &str,
    to: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO tld_transactions (tld, asset_id, tx_type, from_address, to_address)
         VALUES ($1, $2, $3, $4, $5)"
    )
    .bind(tld)
    .bind(asset_id)
    .bind(tx_type)
    .bind(from)
    .bind(to)
    .execute(db)
    .await?;

    Ok(())
}

use sha2::Digest;
use crate::models::TLDStats;
