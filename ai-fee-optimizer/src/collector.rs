use anyhow::Result;
use tokio::time::{interval, Duration};

use crate::db::{MetricSnapshot, TimeSeriesDB};
use crate::prometheus::PrometheusClient;

/// Collector that periodically fetches metrics from Prometheus and stores them
pub struct MetricsCollector {
    prometheus: PrometheusClient,
    db: TimeSeriesDB,
    collection_interval: Duration,
}

impl MetricsCollector {
    pub async fn new(
        prometheus_url: String,
        db_path: String,
        collection_interval_secs: u64,
    ) -> Result<Self> {
        let prometheus = PrometheusClient::new(prometheus_url);
        let db = TimeSeriesDB::new(db_path).await?;

        Ok(Self {
            prometheus,
            db,
            collection_interval: Duration::from_secs(collection_interval_secs),
        })
    }

    /// Collect current metrics snapshot
    async fn collect_snapshot(&self) -> Result<MetricSnapshot> {
        let window = "5m";

        // Collect each metric with a safe fallback so a single missing series
        // does not break the entire snapshot insert (NOT NULL constraint).
        let protocol_revenue = match self.prometheus.get_protocol_revenue().await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "protocol_revenue missing; defaulting to 0");
                0.0
            }
        };

        let revenue_rate = match self.prometheus.get_revenue_rate(window).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "revenue_rate missing; defaulting to 0");
                0.0
            }
        };

        let avg_fee_multiplier = match self.prometheus.get_avg_fee_multiplier(window).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "avg_fee_multiplier missing; defaulting to 0");
                0.0
            }
        };

        let mempool_size = match self.prometheus.get_mempool_size().await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "mempool_size missing; defaulting to 0");
                0.0
            }
        };

        let rejection_rate = match self.prometheus.get_rejection_rate(window).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "rejection_rate missing; defaulting to 0");
                0.0
            }
        };

        let ai_latency_p99 = match self.prometheus.get_ai_latency_p99(window).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "ai_latency_p99 missing; defaulting to 0");
                0.0
            }
        };

        let mev_reorder_rate = match self.prometheus.get_mev_reorder_rate(window).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, "mev_reorder_rate missing; defaulting to 0");
                0.0
            }
        };

        let snapshot = MetricSnapshot {
            timestamp: chrono::Utc::now().timestamp(),
            protocol_revenue,
            revenue_rate,
            avg_fee_multiplier,
            mempool_size,
            rejection_rate,
            ai_latency_p99,
            mev_reorder_rate,
        };

        Ok(snapshot)
    }

    /// Start the collection loop
    pub async fn start(&self) {
        let mut ticker = interval(self.collection_interval);

        loop {
            ticker.tick().await;

            match self.collect_snapshot().await {
                Ok(snapshot) => {
                    if let Err(e) = self.db.insert(&snapshot).await {
                        tracing::error!("Failed to insert snapshot: {}", e);
                    } else {
                        tracing::debug!(
                            "Collected snapshot: revenue={}, fee_mult={}, mempool={}",
                            snapshot.protocol_revenue,
                            snapshot.avg_fee_multiplier,
                            snapshot.mempool_size
                        );
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to collect metrics: {}", e);
                }
            }
        }
    }

    /// Get the database handle for analysis
    pub fn get_db(&self) -> TimeSeriesDB {
        self.db.clone()
    }
}

/// Background task manager for the optimizer
pub struct OptimizerService {
    collector: MetricsCollector,
}

impl OptimizerService {
    pub async fn new(
        prometheus_url: String,
        db_path: String,
        collection_interval_secs: u64,
    ) -> Result<Self> {
        let collector = MetricsCollector::new(
            prometheus_url,
            db_path,
            collection_interval_secs,
        ).await?;
        
        Ok(Self { collector })
    }

    /// Get the shared database handle
    pub fn get_db(&self) -> TimeSeriesDB {
        self.collector.get_db()
    }

    /// Start all background services
    pub fn start(self) {
        // Start metrics collection in background tokio task
        tokio::spawn(async move {
            self.collector.start().await;
        });

        tracing::info!("AI Fee Optimizer service started");
    }
}

#[derive(Debug, serde::Serialize)]
pub struct DatabaseStats {
    pub total_snapshots: i64,
    pub latest_timestamp: Option<i64>,
}
