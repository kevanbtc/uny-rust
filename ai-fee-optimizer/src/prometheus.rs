use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;

/// Prometheus instant query response
#[derive(Debug, Deserialize)]
pub struct PrometheusResponse {
    pub status: String,
    pub data: PrometheusData,
}

#[derive(Debug, Deserialize)]
pub struct PrometheusData {
    #[serde(rename = "resultType")]
    pub result_type: String,
    pub result: Vec<PrometheusResult>,
}

#[derive(Debug, Deserialize)]
pub struct PrometheusResult {
    pub metric: HashMap<String, String>,
    pub value: (f64, String), // (timestamp, value)
}

/// Prometheus range query response
#[derive(Debug, Deserialize)]
pub struct PrometheusRangeResponse {
    pub status: String,
    pub data: PrometheusRangeData,
}

#[derive(Debug, Deserialize)]
pub struct PrometheusRangeData {
    #[serde(rename = "resultType")]
    pub result_type: String,
    pub result: Vec<PrometheusRangeResult>,
}

#[derive(Debug, Deserialize)]
pub struct PrometheusRangeResult {
    pub metric: HashMap<String, String>,
    pub values: Vec<(f64, String)>, // Vec of (timestamp, value)
}

/// Prometheus API client for querying metrics
pub struct PrometheusClient {
    base_url: String,
    client: reqwest::Client,
}

impl PrometheusClient {
    pub fn new(prometheus_url: String) -> Self {
        Self {
            base_url: prometheus_url,
            client: reqwest::Client::new(),
        }
    }

    /// Query instant value of a metric
    pub async fn query_instant(&self, query: &str) -> Result<PrometheusResponse> {
        let url = format!("{}/api/v1/query", self.base_url);
        let response = self
            .client
            .get(&url)
            .query(&[("query", query)])
            .send()
            .await?
            .json::<PrometheusResponse>()
            .await?;

        Ok(response)
    }

    /// Query range of values for a metric
    pub async fn query_range(
        &self,
        query: &str,
        start: i64,
        end: i64,
        step: &str,
    ) -> Result<PrometheusRangeResponse> {
        let url = format!("{}/api/v1/query_range", self.base_url);
        let response = self
            .client
            .get(&url)
            .query(&[
                ("query", query),
                ("start", &start.to_string()),
                ("end", &end.to_string()),
                ("step", step),
            ])
            .send()
            .await?
            .json::<PrometheusRangeResponse>()
            .await?;

        Ok(response)
    }

    /// Get current protocol revenue
    pub async fn get_protocol_revenue(&self) -> Result<f64> {
        let response = self.query_instant("unykorn_protocol_revenue_total").await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(0.0)
        }
    }

    /// Get revenue rate over time window (per minute)
    pub async fn get_revenue_rate(&self, window: &str) -> Result<f64> {
        let query = format!("rate(unykorn_protocol_revenue_total[{}]) * 60", window);
        let response = self.query_instant(&query).await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(0.0)
        }
    }

    /// Get average AI fee multiplier over time window
    pub async fn get_avg_fee_multiplier(&self, window: &str) -> Result<f64> {
        let query = format!(
            "histogram_quantile(0.50, rate(unykorn_ai_fee_multiplier_bucket[{}]))",
            window
        );
        let response = self.query_instant(&query).await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(1.0)
        }
    }

    /// Get mempool size
    pub async fn get_mempool_size(&self) -> Result<f64> {
        let response = self.query_instant("unykorn_mempool_size").await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(0.0)
        }
    }

    /// Get transaction rejection rate
    pub async fn get_rejection_rate(&self, window: &str) -> Result<f64> {
        let query = format!(
            "rate(unykorn_transactions_rejected_total[{}]) / rate(unykorn_transactions_submitted_total[{}])",
            window, window
        );
        let response = self.query_instant(&query).await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(0.0)
        }
    }

    /// Get AI evaluation latency (p99)
    pub async fn get_ai_latency_p99(&self, window: &str) -> Result<f64> {
        let query = format!(
            "histogram_quantile(0.99, rate(unykorn_ai_evaluation_seconds_bucket[{}]))",
            window
        );
        let response = self.query_instant(&query).await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(0.0)
        }
    }

    /// Get MEV reordering rate
    pub async fn get_mev_reorder_rate(&self, window: &str) -> Result<f64> {
        let query = format!(
            "rate(unykorn_mev_reordered_total[{}]) / rate(unykorn_transactions_submitted_total[{}])",
            window, window
        );
        let response = self.query_instant(&query).await?;
        
        if let Some(result) = response.data.result.first() {
            let value = result.value.1.parse::<f64>()?;
            Ok(value)
        } else {
            Ok(0.0)
        }
    }

    /// Get time-series data for correlation analysis
    pub async fn get_time_series(
        &self,
        metric: &str,
        hours_back: i64,
    ) -> Result<Vec<(i64, f64)>> {
        let now = chrono::Utc::now().timestamp();
        let start = now - (hours_back * 3600);
        
        let response = self.query_range(metric, start, now, "60s").await?;
        
        let mut data = Vec::new();
        if let Some(result) = response.data.result.first() {
            for (timestamp, value_str) in &result.values {
                if let Ok(value) = value_str.parse::<f64>() {
                    data.push((*timestamp as i64, value));
                }
            }
        }
        
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires running Prometheus instance
    async fn test_query_instant() {
        let client = PrometheusClient::new("http://localhost:9090".to_string());
        let result = client.get_protocol_revenue().await;
        assert!(result.is_ok());
    }
}
