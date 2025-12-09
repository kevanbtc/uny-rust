use anyhow::Result;
use automation::AutomationController;
use axum::{extract::State as AxumState, routing::{get, post}, Json, Router};
use common::{Block, PolicyDecision, Transaction, RiskLevel};
use consensus::{next_block_id, ConsensusEngine, SingleNodeConsensus};
use genesis::build_genesis;
use identity::IdentityRecord;
use ledger::Ledger;
use policy::{LocalRulesEngine, PolicyEngine};
use rpc::status;
use serde::{Deserialize, Serialize};
use state::ChainState;
use std::sync::Arc;
use tokio::sync::{Mutex, RwLock};
use tokio::time::{sleep, Duration, Instant};
use tracing::{info, error};
use tracing_subscriber::EnvFilter;
use vm::VirtualMachine;
use rand::Rng;

mod metrics;
mod ai_policy_advisor;
mod unified_handlers;
mod subdomain_handlers;
mod unykorn_identity_handlers;
mod vault_integration;

#[cfg(feature = "ai-policy")]
use policy::HttpPolicyClient;

use ai_policy_advisor::PolicyAdvisor;

// Economic modules
use integration::EconomicEngine;
use learncoin::{EffortType, ValidationProof, RewardMultipliers, MintingConfig};
use identity::IdentitySector;
use vault::AssetType;
use compliance;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use credit_ledger::CreditLedger;

// Economic constants
const MIN_FEE_THRESHOLD: u64 = 1; // Minimum fee required for inclusion (anti-spam)
const MAX_AGE_BONUS: f32 = 0.5; // Maximum age bonus multiplier (50%)
const AGE_SCALE_SECONDS: f32 = 60.0; // Seconds to reach max age bonus

// AI Policy Advisor constants (Phase 3A - Advisory Mode)
const AI_ADVISOR_ENABLED: bool = true; // Set to false to disable AI advisory
const AI_ADVISOR_POLL_INTERVAL: u64 = 10; // Poll every N blocks

fn ai_advisor_url() -> String {
    std::env::var("AI_POLICY_URL").unwrap_or_else(|_| "http://localhost:8788".to_string())
}

// Phase 3B - Bounded Authority (Hybrid AI Control)
const PHASE_3B_ENABLED: bool = false; // Set to true to enable bounded AI authority
const AI_AUTHORITY_WEIGHT: f32 = 0.20; // AI controls 20% of fee adjustment
const AI_MIN_CONFIDENCE: f64 = 0.6; // Minimum confidence to apply AI recommendations
const AI_MAX_DELTA: f32 = 0.3; // Maximum 30% change from current policy
const AI_CIRCUIT_BREAKER_THRESHOLD: f32 = 0.5; // Disable AI if divergence >50%

#[derive(Clone, Debug)]
struct PendingTransaction {
    tx: Transaction,
    priority: f32,
    submitted_at: std::time::Instant,
}

impl PendingTransaction {
    fn new(tx: Transaction) -> Self {
        Self {
            tx,
            priority: 0.0,
            submitted_at: std::time::Instant::now(),
        }
    }
    
    fn calculate_priority(&mut self, decision: &PolicyDecision, ai_multiplier: Option<f32>) {
        // Priority = amount × blended multiplier × age bonus
        let age_secs = self.submitted_at.elapsed().as_secs_f32();
        let age_bonus = 1.0 + (age_secs / AGE_SCALE_SECONDS).min(MAX_AGE_BONUS);
        
        // Phase 3B: Blend current policy with AI recommendation
        let effective_multiplier = if let Some(ai_mult) = ai_multiplier {
            decision.fee_multiplier * (1.0 - AI_AUTHORITY_WEIGHT) + ai_mult * AI_AUTHORITY_WEIGHT
        } else {
            decision.fee_multiplier
        };
        
        self.priority = self.tx.amount as f32 * effective_multiplier * age_bonus;
    }
    
    fn age_seconds(&self) -> f32 {
        self.submitted_at.elapsed().as_secs_f32()
    }
}

type SharedLedger = Arc<RwLock<Ledger>>;
type SharedState = Arc<RwLock<ChainState>>;
type Mempool = Arc<Mutex<Vec<PendingTransaction>>>;

#[derive(Clone)]
struct AppState {
    ledger: SharedLedger,
    state: SharedState,
    mempool: Mempool,
    policy_engine: Arc<dyn PolicyEngine>,
    chain_id: u64,
    ai_advisor: Option<Arc<Mutex<PolicyAdvisor>>>,
    economic_engine: Arc<Mutex<EconomicEngine>>,
    db_pool: Option<Arc<sqlx::PgPool>>,
    compliance_engine: Option<Arc<compliance::ComplianceEngine>>,
    notary_ledger: Arc<Mutex<notary::NotaryLedger>>,
    ip_registrar: Arc<Mutex<ip_registrar::IpRegistrar>>,
    credit_ledger: Arc<Mutex<CreditLedger>>,
    openai_service: Arc<Mutex<openai_integration::OpenAIService>>,
    affiliate_engine: Arc<Mutex<AffiliateEngine>>,
}

// Placeholder affiliate engine (will be replaced with smart contract interaction)
pub struct AffiliateEngine;
impl AffiliateEngine {
    pub async fn register_purchase(&self, _buyer: &str, _referrer: &str, _amount: f64, _product: &str) -> Result<()> {
        Ok(())
    }
}

#[derive(Serialize)]
struct StatusResponse {
    height: u64,
    protocol_revenue: u64,
    total_fees: u64,
    mempool_size: usize,
    mempool_total_value: u64,
    ai_priority_enabled: bool,
}

#[derive(Serialize)]
struct SubmitResponse {
    tx_hash: String,
    message: String,
}

#[derive(Debug)]
struct MevAnalysis {
    original_order: Vec<String>,
    priority_order: Vec<String>,
    reordered_count: usize,
    rejected_count: usize,
    total_value_reordered: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("info".parse()?))
        .init();

    // Register Prometheus metrics
    metrics::register_metrics();
    info!("prometheus metrics registered");

    let chain_id = 8810u64;
    let (genesis_block, genesis_state) = build_genesis(chain_id);
    let mut ledger = Ledger::new();
    ledger.push_block(genesis_block.clone())?;

    let shared_ledger = Arc::new(RwLock::new(ledger));
    let shared_state = Arc::new(RwLock::new(genesis_state));
    let mempool = Arc::new(Mutex::new(Vec::new()));

    let policy_engine = build_policy_engine();

    // Initialize AI Policy Advisor (Phase 3A - Advisory Mode)
    let ai_advisor = if AI_ADVISOR_ENABLED {
        let url = ai_advisor_url();
        info!(
            url = %url,
            poll_interval = AI_ADVISOR_POLL_INTERVAL,
            "AI Policy Advisor enabled (advisory mode - no automatic changes)"
        );
        Some(Arc::new(Mutex::new(PolicyAdvisor::new(
            url,
            AI_ADVISOR_POLL_INTERVAL,
        ))))
    } else {
        info!("AI Policy Advisor disabled");
        None
    };

    // Initialize Economic Engine
    let economic_engine = Arc::new(Mutex::new(EconomicEngine::new(MintingConfig::default())));
    info!("Economic Engine initialized (LearnCoin PoE)");

    // Connect to Postgres (optional for vault persistence)
    let db_pool = match std::env::var("DATABASE_URL") {
        Ok(url) => {
            info!("Connecting to Postgres for vault persistence: {}", url);
            match sqlx::PgPool::connect(&url).await {
                Ok(pool) => {
                    info!("✅ Connected to Postgres - vault persistence enabled");
                    Some(Arc::new(pool))
                }
                Err(e) => {
                    info!("⚠️  Failed to connect to Postgres: {} - vaults will be in-memory only", e);
                    None
                }
            }
        }
        Err(_) => {
            info!("ℹ️  DATABASE_URL not set - vaults will be in-memory only");
            None
        }
    };

    // Initialize compliance engine if database is available
    let compliance_engine = if db_pool.is_some() {
        info!("✅ Initializing ComplianceEngine with database");
        Some(Arc::new(compliance::ComplianceEngine::new("energy_l1_v0.1.0".to_string())))
    } else {
        info!("⚠️  ComplianceEngine disabled (no database)");
        None
    };

    // Initialize Notary Ledger (Legal OS)
    let notary_ledger = Arc::new(Mutex::new(notary::NotaryLedger::new()));
    info!("✅ Notary Ledger initialized (certificate minting enabled)");

    // Initialize IP Registrar (IP Lockbox)
    let ip_registrar = Arc::new(Mutex::new(ip_registrar::IpRegistrar::new()));
    info!("✅ IP Registrar initialized (intellectual property registration enabled)");

    // Initialize HandshakeCredits Ledger (Revenue Engine)
    let credit_ledger = Arc::new(Mutex::new(CreditLedger::new()));
    info!("✅ HandshakeCredits Ledger initialized (prepaid credit system enabled)");

    // Initialize OpenAI service
    let openai_service = match openai_integration::OpenAIService::new() {
        Ok(service) => {
            info!("✅ OpenAI service initialized");
            Arc::new(Mutex::new(service))
        },
        Err(e) => {
            error!("⚠️  OpenAI service initialization failed: {}. Voice/AI features disabled.", e);
            Arc::new(Mutex::new(openai_integration::OpenAIService::new().unwrap()))
        }
    };

    let app_state = AppState {
        ledger: shared_ledger.clone(),
        state: shared_state.clone(),
        mempool: mempool.clone(),
        policy_engine: policy_engine.clone(),
        chain_id,
        ai_advisor: ai_advisor.clone(),
        economic_engine: economic_engine.clone(),
        db_pool,
        compliance_engine,
        notary_ledger: notary_ledger.clone(),
        ip_registrar: ip_registrar.clone(),
        credit_ledger: credit_ledger.clone(),
        openai_service,
        affiliate_engine: Arc::new(Mutex::new(AffiliateEngine)),
    };

    // Start automation
    let automation = AutomationController::new(policy_engine.clone(), Duration::from_secs(5));
    tokio::spawn(async move {
        automation.run().await;
    });

    // Start RPC server
    let rpc_state = app_state.clone();
    tokio::spawn(async move {
        info!("RPC server task starting...");
        if let Err(e) = start_rpc_server(rpc_state).await {
            error!("RPC server failed: {:?}", e);
        }
        info!("RPC server task exited");
    });

    // Start multi-agent transaction sources
    let agents_state = app_state.clone();
    tokio::spawn(async move {
        run_agent_sources(agents_state).await;
    });

    // Start uptime counter
    let uptime_state = app_state.clone();
    tokio::spawn(async move {
        loop {
            sleep(Duration::from_secs(1)).await;
            metrics::UPTIME_SECONDS.inc();
        }
    });

    info!("node starting with AI-priority mempool and spam protection");
    println!("Starting Unykorn L1 (chain id {chain_id})");
    println!("🧠 AI-PRIORITY MEMPOOL + MEV ANALYSIS ENABLED");
    println!("💰 Minimum fee: {} (spam protection active)", MIN_FEE_THRESHOLD);
    
    if AI_ADVISOR_ENABLED {
        println!("🤖 AI POLICY ADVISOR: ENABLED (Phase 3A - Advisory Mode)");
        println!("   ↳ Polling optimizer every {} blocks", AI_ADVISOR_POLL_INTERVAL);
        println!("   ↳ Shadow mode: recommendations logged, NOT applied");
        println!("   ↳ Optimizer URL: {}", ai_advisor_url());
    }
    
    println!("AI-powered governance active");
    println!("Revenue generation enabled");
    println!("RPC server: http://localhost:3030");
    println!("Dashboard: http://localhost:3030/dashboard");
    println!("📊 Metrics: http://localhost:3030/metrics\n");

    // Continuous block production loop
    loop {
        produce_block(&app_state).await?;
        
        let ledger = shared_ledger.read().await;
        let state = shared_state.read().await;
        let status = status(&ledger);
        
        info!(
            height = status.height,
            revenue = state.protocol_revenue,
            total_fees = state.total_fees_collected,
            "block produced"
        );
        
        println!(
            "Block #{} | Revenue: {} | Total Fees: {}",
            status.height, state.protocol_revenue, state.total_fees_collected
        );
        
        sleep(Duration::from_secs(3)).await;
    }
}

