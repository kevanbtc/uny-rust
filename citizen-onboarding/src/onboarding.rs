use sqlx::{PgPool, Row};
use anyhow::Result;
use chrono::Utc;
use crate::models::*;

pub async fn create_citizen(db: &PgPool, req: &StartOnboardingRequest) -> Result<String> {
    let result = sqlx::query(
        "SELECT create_citizen($1, $2, $3, $4)"
    )
    .bind(&req.full_domain)
    .bind(&req.wallet_address)
    .bind(&req.erc6551_vault)
    .bind(&req.jurisdiction)
    .fetch_one(db)
    .await?;

    let citizen_id: String = result.try_get(0)?;
    
    // Also register the domain if it doesn't exist
    sqlx::query(
        "INSERT INTO domains (full_domain, tld, name, owner, status) 
         VALUES ($1, $2, $3, $4, 'active')
         ON CONFLICT (full_domain) DO NOTHING"
    )
    .bind(&req.full_domain)
    .bind(extract_tld(&req.full_domain))
    .bind(extract_name(&req.full_domain))
    .bind(&req.wallet_address)
    .execute(db)
    .await?;

    Ok(citizen_id)
}

pub async fn store_document(
    db: &PgPool,
    citizen_id: &str,
    document_type: &str,
    ipfs_hash: &str,
) -> Result<()> {
    // Store as citizen asset documentation
    sqlx::query(
        "UPDATE citizen_assets 
         SET ipfs_documentation = $1 
         WHERE citizen_id = $2 AND asset_type = $3"
    )
    .bind(ipfs_hash)
    .bind(citizen_id)
    .bind(document_type)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn record_agreement(
    db: &PgPool,
    citizen_id: &str,
    req: &SignAgreementRequest,
) -> Result<i32> {
    // Upload agreement text to IPFS (would be done in caller)
    let ipfs_hash = "QmAgreement..."; // Placeholder

    let result = sqlx::query(
        "INSERT INTO onboarding_agreements 
         (citizen_id, agreement_type, agreement_text, ipfs_hash, signature_type, signature_data, ip_address)
         VALUES ($1, $2, $3, $4, $5, $6, $7)
         RETURNING agreement_id"
    )
    .bind(citizen_id)
    .bind(&req.agreement_type)
    .bind("Full agreement text...") // Would be loaded from template
    .bind(ipfs_hash)
    .bind(&req.signature_type)
    .bind(serde_json::to_value(&req.signature_data).unwrap())
    .bind(&req.ip_address)
    .fetch_one(db)
    .await?;

    Ok(result.try_get("agreement_id")?)
}

pub async fn check_all_agreements_signed(db: &PgPool, citizen_id: &str) -> Result<bool> {
    let required_agreements = vec!["TOS", "RWA_TOKENIZATION", "PRIVACY_POLICY"];
    
    let result = sqlx::query(
        "SELECT COUNT(DISTINCT agreement_type) as signed_count
         FROM onboarding_agreements 
         WHERE citizen_id = $1 AND is_valid = true"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    let signed_count: i64 = result.try_get("signed_count")?;
    Ok(signed_count >= required_agreements.len() as i64)
}

pub async fn mark_onboarding_complete(db: &PgPool, citizen_id: &str) -> Result<()> {
    sqlx::query(
        "UPDATE citizens 
         SET onboarding_complete = true, kyc_status = 'verified', last_login = NOW()
         WHERE citizen_id = $1"
    )
    .bind(citizen_id)
    .execute(db)
    .await?;

    // Give them initial UNY for gas
    sqlx::query(
        "INSERT INTO citizen_balances (citizen_id, token_symbol, balance)
         VALUES ($1, 'UNY', 1000)
         ON CONFLICT (citizen_id, token_symbol) DO UPDATE SET balance = 1000"
    )
    .bind(citizen_id)
    .execute(db)
    .await?;

    Ok(())
}

pub async fn initialize_ai_assistant(db: &PgPool, citizen_id: &str) -> Result<()> {
    // Get citizen info
    let citizen = sqlx::query(
        "SELECT full_domain FROM citizens WHERE citizen_id = $1"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    let full_domain: String = citizen.try_get("full_domain")?;
    let name_part = extract_name(&full_domain);
    let assistant_name = format!("{}'s Financial AI", capitalize(&name_part));

    sqlx::query(
        "INSERT INTO citizen_ai_assistants (citizen_id, assistant_name, voice_model, status)
         VALUES ($1, $2, 'en-US-Neural2-J', 'active')"
    )
    .bind(citizen_id)
    .bind(&assistant_name)
    .execute(db)
    .await?;

    // Send welcome notification
    sqlx::query(
        "INSERT INTO citizen_notifications (citizen_id, notification_type, title, body)
         VALUES ($1, 'welcome', 'Welcome to Unykorn!', $2)"
    )
    .bind(citizen_id)
    .bind(format!(
        "Your AI assistant '{}' is ready to help you manage your sovereign world.",
        assistant_name
    ))
    .execute(db)
    .await?;

    Ok(())
}

pub async fn fetch_dashboard(db: &PgPool, citizen_id: &str) -> Result<CitizenDashboard> {
    // Get citizen info
    let citizen = sqlx::query(
        "SELECT * FROM citizen_portfolio WHERE citizen_id = $1"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    // Get balances
    let balances_rows = sqlx::query(
        "SELECT token_symbol, balance FROM citizen_balances WHERE citizen_id = $1"
    )
    .bind(citizen_id)
    .fetch_all(db)
    .await?;

    let balances: Vec<TokenBalance> = balances_rows.iter().map(|row| {
        TokenBalance {
            symbol: row.get("token_symbol"),
            balance: row.get("balance"),
            value_usd: None,
        }
    }).collect();

    // Get assets
    let assets_rows = sqlx::query(
        "SELECT * FROM citizen_assets WHERE citizen_id = $1 AND status = 'active'"
    )
    .bind(citizen_id)
    .fetch_all(db)
    .await?;

    let assets: Vec<CitizenAsset> = assets_rows.iter().map(|row| {
        CitizenAsset {
            asset_id: row.get("asset_id"),
            asset_type: row.get("asset_type"),
            asset_identifier: row.get("asset_identifier"),
            quantity: row.get("quantity"),
            current_value_usd: row.get("current_value_usd"),
            ipfs_documentation: row.get("ipfs_documentation"),
        }
    }).collect();

    // Get recent revenue
    let revenue_rows = sqlx::query(
        "SELECT source, amount, currency, period_end 
         FROM citizen_revenue 
         WHERE citizen_id = $1 
         ORDER BY period_end DESC 
         LIMIT 10"
    )
    .bind(citizen_id)
    .fetch_all(db)
    .await?;

    let recent_revenue: Vec<RevenueEntry> = revenue_rows.iter().map(|row| {
        RevenueEntry {
            source: row.get("source"),
            amount: row.get("amount"),
            currency: row.get("currency"),
            period_end: row.get("period_end"),
        }
    }).collect();

    // Get unread counts
    let unread_messages: i32 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM citizen_messages WHERE to_citizen = $1 AND read_status = false"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    let unread_notifications: i32 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM citizen_notifications WHERE citizen_id = $1 AND read_status = false"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    // Get AI assistant
    let ai = sqlx::query(
        "SELECT assistant_name, status FROM citizen_ai_assistants WHERE citizen_id = $1"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    Ok(CitizenDashboard {
        citizen_id: citizen.get("citizen_id"),
        full_domain: citizen.get("full_domain"),
        wallet_address: citizen.get("wallet_address"),
        erc6551_vault: citizen.get("erc6551_vault"),
        total_assets_usd: citizen.get("total_assets_usd"),
        balances,
        assets,
        recent_revenue,
        unread_messages,
        unread_notifications,
        ai_assistant: AIAssistantInfo {
            assistant_name: ai.get("assistant_name"),
            status: ai.get("status"),
            last_interaction: None,
        },
    })
}

pub async fn fetch_messages(db: &PgPool, citizen_id: &str) -> Result<Vec<CitizenMessage>> {
    let rows = sqlx::query_as::<_, CitizenMessage>(
        "SELECT * FROM citizen_messages 
         WHERE to_citizen = $1 
         ORDER BY sent_at DESC 
         LIMIT 50"
    )
    .bind(citizen_id)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

pub async fn send_citizen_message(
    db: &PgPool,
    from_citizen: &str,
    req: &SendMessageRequest,
) -> Result<i32> {
    let result = sqlx::query(
        "INSERT INTO citizen_messages (from_citizen, to_citizen, subject, body, attachments)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING message_id"
    )
    .bind(from_citizen)
    .bind(&req.to_citizen)
    .bind(&req.subject)
    .bind(&req.body)
    .bind(serde_json::to_value(&req.attachments).unwrap())
    .fetch_one(db)
    .await?;

    let message_id: i32 = result.try_get("message_id")?;

    // Create notification for recipient
    sqlx::query(
        "INSERT INTO citizen_notifications (citizen_id, notification_type, title, body, action_url)
         VALUES ($1, 'message', 'New message from ' || $2, $3, '/messages/' || $4)"
    )
    .bind(&req.to_citizen)
    .bind(from_citizen)
    .bind(&req.body)
    .bind(message_id)
    .execute(db)
    .await?;

    Ok(message_id)
}

pub async fn fetch_notifications(db: &PgPool, citizen_id: &str) -> Result<Vec<CitizenNotification>> {
    let rows = sqlx::query_as::<_, CitizenNotification>(
        "SELECT * FROM citizen_notifications 
         WHERE citizen_id = $1 
         ORDER BY created_at DESC 
         LIMIT 50"
    )
    .bind(citizen_id)
    .fetch_all(db)
    .await?;

    Ok(rows)
}

// ========== HELPER FUNCTIONS ==========

fn extract_tld(full_domain: &str) -> String {
    full_domain.split('.').last().unwrap_or("").to_string()
}

fn extract_name(full_domain: &str) -> String {
    full_domain.split('.').next().unwrap_or("").to_string()
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().chain(chars).collect(),
    }
}

pub async fn upload_to_ipfs(ipfs_gateway: &str, data: &[u8]) -> Result<String> {
    let client = reqwest::Client::new();
    let response = client
        .post(format!("{}/api/v0/add", ipfs_gateway))
        .body(data.to_vec())
        .send()
        .await?;

    let json: serde_json::Value = response.json().await?;
    let hash = json["Hash"].as_str().unwrap_or("").to_string();

    Ok(hash)
}
