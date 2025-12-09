use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use hierarchical_compliance::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tower_http::cors::CorsLayer;

type SharedEngine = Arc<Mutex<HierarchicalComplianceEngine>>;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    
    // Initialize the hierarchical compliance engine
    let engine = HierarchicalComplianceEngine::new("0xROOT_COMPLIANCE_REGISTRY".to_string());
    let shared_engine = Arc::new(Mutex::new(engine));
    
    // Initialize with demo data
    initialize_demo_network(shared_engine.clone());
    
    let app = Router::new()
        .route("/", get(health_check))
        .route("/api/topology", get(get_network_topology))
        .route("/api/compliance/check", post(check_compliance))
        .route("/api/signals/propagate", post(propagate_signal))
        .route("/api/signals/recent", get(get_recent_signals))
        .route("/api/root/rules", get(get_root_rules))
        .route("/api/tld/:tld_name", get(get_tld_info))
        .route("/api/jurisdiction/:jurisdiction_id", get(get_jurisdiction_info))
        .route("/api/visualization/hierarchy", get(get_hierarchy_visualization))
        .layer(CorsLayer::permissive())
        .with_state(shared_engine);
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8899")
        .await
        .unwrap();
    
    tracing::info!("🧠 Hierarchical Compliance Engine running on http://0.0.0.0:8899");
    tracing::info!("📊 Topology: http://localhost:8899/api/topology");
    tracing::info!("🔍 Visualization: http://localhost:8899/api/visualization/hierarchy");
    
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "Unykorn Financial Neural Network - Hierarchical Compliance Engine"
}

async fn get_network_topology(State(engine): State<SharedEngine>) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    let topology = engine.get_network_topology();
    Json(topology)
}

async fn check_compliance(
    State(engine): State<SharedEngine>,
    Json(request): Json<ComplianceCheckRequest>,
) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    let result = engine.check_full_hierarchical_compliance(&request);
    Json(result)
}

async fn propagate_signal(
    State(engine): State<SharedEngine>,
    Json(signal): Json<ComplianceSignal>,
) -> impl IntoResponse {
    let mut engine = engine.lock().unwrap();
    engine.propagate_signal(signal.clone());
    
    (StatusCode::OK, Json(serde_json::json!({
        "status": "propagated",
        "signal_id": signal.signal_id,
        "severity": signal.severity
    })))
}

async fn get_recent_signals(State(engine): State<SharedEngine>) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    let recent: Vec<ComplianceSignal> = engine
        .signal_history
        .iter()
        .rev()
        .take(20)
        .cloned()
        .collect();
    Json(recent)
}

async fn get_root_rules(State(engine): State<SharedEngine>) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    let rules = engine.root_registry.global_rules.clone();
    Json(rules)
}

async fn get_tld_info(
    State(engine): State<SharedEngine>,
    Path(tld_name): Path<String>,
) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    match engine.tld_authorities.get(&tld_name) {
        Some(tld) => (StatusCode::OK, Json(serde_json::to_value(tld).unwrap())),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "TLD not found"})),
        ),
    }
}

async fn get_jurisdiction_info(
    State(engine): State<SharedEngine>,
    Path(jurisdiction_id): Path<String>,
) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    match engine.jurisdiction_shells.get(&jurisdiction_id) {
        Some(jurisdiction) => (StatusCode::OK, Json(serde_json::to_value(jurisdiction).unwrap())),
        None => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Jurisdiction not found"})),
        ),
    }
}

#[derive(Serialize)]
struct HierarchyVisualization {
    root: RootNode,
    tlds: Vec<TLDNode>,
    jurisdictions: Vec<JurisdictionNode>,
}

#[derive(Serialize)]
struct RootNode {
    name: String,
    contract: String,
    rules: usize,
    sanctioned: usize,
}

#[derive(Serialize)]
struct TLDNode {
    name: String,
    asset_class: String,
    contract: String,
    rules: usize,
    jurisdictions: usize,
}

#[derive(Serialize)]
struct JurisdictionNode {
    name: String,
    client_type: String,
    contract: String,
    rules: usize,
    tld: String,
}

async fn get_hierarchy_visualization(State(engine): State<SharedEngine>) -> impl IntoResponse {
    let engine = engine.lock().unwrap();
    
    let root = RootNode {
        name: "Root Compliance Registry".to_string(),
        contract: engine.root_registry.contract_address.clone(),
        rules: engine.root_registry.global_rules.len(),
        sanctioned: engine.root_registry.sanctioned_entities.len(),
    };
    
    let tlds: Vec<TLDNode> = engine
        .tld_authorities
        .values()
        .map(|tld| TLDNode {
            name: format!(".{}", tld.tld_name),
            asset_class: format!("{:?}", tld.asset_class),
            contract: tld.contract_address.clone(),
            rules: tld.tld_rules.len(),
            jurisdictions: engine
                .jurisdiction_shells
                .values()
                .filter(|j| {
                    // In production, would check actual links
                    true
                })
                .count(),
        })
        .collect();
    
    let jurisdictions: Vec<JurisdictionNode> = engine
        .jurisdiction_shells
        .values()
        .map(|jurisdiction| JurisdictionNode {
            name: jurisdiction.jurisdiction_name.clone(),
            client_type: format!("{:?}", jurisdiction.client_type),
            contract: jurisdiction.contract_address.clone(),
            rules: jurisdiction.local_rules.len(),
            tld: "gold".to_string(), // In production, would track actual parent TLD
        })
        .collect();
    
    let visualization = HierarchyVisualization {
        root,
        tlds,
        jurisdictions,
    };
    
    Json(visualization)
}