async fn produce_block(app: &AppState) -> Result<()> {
    let block_start = Instant::now();
    let vm = VirtualMachine::new();
    
    // Pull pending transactions from mempool
    let mut mempool = app.mempool.lock().await;
    let mempool_size_before = mempool.len();
    let mut pending_txs = mempool.drain(..).collect::<Vec<_>>();
    drop(mempool);
    
    // Update mempool metrics
    metrics::MEMPOOL_SIZE.set(0); // Drained
    
    // Add coordinator transaction if mempool empty
    if pending_txs.is_empty() {
        let mut rng = rand::thread_rng();
        let amount = rng.gen_range(50..500);
        pending_txs.push(PendingTransaction::new(
            Transaction::new("coordinator", "treasury", amount)
        ));
    }
    
    // Track original order for MEV analysis
    let original_order: Vec<String> = pending_txs.iter()
        .map(|p| p.tx.tx_hash.clone())
        .collect();
    
    // Evaluate all transactions with AI and DYNAMICALLY calculate priorities
    let mut evaluated_pending = Vec::new();
    let mut rejected_count = 0;
    for mut pending in pending_txs {
        let eval_start = Instant::now();
        let decision = app.policy_engine.evaluate(&pending.tx).await?;
        let eval_duration = eval_start.elapsed();
        
        // Track AI metrics
        metrics::AI_EVALUATIONS.inc();
        metrics::AI_EVALUATION_TIME.observe(eval_duration.as_secs_f64());
        metrics::AI_FEE_MULTIPLIER.observe(decision.fee_multiplier as f64);
        
        match decision.risk {
            RiskLevel::Low => metrics::AI_RISK_LOW.inc(),
            RiskLevel::Medium => metrics::AI_RISK_MEDIUM.inc(),
            RiskLevel::High => metrics::AI_RISK_HIGH.inc(),
        }
        
        // Calculate base fee and check minimum threshold (SPAM PROTECTION)
        let base_fee = (pending.tx.amount as f32 * 0.01).max(1.0) as u64;
        let fee = (base_fee as f32 * decision.fee_multiplier) as u64;
        
        if fee < MIN_FEE_THRESHOLD {
            info!(
                tx_hash = %pending.tx.tx_hash,
                fee = fee,
                threshold = MIN_FEE_THRESHOLD,
                "transaction rejected: fee below minimum threshold"
            );
            rejected_count += 1;
            metrics::TRANSACTIONS_REJECTED.inc();
            continue; // Skip this transaction
        }
        
        // DYNAMIC PRIORITY RECALCULATION (prevents gaming)
        // Phase 3B: Pass AI multiplier for bounded authority blending
        pending.calculate_priority(&decision, None); // AI adjustment happens per-block, not per-tx
        evaluated_pending.push((pending, decision, fee));
    }
    
    // Sort by priority (highest first) - MEV-AWARE AI OPTIMIZATION
    evaluated_pending.sort_by(|a, b| {
        b.0.priority.partial_cmp(&a.0.priority).unwrap_or(std::cmp::Ordering::Equal)
    });
    
    // Track reordered order for MEV analysis
    let priority_order: Vec<String> = evaluated_pending.iter()
        .map(|(p, _, _)| p.tx.tx_hash.clone())
        .collect();
    
    let reordered_count = original_order.iter().zip(&priority_order)
        .filter(|(a, b)| a != b)
        .count();
    
    let total_value_reordered: u64 = evaluated_pending.iter()
        .map(|(p, _, _)| p.tx.amount)
        .sum();
    
    // MEV ANALYSIS LOGGING & METRICS
    if reordered_count > 0 {
        metrics::MEV_BLOCKS_WITH_REORDERING.inc();
        metrics::MEV_REORDERED_TRANSACTIONS.inc_by(reordered_count as u64);
        metrics::MEV_REORDERED_VALUE.inc_by(total_value_reordered as u64);
    }
    
    if reordered_count > 0 || rejected_count > 0 {
        info!(
            original_count = original_order.len(),
            included_count = evaluated_pending.len(),
            rejected = rejected_count,
            reordered = reordered_count,
            total_value = total_value_reordered,
            "MEV analysis: priority reordering applied"
        );
    }
    
    // Apply fees and build final transaction list
    let mut evaluated_txs = Vec::new();
    let mut block_revenue: u64 = 0;
    for (pending, decision, fee) in evaluated_pending {
        // Track per-transaction metrics before consuming pending
        let priority = pending.priority;
        let age = pending.age_seconds();
        
        let tx = pending.tx.with_fee(fee);
        
        metrics::TRANSACTION_PRIORITY.observe(priority as f64);
        metrics::TRANSACTION_AGE.observe(age as f64);
        metrics::FEES_PER_TRANSACTION.observe(fee as f64);
        block_revenue += fee;
        
        info!(
            tx_hash = %tx.tx_hash,
            amount = tx.amount,
            fee = tx.fee,
            priority = priority,
            age_secs = age,
            risk = ?decision.risk,
            multiplier = decision.fee_multiplier,
            "transaction included in block"
        );
        evaluated_txs.push(tx);
    }
    
    let mut state = app.state.write().await;
    let exec = vm.execute_block(&mut state, &evaluated_txs)?;

    let mut ledger = app.ledger.write().await;
    let parent_id = ledger.latest_block().map(|b| b.id).unwrap_or(0);
    let block_id = next_block_id(parent_id);
    let tx_count = evaluated_txs.len();
    
    let block = Block {
        id: block_id,
        parent_id,
        chain_id: app.chain_id,
        transactions: evaluated_txs,
        events: exec.events,
    };

    let consensus = SingleNodeConsensus::default();
    consensus.validate_block(&block)?;
    ledger.push_block(block.clone())?;
    
    // Update block and revenue metrics
    let block_duration = block_start.elapsed();
    metrics::BLOCKS_PRODUCED.inc();
    metrics::BLOCK_HEIGHT.set(block.id as i64);
    metrics::BLOCK_PRODUCTION_TIME.observe(block_duration.as_secs_f64());
    metrics::TRANSACTIONS_PER_BLOCK.observe(tx_count as f64);
    metrics::REVENUE_PER_BLOCK.observe(block_revenue as f64);
    metrics::PROTOCOL_REVENUE.set(state.protocol_revenue as f64);
    metrics::TOTAL_FEES.set(state.total_fees_collected as f64);
    
    // AI Policy Advisor: Poll for recommendations (Phase 3A - Advisory Mode)
    // Phase 3B: Bounded Authority (if enabled and confidence threshold met)
    let ai_multiplier_adjustment: Option<f32> = if let Some(advisor_arc) = &app.ai_advisor {
        let mut advisor = advisor_arc.lock().await;
        
        if advisor.should_poll(block_id) {
            // Calculate current average multiplier from recent decisions
            let current_multiplier = 1.0f32; // In Phase 3A, we use a baseline value
            
            metrics::AI_RECOMMENDATION_POLLS.inc();
            
            match advisor.poll_recommendation(block_id, current_multiplier).await {
                Ok(comparison) => {
                    // Update AI recommendation metrics
                    metrics::AI_RECOMMENDATION_CURRENT_MULTIPLIER.set(comparison.ai_recommended_multiplier);
                    metrics::AI_RECOMMENDATION_DELTA.set(comparison.delta_multiplier);
                    metrics::AI_RECOMMENDATION_CONFIDENCE.set(comparison.confidence_score);
                    
                    let divergence_pct = (comparison.delta_multiplier / current_multiplier as f64) * 100.0;
                    metrics::AI_POLICY_DIVERGENCE.set(divergence_pct);
                    
                    // Phase 3B: Safety checks for bounded authority
                    let ai_mult = comparison.ai_recommended_multiplier as f32;
                    let delta = (ai_mult - current_multiplier).abs();
                    let confidence = comparison.confidence_score;
                    
                    let passes_confidence = confidence >= AI_MIN_CONFIDENCE;
                    let passes_delta = delta <= AI_MAX_DELTA;
                    let passes_circuit_breaker = divergence_pct.abs() <= AI_CIRCUIT_BREAKER_THRESHOLD as f64;
                    
                    let can_apply = PHASE_3B_ENABLED && passes_confidence && passes_delta && passes_circuit_breaker;
                    
                    if can_apply {
                        info!(
                            block = block_id,
                            current = current_multiplier,
                            recommended = ai_mult,
                            delta = delta,
                            divergence_pct = divergence_pct,
                            confidence = confidence,
                            authority_weight = AI_AUTHORITY_WEIGHT,
                            "📊 AI POLICY APPLIED (bounded authority)"
                        );
                        Some(ai_mult)
                    } else {
                        info!(
                            block = block_id,
                            current = current_multiplier,
                            recommended = ai_mult,
                            delta = delta,
                            divergence_pct = divergence_pct,
                            confidence = confidence,
                            passes_confidence = passes_confidence,
                            passes_delta = passes_delta,
                            passes_circuit_breaker = passes_circuit_breaker,
                            "📊 AI POLICY ADVISORY (not applied - safety checks failed)"
                        );
                        None
                    }
                }
                Err(e) => {
                    metrics::AI_RECOMMENDATION_FAILURES.inc();
                    info!(
                        block = block_id,
                        error = %e,
                        "AI policy advisor poll failed"
                    );
                    None
                }
            }
        } else {
            None
        }
    } else {
        None
    };
    
    // Store AI multiplier for use in next block's priority calculations
    // In Phase 3B, this will blend with human policy decisions
    if ai_multiplier_adjustment.is_some() {
        metrics::AI_POLICY_CHANGES.inc();
    }
    
    Ok(())
}

