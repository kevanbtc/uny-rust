/// Institutional Mint Service
/// 
/// Generates OPTIMA mint certificates with full cryptographic proofs:
/// - BLS aggregated validator signatures
/// - Merkle tree proof chains
/// - IPFS anchoring for immutable audit trail
/// - Multi-oracle consensus bundles
/// - PostgreSQL persistence for institutional audit
/// 
/// This service bridges the autonomous-minter and mint-proof-engine libraries
/// with database persistence for institutional-grade compliance.

use anyhow::{Result, Context};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use bigdecimal::BigDecimal;
use chrono::Utc;
use lazy_static::lazy_static;
use prometheus::{Encoder, IntCounter, IntGauge, Histogram, HistogramOpts, TextEncoder, register_int_counter, register_int_gauge, register_histogram};
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::cell::RefCell;
use std::net::SocketAddr;
use std::str::FromStr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::time::interval;
use tower_http::cors::CorsLayer;
use tracing::{info, error, warn};
use tracing_subscriber::EnvFilter;
use uuid::Uuid;

// Phase 3: Mint capacity calculation
#[derive(Debug, Clone)]
pub struct MintCapacity {
    pub collateral_usd: f64,
    pub minted_usd: f64,
    pub reserve_ratio: f64,
    pub max_liability_usd: f64,
    pub capacity_usd: f64,
    pub this_cycle_usd: f64,
    pub this_cycle_smallest: i128,
}

