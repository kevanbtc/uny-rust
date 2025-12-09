use std::collections::HashMap;
use std::path::Path;
use anyhow::Result;
use crate::models::TLDConfig;

pub async fn load_all_tld_configs() -> Result<HashMap<String, TLDConfig>> {
    let mut configs = HashMap::new();

    // Load all TLD configs from config directory
    let config_dir = Path::new("config/tlds");
    
    if !config_dir.exists() {
        // Return default configs if directory doesn't exist
        return Ok(get_default_tld_configs());
    }

    let entries = std::fs::read_dir(config_dir)?;
    
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        if path.extension().and_then(|s| s.to_str()) == Some("toml") {
            let content = std::fs::read_to_string(&path)?;
            let config: TLDConfig = toml::from_str(&content)?;
            configs.insert(config.tld.clone(), config);
        }
    }

    Ok(configs)
}

/// Default TLD configurations for all 28 TLDs
pub fn get_default_tld_configs() -> HashMap<String, TLDConfig> {
    let mut configs = HashMap::new();

    // FINANCIAL TLDs
    configs.insert(".rwa".to_string(), create_default_config(
        ".rwa", "Real World Assets", TLDCategory::Financial,
        vec!["real_estate", "commodities", "securities"]
    ));

    configs.insert(".vault".to_string(), create_default_config(
        ".vault", "Asset Vaults", TLDCategory::Financial,
        vec!["gold_vault", "commodity_vault", "cash_vault"]
    ));

    configs.insert(".bond".to_string(), create_default_config(
        ".bond", "Fixed Income", TLDCategory::Financial,
        vec!["corporate_bond", "municipal_bond", "treasury"]
    ));

    configs.insert(".equity".to_string(), create_default_config(
        ".equity", "Equity Securities", TLDCategory::Financial,
        vec!["common_stock", "preferred_stock", "reit"]
    ));

    configs.insert(".fund".to_string(), create_default_config(
        ".fund", "Investment Funds", TLDCategory::Financial,
        vec!["mutual_fund", "etf", "hedge_fund"]
    ));

    configs.insert(".treasury".to_string(), create_default_config(
        ".treasury", "Treasury Management", TLDCategory::Financial,
        vec!["cash", "securities", "derivatives"]
    ));

    configs.insert(".sukuk".to_string(), create_default_config(
        ".sukuk", "Islamic Finance", TLDCategory::Financial,
        vec!["ijara", "mudaraba", "musharaka"]
    ));

    // COMMODITY TLDs
    configs.insert(".gold".to_string(), create_default_config(
        ".gold", "Gold Assets", TLDCategory::Commodity,
        vec!["physical_gold", "gold_certificates", "gold_etf"]
    ));

    configs.insert(".oil".to_string(), create_default_config(
        ".oil", "Oil & Gas", TLDCategory::Commodity,
        vec!["crude_oil", "natural_gas", "refined_products"]
    ));

    configs.insert(".energy".to_string(), create_default_config(
        ".energy", "Energy Assets", TLDCategory::Commodity,
        vec!["electricity", "renewable", "transmission"]
    ));

    configs.insert(".carbon".to_string(), create_default_config(
        ".carbon", "Carbon Credits", TLDCategory::Commodity,
        vec!["carbon_offset", "recs", "vcu"]
    ));

    configs.insert(".copper".to_string(), create_default_config(
        ".copper", "Base Metals", TLDCategory::Commodity,
        vec!["copper", "aluminum", "zinc"]
    ));

    configs.insert(".water".to_string(), create_default_config(
        ".water", "Water Rights", TLDCategory::Commodity,
        vec!["water_rights", "irrigation_rights", "aquifer_credits"]
    ));

    configs.insert(".agri".to_string(), create_default_config(
        ".agri", "Agricultural Assets", TLDCategory::Commodity,
        vec!["farmland", "crop_contracts", "livestock"]
    ));

    // REAL ESTATE TLDs
    configs.insert(".land".to_string(), create_default_config(
        ".land", "Land Parcels", TLDCategory::RealEstate,
        vec!["residential", "commercial", "industrial", "agricultural"]
    ));

    configs.insert(".lease".to_string(), create_default_config(
        ".lease", "Lease Agreements", TLDCategory::RealEstate,
        vec!["residential_lease", "commercial_lease", "ground_lease"]
    ));

    configs.insert(".real".to_string(), create_default_config(
        ".real", "Real Estate", TLDCategory::RealEstate,
        vec!["property", "development", "construction"]
    ));

    // TECHNOLOGY TLDs
    configs.insert(".compute".to_string(), create_default_config(
        ".compute", "Computing Power", TLDCategory::Technology,
        vec!["gpu_hours", "cpu_hours", "storage"]
    ));

    configs.insert(".ip".to_string(), create_default_config(
        ".ip", "Intellectual Property", TLDCategory::Technology,
        vec!["patent", "trademark", "copyright"]
    ));

    configs.insert(".power".to_string(), create_default_config(
        ".power", "Power Assets", TLDCategory::Technology,
        vec!["generation", "transmission", "distribution"]
    ));

    // OPERATIONAL TLDs
    configs.insert(".mining".to_string(), create_default_config(
        ".mining", "Mining Operations", TLDCategory::Operational,
        vec!["mining_claim", "mineral_rights", "extraction_license"]
    ));

    configs.insert(".claim".to_string(), create_default_config(
        ".claim", "Claims & Rights", TLDCategory::Operational,
        vec!["mineral_claim", "water_claim", "timber_rights"]
    ));

    // IDENTITY TLDs
    configs.insert(".agent".to_string(), create_default_config(
        ".agent", "AI Agents", TLDCategory::Identity,
        vec!["autonomous_agent", "trading_bot", "oracle"]
    ));

    configs.insert(".private".to_string(), create_default_config(
        ".private", "Private Networks", TLDCategory::Identity,
        vec!["private_network", "vpn", "secure_channel"]
    ));

    configs.insert(".gov".to_string(), create_default_config(
        ".gov", "Governance", TLDCategory::Identity,
        vec!["dao", "voting", "proposal"]
    ));

    // NETWORK TLDs
    configs.insert(".mainnet".to_string(), create_default_config(
        ".mainnet", "Main Network", TLDCategory::Network,
        vec!["validator", "node", "relay"]
    ));

    configs.insert(".3".to_string(), create_default_config(
        ".3", "Layer 3", TLDCategory::Network,
        vec!["l3_app", "l3_chain", "l3_service"]
    ));

    configs.insert(".u".to_string(), create_default_config(
        ".u", "Unykorn Core", TLDCategory::Network,
        vec!["core_service", "system_module", "protocol"]
    ));

    configs
}