fn build_policy_engine() -> Arc<dyn PolicyEngine> {
    #[cfg(feature = "ai-policy")]
    if let Ok(endpoint) = std::env::var("AI_POLICY_ENDPOINT") {
        if !endpoint.trim().is_empty() {
            info!(%endpoint, "using remote AI policy endpoint");
            return Arc::new(HttpPolicyClient::new(endpoint));
        }
    }

    info!("using local deterministic policy engine");
    Arc::new(LocalRulesEngine::new(seed_identities()))
}

async fn start_rpc_server(app: AppState) -> Result<()> {
    info!("Building router with {} routes...", 16);
    info!("✅ Compliance module imported and ready");
    let router = Router::new()
        .route("/status", get(handle_status))
        .route("/submit", post(handle_submit))
        .route("/dashboard", get(handle_dashboard))
        .route("/metrics", get(handle_metrics))
        // NEW: Universal multi-sector endpoints
        .route("/identity/register", post(register_identity_handler))
        .route("/identity/:identity_id/state", get(get_identity_state_handler))
        .route("/vault/:identity_id/convert", post(convert_asset_handler))
        .route("/vault/:identity_id/redeem", post(redeem_asset_handler))
        .route("/sector/:sector/submit-event", post(submit_sector_event_handler))
        // Compliance endpoints
        .route("/compliance/:identity_id", get(get_compliance_receipts_handler))
        .route("/compliance/tx/:tx_hash", get(get_compliance_receipt_by_tx_handler))
        // Notary & IP endpoints (Legal OS)
        .route("/notary/mint", post(mint_certificate_handler))
        .route("/notary/certificate/:cert_id", get(get_certificate_handler))
        .route("/notary/owner/:owner_id", get(list_certificates_by_owner_handler))
        .route("/ip/register", post(register_ip_handler))
        .route("/ip/registration/:ip_id", get(get_ip_registration_handler))
        .route("/ip/owner/:owner_id", get(list_ip_by_owner_handler))
        .route("/ip/transfer/:ip_id", post(transfer_ip_handler))
        // HandshakeCredits endpoints (Revenue Engine)
        .route("/credits/purchase", post(purchase_credits_handler))
        .route("/credits/balance/:owner_id", get(get_credit_balance_handler))
        .route("/credits/consume", post(consume_credits_handler))
        .route("/credits/convert", post(convert_credits_to_hsk_handler))
        .route("/credits/transactions/:owner_id", get(get_credit_transactions_handler))
        .route("/credits/admin/mint", post(admin_mint_credits_handler))
        // TLD Registry endpoints (Unified Sovereign Platform)
        .route("/tld/mint", post(unified_handlers::mint_tld_handler))
        .route("/tld/available", get(unified_handlers::get_available_tlds_handler))
        .route("/tld/config/:tld_name", get(unified_handlers::get_tld_config_handler))
        // Subdomain minting endpoints (Sovereign Identity System)
        .route("/subdomain/mint", post(subdomain_handlers::mint_subdomain_handler))
        .route("/subdomain/check", get(subdomain_handlers::check_subdomain_availability))
        .route("/subdomain/info/:domain", get(subdomain_handlers::get_subdomain_info))
        .route("/subdomain/owner/:owner", get(subdomain_handlers::list_subdomains_by_owner))
        // USS-2 Identity Object endpoints (Sovereign UUID-based identities)
        .route("/identity/subdomain/check", get(unykorn_identity_handlers::check_subdomain_availability))
        .route("/identity/subdomain/mint", post(unykorn_identity_handlers::mint_subdomain_handler))
        .route("/identity/:domain", get(unykorn_identity_handlers::get_subdomain_complete))
        .route("/identity/owner/:address", get(unykorn_identity_handlers::list_subdomains_by_owner))
        // USS-11 Vault Account endpoints (Sovereign UUID-based vaults)
        .route("/vault/:vault_id/balance/:asset", get(vault_integration::get_vault_balance_handler))
        .route("/vault/:vault_id/balances", get(vault_integration::get_all_vault_balances_handler))
        .route("/vault/owner/:identity_id", get(vault_integration::get_vaults_by_owner_handler))
        // Affiliate endpoints
        .route("/affiliate/stats/:address", get(unified_handlers::get_affiliate_stats_handler))
        // RWA endpoints
        .route("/rwa/mint", post(unified_handlers::mint_rwa_handler))
        // PoF endpoints
        .route("/pof/generate", post(unified_handlers::generate_pof_handler))
        // LEGACY: Education-specific endpoints (backward compatibility)
        .route("/identity/register-student", post(register_student_handler))
        .route("/learncoin/submit-effort", post(submit_effort_handler))
        .route("/vault/:student_id/convert-to-bond", post(convert_to_bond_handler))
        .route("/vault/:student_id/redeem-stable", post(redeem_stable_handler))
        .route("/identity/:student_id/student-state", get(get_student_state_handler))
        .with_state(app);

    info!("Router built successfully");
    let addr = std::net::SocketAddr::from(([0, 0, 0, 0], 3030));
    info!("Attempting to bind to {addr}...");
    let listener = tokio::net::TcpListener::bind(addr).await
        .map_err(|e| anyhow::anyhow!("Failed to bind to {}: {}", addr, e))?;
    info!("RPC server listening on {addr}");
    info!("Economic endpoints: /identity/register, /learncoin/submit-effort, /vault/:id/*");
    info!("Starting axum serve loop...");
    let result = axum::serve(listener, router.into_make_service()).await;
    error!("⚠️  AXUM SERVE EXITED! This should never happen! Result: {:?}", result);
    result.map_err(|e| anyhow::anyhow!("Axum serve failed: {}", e))?;
    Ok(())
}

async fn handle_status(AxumState(app): AxumState<AppState>) -> Json<StatusResponse> {
    let ledger = app.ledger.read().await;
    let state = app.state.read().await;
    let mempool = app.mempool.lock().await;
    let status = status(&ledger);
    let mempool_total_value: u64 = mempool.iter().map(|p| p.tx.amount).sum();
    Json(StatusResponse {
        height: status.height as u64,
        protocol_revenue: state.protocol_revenue,
        total_fees: state.total_fees_collected,
        mempool_size: mempool.len(),
        mempool_total_value,
        ai_priority_enabled: true,
    })
}

async fn handle_submit(
    AxumState(app): AxumState<AppState>,
    Json(tx): Json<Transaction>,
) -> Json<SubmitResponse> {
    let tx_hash = tx.tx_hash.clone();
    let mut mempool = app.mempool.lock().await;
    let mempool_value: u64 = mempool.iter().map(|p| p.tx.amount).sum();
    mempool.push(PendingTransaction::new(tx.clone()));
    
    // Update mempool metrics
    metrics::TRANSACTIONS_SUBMITTED.inc();
    metrics::MEMPOOL_SIZE.set(mempool.len() as i64);
    metrics::MEMPOOL_VALUE.set((mempool_value + tx.amount) as f64);
    
    info!(tx_hash = %tx_hash, "transaction submitted to AI-priority mempool");
    Json(SubmitResponse {
        tx_hash,
        message: "Transaction accepted for AI prioritization".into(),
    })
}

async fn handle_metrics() -> String {
    metrics::metrics_text()
}

