use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// TLD Configuration - defines behavior for each TLD
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TLDConfig {
    pub tld: String,
    pub name: String,
    pub description: String,
    pub category: TLDCategory,
    pub asset_types: Vec<AssetType>,
    pub metadata_schema: MetadataSchema,
    pub pricing_model: PricingModel,
    pub compliance_rules: ComplianceRules,
    pub features: Features,
    pub ui_config: UIConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TLDCategory {
    Financial,
    Commodity,
    RealEstate,
    Technology,
    Operational,
    Identity,
    Network,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetType {
    pub name: String,
    pub description: String,
    pub required_fields: Vec<String>,
    pub optional_fields: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataSchema {
    pub fields: HashMap<String, FieldDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldDefinition {
    pub field_type: FieldType,
    pub required: bool,
    pub validation: Option<String>,  // Regex or validation rule
    pub description: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Date,
    URL,
    IPFS,
    Address,
    JSON,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PricingModel {
    pub model_type: PricingModelType,
    pub base_price: Option<f64>,
    pub dynamic_pricing: bool,
    pub oracle_required: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PricingModelType {
    Fixed,
    Oracle,
    Auction,
    Formula,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplianceRules {
    pub kyc_required: bool,
    pub accredited_only: bool,
    pub jurisdictions: Vec<String>,
    pub max_holding: Option<u64>,
    pub transfer_restrictions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Features {
    pub subdomain_support: bool,
    pub vault_integration: bool,
    pub stablecoin_minting: bool,
    pub fractional_ownership: bool,
    pub revenue_distribution: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UIConfig {
    pub primary_color: String,
    pub icon: String,
    pub banner_image: Option<String>,
    pub custom_css: Option<String>,
}

/// Asset in the TLD registry
#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Asset {
    pub id: String,
    pub tld: String,
    pub asset_type: String,
    pub owner: String,
    pub metadata: serde_json::Value,
    pub ipfs_hash: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
    pub status: AssetStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text")]
pub enum AssetStatus {
    Active,
    Pending,
    Frozen,
    Burned,
}

/// API Request/Response Models
#[derive(Debug, Deserialize)]
pub struct MintAssetRequest {
    pub asset_type: String,
    pub owner: String,
    pub metadata: serde_json::Value,
    pub ipfs_hash: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct MintAssetResponse {
    pub asset_id: String,
    pub tld: String,
    pub owner: String,
    pub status: AssetStatus,
    pub transaction_hash: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TransferAssetRequest {
    pub asset_id: String,
    pub from: String,
    pub to: String,
    pub signature: String,
}

#[derive(Debug, Serialize)]
pub struct TransferAssetResponse {
    pub asset_id: String,
    pub from: String,
    pub to: String,
    pub transaction_hash: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize)]
pub struct SearchAssetsQuery {
    pub query: Option<String>,
    pub asset_type: Option<String>,
    pub owner: Option<String>,
    pub status: Option<AssetStatus>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct SearchAssetsResponse {
    pub assets: Vec<Asset>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

#[derive(Debug, Serialize)]
pub struct AssetVerification {
    pub asset_id: String,
    pub verified: bool,
    pub owner: String,
    pub metadata_hash: String,
    pub ipfs_hash: Option<String>,
    pub chain_verification: bool,
}

#[derive(Debug, Serialize)]
pub struct TLDStats {
    pub total_assets: i64,
    pub active_assets: i64,
    pub unique_owners: i64,
    pub total_value: i64,
    pub total_transactions: i64,
}
