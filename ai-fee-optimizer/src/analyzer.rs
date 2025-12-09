use anyhow::Result;
use serde::{Deserialize, Serialize};
use statrs::statistics::Statistics;
use chrono::Timelike;

use crate::db::TimeSeriesDB;

/// Correlation analysis results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationAnalysis {
    /// Correlation between fee multiplier and revenue rate
    pub fee_revenue_correlation: f64,
    
    /// Correlation between rejection rate and revenue
    pub rejection_revenue_correlation: f64,
    
    /// Correlation between mempool size and fee multiplier
    pub mempool_fee_correlation: f64,
    
    /// Correlation between AI latency and throughput
    pub latency_throughput_correlation: f64,
    
    /// Correlation between MEV rate and revenue
    pub mev_revenue_correlation: f64,
    
    /// Number of data points used
    pub sample_size: usize,
    
    /// Time range analyzed
    pub time_range_hours: f64,
}

/// Price elasticity analysis results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElasticityAnalysis {
    /// Elasticity coefficient (% change in volume / % change in fee)
    pub elasticity: f64,
    
    /// Optimal fee multiplier for max revenue
    pub optimal_fee_multiplier: f64,
    
    /// Expected revenue at optimal fee
    pub expected_revenue_at_optimal: f64,
    
    /// Current fee multiplier (for comparison)
    pub current_fee_multiplier: f64,
    
    /// Improvement potential (%)
    pub improvement_potential_pct: f64,
}

/// Time-based pattern analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimePatternAnalysis {
    /// Average revenue by hour of day (0-23)
    pub hourly_revenue: Vec<f64>,
    
    /// Peak revenue hour
    pub peak_hour: usize,
    
    /// Low revenue hour
    pub low_hour: usize,
    
    /// Revenue variance (measure of volatility)
    pub revenue_variance: f64,
}

/// Comprehensive analysis combining all insights
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComprehensiveAnalysis {
    pub correlation: CorrelationAnalysis,
    pub elasticity: ElasticityAnalysis,
    pub time_patterns: TimePatternAnalysis,
    pub generated_at: i64,
}

/// Analyzer for discovering relationships in metrics data
pub struct Analyzer {
    db: TimeSeriesDB,
}

impl Analyzer {
    pub fn new(db: TimeSeriesDB) -> Self {
        Self { db }
    }

    /// Calculate Pearson correlation coefficient between two series
    fn pearson_correlation(x: &[f64], y: &[f64]) -> f64 {
        if x.len() != y.len() || x.is_empty() {
            return 0.0;
        }

        let n = x.len() as f64;
        let mean_x = x.mean();
        let mean_y = y.mean();
        
        let mut numerator = 0.0;
        let mut sum_sq_x = 0.0;
        let mut sum_sq_y = 0.0;

        for i in 0..x.len() {
            let dx = x[i] - mean_x;
            let dy = y[i] - mean_y;
            numerator += dx * dy;
            sum_sq_x += dx * dx;
            sum_sq_y += dy * dy;
        }

        if sum_sq_x == 0.0 || sum_sq_y == 0.0 {
            return 0.0;
        }

        numerator / (sum_sq_x.sqrt() * sum_sq_y.sqrt())
    }

    /// Perform correlation analysis on historical data
    pub async fn analyze_correlations(&self, hours_back: i64) -> Result<CorrelationAnalysis> {
        let now = chrono::Utc::now().timestamp();
        let start = now - (hours_back * 3600);
        
        let snapshots = self.db.get_range(start, now).await?;
        
        if snapshots.len() < 10 {
            anyhow::bail!("Insufficient data for correlation analysis (need at least 10 points)");
        }

        // Extract time series
        let fee_multipliers: Vec<f64> = snapshots.iter().map(|s| s.avg_fee_multiplier).collect();
        let revenue_rates: Vec<f64> = snapshots.iter().map(|s| s.revenue_rate).collect();
        let rejection_rates: Vec<f64> = snapshots.iter().map(|s| s.rejection_rate).collect();
        let mempool_sizes: Vec<f64> = snapshots.iter().map(|s| s.mempool_size).collect();
        let ai_latencies: Vec<f64> = snapshots.iter().map(|s| s.ai_latency_p99).collect();
        let mev_rates: Vec<f64> = snapshots.iter().map(|s| s.mev_reorder_rate).collect();

        // Calculate throughput proxy (inverse of latency)
        let throughputs: Vec<f64> = ai_latencies.iter().map(|l| 1.0 / (l + 0.001)).collect();

        Ok(CorrelationAnalysis {
            fee_revenue_correlation: Self::pearson_correlation(&fee_multipliers, &revenue_rates),
            rejection_revenue_correlation: Self::pearson_correlation(&rejection_rates, &revenue_rates),
            mempool_fee_correlation: Self::pearson_correlation(&mempool_sizes, &fee_multipliers),
            latency_throughput_correlation: Self::pearson_correlation(&ai_latencies, &throughputs),
            mev_revenue_correlation: Self::pearson_correlation(&mev_rates, &revenue_rates),
            sample_size: snapshots.len(),
            time_range_hours: hours_back as f64,
        })
    }