async fn handle_dashboard(AxumState(app): AxumState<AppState>) -> axum::response::Html<String> {
    let ledger = app.ledger.read().await;
    let state = app.state.read().await;
    let mempool = app.mempool.lock().await;
    let status = status(&ledger);
    
    let mempool_total_value: u64 = mempool.iter().map(|p| p.tx.amount).sum();
    
    let html = format!(
        r#"<!DOCTYPE html>
<html>
<head>
    <title>Unykorn L1 Dashboard</title>
    <meta http-equiv="refresh" content="2">
    <style>
        body {{ font-family: system-ui; padding: 2rem; background: #0a0e27; color: #e0e7ff; }}
        .container {{ max-width: 1200px; margin: 0 auto; }}
        h1 {{ color: #818cf8; margin-bottom: 0.5rem; }}
        .subtitle {{ color: #a5b4fc; margin-bottom: 2rem; }}
        .badge {{ display: inline-block; padding: 0.25rem 0.75rem; background: #7c3aed; color: #e9d5ff; border-radius: 12px; font-size: 0.75rem; margin-left: 0.5rem; }}
        .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(220px, 1fr)); gap: 1.5rem; margin-bottom: 2rem; }}
        .card {{ background: #1e1b4b; border: 1px solid #4c1d95; border-radius: 8px; padding: 1.5rem; }}
        .card h2 {{ color: #c7d2fe; font-size: 0.875rem; margin: 0 0 0.5rem 0; text-transform: uppercase; }}
        .card .value {{ font-size: 2rem; font-weight: bold; color: #818cf8; }}
        .card .label {{ font-size: 0.75rem; color: #a5b4fc; margin-top: 0.25rem; }}
        .status {{ display: inline-block; padding: 0.25rem 0.75rem; background: #065f46; color: #6ee7b7; border-radius: 12px; font-size: 0.875rem; }}
    </style>
</head>
<body>
    <div class="container">
        <h1>🦄 Unykorn L1 Revenue Dashboard</h1>
        <p class="subtitle">Chain ID: {} | <span class="status">● LIVE</span> <span class="badge">🧠 AI-PRIORITY ENABLED</span></p>
        
        <div class="grid">
            <div class="card">
                <h2>Block Height</h2>
                <div class="value">{}</div>
                <div class="label">Latest block</div>
            </div>
            <div class="card">
                <h2>Protocol Revenue</h2>
                <div class="value">{}</div>
                <div class="label">Total earned</div>
            </div>
            <div class="card">
                <h2>Total Fees</h2>
                <div class="value">{}</div>
                <div class="label">All-time collection</div>
            </div>
            <div class="card">
                <h2>Mempool Size</h2>
                <div class="value">{}</div>
                <div class="label">Pending transactions</div>
            </div>
            <div class="card">
                <h2>Mempool Value</h2>
                <div class="value">{}</div>
                <div class="label">Total pending volume</div>
            </div>
        </div>
        
        <div class="card">
            <h2>Submit Transaction</h2>
            <p style="margin: 1rem 0; color: #a5b4fc;">POST to <code style="background:#0f172a;padding:0.25rem 0.5rem;border-radius:4px;">/submit</code> with JSON:</p>
            <pre style="background:#0f172a;padding:1rem;border-radius:4px;overflow:auto;">curl -X POST http://localhost:3030/submit -H "Content-Type: application/json" -d '{{
  "tx_hash": "unique_hash",
  "from": "alice",
  "to": "bob",
  "amount": 100,
  "fee": 0,
  "metadata": {{}}
}}'</pre>
        </div>
    </div>
</body>
</html>"#,
        app.chain_id,
        status.height,
        state.protocol_revenue,
        state.total_fees_collected,
        mempool.len(),
        mempool_total_value
    );
    
    axum::response::Html(html)
}

async fn run_agent_sources(app: AppState) {
    sleep(Duration::from_secs(2)).await;
    info!("starting multi-agent transaction sources with AI-priority");
    
    let agents = vec![
        ("trader_1", "treasury", 80..200, 4),
        ("vault_alpha", "vault_beta", 100..500, 6),
        ("rwa_issuer", "treasury", 200..1000, 8),
        ("liquidity_bot", "coordinator", 50..150, 3),
    ];
    
    for (from, to, range, interval) in agents {
        let app = app.clone();
        let from = from.to_string();
        let to = to.to_string();
        tokio::spawn(async move {
            use rand::SeedableRng;
            let mut rng = rand::rngs::StdRng::from_entropy();
            loop {
                sleep(Duration::from_secs(interval)).await;
                let amount = rng.gen_range(range.clone());
                let tx = Transaction::new(&from, &to, amount);
                let mut mempool = app.mempool.lock().await;
                mempool.push(PendingTransaction::new(tx));
            }
        });
    }
}

// ===== ECONOMIC RPC TYPES =====

// Universal multi-sector types
#[derive(Deserialize)]
struct RegisterIdentityRequest {
    identity_id: String,
    sector: String, // JSON string representation of IdentitySector variant
    controller_ids: Vec<String>,
    age_restricted: bool,
}

#[derive(Serialize)]
struct RegisterIdentityResponse {
    success: bool,
    message: String,
    identity_id: String,
    sector: String,
}

#[derive(Serialize)]
struct IdentityStateResponse {
    success: bool,
    identity_id: String,
    sector: String,
    token_balance: u128,
    reputation_score: u128,
    vault_assets: HashMap<String, u128>, // AssetType as string key
    ai_dna_version: u32,
    ai_dna_hash: String,
    pending_dna_update: bool,
}

#[derive(Deserialize)]
struct ConvertAssetRequest {
    from_asset: String, // AssetType as string (e.g., "LearnCoin", "EnergyToken")
    amount: u128,
    conversion_rate: f64,
    bond_sector: String,
}

#[derive(Serialize)]
struct ConvertAssetResponse {
    success: bool,
    bonds_received: u128,
    from_asset: String,
    bond_asset: String,
    new_from_balance: u128,
    new_bond_balance: u128,
}

#[derive(Deserialize)]
struct RedeemAssetRequest {
    from_asset: String, // AssetType as string
    amount: u128,
    redemption_rate: f64,
    stable_name: String,
}

#[derive(Serialize)]
struct RedeemAssetResponse {
    success: bool,
    stable_received: u128,
    from_asset: String,
    stable_asset: String,
    new_from_balance: u128,
    new_stable_balance: u128,
    message: Option<String>,
}

// DEPRECATED: Legacy education-specific types (backward compatibility)
#[derive(Deserialize)]
struct RegisterStudentRequest {
    student_id: String,
    guardian_ids: Vec<String>,
    age: u8,
    grade_level: u8,
}

#[derive(Serialize)]
struct RegisterStudentResponse {
    success: bool,
    message: String,
    student_id: String,
}

#[derive(Deserialize)]
struct SubmitEffortRequest {
    identity_id: String,
    effort: EffortType,
    timestamp: DateTime<Utc>,
    validation_proof: ValidationProof,
    multipliers: RewardMultipliers,
}

#[derive(Serialize)]
struct SubmitEffortResponse {
    success: bool,
    lrn_minted: u64,
    effort_points: u128,
    new_identity_balance: u128,
    new_vault_balance: u128,
    ai_dna_update_pending: bool,
}

#[derive(Deserialize)]
struct ConvertToBondRequest {
    lrn_amount: u128,
    conversion_rate: f64,
}

#[derive(Serialize)]
struct ConvertToBondResponse {
    success: bool,
    bonds_received: u128,
    new_lrn_balance: u128,
    new_bond_balance: u128,
}

#[derive(Deserialize)]
struct RedeemStableRequest {
    lrn_amount: u128,
    redemption_rate: f64,
}

#[derive(Serialize)]
struct RedeemStableResponse {
    success: bool,
    stable_received: u128,
    new_lrn_balance: u128,
    new_stable_balance: u128,
    message: Option<String>,
}

#[derive(Serialize)]
struct StudentStateResponse {
    success: bool,
    learncoin_balance: u128,
    effort_score_total: u128,
    vault_lrn_balance: u128,
    vault_bond_balance: u128,
    vault_stable_balance: u128,
    ai_dna_version: u32,
    ai_dna_hash: String,
    pending_dna_update: bool,
}

// ===== HELPER FUNCTIONS =====

fn parse_asset_type(asset_str: &str) -> Result<AssetType> {
    match asset_str {
        "LearnCoin" => Ok(AssetType::LearnCoin),
        "EnergyToken" => Ok(AssetType::EnergyToken),
        "CarbonCredit" => Ok(AssetType::CarbonCredit),
        "GoldToken" => Ok(AssetType::GoldToken),
        s if s.starts_with("Bond(") => {
            let sector = s.trim_start_matches("Bond(").trim_end_matches(")");
            Ok(AssetType::Bond(sector.to_string()))
        }
        s if s.starts_with("Stable(") => {
            let name = s.trim_start_matches("Stable(").trim_end_matches(")");
            Ok(AssetType::Stable(name.to_string()))
        }
        s if s.starts_with("SectorToken(") => {
            let sector = s.trim_start_matches("SectorToken(").trim_end_matches(")");
            Ok(AssetType::SectorToken(sector.to_string()))
        }
        s if s.starts_with("RWAToken(") => {
            let name = s.trim_start_matches("RWAToken(").trim_end_matches(")");
            Ok(AssetType::RWAToken(name.to_string()))
        }
        _ => Err(anyhow::anyhow!("Unknown asset type: {}", asset_str)),
    }
}

fn asset_type_to_string(asset: &AssetType) -> String {
    match asset {
        AssetType::LearnCoin => "LearnCoin".to_string(),
        AssetType::EnergyToken => "EnergyToken".to_string(),
        AssetType::CarbonCredit => "CarbonCredit".to_string(),
        AssetType::GoldToken => "GoldToken".to_string(),
        AssetType::Bond(sector) => format!("Bond({})", sector),
        AssetType::Stable(name) => format!("Stable({})", name),
        AssetType::SectorToken(sector) => format!("SectorToken({})", sector),
        AssetType::RWAToken(name) => format!("RWAToken({})", name),
    }
}

fn parse_identity_sector(sector_str: &str) -> Result<IdentitySector> {
    // Simple string-based parsing for common sectors
    // In production, use proper JSON deserialization
    match sector_str {
        "Education" => Ok(IdentitySector::Education(identity::EducationMetadata {
            age: 0,
            grade_level: 0,
            school_id: None,
            learning_styles: vec![],
            active_habits: vec![],
        })),
        "Energy" => Ok(IdentitySector::Energy(identity::EnergyMetadata {
            producer_type: "unknown".to_string(),
            capacity_kw: 0,
            location_zone: "unknown".to_string(),
            grid_operator: None,
        })),
        "Carbon" => Ok(IdentitySector::Carbon(identity::CarbonMetadata {
            project_type: "unknown".to_string(),
            methodology: "unknown".to_string(),
            jurisdiction: "unknown".to_string(),
            registry: "unknown".to_string(),
        })),
        "Governance" => Ok(IdentitySector::Governance),
        "Universal" => Ok(IdentitySector::Universal),
        _ => Err(anyhow::anyhow!("Unknown sector: {}", sector_str)),
    }
}

// ===== UNIVERSAL MULTI-SECTOR RPC HANDLERS =====

async fn register_identity_handler(
    AxumState(app): AxumState<AppState>,
    body: String,
) -> Json<RegisterIdentityResponse> {
    info!("register_identity_handler: received body length={}", body.len());
    
    // Manual deserialization with detailed error logging
    let req: RegisterIdentityRequest = match serde_json::from_str::<RegisterIdentityRequest>(&body) {
        Ok(r) => {
            info!("Successfully deserialized: identity_id={}, sector={}", r.identity_id, r.sector);
            r
        }
        Err(e) => {
            error!("JSON deserialization failed: {:?}", e);
            error!("Raw body: {}", body);
            return Json(RegisterIdentityResponse {
                success: false,
                message: format!("Invalid JSON: {}", e),
                identity_id: "unknown".to_string(),
                sector: "unknown".to_string(),
            });
        }
    };
    
    let mut engine = app.economic_engine.lock().await;
    
    let sector = match parse_identity_sector(&req.sector) {
        Ok(s) => s,
        Err(e) => {
            return Json(RegisterIdentityResponse {
                success: false,
                message: format!("Invalid sector: {}", e),
                identity_id: req.identity_id,
                sector: req.sector,
            });
        }
    };
    
    match engine.register_identity(
        req.identity_id.clone(),
        sector,
        req.controller_ids,
        req.age_restricted,
    ) {
        Ok(_) => {
            info!("Identity registered: {} (sector: {})", req.identity_id, req.sector);
            metrics::STUDENT_COUNT.inc(); // TODO: Rename to IDENTITY_COUNT
            Json(RegisterIdentityResponse {
                success: true,
                message: format!("Identity {} registered successfully in {} sector", req.identity_id, req.sector),
                identity_id: req.identity_id,
                sector: req.sector,
            })
        }
        Err(e) => {
            info!("Identity registration failed: {}", e);
            Json(RegisterIdentityResponse {
                success: false,
                message: format!("Registration failed: {}", e),
                identity_id: req.identity_id,
                sector: req.sector,
            })
        }
    }
}

async fn get_identity_state_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(identity_id): axum::extract::Path<String>,
) -> Json<IdentityStateResponse> {
    let engine = app.economic_engine.lock().await;
    
    match engine.get_identity_state(&identity_id) {
        Ok(state) => {
            let mut vault_assets_map = HashMap::new();
            for (asset_type, balance) in state.vault_assets {
                vault_assets_map.insert(asset_type_to_string(&asset_type), balance);
            }
            
            Json(IdentityStateResponse {
                success: true,
                identity_id: state.identity_id,
                sector: state.sector,
                token_balance: state.token_balance,
                reputation_score: state.reputation_score,
                vault_assets: vault_assets_map,
                ai_dna_version: state.ai_dna_version,
                ai_dna_hash: state.ai_dna_hash,
                pending_dna_update: state.pending_dna_update,
            })
        }
        Err(e) => {
            info!("Get identity state failed for {}: {}", identity_id, e);
            Json(IdentityStateResponse {
                success: false,
                identity_id,
                sector: String::new(),
                token_balance: 0,
                reputation_score: 0,
                vault_assets: HashMap::new(),
                ai_dna_version: 0,
                ai_dna_hash: String::new(),
                pending_dna_update: false,
            })
        }
    }
}

async fn convert_asset_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(identity_id): axum::extract::Path<String>,
    Json(req): Json<ConvertAssetRequest>,
) -> Json<ConvertAssetResponse> {
    let mut engine = app.economic_engine.lock().await;
    
    let from_asset = match parse_asset_type(&req.from_asset) {
        Ok(a) => a,
        Err(e) => {
            return Json(ConvertAssetResponse {
                success: false,
                bonds_received: 0,
                from_asset: req.from_asset,
                bond_asset: format!("Bond({})", req.bond_sector),
                new_from_balance: 0,
                new_bond_balance: 0,
            });
        }
    };
    
    // Use persistent method if database available
    let result = if let Some(db_pool) = &app.db_pool {
        info!("🗄️ Using persistent conversion (database enabled)");
        engine.convert_to_bonds_persistent(
            &identity_id,
            &from_asset,
            req.amount,
            req.conversion_rate,
            req.bond_sector.clone(),
            db_pool
        ).await
    } else {
        info!("💭 Using in-memory conversion (no database)");
        engine.convert_to_bonds(
            &identity_id,
            &from_asset,
            req.amount,
            req.conversion_rate,
            req.bond_sector.clone(),
        )
    };
    
    match result {
        Ok(bonds_received) => {
            let vault = engine.vault_registry.get_vault(&identity_id).unwrap();
            let bond_asset = AssetType::Bond(req.bond_sector.clone());
            let new_from_balance = vault.get_balance(&from_asset);
            let new_bond_balance = vault.get_balance(&bond_asset);
            
            info!(
                "Asset conversion for {}: {} {} → {} Bond({})",
                identity_id, req.amount, req.from_asset, bonds_received, req.bond_sector
            );
            metrics::BOND_CONVERSIONS_TOTAL.inc();
            
            // Generate compliance receipt if engine available
            if let (Some(compliance), Some(db_pool)) = (&app.compliance_engine, &app.db_pool) {
                let tx_hash = format!("convert_{}_{}", identity_id, chrono::Utc::now().timestamp());
                let metadata = serde_json::json!({
                    "from_asset": req.from_asset,
                    "amount": req.amount,
                    "conversion_rate": req.conversion_rate,
                    "bond_sector": req.bond_sector,
                    "bonds_received": bonds_received,
                });
                
                match compliance.generate_receipt(
                    tx_hash,
                    identity_id.clone(),
                    compliance::Jurisdiction::Global,  // TODO: Get from identity
                    compliance::EventType::Conversion,
                    req.amount,
                    metadata,
                ) {
                    Ok(receipt) => {
                        if let Err(e) = compliance.save_receipt(&receipt, db_pool).await {
                            info!("⚠️  Failed to save compliance receipt: {}", e);
                        } else {
                            info!("📋 Compliance receipt generated: {}", receipt.receipt_id);
                        }
                    }
                    Err(e) => info!("⚠️  Failed to generate compliance receipt: {}", e),
                }
            }
            
            Json(ConvertAssetResponse {
                success: true,
                bonds_received,
                from_asset: req.from_asset,
                bond_asset: format!("Bond({})", req.bond_sector),
                new_from_balance,
                new_bond_balance,
            })
        }
        Err(e) => {
            info!("Asset conversion failed for {}: {}", identity_id, e);
            Json(ConvertAssetResponse {
                success: false,
                bonds_received: 0,
                from_asset: req.from_asset,
                bond_asset: format!("Bond({})", req.bond_sector),
                new_from_balance: 0,
                new_bond_balance: 0,
            })
        }
    }
}

async fn redeem_asset_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(identity_id): axum::extract::Path<String>,
    Json(req): Json<RedeemAssetRequest>,
) -> Json<RedeemAssetResponse> {
    let mut engine = app.economic_engine.lock().await;
    
    let from_asset = match parse_asset_type(&req.from_asset) {
        Ok(a) => a,
        Err(e) => {
            return Json(RedeemAssetResponse {
                success: false,
                stable_received: 0,
                from_asset: req.from_asset,
                stable_asset: format!("Stable({})", req.stable_name),
                new_from_balance: 0,
                new_stable_balance: 0,
                message: Some(format!("Invalid asset type: {}", e)),
            });
        }
    };
    
    // Use persistent method if database available
    let result = if let Some(db_pool) = &app.db_pool {
        engine.redeem_for_stable_persistent(
            &identity_id,
            &from_asset,
            req.amount,
            req.redemption_rate,
            req.stable_name.clone(),
            db_pool
        ).await
    } else {
        engine.redeem_for_stable(
            &identity_id,
            &from_asset,
            req.amount,
            req.redemption_rate,
            req.stable_name.clone(),
        )
    };
    
    match result {
        Ok(stable_received) => {
            let vault = engine.vault_registry.get_vault(&identity_id).unwrap();
            let stable_asset = AssetType::Stable(req.stable_name.clone());
            let new_from_balance = vault.get_balance(&from_asset);
            let new_stable_balance = vault.get_balance(&stable_asset);
            
            info!(
                "Asset redemption for {}: {} {} → {} Stable({})",
                identity_id, req.amount, req.from_asset, stable_received, req.stable_name
            );
            metrics::STABLE_REDEMPTIONS_TOTAL.inc();
            
            Json(RedeemAssetResponse {
                success: true,
                stable_received,
                from_asset: req.from_asset,
                stable_asset: format!("Stable({})", req.stable_name),
                new_from_balance,
                new_stable_balance,
                message: None,
            })
        }
        Err(e) => {
            info!("Asset redemption failed for {}: {}", identity_id, e);
            Json(RedeemAssetResponse {
                success: false,
                stable_received: 0,
                from_asset: req.from_asset,
                stable_asset: format!("Stable({})", req.stable_name),
                new_from_balance: 0,
                new_stable_balance: 0,
                message: Some(format!("Redemption failed: {}", e)),
            })
        }
    }
}

// --- NEW: Universal Sector Event Submission ---

#[derive(Debug, Deserialize)]
struct SectorEventRequest {
    identity_id: String,
    event_data: String,
}

#[derive(Debug, Serialize)]
struct SectorEventResponse {
    success: bool,
    message: String,
    tokens_minted: Option<u128>,
    asset_type: Option<String>,
    new_balance: Option<u128>,
}

async fn submit_sector_event_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(sector): axum::extract::Path<String>,
    Json(req): Json<SectorEventRequest>,
) -> Json<SectorEventResponse> {
    let mut engine = app.economic_engine.lock().await;
    
    // Use persistent method if database available
    let result = if let Some(db_pool) = &app.db_pool {
        engine.submit_sector_event_persistent(
            req.identity_id.clone(),
            &sector,
            &req.event_data,
            db_pool
        ).await
    } else {
        engine.submit_sector_event(req.identity_id.clone(), &sector, &req.event_data)
    };
    
    match result {
        Ok(result) => {
            info!(
                "Sector event processed for {}: {} {} minted",
                req.identity_id, result.tokens_minted,
                asset_type_to_string(&result.asset_type)
            );
            
            // Generate compliance receipt for token mint
            if let (Some(compliance), Some(db_pool)) = (&app.compliance_engine, &app.db_pool) {
                let tx_hash = format!("mint_{}_{}_{}", sector, req.identity_id, chrono::Utc::now().timestamp());
                let metadata = serde_json::json!({
                    "sector": sector,
                    "tokens_minted": result.tokens_minted,
                    "asset_type": asset_type_to_string(&result.asset_type),
                    "event_data": req.event_data,
                });
                
                match compliance.generate_receipt(
                    tx_hash,
                    req.identity_id.clone(),
                    compliance::Jurisdiction::Global,  // TODO: Get from identity
                    compliance::EventType::Mint,
                    result.tokens_minted,
                    metadata,
                ) {
                    Ok(receipt) => {
                        if let Err(e) = compliance.save_receipt(&receipt, db_pool).await {
                            info!("⚠️  Failed to save compliance receipt: {}", e);
                        } else {
                            info!("📋 Compliance receipt generated for mint: {}", receipt.receipt_id);
                        }
                    }
                    Err(e) => info!("⚠️  Failed to generate compliance receipt: {}", e),
                }
            }
            
            Json(SectorEventResponse {
                success: true,
                message: format!(
                    "Event processed successfully. Minted {} {}",
                    result.tokens_minted,
                    asset_type_to_string(&result.asset_type)
                ),
                tokens_minted: Some(result.tokens_minted),
                asset_type: Some(asset_type_to_string(&result.asset_type)),
                new_balance: Some(result.new_vault_balance),
            })
        }
        Err(e) => {
            info!("Sector event failed for {}: {}", req.identity_id, e);
            Json(SectorEventResponse {
                success: false,
                message: format!("Event processing failed: {}", e),
                tokens_minted: None,
                asset_type: None,
                new_balance: None,
            })
        }
    }
}

// ===== LEGACY EDUCATION-SPECIFIC RPC HANDLERS (DEPRECATED) =====

#[allow(deprecated)]
async fn register_student_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<RegisterStudentRequest>,
) -> Json<RegisterStudentResponse> {
    info!("register_student_handler called for student_id={}", req.student_id);
    let mut engine = app.economic_engine.lock().await;
    info!("Economic engine lock acquired");
    
    match engine.register_student(
        req.student_id.clone(),
        req.guardian_ids,
        req.age,
        req.grade_level,
    ) {
        Ok(_) => {
            info!("Student registered: {}", req.student_id);
            metrics::STUDENT_COUNT.inc();
            Json(RegisterStudentResponse {
                success: true,
                message: format!("Student {} registered successfully", req.student_id),
                student_id: req.student_id,
            })
        }
        Err(e) => {
            info!("Student registration failed: {}", e);
            Json(RegisterStudentResponse {
                success: false,
                message: format!("Registration failed: {}", e),
                student_id: req.student_id,
            })
        }
    }
}

async fn submit_effort_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<SubmitEffortRequest>,
) -> Json<SubmitEffortResponse> {
    let mut engine = app.economic_engine.lock().await;
    
    let effort_submission = learncoin::EffortSubmission {
        identity_id: req.identity_id.clone(),
        effort: req.effort,
        timestamp: req.timestamp,
        validation_proof: req.validation_proof,
        multipliers: req.multipliers,
    };
    
    match engine.submit_effort(effort_submission) {
        Ok(result) => {
            info!(
                "Effort submitted by {}: {} LRN minted, {} effort points",
                req.identity_id, result.lrn_minted, result.effort_points
            );
            metrics::EFFORT_SUBMISSIONS_TOTAL.inc();
            metrics::LRN_MINTED_TOTAL.set(result.lrn_minted as f64);
            
            Json(SubmitEffortResponse {
                success: true,
                lrn_minted: result.lrn_minted,
                effort_points: result.effort_points as u128,
                new_identity_balance: result.new_identity_balance,
                new_vault_balance: result.new_vault_balance,
                ai_dna_update_pending: result.ai_dna_update_pending,
            })
        }
        Err(e) => {
            info!("Effort submission failed for {}: {}", req.identity_id, e);
            Json(SubmitEffortResponse {
                success: false,
                lrn_minted: 0,
                effort_points: 0,
                new_identity_balance: 0,
                new_vault_balance: 0,
                ai_dna_update_pending: false,
            })
        }
    }
}

#[allow(deprecated)]
async fn convert_to_bond_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(student_id): axum::extract::Path<String>,
    Json(req): Json<ConvertToBondRequest>,
) -> Json<ConvertToBondResponse> {
    let mut engine = app.economic_engine.lock().await;
    
    match engine.convert_lrn_to_bonds(
        &student_id,
        req.lrn_amount,
        req.conversion_rate,
    ) {
        Ok(bonds_received) => {
            // Get updated balances from vault using new multi-asset API
            let vault = engine.vault_registry.get_vault(&student_id).unwrap();
            let new_lrn_balance = vault.get_balance(&AssetType::LearnCoin);
            let new_bond_balance = vault.get_balance(&AssetType::Bond("Education".to_string()));
            info!(
                "LRN→Bond conversion for {}: {} LRN → {} EDB",
                student_id, req.lrn_amount, bonds_received
            );
            metrics::BOND_CONVERSIONS_TOTAL.inc();
            
            Json(ConvertToBondResponse {
                success: true,
                bonds_received,
                new_lrn_balance,
                new_bond_balance,
            })
        }
        Err(e) => {
            info!("Bond conversion failed for {}: {}", student_id, e);
            Json(ConvertToBondResponse {
                success: false,
                bonds_received: 0,
                new_lrn_balance: 0,
                new_bond_balance: 0,
            })
        }
    }
}

#[allow(deprecated)]
async fn redeem_stable_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(student_id): axum::extract::Path<String>,
    Json(req): Json<RedeemStableRequest>,
) -> Json<RedeemStableResponse> {
    let mut engine = app.economic_engine.lock().await;
    let timestamp = Utc::now().timestamp() as u64;
    
    match engine.redeem_lrn_for_stable(
        &student_id,
        req.lrn_amount,
        req.redemption_rate,
    ) {
        Ok(stable_received) => {
            // Get updated balances from vault using new multi-asset API
            let vault = engine.vault_registry.get_vault(&student_id).unwrap();
            let new_lrn_balance = vault.get_balance(&AssetType::LearnCoin);
            let new_stable_balance = vault.get_balance(&AssetType::Stable("USDC".to_string()));
            info!(
                "LRN→Stable redemption for {}: {} LRN → {} stable",
                student_id, req.lrn_amount, stable_received
            );
            metrics::STABLE_REDEMPTIONS_TOTAL.inc();
            
            Json(RedeemStableResponse {
                success: true,
                stable_received,
                new_lrn_balance,
                new_stable_balance,
                message: None,
            })
        }
        Err(e) => {
            info!("Stable redemption failed for {}: {}", student_id, e);
            Json(RedeemStableResponse {
                success: false,
                stable_received: 0,
                new_lrn_balance: 0,
                new_stable_balance: 0,
                message: Some(format!("Redemption failed: {}", e)),
            })
        }
    }
}

#[allow(deprecated)]
async fn get_student_state_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(student_id): axum::extract::Path<String>,
) -> Json<StudentStateResponse> {
    let engine = app.economic_engine.lock().await;
    
    match engine.get_student_state(&student_id) {
        Ok(state) => {
            Json(StudentStateResponse {
                success: true,
                learncoin_balance: state.learncoin_balance,
                effort_score_total: state.effort_score_total,
                vault_lrn_balance: state.vault_lrn,
                vault_bond_balance: state.vault_bonds,
                vault_stable_balance: state.vault_stable,
                ai_dna_version: state.ai_dna_version,
                ai_dna_hash: state.ai_dna_hash,
                pending_dna_update: state.pending_dna_update,
            })
        }
        Err(e) => {
            info!("Get student state failed for {}: {}", student_id, e);
            Json(StudentStateResponse {
                success: false,
                learncoin_balance: 0,
                effort_score_total: 0,
                vault_lrn_balance: 0,
                vault_bond_balance: 0,
                vault_stable_balance: 0,
                ai_dna_version: 0,
                ai_dna_hash: String::new(),
                pending_dna_update: false,
            })
        }
    }
}

fn seed_identities() -> Vec<IdentityRecord> {
    vec![IdentityRecord {
        agent_id: "coordinator".into(),
        dna_hash: "abc123".into(),
        lineage_hash: "ln0".into(),
        risk_level: 2,
    }]
}

// ===== COMPLIANCE ENDPOINTS =====

#[derive(Serialize)]
struct ComplianceReceiptsResponse {
    success: bool,
    receipts: Vec<compliance::ComplianceReceipt>,
    count: usize,
}

async fn get_compliance_receipts_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(identity_id): axum::extract::Path<String>,
) -> Json<ComplianceReceiptsResponse> {
    if let (Some(compliance), Some(db_pool)) = (&app.compliance_engine, &app.db_pool) {
        match compliance.get_receipts_for_identity(&identity_id, db_pool).await {
            Ok(receipts) => {
                let count = receipts.len();
                info!("Retrieved {} compliance receipts for {}", count, identity_id);
                Json(ComplianceReceiptsResponse {
                    success: true,
                    receipts,
                    count,
                })
            }
            Err(e) => {
                info!("Failed to retrieve compliance receipts for {}: {}", identity_id, e);
                Json(ComplianceReceiptsResponse {
                    success: false,
                    receipts: vec![],
                    count: 0,
                })
            }
        }
    } else {
        Json(ComplianceReceiptsResponse {
            success: false,
            receipts: vec![],
            count: 0,
        })
    }
}

#[derive(Serialize)]
struct ComplianceReceiptResponse {
    success: bool,
    receipt: Option<compliance::ComplianceReceipt>,
    message: String,
}

async fn get_compliance_receipt_by_tx_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(tx_hash): axum::extract::Path<String>,
) -> Json<ComplianceReceiptResponse> {
    // TODO: Implement tx_hash lookup once we add that index
    Json(ComplianceReceiptResponse {
        success: false,
        receipt: None,
        message: "TX hash lookup not yet implemented".to_string(),
    })
}

// ===== NOTARY & IP REGISTRAR HANDLERS (LEGAL OS) =====

#[derive(Debug, Deserialize)]
struct MintCertificateRequest {
    owner: String,
    cert_type: String,  // "ProofOfFunds", "Contract", "IntellectualProperty", etc.
    metadata_hash: String,
    arweave_tx: Option<String>,
    bundlr_tx: Option<String>,
    ipfs_cid: Option<String>,
    jurisdiction: String,  // "US", "EU", "Global", etc.
    signers: Vec<String>,
    metadata_json: Option<String>,
    expires_at: Option<u64>,
}

#[derive(Debug, Serialize)]
struct MintCertificateResponse {
    success: bool,
    certificate_id: Option<u64>,
    fingerprint: Option<String>,
    message: String,
}

async fn mint_certificate_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<MintCertificateRequest>,
) -> Json<MintCertificateResponse> {
    let mut notary = app.notary_ledger.lock().await;
    
    // Parse certificate type
    let cert_type = match req.cert_type.as_str() {
        "ProofOfFunds" => notary::CertificateType::ProofOfFunds,
        "Contract" => notary::CertificateType::Contract,
        "ComplianceReceipt" => notary::CertificateType::ComplianceReceipt,
        "IntellectualProperty" => notary::CertificateType::IntellectualProperty,
        "Document" => notary::CertificateType::Document,
        other => notary::CertificateType::Custom(other.to_string()),
    };
    
    // Parse jurisdiction
    let jurisdiction = match req.jurisdiction.as_str() {
        "US" => notary::Jurisdiction::US,
        "EU" => notary::Jurisdiction::EU,
        "UK" => notary::Jurisdiction::UK,
        "CA" => notary::Jurisdiction::CA,
        "AU" => notary::Jurisdiction::AU,
        "SG" => notary::Jurisdiction::SG,
        "CH" => notary::Jurisdiction::CH,
        "Global" => notary::Jurisdiction::Global,
        other => notary::Jurisdiction::Custom(other.to_string()),
    };
    
    match notary.mint_certificate(
        req.owner,
        cert_type,
        req.metadata_hash,
        req.arweave_tx,
        req.bundlr_tx,
        req.ipfs_cid,
        jurisdiction,
        req.signers,
        req.metadata_json,
        req.expires_at,
    ) {
        Ok(cert) => {
            let fingerprint = cert.fingerprint();
            let cert_id = cert.id;
            
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Err(e) = notary.save_certificate(cert_id, db_pool).await {
                    info!("⚠️ Failed to persist certificate to database: {}", e);
                }
            }
            
            info!("✅ Certificate {} minted for owner {} (fingerprint: {})", cert_id, cert.owner, fingerprint);
            
            Json(MintCertificateResponse {
                success: true,
                certificate_id: Some(cert_id),
                fingerprint: Some(fingerprint),
                message: format!("Certificate {} successfully minted", cert_id),
            })
        }
        Err(e) => {
            Json(MintCertificateResponse {
                success: false,
                certificate_id: None,
                fingerprint: None,
                message: format!("Failed to mint certificate: {}", e),
            })
        }
    }
}

