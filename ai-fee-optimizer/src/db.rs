use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::{SqlitePool, Row};
use std::path::Path;

/// Metric snapshot stored in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSnapshot {
    pub timestamp: i64,
    pub protocol_revenue: f64,
    pub revenue_rate: f64,
    pub avg_fee_multiplier: f64,
    pub mempool_size: f64,
    pub rejection_rate: f64,
    pub ai_latency_p99: f64,
    pub mev_reorder_rate: f64,
}

/// SQLite-backed time-series database for caching metrics (async via sqlx)
#[derive(Clone)]
pub struct TimeSeriesDB {
    pool: SqlitePool,
}

impl TimeSeriesDB {
    /// Create or open the database
    pub async fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path_str = path.as_ref().to_string_lossy();
        let url = format!("sqlite:{}", path_str);
        
        let pool = SqlitePool::connect(&url).await?;

        Self::ensure_schema(&pool).await?;

        Ok(Self { pool })
    }

    /// Ensure the metrics table exists and has the relaxed schema (rejection_rate nullable)
    async fn ensure_schema(pool: &SqlitePool) -> Result<()> {
        // Create table with desired schema if missing
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS metrics (
                timestamp INTEGER PRIMARY KEY,
                protocol_revenue REAL NOT NULL,
                revenue_rate REAL NOT NULL,
                avg_fee_multiplier REAL NOT NULL,
                mempool_size REAL NOT NULL,
                rejection_rate REAL,
                ai_latency_p99 REAL NOT NULL,
                mev_reorder_rate REAL NOT NULL
            )"
        )
        .execute(pool)
        .await?;

        // Create index on timestamp for fast range queries
        sqlx::query("CREATE INDEX IF NOT EXISTS idx_timestamp ON metrics(timestamp)")
            .execute(pool)
            .await?;

        Ok(())
    }

    /// Insert a metric snapshot
    pub async fn insert(&self, snapshot: &MetricSnapshot) -> Result<()> {
        sqlx::query(
            "INSERT OR REPLACE INTO metrics 
             (timestamp, protocol_revenue, revenue_rate, avg_fee_multiplier, 
              mempool_size, rejection_rate, ai_latency_p99, mev_reorder_rate)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(snapshot.timestamp)
        .bind(snapshot.protocol_revenue)
        .bind(snapshot.revenue_rate)
        .bind(snapshot.avg_fee_multiplier)
        .bind(snapshot.mempool_size)
        .bind(snapshot.rejection_rate)
        .bind(snapshot.ai_latency_p99)
        .bind(snapshot.mev_reorder_rate)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }

    /// Get all snapshots within a time range
    pub async fn get_range(&self, start: i64, end: i64) -> Result<Vec<MetricSnapshot>> {
        let rows = sqlx::query(
            "SELECT timestamp, protocol_revenue, revenue_rate, avg_fee_multiplier,
                    mempool_size, rejection_rate, ai_latency_p99, mev_reorder_rate
             FROM metrics
             WHERE timestamp >= ? AND timestamp <= ?
             ORDER BY timestamp ASC"
        )
        .bind(start)
        .bind(end)
        .fetch_all(&self.pool)
        .await?;

        let snapshots = rows.iter().map(|row| {
            MetricSnapshot {
                timestamp: row.get(0),
                protocol_revenue: row.get(1),
                revenue_rate: row.get(2),
                avg_fee_multiplier: row.get(3),
                mempool_size: row.get(4),
                rejection_rate: row.get(5),
                ai_latency_p99: row.get(6),
                mev_reorder_rate: row.get(7),
            }
        }).collect();

        Ok(snapshots)
    }

    /// Get the most recent snapshot
    pub async fn get_latest(&self) -> Result<Option<MetricSnapshot>> {
        let row = sqlx::query(
            "SELECT timestamp, protocol_revenue, revenue_rate, avg_fee_multiplier,
                    mempool_size, rejection_rate, ai_latency_p99, mev_reorder_rate
             FROM metrics
             ORDER BY timestamp DESC
             LIMIT 1"
        )
        .fetch_optional(&self.pool)
        .await?;

        Ok(row.map(|r| MetricSnapshot {
            timestamp: r.get(0),
            protocol_revenue: r.get(1),
            revenue_rate: r.get(2),
            avg_fee_multiplier: r.get(3),
            mempool_size: r.get(4),
            rejection_rate: r.get(5),
            ai_latency_p99: r.get(6),
            mev_reorder_rate: r.get(7),
        }))
    }

    /// Get count of stored snapshots
    pub async fn count(&self) -> Result<i64> {
        let row = sqlx::query("SELECT COUNT(*) FROM metrics")
            .fetch_one(&self.pool)
            .await?;
        Ok(row.get(0))
    }

    /// Delete snapshots older than a given timestamp
    pub async fn prune_old(&self, before: i64) -> Result<u64> {
        let result = sqlx::query("DELETE FROM metrics WHERE timestamp < ?")
            .bind(before)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    /// Get average values over a time window
    pub async fn get_averages(&self, start: i64, end: i64) -> Result<MetricSnapshot> {
        let row = sqlx::query(
            "SELECT 
                AVG(timestamp) as avg_timestamp,
                AVG(protocol_revenue) as avg_revenue,
                AVG(revenue_rate) as avg_rate,
                AVG(avg_fee_multiplier) as avg_multiplier,
                AVG(mempool_size) as avg_mempool,
                AVG(rejection_rate) as avg_rejection,
                AVG(ai_latency_p99) as avg_latency,
                AVG(mev_reorder_rate) as avg_mev
             FROM metrics
             WHERE timestamp >= ? AND timestamp <= ?"
        )
        .bind(start)
        .bind(end)
        .fetch_one(&self.pool)
        .await?;

        Ok(MetricSnapshot {
            timestamp: row.get::<f64, _>(0) as i64,
            protocol_revenue: row.get(1),
            revenue_rate: row.get(2),
            avg_fee_multiplier: row.get(3),
            mempool_size: row.get(4),
            rejection_rate: row.get(5),
            ai_latency_p99: row.get(6),
            mev_reorder_rate: row.get(7),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_db_operations() -> Result<()> {
        let db = TimeSeriesDB::new(":memory:").await?;

        let snapshot = MetricSnapshot {
            timestamp: 1000,
            protocol_revenue: 100.0,
            revenue_rate: 5.0,
            avg_fee_multiplier: 1.5,
            mempool_size: 10.0,
            rejection_rate: 0.1,
            ai_latency_p99: 0.3,
            mev_reorder_rate: 0.05,
        };

        db.insert(&snapshot).await?;
        assert_eq!(db.count().await?, 1);

        let latest = db.get_latest().await?;
        assert!(latest.is_some());
        assert_eq!(latest.unwrap().timestamp, 1000);

        Ok(())
    }
}
