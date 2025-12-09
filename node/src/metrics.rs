use lazy_static::lazy_static;
use prometheus::{
    IntCounter, IntGauge, Histogram, HistogramOpts, Registry, Gauge,
};

lazy_static! {
    pub static ref REGISTRY: Registry = Registry::new();
    
    // Block metrics
    pub static ref BLOCKS_PRODUCED: IntCounter = IntCounter::new(
        "unykorn_blocks_produced_total",
        "Total number of blocks produced"
    ).unwrap();
    
    pub static ref BLOCK_HEIGHT: IntGauge = IntGauge::new(
        "unykorn_block_height",
        "Current block height"
    ).unwrap();
    
    pub static ref BLOCK_PRODUCTION_TIME: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_block_production_seconds",
            "Time taken to produce a block"
        )
    ).unwrap();
    
    // Mempool metrics
    pub static ref MEMPOOL_SIZE: IntGauge = IntGauge::new(
        "unykorn_mempool_size",
        "Current number of transactions in mempool"
    ).unwrap();
    
    pub static ref MEMPOOL_CAPACITY_UTILIZATION: Gauge = Gauge::new(
        "unykorn_mempool_capacity_utilization",
        "Mempool capacity utilization (0-1)"
    ).unwrap();
    
    pub static ref TRANSACTIONS_PROCESSED: IntCounter = IntCounter::new(
        "unykorn_transactions_processed_total",
        "Total number of transactions processed"
    ).unwrap();
    
    pub static ref TRANSACTIONS_SUBMITTED: IntCounter = IntCounter::new(
        "unykorn_transactions_submitted_total",
        "Total transactions submitted to mempool"
    ).unwrap();
    
    pub static ref TRANSACTIONS_REJECTED: IntCounter = IntCounter::new(
        "unykorn_transactions_rejected_total",
        "Total transactions rejected"
    ).unwrap();
    
    pub static ref MEMPOOL_VALUE: Gauge = Gauge::new(
        "unykorn_mempool_value",
        "Total value in mempool"
    ).unwrap();
    
    pub static ref TRANSACTION_PRIORITY: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_transaction_priority",
            "Transaction priority distribution"
        )
    ).unwrap();
    
    pub static ref TRANSACTION_AGE: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_transaction_age_seconds",
            "Transaction age in mempool"
        )
    ).unwrap();
    
    pub static ref TRANSACTIONS_PER_BLOCK: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_transactions_per_block",
            "Number of transactions per block"
        )
    ).unwrap();
    
    // AI Policy metrics
    pub static ref AI_FEE_MULTIPLIER: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_ai_fee_multiplier",
            "Current AI-driven fee multiplier"
        )
    ).unwrap();
    
    pub static ref AI_POLICY_CHANGES: IntCounter = IntCounter::new(
        "unykorn_ai_policy_changes_total",
        "Total number of AI policy changes"
    ).unwrap();
    
    pub static ref AI_SURGE_PRICING_ENABLED: IntGauge = IntGauge::new(
        "unykorn_ai_surge_pricing_enabled",
        "Whether surge pricing is enabled (0 or 1)"
    ).unwrap();
    
    pub static ref AI_EVALUATIONS: IntCounter = IntCounter::new(
        "unykorn_ai_evaluations_total",
        "Total number of AI policy evaluations"
    ).unwrap();
    
    pub static ref AI_EVALUATION_TIME: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_ai_evaluation_seconds",
            "Time taken for AI policy evaluation"
        )
    ).unwrap();
    
    pub static ref AI_RISK_LOW: IntCounter = IntCounter::new(
        "unykorn_ai_risk_low_total",
        "Total low risk assessments"
    ).unwrap();
    
    pub static ref AI_RISK_MEDIUM: IntCounter = IntCounter::new(
        "unykorn_ai_risk_medium_total",
        "Total medium risk assessments"
    ).unwrap();
    
    pub static ref AI_RISK_HIGH: IntCounter = IntCounter::new(
        "unykorn_ai_risk_high_total",
        "Total high risk assessments"
    ).unwrap();
    
    // Revenue metrics
    pub static ref REVENUE_COLLECTED: Gauge = Gauge::new(
        "unykorn_revenue_collected",
        "Total revenue collected in ETH"
    ).unwrap();
    
    pub static ref REVENUE_PER_BLOCK: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_revenue_per_block",
            "Revenue collected per block (ETH)"
        )
    ).unwrap();
    
    pub static ref AVERAGE_GAS_PRICE: Gauge = Gauge::new(
        "unykorn_average_gas_price",
        "Average gas price in gwei"
    ).unwrap();
    
    pub static ref PROTOCOL_REVENUE: Gauge = Gauge::new(
        "unykorn_protocol_revenue",
        "Total protocol revenue"
    ).unwrap();
    
    pub static ref TOTAL_FEES: Gauge = Gauge::new(
        "unykorn_total_fees",
        "Total fees collected"
    ).unwrap();
    
    pub static ref FEES_PER_TRANSACTION: Histogram = Histogram::with_opts(
        HistogramOpts::new(
            "unykorn_fees_per_transaction",
            "Fee per transaction distribution"
        )
    ).unwrap();
    
    // MEV metrics
    pub static ref MEV_OPPORTUNITIES_DETECTED: IntCounter = IntCounter::new(
        "unykorn_mev_opportunities_detected_total",
        "Total MEV opportunities detected"
    ).unwrap();
    
    pub static ref MEV_REORDERED_TRANSACTIONS: IntCounter = IntCounter::new(
        "unykorn_mev_reordered_transactions_total",
        "Total transactions reordered for MEV"
    ).unwrap();
    
    pub static ref MEV_REVENUE: Gauge = Gauge::new(
        "unykorn_mev_revenue",
        "Total MEV revenue extracted"
    ).unwrap();
    
    pub static ref MEV_BLOCKS_WITH_REORDERING: IntCounter = IntCounter::new(
        "unykorn_mev_blocks_with_reordering_total",
        "Total blocks with MEV reordering"
    ).unwrap();
    
    pub static ref MEV_REORDERED_VALUE: IntCounter = IntCounter::new(
        "unykorn_mev_reordered_value_total",
        "Total value of reordered transactions"
    ).unwrap();
    
    // AI Advisor metrics (Phase 3A)
    pub static ref AI_RECOMMENDATION_CURRENT_MULTIPLIER: Gauge = Gauge::new(
        "unykorn_ai_current_multiplier",
        "Current fee multiplier being used by the node"
    ).unwrap();
    
    pub static ref AI_RECOMMENDATION_RECOMMENDED_MULTIPLIER: Gauge = Gauge::new(
        "unykorn_ai_recommended_multiplier",
        "Fee multiplier recommended by AI optimizer"
    ).unwrap();
    
    pub static ref AI_RECOMMENDATION_DELTA: Gauge = Gauge::new(
        "unykorn_ai_multiplier_delta",
        "Delta between current and recommended multiplier"
    ).unwrap();
    
    pub static ref AI_RECOMMENDATION_CONFIDENCE: Gauge = Gauge::new(
        "unykorn_ai_recommendation_confidence",
        "Confidence score of AI recommendation (0-1)"
    ).unwrap();
    
    pub static ref AI_RECOMMENDATION_POLLS: IntCounter = IntCounter::new(
        "unykorn_ai_recommendation_polls_total",
        "Total number of AI recommendation polls"
    ).unwrap();
    
    pub static ref AI_RECOMMENDATION_FAILURES: IntCounter = IntCounter::new(
        "unykorn_ai_recommendation_failures_total",
        "Total number of failed AI recommendation polls"
    ).unwrap();
    
    pub static ref AI_POLICY_DIVERGENCE: Gauge = Gauge::new(
        "unykorn_ai_policy_divergence_percent",
        "Percentage divergence between current and recommended policy"
    ).unwrap();
    
    // System health metrics
    pub static ref UPTIME_SECONDS: IntGauge = IntGauge::new(
        "unykorn_uptime_seconds",
        "Node uptime in seconds"
    ).unwrap();
    
    pub static ref ERROR_COUNT: IntCounter = IntCounter::new(
        "unykorn_errors_total",
        "Total error count"
    ).unwrap();
    
    // Economic metrics (LearnCoin PoE)
    pub static ref EFFORT_SUBMISSIONS_TOTAL: IntCounter = IntCounter::new(
        "unykorn_effort_submissions_total",
        "Total effort submissions (PoE)"
    ).unwrap();
    
    pub static ref LRN_MINTED_TOTAL: Gauge = Gauge::new(
        "unykorn_lrn_minted_total",
        "Total LRN minted (cumulative)"
    ).unwrap();
    
    pub static ref BOND_CONVERSIONS_TOTAL: IntCounter = IntCounter::new(
        "unykorn_bond_conversions_total",
        "Total LRN→EDB conversions"
    ).unwrap();
    
    pub static ref STABLE_REDEMPTIONS_TOTAL: IntCounter = IntCounter::new(
        "unykorn_stable_redemptions_total",
        "Total LRN→stable redemptions"
    ).unwrap();
    
    pub static ref AI_DNA_UPDATES_TOTAL: IntCounter = IntCounter::new(
        "unykorn_ai_dna_updates_total",
        "Total AI DNA updates applied"
    ).unwrap();
    
    pub static ref STUDENT_COUNT: IntGauge = IntGauge::new(
        "unykorn_student_count",
        "Total registered students"
    ).unwrap();
}