#[derive(Debug, Serialize)]
struct GetCertificateResponse {
    success: bool,
    certificate: Option<notary::Certificate>,
    message: String,
}

async fn get_certificate_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(cert_id): axum::extract::Path<u64>,
) -> Json<GetCertificateResponse> {
    let notary = app.notary_ledger.lock().await;
    
    if let Some(cert) = notary.get_certificate(cert_id) {
        Json(GetCertificateResponse {
            success: true,
            certificate: Some(cert.clone()),
            message: "Certificate retrieved".to_string(),
        })
    } else {
        Json(GetCertificateResponse {
            success: false,
            certificate: None,
            message: format!("Certificate {} not found", cert_id),
        })
    }
}

#[derive(Debug, Serialize)]
struct ListCertificatesResponse {
    success: bool,
    certificates: Vec<notary::Certificate>,
    count: usize,
}

async fn list_certificates_by_owner_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(owner_id): axum::extract::Path<String>,
) -> Json<ListCertificatesResponse> {
    let notary = app.notary_ledger.lock().await;
    let certs: Vec<notary::Certificate> = notary.get_certificates_by_owner(&owner_id)
        .iter()
        .map(|c| (*c).clone())
        .collect();
    let count = certs.len();
    
    Json(ListCertificatesResponse {
        success: true,
        certificates: certs,
        count,
    })
}

