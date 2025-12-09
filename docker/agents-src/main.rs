use anyhow::Result;
use serde_json::json;
use std::env;
use std::time::Duration;
use tracing::{info, error};

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    
    let node_rpc = env::var("NODE_RPC").unwrap_or_else(|_| "http://localhost:3030".to_string());
    let ollama_endpoint = env::var("OLLAMA_ENDPOINT").unwrap_or_else(|_| "http://localhost:11434".to_string());
    let vllm_endpoint = env::var("VLLM_ENDPOINT").unwrap_or_else(|_| "http://localhost:8000".to_string());
    
    info!("AI Agent Kernel starting...");
    info!("Node RPC: {}", node_rpc);
    info!("Ollama: {}", ollama_endpoint);
    info!("vLLM: {}", vllm_endpoint);
    
    let client = reqwest::Client::new();
    
    // Check AI backends
    match check_ollama(&client, &ollama_endpoint).await {
        Ok(_) => info!("✓ Ollama backend available"),
        Err(e) => error!("✗ Ollama unavailable: {}", e),
    }
    
    match check_vllm(&client, &vllm_endpoint).await {
        Ok(_) => info!("✓ vLLM backend available"),
        Err(e) => error!("✗ vLLM unavailable: {}", e),
    }
    
    info!("Agent kernel ready. Waiting for tasks...");
    
    // Main agent loop
    loop {
        // Poll for agent tasks from node
        // For now just heartbeat
        
        tokio::time::sleep(Duration::from_secs(10)).await;
    }
}

async fn check_ollama(client: &reqwest::Client, endpoint: &str) -> Result<()> {
    let resp = client
        .get(format!("{}/api/version", endpoint))
        .send()
        .await?;
    
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("Ollama not responding"))
    }
}

async fn check_vllm(client: &reqwest::Client, endpoint: &str) -> Result<()> {
    let resp = client
        .get(format!("{}/v1/models", endpoint))
        .send()
        .await?;
    
    if resp.status().is_success() {
        Ok(())
    } else {
        Err(anyhow::anyhow!("vLLM not responding"))
    }
}
