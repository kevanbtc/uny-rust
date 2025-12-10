use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize)]
struct ReserveDashboard {
    last_updated: DateTime<Utc>,
    collateral_summary: CollateralSummary,
    reserve_status: ReserveStatus,
    mint_capacity: MintCapacity,
    vault_nfts: Vec<VaultNFT>,
    recent_mints: Vec<RecentMint>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CollateralSummary {
    total_nominal_value_usd: f64,
    total_effective_value_usd: f64,
    haircut_percent: f64,
    collateral_pools: Vec<CollateralPool>,
}

#[derive(Debug, Serialize, Deserialize)]
struct CollateralPool {
    pool_id: String,
    pool_name: String,
    asset_type: String,
    nominal_value_usd: f64,
    effective_value_usd: f64,
    haircut_percent: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct ReserveStatus {
    reserve_ratio_required: f64,
    reserve_ratio_actual: f64,
    is_overcollateralized: bool,
    total_optima_minted: f64,
    total_reserves_usd: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct MintCapacity {
    max_mintable_optima: f64,
    currently_minted: f64,
    remaining_capacity: f64,
    utilization_percent: f64,
}

#[derive(Debug, Serialize, Deserialize)]
struct VaultNFT {
    vault_id: String,
    token_id: Option<u64>,
    instrument_type: String,
    serial_number: String,
    face_value_eur: f64,
    issuer_name: String,
    maturity_date: String,
    ipfs_metadata_uri: String,
    contract_address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct RecentMint {
    certificate_id: String,
    amount_usd: f64,
    instrument: String,
    minted_at: DateTime<Utc>,
    ipfs_cid: String,
}

async fn get_reserve_dashboard(pool: web::Data<PgPool>) -> impl Responder {
    // Query collateral pools
    let collateral_query = sqlx::query!(
        r#"
        SELECT 
            pool_id::text,
            pool_name,
            asset_type,
            nominal_value_usd,
            effective_value_usd,
            ((nominal_value_usd - effective_value_usd) / nominal_value_usd * 100) as haircut_percent
        FROM collateral_pools
        WHERE is_active = true
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(pool.get_ref())
    .await;

    let collateral_pools: Vec<CollateralPool> = match collateral_query {
        Ok(rows) => rows
            .into_iter()
            .map(|row| CollateralPool {
                pool_id: row.pool_id.unwrap_or_default(),
                pool_name: row.pool_name,
                asset_type: row.asset_type,
                nominal_value_usd: row.nominal_value_usd.to_string().parse().unwrap_or(0.0),
                effective_value_usd: row.effective_value_usd.to_string().parse().unwrap_or(0.0),
                haircut_percent: row.haircut_percent.unwrap_or(0.0),
            })
            .collect(),
        Err(e) => {
            eprintln!("Error fetching collateral pools: {}", e);
            vec![]
        }
    };

    let total_nominal: f64 = collateral_pools.iter().map(|p| p.nominal_value_usd).sum();
    let total_effective: f64 = collateral_pools.iter().map(|p| p.effective_value_usd).sum();
    let avg_haircut = if total_nominal > 0.0 {
        ((total_nominal - total_effective) / total_nominal) * 100.0
    } else {
        0.0
    };

    // Query mint certificates
    let mint_query = sqlx::query!(
        r#"
        SELECT 
            COUNT(*) as cert_count,
            COALESCE(SUM(amount), 0) as total_minted
        FROM mint_certificates
        "#
    )
    .fetch_one(pool.get_ref())
    .await;

    let (total_minted, mint_count) = match mint_query {
        Ok(row) => (
            row.total_minted.unwrap_or(0.0),
            row.cert_count.unwrap_or(0),
        ),
        Err(e) => {
            eprintln!("Error fetching mint data: {}", e);
            (0.0, 0)
        }
    };

    // Calculate reserve ratios
    let required_ratio = 1.5; // 150%
    let actual_ratio = if total_minted > 0.0 {
        total_effective / total_minted
    } else {
        0.0
    };

    let max_mintable = total_effective / required_ratio;
    let remaining_capacity = max_mintable - total_minted;
    let utilization = if max_mintable > 0.0 {
        (total_minted / max_mintable) * 100.0
    } else {
        0.0
    };

    // Query recent mints
    let recent_mints_query = sqlx::query!(
        r#"
        SELECT 
            certificate_id,
            amount,
            instrument,
            minted_at,
            ipfs_cid
        FROM mint_certificates
        ORDER BY minted_at DESC
        LIMIT 10
        "#
    )
    .fetch_all(pool.get_ref())
    .await;

    let recent_mints: Vec<RecentMint> = match recent_mints_query {
        Ok(rows) => rows
            .into_iter()
            .map(|row| RecentMint {
                certificate_id: row.certificate_id,
                amount_usd: row.amount,
                instrument: row.instrument,
                minted_at: row.minted_at,
                ipfs_cid: row.ipfs_cid.unwrap_or_default(),
            })
            .collect(),
        Err(e) => {
            eprintln!("Error fetching recent mints: {}", e);
            vec![]
        }
    };

    // Hardcoded vault NFTs (until smart contract deployment)
    let vault_nfts = vec![
        VaultNFT {
            vault_id: "VAULT-SAN-001".to_string(),
            token_id: None,
            instrument_type: "Promissory Note".to_string(),
            serial_number: "ES2026-SAN-0001".to_string(),
            face_value_eur: 20_000_000.0,
            issuer_name: "Banco Santander S.A.".to_string(),
            maturity_date: "2026-12-31".to_string(),
            ipfs_metadata_uri: "ipfs://QmVAULT001".to_string(),
            contract_address: None,
        },
        // ... (additional 9 vaults)
    ];

    let dashboard = ReserveDashboard {
        last_updated: Utc::now(),
        collateral_summary: CollateralSummary {
            total_nominal_value_usd: total_nominal,
            total_effective_value_usd: total_effective,
            haircut_percent: avg_haircut,
            collateral_pools,
        },
        reserve_status: ReserveStatus {
            reserve_ratio_required: required_ratio,
            reserve_ratio_actual: actual_ratio,
            is_overcollateralized: actual_ratio >= required_ratio,
            total_optima_minted: total_minted,
            total_reserves_usd: total_effective,
        },
        mint_capacity: MintCapacity {
            max_mintable_optima: max_mintable,
            currently_minted: total_minted,
            remaining_capacity,
            utilization_percent: utilization,
        },
        vault_nfts,
        recent_mints,
    };

    HttpResponse::Ok().json(dashboard)
}

async fn health_check() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "healthy",
        "service": "Optima Global Reserve Dashboard API",
        "version": "1.0.0"
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://unykorn:dev_password@localhost:5432/unykorn".to_string());

    let pool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to database");

    println!("🚀 Optima Global Reserve Dashboard API");
    println!("========================================");
    println!("📡 Listening on: http://0.0.0.0:8080");
    println!("🔗 Endpoints:");
    println!("   GET /api/v1/reserve-dashboard");
    println!("   GET /health");
    println!("========================================\n");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/api/v1/reserve-dashboard", web::get().to(get_reserve_dashboard))
            .route("/health", web::get().to(health_check))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