#[derive(Debug, Deserialize)]
struct RegisterIpRequest {
    owner: String,
    ip_type: String,  // "Patent", "Trademark", "TradeSecret", "SmartContract", etc.
    content_hash: String,
    description: String,
    arweave_tx: Option<String>,
    bundlr_tx: Option<String>,
    ipfs_cid: Option<String>,
    appraisal_value: Option<u128>,
    licensing_json: Option<String>,  // JSON-serialized LicensingRights
    metadata_json: Option<String>,
}

#[derive(Debug, Serialize)]
struct RegisterIpResponse {
    success: bool,
    ip_id: Option<u64>,
    fingerprint: Option<String>,
    message: String,
}

async fn register_ip_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<RegisterIpRequest>,
) -> Json<RegisterIpResponse> {
    let mut registrar = app.ip_registrar.lock().await;
    
    // Parse IP type
    let ip_type = match req.ip_type.as_str() {
        "Patent" => ip_registrar::IpType::Patent,
        "Trademark" => ip_registrar::IpType::Trademark,
        "ServiceMark" => ip_registrar::IpType::ServiceMark,
        "TradeSecret" => ip_registrar::IpType::TradeSecret,
        "DesignDocument" => ip_registrar::IpType::DesignDocument,
        "SmartContract" => ip_registrar::IpType::SmartContract,
        "Algorithm" => ip_registrar::IpType::Algorithm,
        "BrandAsset" => ip_registrar::IpType::BrandAsset,
        "DomainName" => ip_registrar::IpType::DomainName,
        "BlockchainArchitecture" => ip_registrar::IpType::BlockchainArchitecture,
        "TokenomicsModel" => ip_registrar::IpType::TokenomicsModel,
        "AIModel" => ip_registrar::IpType::AIModel,
        "TrainingData" => ip_registrar::IpType::TrainingData,
        "ComplianceSystem" => ip_registrar::IpType::ComplianceSystem,
        "DeploymentScript" => ip_registrar::IpType::DeploymentScript,
        "APIDesign" => ip_registrar::IpType::APIDesign,
        "DatabaseSchema" => ip_registrar::IpType::DatabaseSchema,
        other => ip_registrar::IpType::Custom(other.to_string()),
    };
    
    // Parse licensing rights (or use default)
    let licensing = if let Some(json) = req.licensing_json {
        match serde_json::from_str(&json) {
            Ok(rights) => rights,
            Err(_) => ip_registrar::LicensingRights::default(),
        }
    } else {
        ip_registrar::LicensingRights::default()
    };
    
    match registrar.register_ip(
        req.owner,
        ip_type,
        req.content_hash,
        req.description,
        req.arweave_tx,
        req.bundlr_tx,
        req.ipfs_cid,
        req.appraisal_value,
        licensing,
        req.metadata_json,
    ) {
        Ok(ip) => {
            let fingerprint = ip.fingerprint();
            let ip_id = ip.id;
            
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Err(e) = registrar.save_ip(ip_id, db_pool).await {
                    info!("⚠️ Failed to persist IP registration to database: {}", e);
                }
            }
            
            info!("✅ IP {} registered for owner {} (type: {:?}, fingerprint: {})", ip_id, ip.owner, ip.ip_type, fingerprint);
            
            Json(RegisterIpResponse {
                success: true,
                ip_id: Some(ip_id),
                fingerprint: Some(fingerprint),
                message: format!("IP registration {} successfully created", ip_id),
            })
        }
        Err(e) => {
            Json(RegisterIpResponse {
                success: false,
                ip_id: None,
                fingerprint: None,
                message: format!("Failed to register IP: {}", e),
            })
        }
    }
}

