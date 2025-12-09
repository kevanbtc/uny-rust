use axum::{extract::State, routing::{get, post}, Json, Router};
use common::{PolicyDecision, RiskLevel, Transaction};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, env, net::SocketAddr};
use thiserror::Error;
use tokio::{net::TcpListener, time::{sleep, Duration}};
use tracing::{info, warn};

#[derive(Clone)]
struct AppState {
    backend: Backend,
    client: reqwest::Client,
    cfg: BackendConfig,
}

#[derive(Clone, Debug)]
struct BackendConfig {
    ollama_url: String,
    ollama_model: String,
    openai_url: String,
    openai_model: String,
    openai_key: Option<String>,
    copilot_url: String,
    copilot_model: String,
    copilot_key: Option<String>,
}

#[derive(Clone, Debug)]
enum Backend {
    Heuristic,
    Ollama,
    OpenAi,
    Copilot,
}

impl Backend {
    fn from_env() -> Self {
        match env::var("AI_BACKEND").unwrap_or_else(|_| "heuristic".into()).to_lowercase().as_str() {
            "ollama" => Self::Ollama,
            "openai" => Self::OpenAi,
            "copilot" => Self::Copilot,
            _ => Self::Heuristic,
        }
    }

    fn as_str(&self) -> &'static str {
        match self {
            Backend::Heuristic => "heuristic",
            Backend::Ollama => "ollama",
            Backend::OpenAi => "openai",
            Backend::Copilot => "copilot",
        }
    }
}

#[derive(Debug, Error)]
enum EvalError {
    #[error("missing api key for {0}")] 
    MissingKey(&'static str),
    #[error("http error: {0}")] 
    Http(#[from] reqwest::Error),
    #[error("invalid response: {0}")] 
    InvalidResponse(String),
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct OpenAiResponse {
    choices: Vec<OpenAiChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAiChoice {
    message: OpenAiMessage,
}

#[derive(Debug, Deserialize)]
struct OpenAiMessage {
    content: String,
}

#[derive(Debug, Deserialize, Serialize)]
struct DecisionDraft {
    risk: String,
    #[serde(default)]
    fee_multiplier: f32,
    #[serde(default)]
    notes: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}

async fn handle_policy(
    State(state): State<AppState>,
    Json(tx): Json<Transaction>,
) -> Json<PolicyDecision> {
    let decision = match evaluate(&state, &tx).await {
        Ok(decision) => decision,
        Err(err) => {
            warn!(%err, "backend evaluation failed, falling back");
            fallback_decision(&tx, "backend error")
        }
    };
    Json(decision)
}

async fn evaluate(state: &AppState, tx: &Transaction) -> Result<PolicyDecision, EvalError> {
    match state.backend {
        Backend::Heuristic => Ok(heuristic_decision(tx)),
        Backend::Ollama => call_ollama(state, tx).await,
        Backend::OpenAi => call_openai(state, tx).await,
        Backend::Copilot => call_copilot(state, tx).await,
    }
}

fn heuristic_decision(tx: &Transaction) -> PolicyDecision {
    let flagged = tx
        .metadata
        .get("flag")
        .map(|v| v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    let (risk, fee_multiplier, notes) = if flagged {
        (RiskLevel::High, 1.5, "Denied: flagged by metadata".to_string())
    } else {
        (RiskLevel::Low, 1.0, "Allowed by heuristic".to_string())
    };

    PolicyDecision {
        tx_hash: tx.tx_hash.clone(),
        risk,
        fee_multiplier,
        notes,
    }
}

fn fallback_decision(tx: &Transaction, reason: &str) -> PolicyDecision {
    PolicyDecision {
        tx_hash: tx.tx_hash.clone(),
        risk: RiskLevel::Medium,
        fee_multiplier: 1.0,
        notes: reason.to_string(),
    }
}

fn decision_from_draft(tx: &Transaction, draft: DecisionDraft) -> Result<PolicyDecision, EvalError> {
    let risk = match draft.risk.to_lowercase().as_str() {
        "low" => RiskLevel::Low,
        "medium" => RiskLevel::Medium,
        "high" => RiskLevel::High,
        other => return Err(EvalError::InvalidResponse(format!("unknown risk '{other}'"))),
    };

    Ok(PolicyDecision {
        tx_hash: tx.tx_hash.clone(),
        risk,
        fee_multiplier: if draft.fee_multiplier == 0.0 { 1.0 } else { draft.fee_multiplier },
        notes: if draft.notes.is_empty() { "AI provided no notes".into() } else { draft.notes },
    })
}

async fn call_ollama(state: &AppState, tx: &Transaction) -> Result<PolicyDecision, EvalError> {
    let prompt = build_prompt(tx);
    #[derive(Serialize)]
    struct OllamaBody<'a> {
        model: &'a str,
        prompt: String,
        stream: bool,
        #[serde(rename = "format")]
        format_hint: &'static str,
    }

    let body = OllamaBody {
        model: &state.cfg.ollama_model,
        prompt,
        stream: false,
        format_hint: "json",
    };

    let resp = state
        .client
        .post(&state.cfg.ollama_url)
        .json(&body)
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(EvalError::InvalidResponse(format!("ollama status {}", resp.status())));
    }

    let parsed: OllamaResponse = resp.json().await?;
    let value = parsed.response;
    let draft: DecisionDraft = if value.is_string() {
        serde_json::from_str(value.as_str().unwrap()).map_err(|e| EvalError::InvalidResponse(e.to_string()))?
    } else {
        serde_json::from_value(value).map_err(|e| EvalError::InvalidResponse(e.to_string()))?
    };

    decision_from_draft(tx, draft)
}

async fn call_openai(state: &AppState, tx: &Transaction) -> Result<PolicyDecision, EvalError> {
    let key = state
        .cfg
        .openai_key
        .as_ref()
        .ok_or(EvalError::MissingKey("openai"))?;

    let prompt = build_prompt(tx);
    #[derive(Serialize)]
    struct Message<'a> {
        role: &'a str,
        content: String,
    }
    #[derive(Serialize)]
    struct Request<'a> {
        model: &'a str,
        messages: Vec<Message<'a>>,
        temperature: f32,
    }

    let req = Request {
        model: &state.cfg.openai_model,
        messages: vec![
            Message {
                role: "system",
                content: SYSTEM_PROMPT.to_string(),
            },
            Message {
                role: "user",
                content: prompt,
            },
        ],
        temperature: 0.2,
    };

    let resp = state
        .client
        .post(format!("{}/v1/chat/completions", state.cfg.openai_url))
        .bearer_auth(key)
        .json(&req)
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(EvalError::InvalidResponse(format!("openai status {}", resp.status())));
    }