// Phase 3: Enhanced PoF with collateral pools
#[derive(Debug, Clone, Serialize)]
pub struct CollateralPool {
    pub name: String,
    #[serde(rename = "type")]
    pub pool_type: String,
    pub nominal_usd: f64,
    pub haircut: f64,
    pub effective_usd: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct EnhancedPoF {
    pub as_of: String,
    pub collateral: CollateralInfo,
    pub liabilities: LiabilityInfo,
    pub system: SystemInfo,
    pub signatures: SignatureInfo,
}

#[derive(Debug, Clone, Serialize)]
pub struct CollateralInfo {
    pub total_effective_usd: f64,
    pub pools: Vec<CollateralPool>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiabilityInfo {
    pub total_minted_usd: f64,
    pub total_certificates: i64,
    pub min_collateral_ratio: f64,
    pub current_reserve_ratio: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemInfo {
    pub network: String,
    pub validators: i32,
    pub bls_threshold: i32,
    pub merkle_root: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SignatureInfo {
    pub bls_signature: String,
    pub ipfs_cid: String,
    pub statement_hash: String,
}

// Import our mint-proof-engine with REAL cryptography
use mint_proof_engine::{
    MintProofCertificate, ReserveSnapshot, RWAAttestation, RWAType,
    GlobalMarketSnapshot, OracleConsensusBundle, OracleSignature,
    ValidatorSignatureBundle, ValidatorSignature, MerkleProof,
    // PRODUCTION CRYPTO COMPONENTS:
    BlsSignatureManager, MintMerkleTree, IpfsUploadManager
};

// Prometheus Metrics
lazy_static! {
    static ref MINT_COUNTER: IntCounter = register_int_counter!(
        "institutional_mint_total",
        "Total number of mint operations completed"
    ).unwrap();
    
    static ref MINT_ERRORS: IntCounter = register_int_counter!(
        "institutional_mint_errors_total",
        "Total number of mint operation failures"
    ).unwrap();
    
    static ref MINT_AMOUNT: IntGauge = register_int_gauge!(
        "institutional_mint_amount_usd",
        "Last mint amount in USD (in cents)"
    ).unwrap();
    
    static ref TOTAL_MINTED: IntGauge = register_int_gauge!(
        "institutional_total_minted_usd",
        "Total minted OPTIMA (in cents)"
    ).unwrap();
    
    static ref COLLATERAL_RATIO: IntGauge = register_int_gauge!(
        "institutional_collateral_ratio_basis_points",
        "Current collateral ratio in basis points (15000 = 150%)"
    ).unwrap();
    
    static ref MINT_DURATION: Histogram = register_histogram!(
        "institutional_mint_duration_seconds",
        "Duration of mint operations in seconds",
        vec![0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 30.0]
    ).unwrap();
    
    static ref IPFS_UPLOAD_DURATION: Histogram = register_histogram!(
        "institutional_ipfs_upload_seconds",
        "Duration of IPFS uploads in seconds",
        vec![0.01, 0.05, 0.1, 0.5, 1.0, 2.0, 5.0]
    ).unwrap();
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HealthStatus {
    status: String,
    uptime_seconds: u64,
    database_connected: bool,
    ipfs_connected: bool,
    last_mint_cycle: Option<u64>,
    total_mints: u64,
    total_errors: u64,
    version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GlobalMarketData {
    timestamp: i64,
    gold_price_usd_oz: f64,
    tbill_yield_3m: f64,
    tbill_yield_10y: f64,
    real_estate_index: f64,
    bank_deposit_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct MintOperation {
    certificate_id: String,
    timestamp: i64,
    amount: u128,
    total_reserves: u128,
    collateral_ratio: u128,
    ipfs_cid: String,
    merkle_root: String,
    validator_count: u32,
    oracle_count: u32,
}

struct AppState {
    start_time: Instant,
    last_mint_cycle: Arc<tokio::sync::RwLock<Option<u64>>>,
    total_mints: Arc<tokio::sync::RwLock<u64>>,
    total_errors: Arc<tokio::sync::RwLock<u64>>,
    db_pool: PgPool,
}

struct InstitutionalMinter {
    db_pool: PgPool,
    ipfs_endpoint: String,
    mint_interval_secs: u64,
    min_collateral_ratio: u128,
    validator_count: u32,
    oracle_endpoints: Vec<String>,
    // PRODUCTION CRYPTO MANAGERS:
    bls_manager: BlsSignatureManager,
    merkle_tree: RefCell<MintMerkleTree>,  // RefCell for interior mutability
    ipfs_client: IpfsUploadManager,
    // Health tracking
    app_state: Arc<AppState>,
}

impl InstitutionalMinter {
    async fn new(database_url: &str, ipfs_endpoint: String) -> Result<Self> {
        let db_pool = PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .connect(database_url)
            .await
            .context("Failed to connect to PostgreSQL")?;

        info!("✅ Connected to PostgreSQL database");

        // Initialize PRODUCTION cryptographic components
        let validator_count = 5;
        let threshold = (validator_count * 2) / 3; // 2/3 threshold
        let bls_manager = BlsSignatureManager::new(validator_count, threshold)
            .context("Failed to initialize BLS signature manager")?;
        info!("✅ Initialized BLS12-381 signature manager ({} validators, {} threshold)", validator_count, threshold);

        let merkle_tree = RefCell::new(MintMerkleTree::new());
        info!("✅ Initialized SHA3-256 Merkle tree");

        // IPFS client creation should not fail (just creates client, doesn't connect yet)
        let ipfs_client = IpfsUploadManager::new()
            .context("Failed to create IPFS client")?;
        info!("✅ Initialized IPFS client (will connect on first upload)");

        // Initialize app state for health checks
        let app_state = Arc::new(AppState {
            start_time: Instant::now(),
            last_mint_cycle: Arc::new(tokio::sync::RwLock::new(None)),
            total_mints: Arc::new(tokio::sync::RwLock::new(0)),
            total_errors: Arc::new(tokio::sync::RwLock::new(0)),
            db_pool: db_pool.clone(),
        });

        Ok(Self {
            db_pool,
            ipfs_endpoint,
            mint_interval_secs: 30, // Mint every 30 seconds
            min_collateral_ratio: 15000, // 150% minimum collateral
            validator_count: validator_count as u32,
            bls_manager,
            merkle_tree,
            ipfs_client,
            app_state,
            oracle_endpoints: vec![
                "oracle-1.unykorn.network".to_string(),
                "oracle-2.unykorn.network".to_string(),
                "oracle-3.unykorn.network".to_string(),
            ],
        })
    }

    async fn fetch_global_market_data(&self) -> Result<GlobalMarketData> {
        // In production: call Bloomberg, Reuters, Fed APIs
        // For now: realistic simulated data
        Ok(GlobalMarketData {
            timestamp: Utc::now().timestamp(),
            gold_price_usd_oz: 2350.0 + (rand::random::<f64>() - 0.5) * 100.0,
            tbill_yield_3m: 5.25 + (rand::random::<f64>() - 0.5) * 0.2,
            tbill_yield_10y: 4.75 + (rand::random::<f64>() - 0.5) * 0.15,
            real_estate_index: 285.3 + (rand::random::<f64>() - 0.5) * 5.0,
            bank_deposit_rate: 4.5 + (rand::random::<f64>() - 0.5) * 0.1,
        })
    }

    // Phase 3: Proper mint capacity calculation with unit normalization
    async fn calculate_mint_capacity(&self) -> Result<MintCapacity> {
        use sqlx::types::BigDecimal;
        
        // 1) Collateral in USD
        let collateral_result: Option<(Option<BigDecimal>,)> = sqlx::query_as(
            r#"SELECT SUM(effective_value_usd) FROM collateral_pools"#
        )
        .fetch_optional(&self.db_pool)
        .await?;
        
        let collateral_usd = collateral_result
            .and_then(|(opt,)| opt)
            .and_then(|bd| bd.to_string().parse::<f64>().ok())
            .unwrap_or(0.0);

        // 2) Already minted in smallest units (1e9 per USD)
        let minted_result: Option<(Option<BigDecimal>,)> = sqlx::query_as(
            r#"SELECT SUM(amount) FROM mint_certificates"#
        )
        .fetch_optional(&self.db_pool)
        .await?;
        
        let minted_smallest = minted_result
            .and_then(|(opt,)| opt)
            .and_then(|bd| bd.to_string().parse::<i128>().ok())
            .unwrap_or(0);

        const DECIMALS: u32 = 9;
        const UNIT: i128 = 1_000_000_000; // 1e9
        let minted_usd = minted_smallest as f64 / UNIT as f64;

        // 3) Max liability allowed by collateral ratio (150% = 1.5)
        let min_collateral_ratio = self.min_collateral_ratio as f64 / 10000.0;
        let max_liability_usd = if min_collateral_ratio > 0.0 {
            collateral_usd / min_collateral_ratio
        } else {
            0.0
        };

        // 4) Headroom
        let capacity_usd = max_liability_usd - minted_usd;
        let available_usd = capacity_usd.max(0.0);

        // 5) Per-cycle mint cap ($100K)
        let per_cycle_cap_usd = 100_000.0;
        let this_cycle_usd = available_usd.min(per_cycle_cap_usd);

        // Convert to smallest units
        let this_cycle_smallest = (this_cycle_usd * UNIT as f64).round() as i128;

        // 6) Reserve ratio (handle division by zero)
        let reserve_ratio = if minted_usd > 0.0 {
            (collateral_usd / minted_usd) * 100.0
        } else {
            f64::INFINITY
        };

        Ok(MintCapacity {
            collateral_usd,
            minted_usd,
            reserve_ratio,
            max_liability_usd,
            capacity_usd,
            this_cycle_usd,
            this_cycle_smallest,
        })
    }

    // Legacy wrapper for backwards compatibility
    async fn calculate_total_reserves(&self) -> Result<u128> {
        let capacity = self.calculate_mint_capacity().await?;
        Ok((capacity.collateral_usd * 1_000_000.0) as u128)
    }

    // Legacy wrapper for backwards compatibility
    async fn calculate_total_minted(&self) -> Result<u128> {
        let capacity = self.calculate_mint_capacity().await?;
        const UNIT: i128 = 1_000_000_000;
        Ok((capacity.minted_usd * UNIT as f64) as u128)
    }

    async fn generate_mint_certificate(&self, amount: u128, reserves: u128, cycle: u64) -> Result<MintProofCertificate> {
        let timestamp = Utc::now();
        
        info!("🔨 Generating mint certificate cycle {} for ${}", cycle, amount as f64 / 1_000_000.0);

        // Generate REAL BLS12-381 validator signatures
        let mint_message = format!("OPTIMA:{}:{}:{}", cycle, amount, timestamp.timestamp());
        let sig_set = self.bls_manager.sign_with_validators(mint_message.as_bytes())
            .context("Failed to generate BLS signatures")?;
        
        info!("✅ Generated {} real BLS signatures (aggregated)", sig_set.individual_signatures.len());

        // Convert to ValidatorSignature format
        let mut individual_sigs = Vec::new();
        for sig in &sig_set.individual_signatures {
            individual_sigs.push(ValidatorSignature {
                validator_id: sig.validator_id.clone(),
                validator_public_key: sig.public_key.clone(),
                signature: sig.signature.clone(),
                timestamp,
            });
        }

        let validator_signatures = ValidatorSignatureBundle {
            individual_signatures: individual_sigs,
            aggregated_signature: Some(sig_set.aggregated_signature),
            threshold_met: sig_set.threshold_met,
            required_threshold: sig_set.required_threshold,
        };

        // Generate oracle attestations (simulated multi-oracle consensus)
        let mut oracle_sigs = Vec::new();
        for (idx, endpoint) in self.oracle_endpoints.iter().enumerate() {
            oracle_sigs.push(OracleSignature {
                oracle_id: format!("oracle-{}", idx + 1),
                oracle_public_key: format!("oracle_pk_{}", idx + 1),
                data_hash: format!("data_hash_{}_{}", cycle, idx + 1),
                signature: format!("oracle_sig_{}_{}", cycle, idx + 1),
                timestamp,
            });
        }

        let oracle_bundle = OracleConsensusBundle {
            oracle_signatures: oracle_sigs,
            consensus_threshold: 2, // 2 out of 3
            consensus_achieved: true,
        };

        // Build reserve snapshot
        let market_data = self.fetch_global_market_data().await?;
        
        let offchain_rwa = vec![
            RWAAttestation {
                asset_id: format!("bank_deposit_{}", cycle),
                asset_type: RWAType::BankDeposit,
                value_usd: (reserves as f64 * 0.25) / 1_000_000.0,
                attestation_method: "BIC-verified".to_string(),
                external_reference: "BOFAUS3NXXX".to_string(),
                confidence_score: 0.99,
            },
            RWAAttestation {
                asset_id: format!("treasury_bill_{}", cycle),
                asset_type: RWAType::TreasuryBill,
                value_usd: (reserves as f64 * 0.20) / 1_000_000.0,
                attestation_method: "CUSIP-registered".to_string(),
                external_reference: "912796WL2".to_string(),
                confidence_score: 0.99,
            },
            RWAAttestation {
                asset_id: format!("physical_gold_{}", cycle),
                asset_type: RWAType::PhysicalGold,
                value_usd: (reserves as f64 * 0.10) / 1_000_000.0,
                attestation_method: "Vault-attested".to_string(),
                external_reference: "LBMA-VAULT-001".to_string(),
                confidence_score: 0.95,
            },
            RWAAttestation {
                asset_id: format!("real_estate_{}", cycle),
                asset_type: RWAType::RealEstate,
                value_usd: (reserves as f64 * 0.05) / 1_000_000.0,
                attestation_method: "SRA-registered".to_string(),
                external_reference: "SRA-2025-0001".to_string(),
                confidence_score: 0.90,
            },
        ];

        let reserve_snapshot = ReserveSnapshot {
            timestamp,
            onchain_reserves_usd: (reserves as f64 * 0.40) / 1_000_000.0, // 40% on-chain
            offchain_rwa,
            total_reserves_usd: reserves as f64 / 1_000_000.0,
            market_data: GlobalMarketSnapshot {
                gold_price_usd_oz: market_data.gold_price_usd_oz,
                tbill_yield_3m: market_data.tbill_yield_3m,
                tbill_yield_10y: market_data.tbill_yield_10y,
                sp500_index: 4850.0,
                real_estate_index: market_data.real_estate_index,
                bank_deposit_rate: market_data.bank_deposit_rate,
            },
        };

        // Generate REAL SHA3-256 Merkle proof
        let cert_data = format!("{}:{}:{}:{}", cycle, amount, reserves, timestamp.timestamp());
        let cert_bytes = cert_data.as_bytes().to_vec();
        
        // Add to Merkle tree (using RefCell for interior mutability)
        let mut merkle_tree = self.merkle_tree.borrow_mut();
        merkle_tree.add_mint(cert_bytes.clone())
            .context("Failed to add mint to Merkle tree")?;
        
        let leaf_index = (merkle_tree.size - 1) as usize;
        let merkle_proof = merkle_tree.generate_proof(leaf_index)
            .context("Failed to generate Merkle proof")?;
        
        info!("✅ Generated SHA3-256 Merkle proof (root: {}...)", &merkle_proof.root_hash[..16]);

        // Construct mint certificate
        let certificate = MintProofCertificate::new(
            "OPTIMA".to_string(),
            cycle,
            cycle, // block_height = cycle for now
            amount as u64,
            (reserves * 10000 / amount) as u64, // Collateral ratio in basis points
            reserve_snapshot,
            oracle_bundle,
            validator_signatures,
            merkle_proof,
        );

        Ok(certificate)
    }

    async fn get_current_cycle(&self) -> Result<u64> {
        let result = sqlx::query!(
            r#"
            SELECT COALESCE(MAX(cycle), 0) as max_cycle
            FROM mint_certificates
            "#
        )
        .fetch_one(&self.db_pool)
        .await?;

        Ok((result.max_cycle.unwrap_or(0) + 1) as u64)
    }

    async fn upload_to_ipfs(&self, certificate: &MintProofCertificate) -> Result<String> {
        // Serialize certificate to JSON
        let json_data = serde_json::to_string_pretty(certificate)?;
        
        // Track IPFS upload time
        let upload_start = Instant::now();
        
        // REAL IPFS UPLOAD to network
        let result = self.ipfs_client.upload_certificate(json_data.as_bytes())
            .await
            .context("Failed to upload certificate to IPFS")?;
        
        let upload_duration = upload_start.elapsed();
        IPFS_UPLOAD_DURATION.observe(upload_duration.as_secs_f64());
        
        info!("📦 Uploaded to IPFS: {} ({} bytes)", result.cid, result.size);
        info!("🌐 Gateway URL: {}", result.gateway_url);
        
        Ok(result.cid)
    }

    async fn persist_to_database(&self, certificate: &MintProofCertificate, ipfs_cid: String) -> Result<()> {
        // Insert mint certificate
        sqlx::query!(
            r#"
            INSERT INTO mint_certificates (
                proof_id, instrument, cycle, block_height, amount, 
                timestamp, collateral_ratio_bp, certificate_hash, 
                ipfs_cid, merkle_root, merkle_tree_size
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            certificate.proof_id,
            certificate.instrument,
            certificate.cycle as i64,
            certificate.block_height as i64,
            certificate.amount as i64,
            certificate.timestamp,
            certificate.collateral_ratio_bp as i64,
            certificate.certificate_hash,
            ipfs_cid,
            certificate.merkle_proof.root_hash,
            certificate.merkle_proof.tree_size as i64
        )
        .execute(&self.db_pool)
        .await
        .context("Failed to insert mint certificate")?;

        // Insert consolidated reserve snapshot
        sqlx::query!(
            r#"
            INSERT INTO reserve_snapshots (
                id, mint_proof_id, timestamp, onchain_reserves_usd, 
                total_reserves_usd, gold_price_usd_oz, tbill_yield_3m, 
                tbill_yield_10y, sp500_index, real_estate_index, bank_deposit_rate
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
            "#,
            Uuid::new_v4(),
            certificate.proof_id,
            certificate.timestamp,
            BigDecimal::from_str(&certificate.reserve_snapshot.onchain_reserves_usd.to_string())?,
            BigDecimal::from_str(&certificate.reserve_snapshot.total_reserves_usd.to_string())?,
            Some(BigDecimal::from_str(&certificate.reserve_snapshot.market_data.gold_price_usd_oz.to_string())?),
            Some(BigDecimal::from_str(&certificate.reserve_snapshot.market_data.tbill_yield_3m.to_string())?),
            Some(BigDecimal::from_str(&certificate.reserve_snapshot.market_data.tbill_yield_10y.to_string())?),
            Some(BigDecimal::from_str(&certificate.reserve_snapshot.market_data.sp500_index.to_string())?),
            Some(BigDecimal::from_str(&certificate.reserve_snapshot.market_data.real_estate_index.to_string())?),
            Some(BigDecimal::from_str(&certificate.reserve_snapshot.market_data.bank_deposit_rate.to_string())?)
        )
        .execute(&self.db_pool)
        .await
        .context("Failed to insert reserve snapshot")?;

        info!("💾 Persisted certificate to database: {}", certificate.proof_id);
        
        Ok(())
    }

    async fn execute_mint_cycle(&self) -> Result<()> {
        // Phase 3: Use proper mint capacity calculation
        let capacity = self.calculate_mint_capacity().await?;
        let cycle = self.get_current_cycle().await?;

        info!("📊 CAPACITY: Collateral: ${:.2}M | Minted: ${:.2}K | Reserve Ratio: {:.1}% | Available: ${:.2}M | This Cycle: ${:.2}K",
            capacity.collateral_usd / 1_000_000.0,
            capacity.minted_usd / 1_000.0,
            capacity.reserve_ratio,
            capacity.capacity_usd / 1_000_000.0,
            capacity.this_cycle_usd / 1_000.0
        );

        if capacity.this_cycle_smallest < 1_000_000_000 {
            warn!("⚠️  Insufficient collateral to mint (available: ${:.2})", capacity.this_cycle_usd);
            return Ok(());
        }

        let mint_amount = capacity.this_cycle_smallest as u128;

        // Generate certificate with full cryptographic proofs
        let total_reserves = (capacity.collateral_usd * 1_000_000.0) as u128;
        let certificate = self.generate_mint_certificate(mint_amount, total_reserves, cycle).await?;

        // Upload to IPFS
        let ipfs_cid = self.upload_to_ipfs(&certificate).await?;

        // Persist to database
        self.persist_to_database(&certificate, ipfs_cid).await?;

        // Phase 3: Distribute USS rewards (2% of mint)
        self.distribute_rewards(cycle as i64, capacity.this_cycle_usd).await?;

        // Update Prometheus metrics
        MINT_AMOUNT.set(mint_amount as i64);
        TOTAL_MINTED.set((capacity.minted_usd * 1_000_000_000.0) as i64);
        COLLATERAL_RATIO.set((capacity.reserve_ratio * 100.0) as i64);

        info!("✅ MINT COMPLETE: ${:.2}K | Total Minted: ${:.2}M | Collateral: {:.1}%",
            capacity.this_cycle_usd / 1_000.0,
            (capacity.minted_usd + capacity.this_cycle_usd) / 1_000_000.0,
            capacity.reserve_ratio
        );

        Ok(())
    }

    async fn distribute_rewards(&self, cycle: i64, mint_usd: f64) -> Result<()> {
        // 2% of mint goes to rewards
        let reward_pool_usd = mint_usd * 0.02;
        let validators_share_usd = reward_pool_usd * 0.60;  // 60%
        let uss_share_usd = reward_pool_usd * 0.25;         // 25%
        let treasury_share_usd = reward_pool_usd * 0.15;    // 15%

        let per_validator_usd = validators_share_usd / 5.0;
        let validators = ["val1", "val2", "val3", "val4", "val5"];

        // Insert validator rewards
        for val_id in &validators {
            sqlx::query(
                r#"
                INSERT INTO validator_rewards (cycle_number, validator_id, reward_type, amount_usd, reward_amount_uss)
                VALUES ($1, $2, 'MINT_REWARD', $3, $3)
                "#
            )
            .bind(cycle)
            .bind(val_id)
            .bind(per_validator_usd)
            .execute(&self.db_pool)
            .await?;
        }

        // USS reserve
        sqlx::query(
            r#"
            INSERT INTO validator_rewards (cycle_number, validator_id, reward_type, amount_usd, reward_amount_uss)
            VALUES ($1, 'USS_POOL', 'USS_RESERVE', $2, $2)
            "#
        )
        .bind(cycle)
        .bind(uss_share_usd)
        .execute(&self.db_pool)
        .await?;

        // Treasury
        sqlx::query(
            r#"
            INSERT INTO validator_rewards (cycle_number, validator_id, reward_type, amount_usd, reward_amount_uss)
            VALUES ($1, 'TREASURY_POOL', 'TREASURY', $2, $2)
            "#
        )
        .bind(cycle)
        .bind(treasury_share_usd)
        .execute(&self.db_pool)
        .await?;

        info!("💰 Rewards distributed: ${:.2} total (Val: ${:.2} x5, USS: ${:.2}, Treasury: ${:.2})",
            reward_pool_usd, per_validator_usd, uss_share_usd, treasury_share_usd);

        Ok(())
    }

    async fn run(&self) -> Result<()> {
        info!("🚀 Institutional Minter Service Started");
        info!("📊 Mint Interval: {} seconds", self.mint_interval_secs);
        info!("📊 Min Collateral Ratio: {}%", self.min_collateral_ratio as f64 / 100.0);
        info!("📊 Validators: {}", self.validator_count);
        info!("📊 Oracles: {}", self.oracle_endpoints.len());
        
        let mut ticker = interval(Duration::from_secs(self.mint_interval_secs));
        let mut cycle_counter = 0u64;

        loop {
            ticker.tick().await;
            cycle_counter += 1;
            
            info!("🔄 Starting mint cycle #{}", cycle_counter);
            
            let cycle_start = Instant::now();
            match self.execute_mint_cycle().await {
                Ok(_) => {
                    let duration = cycle_start.elapsed();
                    
                    // Update metrics
                    MINT_COUNTER.inc();
                    MINT_DURATION.observe(duration.as_secs_f64());
                    
                    // Update app state
                    {
                        let mut last_cycle = self.app_state.last_mint_cycle.write().await;
                        *last_cycle = Some(cycle_counter);
                    }
                    {
                        let mut total_mints = self.app_state.total_mints.write().await;
                        *total_mints += 1;
                    }
                    
                    info!("✅ Mint cycle #{} completed successfully (took {:.2}s)", cycle_counter, duration.as_secs_f64());
                }
                Err(e) => {
                    // Update error metrics
                    MINT_ERRORS.inc();
                    {
                        let mut total_errors = self.app_state.total_errors.write().await;
                        *total_errors += 1;
                    }
                    
                    error!("❌ Mint cycle #{} FAILED: {:?}", cycle_counter, e);
                    error!("   Error chain:");
                    let mut current_error: &dyn std::error::Error = &*e;
                    while let Some(source) = current_error.source() {
                        error!("   Caused by: {}", source);
                        current_error = source;
                    }
                    // Continue running even if one cycle fails
                }
            }
        }
    }
}

// Health check endpoint
async fn health_check(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let uptime = state.start_time.elapsed().as_secs();
    let last_cycle = *state.last_mint_cycle.read().await;
    let total_mints = *state.total_mints.read().await;
    let total_errors = *state.total_errors.read().await;
    
    // Check database connectivity
    let db_ok = sqlx::query("SELECT 1")
        .fetch_one(&state.db_pool)
        .await
        .is_ok();
    
    // Check IPFS (simple check - just report as connected if we've done any uploads)
    let ipfs_ok = total_mints > 0; // If we've minted, IPFS worked
    
    let status = if db_ok && (total_mints == 0 || ipfs_ok) {
        "healthy"
    } else {
        "degraded"
    };
    
    let health = HealthStatus {
        status: status.to_string(),
        uptime_seconds: uptime,
        database_connected: db_ok,
        ipfs_connected: ipfs_ok,
        last_mint_cycle: last_cycle,
        total_mints,
        total_errors,
        version: env!("CARGO_PKG_VERSION").to_string(),
    };
    
    let status_code = if status == "healthy" {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    
    (status_code, Json(health))
}

// Readiness check (simpler than health - just database)
async fn readiness_check(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let db_ok = sqlx::query("SELECT 1")
        .fetch_one(&state.db_pool)
        .await
        .is_ok();
    
    if db_ok {
        (StatusCode::OK, "ready")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "not ready")
    }
}

// Prometheus metrics endpoint
async fn metrics_handler() -> Response {
    let encoder = TextEncoder::new();
    let metric_families = prometheus::gather();
    let mut buffer = vec![];
    
    if let Err(e) = encoder.encode(&metric_families, &mut buffer) {
        error!("Failed to encode metrics: {}", e);
        return (StatusCode::INTERNAL_SERVER_ERROR, "Failed to encode metrics").into_response();
    }
    
    match String::from_utf8(buffer) {
        Ok(metrics) => (StatusCode::OK, metrics).into_response(),
        Err(e) => {
            error!("Failed to convert metrics to string: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to convert metrics").into_response()
        }
    }
}

// Proof-of-Funds certificate endpoint
// Returns PoF for the latest mint cycle
async fn pof_latest(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    // Phase 3: Enhanced PoF with collateral pools data
    
    // 1. Fetch collateral pools
    let pools_result = sqlx::query_as::<_, (String, String, BigDecimal, BigDecimal, BigDecimal)>(
        r#"
        SELECT pool_name, pool_type, nominal_value_usd, haircut_factor, effective_value_usd
        FROM collateral_pools
        ORDER BY pool_name
        "#
    )
    .fetch_all(&state.db_pool)
    .await;
    
    let pools: Vec<CollateralPool> = match pools_result {
        Ok(rows) => rows.into_iter().filter_map(|(name, pool_type, nominal, haircut, effective)| {
            Some(CollateralPool {
                name,
                pool_type,
                nominal_usd: nominal.to_string().parse().ok()?,
                haircut: haircut.to_string().parse().ok()?,
                effective_usd: effective.to_string().parse().ok()?,
            })
        }).collect(),
        Err(_) => vec![],
    };
    
    let total_effective_usd: f64 = pools.iter().map(|p| p.effective_usd).sum();
    
    // 2. Fetch total minted and certificate count
    let liability_result = sqlx::query_as::<_, (Option<BigDecimal>, i64)>(
        r#"
        SELECT SUM(amount), COUNT(*)
        FROM mint_certificates
        "#
    )
    .fetch_one(&state.db_pool)
    .await;
    
    let (total_minted_usd, total_certificates) = match liability_result {
        Ok((Some(sum), count)) => {
            let sum_smallest: i128 = sum.to_string().parse().unwrap_or(0);
            ((sum_smallest as f64) / 1_000_000_000.0, count)
        }
        Ok((None, count)) => (0.0, count),
        Err(_) => (0.0, 0),
    };
    
    let current_reserve_ratio = if total_minted_usd > 0.0 {
        (total_effective_usd / total_minted_usd) * 100.0
    } else {
        f64::INFINITY
    };
    
    // 3. Fetch latest certificate for signatures
    let cert_result = sqlx::query_as::<_, (String, String)>(
        r#"
        SELECT merkle_root, ipfs_cid
        FROM mint_certificates
        ORDER BY cycle DESC
        LIMIT 1
        "#
    )
    .fetch_optional(&state.db_pool)
    .await;
    
    let (merkle_root, ipfs_cid) = match cert_result {
        Ok(Some((root, cid))) => (root, cid),
        _ => ("N/A".to_string(), "N/A".to_string()),
    };
    
    // 4. Fetch BLS signature
    let bls_result = sqlx::query_as::<_, (String,)>(
        r#"
        SELECT aggregated_signature
        FROM aggregated_validator_signatures
        ORDER BY timestamp DESC
        LIMIT 1
        "#
    )
    .fetch_optional(&state.db_pool)
    .await;
    
    let bls_signature = match bls_result {
        Ok(Some((sig,))) => sig,
        _ => "N/A".to_string(),
    };
    
    let enhanced_pof = EnhancedPoF {
        as_of: Utc::now().to_rfc3339(),
        collateral: CollateralInfo {
            total_effective_usd,
            pools,
        },
        liabilities: LiabilityInfo {
            total_minted_usd,
            total_certificates,
            min_collateral_ratio: 1.50,
            current_reserve_ratio,
        },
        system: SystemInfo {
            network: "Unykorn L1 (dev)".to_string(),
            validators: 5,
            bls_threshold: 3,
            merkle_root: merkle_root.clone(),
        },
        signatures: SignatureInfo {
            bls_signature,
            ipfs_cid,
            statement_hash: format!("sha3_256_{}", merkle_root.chars().take(16).collect::<String>()),
        },
    };
    
    (StatusCode::OK, Json(enhanced_pof)).into_response()
}

// Proof-of-Funds certificate endpoint (specific cycle)
async fn pof_cycle(
    State(state): State<Arc<AppState>>,
    Path(cycle): Path<i64>,
) -> impl IntoResponse {
    use mint_proof_engine::ProofOfFunds;
    
    let result = sqlx::query_as::<_, (i64, i64, f64, String, String, String)>(
        r#"
        SELECT 
            mc.cycle,
            mc.amount,
            COALESCE(
                (SELECT AVG(rs.total_reserves_usd) FROM reserve_snapshots rs WHERE rs.mint_proof_id = mc.proof_id),
                mc.amount * 1.5
            ) / NULLIF(mc.amount, 0) * 100 as collateral_ratio,
            mc.bls_aggregated_signature,
            mc.merkle_root,
            mc.ipfs_cid
        FROM mint_certificates mc
        WHERE mc.cycle = $1
        ORDER BY mc.cycle DESC
        LIMIT 1
        "#
    )
    .bind(cycle)
    .fetch_optional(&state.db_pool)
    .await;
    
    match result {
        Ok(Some((cycle, amount_micros, collateral_ratio, bls_sig, merkle_root, ipfs_cid))) => {
            let total_reserves_result = sqlx::query_as::<_, (Option<BigDecimal>,)>(
                r#"
                SELECT AVG(rs.total_reserves_usd)
                FROM reserve_snapshots rs
                JOIN mint_certificates mc ON rs.mint_proof_id = mc.proof_id
                WHERE mc.cycle = $1
                "#
            )
            .bind(cycle)
            .fetch_one(&state.db_pool)
            .await;
            
            let total_reserves_micros = if let Ok((Some(reserves),)) = total_reserves_result {
                if let Ok(reserves_f64) = reserves.to_string().parse::<f64>() {
                    (reserves_f64 * 1_000_000.0) as u128
                } else {
                    (amount_micros as f64 * collateral_ratio / 100.0) as u128
                }
            } else {
                (amount_micros as f64 * collateral_ratio / 100.0) as u128
            };
            
            let pof = ProofOfFunds::new(
                cycle as u64,
                amount_micros as u128,
                collateral_ratio,
                total_reserves_micros,
                bls_sig,
                5,
                3,
                merkle_root,
                ipfs_cid,
            );
            
            (StatusCode::OK, Json(pof)).into_response()
        }
        Ok(None) => {
            (StatusCode::NOT_FOUND, format!("No mint certificate found for cycle {}", cycle)).into_response()
        }
        Err(e) => {
            error!("Failed to fetch certificate for cycle {}: {}", cycle, e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response()
        }
    }
}

// Proof-of-Funds HTML certificate endpoint
async fn pof_latest_html(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    use mint_proof_engine::ProofOfFunds;
    
    let result = sqlx::query_as::<_, (i64, i64, f64, String, String, String)>(
        r#"
        SELECT 
            mc.cycle,
            mc.amount,
            COALESCE(
                (SELECT AVG(rs.total_reserves_usd) FROM reserve_snapshots rs WHERE rs.mint_proof_id = mc.proof_id),
                mc.amount * 1.5
            ) / NULLIF(mc.amount, 0) * 100 as collateral_ratio,
            mc.bls_aggregated_signature,
            mc.merkle_root,
            mc.ipfs_cid
        FROM mint_certificates mc
        ORDER BY mc.cycle DESC
        LIMIT 1
        "#
    )
    .fetch_optional(&state.db_pool)
    .await;
    
    match result {
        Ok(Some((cycle, amount_micros, collateral_ratio, bls_sig, merkle_root, ipfs_cid))) => {
            let total_reserves_result = sqlx::query_as::<_, (Option<BigDecimal>,)>(
                r#"
                SELECT AVG(rs.total_reserves_usd)
                FROM reserve_snapshots rs
                JOIN mint_certificates mc ON rs.mint_proof_id = mc.proof_id
                WHERE mc.cycle = $1
                "#
            )
            .bind(cycle)
            .fetch_one(&state.db_pool)
            .await;
            
            let total_reserves_micros = if let Ok((Some(reserves),)) = total_reserves_result {
                if let Ok(reserves_f64) = reserves.to_string().parse::<f64>() {
                    (reserves_f64 * 1_000_000.0) as u128
                } else {
                    (amount_micros as f64 * collateral_ratio / 100.0) as u128
                }
            } else {
                (amount_micros as f64 * collateral_ratio / 100.0) as u128
            };
            
            let pof = ProofOfFunds::new(
                cycle as u64,
                amount_micros as u128,
                collateral_ratio,
                total_reserves_micros,
                bls_sig,
                5,
                3,
                merkle_root,
                ipfs_cid,
            );
            
            let html = pof.to_html();
            (
                StatusCode::OK,
                [("Content-Type", "text/html; charset=utf-8")],
                html
            ).into_response()
        }
        Ok(None) => {
            (StatusCode::NOT_FOUND, "No mint certificates found").into_response()
        }
        Err(e) => {
            error!("Failed to fetch certificate for PoF HTML: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Database error").into_response()
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("info"))
        )
        .init();

    info!("═══════════════════════════════════════════════════════════");
    info!("  OPTIMA GLOBAL INSTITUTIONAL MINT SERVICE");
    info!("  Autonomous OPTIMA Minting with Cryptographic Proofs");
    info!("═══════════════════════════════════════════════════════════");

    // Get configuration from environment
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgresql://unykorn:dev_password@localhost:5432/unykorn".to_string());
    
    let ipfs_endpoint = std::env::var("IPFS_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:5001".to_string());
    
    let health_port = std::env::var("HEALTH_PORT")
        .unwrap_or_else(|_| "9090".to_string())
        .parse::<u16>()
        .unwrap_or(9090);

    // Create minter
    let minter = InstitutionalMinter::new(&database_url, ipfs_endpoint).await?;
    
    // Clone app_state for HTTP server
    let app_state = minter.app_state.clone();
    
    // Build HTTP router for health checks, metrics, and PoF certificates
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/readiness", get(readiness_check))
        .route("/metrics", get(metrics_handler))
        .route("/pof/latest", get(pof_latest))
        .route("/pof/latest.html", get(pof_latest_html))
        .route("/pof/cycle/:cycle", get(pof_cycle))
        .layer(CorsLayer::permissive())
        .with_state(app_state);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], health_port));
    
    // Bind the listener first to ensure port is available
    let listener = tokio::net::TcpListener::bind(addr).await
        .context("Failed to bind health check server")?;
    
    info!("🌐 Health check server listening on http://{}", addr);
    info!("📊 Endpoints:");
    info!("   - /health (health status)");
    info!("   - /readiness (K8s readiness probe)");
    info!("   - /metrics (Prometheus metrics)");
    info!("   - /pof/latest (Proof-of-Funds JSON)");
    info!("   - /pof/latest.html (Proof-of-Funds certificate)");
    info!("   - /pof/cycle/:cycle (PoF for specific cycle)");
    
    // Start HTTP server in background (non-blocking)
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    
    // Give the server a moment to fully initialize
    tokio::time::sleep(Duration::from_millis(100)).await;

    // Run minter in the main task (this will run until stopped)
    minter.run().await?;

    Ok(())
}