#[derive(Debug, Serialize)]
struct GetIpResponse {
    success: bool,
    registration: Option<ip_registrar::IpRegistration>,
    message: String,
}

async fn get_ip_registration_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(ip_id): axum::extract::Path<u64>,
) -> Json<GetIpResponse> {
    let registrar = app.ip_registrar.lock().await;
    
    if let Some(ip) = registrar.get_ip(ip_id) {
        Json(GetIpResponse {
            success: true,
            registration: Some(ip.clone()),
            message: "IP registration retrieved".to_string(),
        })
    } else {
        Json(GetIpResponse {
            success: false,
            registration: None,
            message: format!("IP registration {} not found", ip_id),
        })
    }
}

#[derive(Debug, Serialize)]
struct ListIpResponse {
    success: bool,
    registrations: Vec<ip_registrar::IpRegistration>,
    count: usize,
    total_portfolio_value: u128,
}

async fn list_ip_by_owner_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(owner_id): axum::extract::Path<String>,
) -> Json<ListIpResponse> {
    let registrar = app.ip_registrar.lock().await;
    let ips: Vec<ip_registrar::IpRegistration> = registrar.get_ips_by_owner(&owner_id)
        .iter()
        .map(|ip| (*ip).clone())
        .collect();
    let count = ips.len();
    let total_value = registrar.portfolio_value(&owner_id);
    
    Json(ListIpResponse {
        success: true,
        registrations: ips,
        count,
        total_portfolio_value: total_value,
    })
}

#[derive(Debug, Deserialize)]
struct TransferIpRequest {
    new_owner: String,
    tx_hash: String,
    notes: Option<String>,
}