    let parsed: OpenAiResponse = resp.json().await?;
    let Some(choice) = parsed.choices.first() else {
        return Err(EvalError::InvalidResponse("no choices".into()));
    };
    let content = choice.message.content.trim();
    let draft: DecisionDraft = serde_json::from_str(content)
        .or_else(|_| serde_json::from_value(serde_json::Value::String(content.to_string())))
        .map_err(|e| EvalError::InvalidResponse(e.to_string()))?;

    decision_from_draft(tx, draft)
}

async fn call_copilot(state: &AppState, tx: &Transaction) -> Result<PolicyDecision, EvalError> {
    let key = state
        .cfg
        .copilot_key
        .as_ref()
        .ok_or(EvalError::MissingKey("copilot"))?;

    let prompt = build_prompt(tx);
    #[derive(Serialize)]
    struct Message<'a> {
        role: &'a str,
        content: String,
    }
    #[derive(Serialize)]
    struct Request<'a> {
        model: &'a str,
        messages: Vec<Message<'a>>,
        temperature: f32,
    }

    let req = Request {
        model: &state.cfg.copilot_model,
        messages: vec![
            Message { role: "system", content: SYSTEM_PROMPT.to_string() },
            Message { role: "user", content: prompt },
        ],
        temperature: 0.2,
    };

    let resp = state
        .client
        .post(format!("{}/chat/completions", state.cfg.copilot_url.trim_end_matches('/')))
        .bearer_auth(key)
        .json(&req)
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(EvalError::InvalidResponse(format!("copilot status {}", resp.status())));
    }

    let parsed: OpenAiResponse = resp.json().await?;
    let Some(choice) = parsed.choices.first() else {
        return Err(EvalError::InvalidResponse("no choices".into()));
    };
    let content = choice.message.content.trim();
    let draft: DecisionDraft = serde_json::from_str(content)
        .map_err(|e| EvalError::InvalidResponse(e.to_string()))?;

    decision_from_draft(tx, draft)
}

