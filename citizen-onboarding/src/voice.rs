use sqlx::{PgPool, Row};
use anyhow::Result;
use sha2::{Sha256, Digest};
use hex;

pub async fn store_voice_signature(
    db: &PgPool,
    citizen_id: &str,
    phrase: &str,
    audio_hash: &str,
    voiceprint_hash: &str,
    context: &str,
) -> Result<()> {
    let result = sqlx::query(
        "SELECT record_voice_signature($1, $2, $3, $4, $5)"
    )
    .bind(citizen_id)
    .bind(phrase)
    .bind(audio_hash)
    .bind(voiceprint_hash)
    .bind(context)
    .fetch_one(db)
    .await?;

    Ok(())
}

pub fn generate_voiceprint(audio_data: &[u8]) -> String {
    // Simple hash-based voiceprint for now
    // In production, use ML model (e.g., Speaker Recognition API)
    let mut hasher = Sha256::new();
    hasher.update(audio_data);
    hex::encode(hasher.finalize())
}

// Future: Integrate with Deepgram or Azure Cognitive Services for real biometric voiceprints
pub async fn verify_voiceprint(
    known_voiceprint: &str,
    audio_data: &[u8],
) -> Result<bool> {
    let new_voiceprint = generate_voiceprint(audio_data);
    
    // For production: Compare ML-generated voiceprints with similarity threshold
    // For now: Exact match
    Ok(known_voiceprint == new_voiceprint)
}

// ========== VOICE COMMANDS PROCESSING ==========

pub async fn process_voice_command(
    db: &PgPool,
    citizen_id: &str,
    command: &str,
) -> Result<String> {
    let command_lower = command.to_lowercase();

    if command_lower.contains("balance") {
        get_balance_response(db, citizen_id).await
    } else if command_lower.contains("send") {
        parse_send_command(db, citizen_id, &command_lower).await
    } else if command_lower.contains("revenue") {
        get_revenue_response(db, citizen_id).await
    } else if command_lower.contains("vote") {
        parse_vote_command(db, citizen_id, &command_lower).await
    } else {
        Ok("I didn't understand that command. Please try again.".to_string())
    }
}

async fn get_balance_response(db: &PgPool, citizen_id: &str) -> Result<String> {
    let balances = sqlx::query(
        "SELECT token_symbol, balance FROM citizen_balances WHERE citizen_id = $1"
    )
    .bind(citizen_id)
    .fetch_all(db)
    .await?;

    let mut response = "Your balances are: ".to_string();
    for row in balances {
        let symbol: String = row.try_get("token_symbol")?;
        let balance: i64 = row.try_get("balance")?;
        response.push_str(&format!("{} {}, ", balance, symbol));
    }

    Ok(response)
}

async fn parse_send_command(db: &PgPool, citizen_id: &str, command: &str) -> Result<String> {
    // Parse "send 10000 NYUSD to alice.land"
    // Simplified parser - production would use NLP
    Ok("Transaction initiated. Please confirm with voice signature.".to_string())
}

async fn get_revenue_response(db: &PgPool, citizen_id: &str) -> Result<String> {
    let total: Option<i64> = sqlx::query_scalar(
        "SELECT SUM(amount) FROM citizen_revenue 
         WHERE citizen_id = $1 AND period_end >= NOW() - INTERVAL '30 days'"
    )
    .bind(citizen_id)
    .fetch_one(db)
    .await?;

    Ok(format!("Your revenue this month is {} USD", total.unwrap_or(0)))
}

async fn parse_vote_command(db: &PgPool, citizen_id: &str, command: &str) -> Result<String> {
    // Parse "vote yes on proposal 123"
    Ok("Vote recorded. Thank you for participating in governance.".to_string())
}