fn create_default_config(
    tld: &str,
    name: &str,
    category: TLDCategory,
    asset_types: Vec<&str>,
) -> TLDConfig {
    use crate::models::*;
    
    TLDConfig {
        tld: tld.to_string(),
        name: name.to_string(),
        description: format!("{} registry and management system", name),
        category,
        asset_types: asset_types.iter().map(|t| AssetType {
            name: t.to_string(),
            description: format!("{} asset type", t),
            required_fields: vec!["owner".to_string(), "name".to_string()],
            optional_fields: vec!["description".to_string(), "ipfs_hash".to_string()],
        }).collect(),
        metadata_schema: MetadataSchema {
            fields: std::collections::HashMap::new(),
        },
        pricing_model: PricingModel {
            model_type: PricingModelType::Fixed,
            base_price: Some(100.0),
            dynamic_pricing: false,
            oracle_required: false,
        },
        compliance_rules: ComplianceRules {
            kyc_required: true,
            accredited_only: false,
            jurisdictions: vec!["Global".to_string()],
            max_holding: None,
            transfer_restrictions: vec![],
        },
        features: Features {
            subdomain_support: true,
            vault_integration: true,
            stablecoin_minting: false,
            fractional_ownership: false,
            revenue_distribution: false,
        },
        ui_config: UIConfig {
            primary_color: "#6366f1".to_string(),
            icon: format!("/icons/{}.svg", tld.trim_start_matches('.')),
            banner_image: None,
            custom_css: None,
        },
    }
}

use crate::models::TLDCategory;