fn build_prompt(tx: &Transaction) -> String {
    let mut metadata = BTreeMap::new();
    for (k, v) in tx.metadata.iter() {
        metadata.insert(k, v);
    }
    format!(
        "You are an AI policy engine. Return JSON only with keys risk (Low/Medium/High), fee_multiplier (float), notes. Transaction: tx_hash={tx_hash}, from={from}, to={to}, amount={amount}, metadata={metadata:?}",
        tx_hash = tx.tx_hash,
        from = tx.from,
        to = tx.to,
        amount = tx.amount,
    )
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

fn build_app(state: AppState) -> Router {
    Router::new()
        .route("/policy", post(handle_policy))
        .route("/health", get(health))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let backend = Backend::from_env();
    let cfg = BackendConfig {
        ollama_url: env::var("OLLAMA_URL").unwrap_or_else(|_| "http://localhost:11434/api/generate".into()),
        ollama_model: env::var("OLLAMA_MODEL").unwrap_or_else(|_| "deepseek-r1".into()),
        openai_url: env::var("OPENAI_BASE_URL").unwrap_or_else(|_| "https://api.openai.com".into()),
        openai_model: env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4.1-mini".into()),
        openai_key: env::var("OPENAI_API_KEY").ok(),
        copilot_url: env::var("COPILOT_BASE_URL").unwrap_or_else(|_| "https://api.githubcopilot.com".into()),
        copilot_model: env::var("COPILOT_MODEL").unwrap_or_else(|_| "gpt-4o-copilot".into()),
        copilot_key: env::var("COPILOT_API_KEY").ok(),
    };

    let state = AppState {
        backend: backend.clone(),
        client: reqwest::Client::new(),
        cfg,
    };

    info!(target: "ai-policy-server", backend = backend.as_str(), "starting ai-policy-server");

    // readiness log
    tokio::spawn(async {
        sleep(Duration::from_millis(200)).await;
        info!(target: "ai-policy-server", "Server warm and ready");
    });

    let addr = SocketAddr::from(([127, 0, 0, 1], env::var("AI_POLICY_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8787)));
    let listener = TcpListener::bind(addr).await.expect("bind failed");
    info!(target: "ai-policy-server", "listening on {addr}");
    axum::serve(listener, build_app(state))
        .await
        .expect("server error");
}

const SYSTEM_PROMPT: &str = "You score blockchain transactions for risk and return strict JSON {\"risk\":\"Low|Medium|High\",\"fee_multiplier\":number,\"notes\":string}. Avoid prose.";

#[cfg(test)]
mod tests {
    use super::*;
    use once_cell::sync::Lazy;
    use tokio::task::JoinHandle;

    static INIT_TRACING: Lazy<()> = Lazy::new(|| {
        let _ = tracing_subscriber::fmt()
            .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
            .try_init();
    });

    async fn spawn_server() -> (SocketAddr, JoinHandle<()>) {
        Lazy::force(&INIT_TRACING);
        let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
            .await
            .expect("bind test listener");
        let addr = listener.local_addr().unwrap();

        let state = AppState {
            backend: Backend::Heuristic,
            client: reqwest::Client::new(),
            cfg: BackendConfig {
                ollama_url: String::new(),
                ollama_model: String::new(),
                openai_url: String::new(),
                openai_model: String::new(),
                openai_key: None,
                copilot_url: String::new(),
                copilot_model: String::new(),
                copilot_key: None,
            },
        };

        let app = build_app(state);
        let handle = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });
        sleep(Duration::from_millis(50)).await;
        (addr, handle)
    }

    #[tokio::test]
    async fn allows_unflagged_request() {
        let (addr, handle) = spawn_server().await;
        let client = reqwest::Client::new();
        let resp: PolicyDecision = client
            .post(format!("http://{addr}/policy"))
            .json(&Transaction::new("alice", "bob", 10))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(resp.risk, RiskLevel::Low);
        assert!(resp.fee_multiplier <= 1.0);
        handle.abort();
    }

    #[tokio::test]
    async fn denies_flagged_request() {
        let (addr, handle) = spawn_server().await;
        let client = reqwest::Client::new();
        let mut tx = Transaction::new("bob", "carol", 5);
        tx.metadata.insert("flag".into(), "true".into());
        let resp: PolicyDecision = client
            .post(format!("http://{addr}/policy"))
            .json(&tx)
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(resp.risk, RiskLevel::High);
        assert!(resp.fee_multiplier > 1.0);
        handle.abort();
    }
}
