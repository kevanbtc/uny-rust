use anyhow::Result;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use ai_fee_optimizer::{ApiServer, OptimizerService};

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ai_fee_optimizer=debug,info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting AI Fee Optimizer");

    // Configuration
    let prometheus_url = std::env::var("PROMETHEUS_URL")
        .unwrap_or_else(|_| "http://localhost:9090".to_string());
    let db_path = std::env::var("DB_PATH")
        .unwrap_or_else(|_| "./metrics_cache.db".to_string());
    let collection_interval_secs = std::env::var("COLLECTION_INTERVAL_SECS")
        .unwrap_or_else(|_| "60".to_string())
        .parse::<u64>()
        .unwrap_or(60);
    let api_port = std::env::var("API_PORT")
        .unwrap_or_else(|_| "8788".to_string())
        .parse::<u16>()
        .unwrap_or(8788);

    tracing::info!("Configuration:");
    tracing::info!("  Prometheus URL: {}", prometheus_url);
    tracing::info!("  Database path: {}", db_path);
    tracing::info!("  Collection interval: {}s", collection_interval_secs);
    tracing::info!("  API port: {}", api_port);

    // Create optimizer service
    let service = OptimizerService::new(
        prometheus_url,
        db_path.clone(),
        collection_interval_secs,
    ).await?;

    // Get shared database handle before starting background task
    let shared_db = service.get_db();

    // Start background services (runs in tokio task)
    service.start();

    // Create API server with shared database handle
    let api_server = ApiServer::new(shared_db);
    let app = api_server.router();

    // Start HTTP server
    let addr = format!("0.0.0.0:{}", api_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    
    tracing::info!("AI Fee Optimizer API listening on {}", addr);
    tracing::info!("Endpoints:");
    tracing::info!("  GET  /health");
    tracing::info!("  GET  /stats");
    tracing::info!("  GET  /analyze/correlations?hours=24");
    tracing::info!("  GET  /analyze/elasticity?hours=24");
    tracing::info!("  GET  /analyze/time-patterns?hours=24");
    tracing::info!("  GET  /analyze/comprehensive?hours=24");

    axum::serve(listener, app).await?;

    Ok(())
}