pub fn register_metrics() {
    // Block metrics
    REGISTRY.register(Box::new(BLOCKS_PRODUCED.clone())).unwrap();
    REGISTRY.register(Box::new(BLOCK_HEIGHT.clone())).unwrap();
    REGISTRY.register(Box::new(BLOCK_PRODUCTION_TIME.clone())).unwrap();
    
    // Mempool metrics
    REGISTRY.register(Box::new(MEMPOOL_SIZE.clone())).unwrap();
    REGISTRY.register(Box::new(MEMPOOL_CAPACITY_UTILIZATION.clone())).unwrap();
    REGISTRY.register(Box::new(TRANSACTIONS_PROCESSED.clone())).unwrap();
    REGISTRY.register(Box::new(TRANSACTIONS_SUBMITTED.clone())).unwrap();
    REGISTRY.register(Box::new(TRANSACTIONS_REJECTED.clone())).unwrap();
    REGISTRY.register(Box::new(MEMPOOL_VALUE.clone())).unwrap();
    REGISTRY.register(Box::new(TRANSACTION_PRIORITY.clone())).unwrap();
    REGISTRY.register(Box::new(TRANSACTION_AGE.clone())).unwrap();
    REGISTRY.register(Box::new(TRANSACTIONS_PER_BLOCK.clone())).unwrap();
    
    // AI Policy metrics
    REGISTRY.register(Box::new(AI_FEE_MULTIPLIER.clone())).unwrap();
    REGISTRY.register(Box::new(AI_POLICY_CHANGES.clone())).unwrap();
    REGISTRY.register(Box::new(AI_SURGE_PRICING_ENABLED.clone())).unwrap();
    REGISTRY.register(Box::new(AI_EVALUATIONS.clone())).unwrap();
    REGISTRY.register(Box::new(AI_EVALUATION_TIME.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RISK_LOW.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RISK_MEDIUM.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RISK_HIGH.clone())).unwrap();
    
    // Revenue metrics
    REGISTRY.register(Box::new(REVENUE_COLLECTED.clone())).unwrap();
    REGISTRY.register(Box::new(REVENUE_PER_BLOCK.clone())).unwrap();
    REGISTRY.register(Box::new(AVERAGE_GAS_PRICE.clone())).unwrap();
    REGISTRY.register(Box::new(PROTOCOL_REVENUE.clone())).unwrap();
    REGISTRY.register(Box::new(TOTAL_FEES.clone())).unwrap();
    REGISTRY.register(Box::new(FEES_PER_TRANSACTION.clone())).unwrap();
    
    // MEV metrics
    REGISTRY.register(Box::new(MEV_OPPORTUNITIES_DETECTED.clone())).unwrap();
    REGISTRY.register(Box::new(MEV_REORDERED_TRANSACTIONS.clone())).unwrap();
    REGISTRY.register(Box::new(MEV_REVENUE.clone())).unwrap();
    REGISTRY.register(Box::new(MEV_BLOCKS_WITH_REORDERING.clone())).unwrap();
    REGISTRY.register(Box::new(MEV_REORDERED_VALUE.clone())).unwrap();
    
    // AI Advisor metrics (Phase 3A)
    REGISTRY.register(Box::new(AI_RECOMMENDATION_CURRENT_MULTIPLIER.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RECOMMENDATION_RECOMMENDED_MULTIPLIER.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RECOMMENDATION_DELTA.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RECOMMENDATION_CONFIDENCE.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RECOMMENDATION_POLLS.clone())).unwrap();
    REGISTRY.register(Box::new(AI_RECOMMENDATION_FAILURES.clone())).unwrap();
    REGISTRY.register(Box::new(AI_POLICY_DIVERGENCE.clone())).unwrap();
    
    // System health metrics
    REGISTRY.register(Box::new(UPTIME_SECONDS.clone())).unwrap();
    REGISTRY.register(Box::new(ERROR_COUNT.clone())).unwrap();
    
    // Economic metrics (LearnCoin PoE)
    REGISTRY.register(Box::new(EFFORT_SUBMISSIONS_TOTAL.clone())).unwrap();
    REGISTRY.register(Box::new(LRN_MINTED_TOTAL.clone())).unwrap();
    REGISTRY.register(Box::new(BOND_CONVERSIONS_TOTAL.clone())).unwrap();
    REGISTRY.register(Box::new(STABLE_REDEMPTIONS_TOTAL.clone())).unwrap();
    REGISTRY.register(Box::new(AI_DNA_UPDATES_TOTAL.clone())).unwrap();
    REGISTRY.register(Box::new(STUDENT_COUNT.clone())).unwrap();
}

pub fn metrics_text() -> String {
    use prometheus::Encoder;
    let encoder = prometheus::TextEncoder::new();
    let metric_families = REGISTRY.gather();
    let mut buffer = Vec::new();
    encoder.encode(&metric_families, &mut buffer).unwrap();
    String::from_utf8(buffer).unwrap()
}