#[derive(Debug, Serialize)]
struct TransferIpResponse {
    success: bool,
    message: String,
}

async fn transfer_ip_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(ip_id): axum::extract::Path<u64>,
    Json(req): Json<TransferIpRequest>,
) -> Json<TransferIpResponse> {
    let mut registrar = app.ip_registrar.lock().await;
    
    match registrar.transfer_ip(ip_id, req.new_owner.clone(), req.tx_hash, req.notes) {
        Ok(_) => {
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Err(e) = registrar.save_ip(ip_id, db_pool).await {
                    info!("⚠️ Failed to persist IP transfer to database: {}", e);
                }
            }
            
            info!("✅ IP {} transferred to {}", ip_id, req.new_owner);
            
            Json(TransferIpResponse {
                success: true,
                message: format!("IP {} successfully transferred to {}", ip_id, req.new_owner),
            })
        }
        Err(e) => {
            Json(TransferIpResponse {
                success: false,
                message: format!("Failed to transfer IP: {}", e),
            })
        }
    }
}

// ========================================
// HANDSHAKECREDITS RPC HANDLERS (Revenue Engine)
// ========================================

#[derive(Deserialize)]
struct PurchaseCreditsRequest {
    owner: String,
    amount_usd: u64,
    payment_reference: String, // Stripe payment ID or USDC tx hash
    metadata: String,
}

#[derive(Serialize)]
struct PurchaseCreditsResponse {
    success: bool,
    credits_purchased: String,
    conversion_eligible_at: i64,
    message: String,
}

async fn purchase_credits_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<PurchaseCreditsRequest>,
) -> Json<PurchaseCreditsResponse> {
    let mut ledger = app.credit_ledger.lock().await;
    
    match ledger.purchase_credits(&req.owner, req.amount_usd, &req.payment_reference, &req.metadata) {
        Ok((credits, eligible_at)) => {
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Some(balance) = ledger.get_balance(&req.owner) {
                    if let Err(e) = ledger.save_balance(db_pool, balance).await {
                        info!("⚠️ Failed to persist credit balance: {}", e);
                    }
                }
            }
            
            Json(PurchaseCreditsResponse {
                success: true,
                credits_purchased: credits.to_string(),
                conversion_eligible_at: eligible_at,
                message: format!("Successfully purchased {} credits (${} USD)", credits, req.amount_usd),
            })
        }
        Err(e) => Json(PurchaseCreditsResponse {
            success: false,
            credits_purchased: "0".to_string(),
            conversion_eligible_at: 0,
            message: format!("Purchase failed: {}", e),
        }),
    }
}

#[derive(Serialize)]
struct CreditBalanceResponse {
    success: bool,
    owner: String,
    total_credits: String,
    consumed_credits: String,
    available_credits: String,
    purchase_date: i64,
    conversion_eligible_at: i64,
    converted_to_hsk: bool,
    days_until_conversion: i64,
}

async fn get_credit_balance_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(owner_id): axum::extract::Path<String>,
) -> Json<CreditBalanceResponse> {
    let ledger = app.credit_ledger.lock().await;
    
    if let Some(balance) = ledger.get_balance(&owner_id) {
        let now = Utc::now().timestamp();
        let days_until = if now < balance.conversion_eligible_at {
            (balance.conversion_eligible_at - now) / 86400
        } else {
            0
        };
        
        Json(CreditBalanceResponse {
            success: true,
            owner: balance.owner.clone(),
            total_credits: balance.total_credits.to_string(),
            consumed_credits: balance.consumed_credits.to_string(),
            available_credits: balance.available_credits.to_string(),
            purchase_date: balance.purchase_date,
            conversion_eligible_at: balance.conversion_eligible_at,
            converted_to_hsk: balance.converted_to_hsk,
            days_until_conversion: days_until,
        })
    } else {
        Json(CreditBalanceResponse {
            success: false,
            owner: owner_id,
            total_credits: "0".to_string(),
            consumed_credits: "0".to_string(),
            available_credits: "0".to_string(),
            purchase_date: 0,
            conversion_eligible_at: 0,
            converted_to_hsk: false,
            days_until_conversion: 0,
        })
    }
}

#[derive(Deserialize)]
struct ConsumeCreditsRequest {
    owner: String,
    amount: String, // u128 as string
    service: String,
    reference_id: String,
    metadata: String,
}

#[derive(Serialize)]
struct ConsumeCreditsResponse {
    success: bool,
    remaining_credits: String,
    message: String,
}

async fn consume_credits_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<ConsumeCreditsRequest>,
) -> Json<ConsumeCreditsResponse> {
    let mut ledger = app.credit_ledger.lock().await;
    
    let amount: u128 = match req.amount.parse() {
        Ok(a) => a,
        Err(_) => return Json(ConsumeCreditsResponse {
            success: false,
            remaining_credits: "0".to_string(),
            message: "Invalid amount format".to_string(),
        }),
    };
    
    match ledger.consume_credits(&req.owner, amount, &req.service, &req.reference_id, &req.metadata) {
        Ok(remaining) => {
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Some(balance) = ledger.get_balance(&req.owner) {
                    if let Err(e) = ledger.save_balance(db_pool, balance).await {
                        info!("⚠️ Failed to persist credit consumption: {}", e);
                    }
                }
            }
            
            Json(ConsumeCreditsResponse {
                success: true,
                remaining_credits: remaining.to_string(),
                message: format!("Consumed {} credits for {}", amount, req.service),
            })
        }
        Err(e) => Json(ConsumeCreditsResponse {
            success: false,
            remaining_credits: "0".to_string(),
            message: format!("Consumption failed: {}", e),
        }),
    }
}

#[derive(Deserialize)]
struct ConvertCreditsRequest {
    owner: String,
    hsk_price_usd: f64, // Current HSK token price from oracle
}

#[derive(Serialize)]
struct ConvertCreditsResponse {
    success: bool,
    credits_converted: String,
    hsk_tokens_received: String,
    message: String,
}

async fn convert_credits_to_hsk_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<ConvertCreditsRequest>,
) -> Json<ConvertCreditsResponse> {
    let mut ledger = app.credit_ledger.lock().await;
    
    match ledger.convert_to_hsk(&req.owner, req.hsk_price_usd) {
        Ok((credits, hsk_tokens)) => {
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Some(balance) = ledger.get_balance(&req.owner) {
                    if let Err(e) = ledger.save_balance(db_pool, balance).await {
                        info!("⚠️ Failed to persist credit conversion: {}", e);
                    }
                }
            }
            
            Json(ConvertCreditsResponse {
                success: true,
                credits_converted: credits.to_string(),
                hsk_tokens_received: hsk_tokens.to_string(),
                message: format!("Converted {} credits to {} HSK tokens", credits, hsk_tokens),
            })
        }
        Err(e) => Json(ConvertCreditsResponse {
            success: false,
            credits_converted: "0".to_string(),
            hsk_tokens_received: "0".to_string(),
            message: format!("Conversion failed: {}", e),
        }),
    }
}

#[derive(Serialize)]
struct CreditTransactionsResponse {
    success: bool,
    owner: String,
    transactions: Vec<CreditTxInfo>,
}

#[derive(Serialize)]
struct CreditTxInfo {
    tx_id: u64,
    tx_type: String,
    amount_credits: String,
    service: Option<String>,
    reference_id: Option<String>,
    timestamp: i64,
}

async fn get_credit_transactions_handler(
    AxumState(app): AxumState<AppState>,
    axum::extract::Path(owner_id): axum::extract::Path<String>,
) -> Json<CreditTransactionsResponse> {
    let ledger = app.credit_ledger.lock().await;
    let transactions = ledger.get_transactions(&owner_id);
    
    let tx_list: Vec<CreditTxInfo> = transactions.into_iter().map(|tx| {
        let tx_type = match tx.tx_type {
            credit_ledger::CreditTxType::Purchase => "Purchase",
            credit_ledger::CreditTxType::Consumption => "Consumption",
            credit_ledger::CreditTxType::Refund => "Refund",
            credit_ledger::CreditTxType::Conversion => "Conversion",
            credit_ledger::CreditTxType::AdminMint => "AdminMint",
        };
        
        CreditTxInfo {
            tx_id: tx.tx_id,
            tx_type: tx_type.to_string(),
            amount_credits: tx.amount_credits.to_string(),
            service: tx.service.clone(),
            reference_id: tx.reference_id.clone(),
            timestamp: tx.timestamp,
        }
    }).collect();
    
    Json(CreditTransactionsResponse {
        success: true,
        owner: owner_id,
        transactions: tx_list,
    })
}

#[derive(Deserialize)]
struct AdminMintCreditsRequest {
    owner: String,
    amount: String, // u128 as string
    reason: String,
}

#[derive(Serialize)]
struct AdminMintCreditsResponse {
    success: bool,
    message: String,
}

async fn admin_mint_credits_handler(
    AxumState(app): AxumState<AppState>,
    Json(req): Json<AdminMintCreditsRequest>,
) -> Json<AdminMintCreditsResponse> {
    let mut ledger = app.credit_ledger.lock().await;
    
    let amount: u128 = match req.amount.parse() {
        Ok(a) => a,
        Err(_) => return Json(AdminMintCreditsResponse {
            success: false,
            message: "Invalid amount format".to_string(),
        }),
    };
    
    match ledger.admin_mint(&req.owner, amount, &req.reason) {
        Ok(_) => {
            // Save to database if available
            if let Some(db_pool) = &app.db_pool {
                if let Some(balance) = ledger.get_balance(&req.owner) {
                    if let Err(e) = ledger.save_balance(db_pool, balance).await {
                        info!("⚠️ Failed to persist admin mint: {}", e);
                    }
                }
            }
            
            Json(AdminMintCreditsResponse {
                success: true,
                message: format!("Admin minted {} credits to {}", amount, req.owner),
            })
        }
        Err(e) => Json(AdminMintCreditsResponse {
            success: false,
            message: format!("Admin mint failed: {}", e),
        }),
    }
}