    /// Analyze price elasticity
    pub async fn analyze_elasticity(&self, hours_back: i64) -> Result<ElasticityAnalysis> {
        let now = chrono::Utc::now().timestamp();
        let start = now - (hours_back * 3600);
        
        let snapshots = self.db.get_range(start, now).await?;
        
        if snapshots.len() < 10 {
            anyhow::bail!("Insufficient data for elasticity analysis");
        }

        // Group data by fee multiplier buckets
        let mut fee_revenue_map: std::collections::HashMap<i32, Vec<f64>> = std::collections::HashMap::new();
        
        for snapshot in &snapshots {
            let bucket = (snapshot.avg_fee_multiplier * 10.0) as i32; // 0.1 granularity
            fee_revenue_map.entry(bucket).or_default().push(snapshot.revenue_rate);
        }

        // Find bucket with highest average revenue
        let mut optimal_bucket = 0;
        let mut max_avg_revenue = 0.0;
        
        for (bucket, revenues) in &fee_revenue_map {
            if revenues.len() >= 3 {
                let avg = revenues.mean();
                if avg > max_avg_revenue {
                    max_avg_revenue = avg;
                    optimal_bucket = *bucket;
                }
            }
        }

        let optimal_fee = optimal_bucket as f64 / 10.0;
        let current_fee = snapshots.last().unwrap().avg_fee_multiplier;
        let current_revenue = snapshots.last().unwrap().revenue_rate;

        let improvement_pct = if current_revenue > 0.0 {
            ((max_avg_revenue - current_revenue) / current_revenue) * 100.0
        } else {
            0.0
        };

        // Calculate elasticity coefficient
        // Elasticity = (% change in quantity) / (% change in price)
        // Here we use rejection rate as proxy for lost quantity
        let fee_changes: Vec<f64> = snapshots.windows(2)
            .map(|w| {
                let pct = (w[1].avg_fee_multiplier - w[0].avg_fee_multiplier) / w[0].avg_fee_multiplier;
                pct
            })
            .collect();
        
        let rejection_changes: Vec<f64> = snapshots.windows(2)
            .map(|w| {
                let pct = (w[1].rejection_rate - w[0].rejection_rate) / (w[0].rejection_rate + 0.001);
                pct
            })
            .collect();

        let elasticity = if !fee_changes.is_empty() && !rejection_changes.is_empty() {
            let avg_rejection_change = rejection_changes.mean();
            let avg_fee_change = fee_changes.mean();
            if avg_fee_change.abs() > 0.001 {
                avg_rejection_change / avg_fee_change
            } else {
                0.0
            }
        } else {
            0.0
        };

        Ok(ElasticityAnalysis {
            elasticity,
            optimal_fee_multiplier: optimal_fee,
            expected_revenue_at_optimal: max_avg_revenue,
            current_fee_multiplier: current_fee,
            improvement_potential_pct: improvement_pct,
        })
    }

    /// Analyze time-based patterns in metrics
    pub async fn analyze_time_patterns(&self, hours_back: i64) -> Result<TimePatternAnalysis> {
        let now = chrono::Utc::now().timestamp();
        let start = now - (hours_back * 3600);
        
        let snapshots = self.db.get_range(start, now).await?;
        
        if snapshots.is_empty() {
            anyhow::bail!("No data available for time pattern analysis");
        }

        // Group by hour of day
        let mut hourly_buckets: Vec<Vec<f64>> = vec![Vec::new(); 24];
        
        for snapshot in &snapshots {
            let datetime = chrono::DateTime::from_timestamp(snapshot.timestamp, 0)
                .unwrap_or_else(|| chrono::Utc::now());
            let hour = datetime.hour() as usize;
            hourly_buckets[hour].push(snapshot.revenue_rate);
        }

        // Calculate average revenue per hour
        let hourly_revenue: Vec<f64> = hourly_buckets
            .iter()
            .map(|bucket| {
                if bucket.is_empty() {
                    0.0
                } else {
                    bucket.mean()
                }
            })
            .collect();

        // Find peak and low hours
        let mut peak_hour = 0;
        let mut max_revenue = 0.0;
        let mut low_hour = 0;
        let mut min_revenue = f64::MAX;

        for (hour, &revenue) in hourly_revenue.iter().enumerate() {
            if revenue > max_revenue {
                max_revenue = revenue;
                peak_hour = hour;
            }
            if revenue < min_revenue && revenue > 0.0 {
                min_revenue = revenue;
                low_hour = hour;
            }
        }

        let revenue_variance = if !hourly_revenue.is_empty() {
            hourly_revenue.iter().copied().collect::<Vec<_>>().variance()
        } else {
            0.0
        };

        Ok(TimePatternAnalysis {
            hourly_revenue,
            peak_hour,
            low_hour,
            revenue_variance,
        })
    }

    /// Generate comprehensive analysis
    pub async fn analyze_comprehensive(&self, hours_back: i64) -> Result<ComprehensiveAnalysis> {
        let correlation = self.analyze_correlations(hours_back).await?;
        let elasticity = self.analyze_elasticity(hours_back).await?;
        let time_patterns = self.analyze_time_patterns(hours_back).await?;

        Ok(ComprehensiveAnalysis {
            correlation,
            elasticity,
            time_patterns,
            generated_at: chrono::Utc::now().timestamp(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pearson_correlation() {
        let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
        let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];
        let corr = Analyzer::pearson_correlation(&x, &y);
        assert!((corr - 1.0).abs() < 0.001); // Perfect correlation
    }
}