fn initialize_demo_network(engine: SharedEngine) {
    let mut engine = engine.lock().unwrap();
    
    // Register .gold TLD
    let gold_tld = TLDAuthority {
        contract_address: "0xGOLD_AUTHORITY".to_string(),
        tld_name: "gold".to_string(),
        asset_class: AssetClass::PreciousMetals,
        tld_rules: vec![
            TLDRule {
                rule_id: "GOLD-ASSAY".to_string(),
                category: "PROOF".to_string(),
                description: "Valid assay certificate required".to_string(),
                mandatory: true,
                active: true,
            },
            TLDRule {
                rule_id: "GOLD-CUSTODY".to_string(),
                category: "CUSTODY".to_string(),
                description: "Physical gold in approved vault".to_string(),
                mandatory: true,
                active: true,
            },
        ],
        required_proofs: vec![
            RequiredProof {
                proof_type: ProofType::AssayCertificate,
                verifier_contract: "0xASSAY_VERIFIER".to_string(),
                required: true,
            },
        ],
        min_asset_value: 1000,
        max_asset_value: 0,
        fractional_ownership_allowed: true,
    };
    engine.register_tld_authority(gold_tld);
    
    // Register .reit TLD
    let reit_tld = TLDAuthority {
        contract_address: "0xREIT_AUTHORITY".to_string(),
        tld_name: "reit".to_string(),
        asset_class: AssetClass::RealEstate,
        tld_rules: vec![
            TLDRule {
                rule_id: "REIT-DEED".to_string(),
                category: "PROOF".to_string(),
                description: "Legal deed required".to_string(),
                mandatory: true,
                active: true,
            },
            TLDRule {
                rule_id: "REIT-APPRAISAL".to_string(),
                category: "VALUATION".to_string(),
                description: "Professional appraisal within 90 days".to_string(),
                mandatory: true,
                active: true,
            },
        ],
        required_proofs: vec![
            RequiredProof {
                proof_type: ProofType::Deed,
                verifier_contract: "0xDEED_VERIFIER".to_string(),
                required: true,
            },
            RequiredProof {
                proof_type: ProofType::Appraisal,
                verifier_contract: "0xAPPRAISAL_VERIFIER".to_string(),
                required: true,
            },
        ],
        min_asset_value: 50000,
        max_asset_value: 0,
        fractional_ownership_allowed: true,
    };
    engine.register_tld_authority(reit_tld);
    
    // Register .energy TLD
    let energy_tld = TLDAuthority {
        contract_address: "0xENERGY_AUTHORITY".to_string(),
        tld_name: "energy".to_string(),
        asset_class: AssetClass::EnergyCredits,
        tld_rules: vec![
            TLDRule {
                rule_id: "ENERGY-METER".to_string(),
                category: "PROOF".to_string(),
                description: "Verified meter readings".to_string(),
                mandatory: true,
                active: true,
            },
            TLDRule {
                rule_id: "ENERGY-CARBON".to_string(),
                category: "ENVIRONMENTAL".to_string(),
                description: "Carbon intensity metadata".to_string(),
                mandatory: true,
                active: true,
            },
        ],
        required_proofs: vec![
            RequiredProof {
                proof_type: ProofType::MeterReading,
                verifier_contract: "0xMETER_VERIFIER".to_string(),
                required: true,
            },
            RequiredProof {
                proof_type: ProofType::CarbonIntensity,
                verifier_contract: "0xCARBON_VERIFIER".to_string(),
                required: true,
            },
        ],
        min_asset_value: 100,
        max_asset_value: 0,
        fractional_ownership_allowed: true,
    };
    engine.register_tld_authority(energy_tld);
    
    // Register UAE DMCC Bank jurisdiction
    let uae_bank = JurisdictionShell {
        contract_address: "0xUAE_DMCC_BANK".to_string(),
        jurisdiction_name: "UAE-DMCC-Bank01".to_string(),
        client_type: ClientType::Bank,
        local_rules: vec![
            LocalRule {
                rule_id: "UAE-CAPITAL".to_string(),
                category: "CAPITAL".to_string(),
                description: "Maintain UAE Central Bank capital requirements".to_string(),
                mandatory: true,
                active: true,
            },
        ],
        sub_authorities: vec!["0xUAE_BRANCH_DUBAI".to_string()],
        max_transaction_size: 1_000_000,
        kyc_refresh_period_days: 365,
        require_accredited_investor: false,
    };
    engine.register_jurisdiction_shell(uae_bank);
    
    // Register Singapore MAS Fund
    let singapore_fund = JurisdictionShell {
        contract_address: "0xSINGAPORE_MAS_FUND".to_string(),
        jurisdiction_name: "Singapore-MAS-Fund01".to_string(),
        client_type: ClientType::Fund,
        local_rules: vec![
            LocalRule {
                rule_id: "SG-ACCREDITED".to_string(),
                category: "INVESTOR".to_string(),
                description: "Only accredited investors".to_string(),
                mandatory: true,
                active: true,
            },
        ],
        sub_authorities: vec![],
        max_transaction_size: 10_000_000,
        kyc_refresh_period_days: 180,
        require_accredited_investor: true,
    };
    engine.register_jurisdiction_shell(singapore_fund);
    
    tracing::info!("✅ Demo network initialized:");
    tracing::info!("   - 3 TLD Authorities: .gold, .reit, .energy");
    tracing::info!("   - 2 Jurisdiction Shells: UAE-DMCC-Bank, Singapore-MAS-Fund");
    tracing::info!("   - {} Global Rules", engine.root_registry.global_rules.len());
}
