use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::thread;
use std::time::Duration;

fn main() {
    println!("=== Vault Persistence Test ===\n");
    
    let client = Client::new();
    let base_url = "http://localhost:3030";
    let identity_id = "rusttest.energy";
    
    // Step 1: Register identity
    println!("1. Registering identity: {}", identity_id);
    let reg_response = client
        .post(format!("{}/identity/register", base_url))
        .json(&json!({
            "identity_id": identity_id,
            "sector": "Energy",
            "controller_ids": [],
            "age_restricted": false
        }))
        .send()
        .expect("Failed to register identity");
    
    println!("   Status: {}", reg_response.status());
    let reg_result: Value = reg_response.json().expect("Failed to parse registration response");
    println!("   Result: {}\n", reg_result);
    
    thread::sleep(Duration::from_secs(2));
    
    // Step 2: Mint tokens via energy event
    println!("2. Minting 500,000 EnergyTokens (500 kWh)");
    
    // Create proper event with computed hash
    let timestamp = chrono::Utc::now().to_rfc3339();
    let validator_id = "test_validator";
    let kwh = 500u32;
    
    // Compute hash (simplified - in production this would use SHA256)
    let reading_hash = format!("{}_{}_{}_{}", identity_id, timestamp, kwh, validator_id);
    
    let event_data = json!({
        "identity_id": identity_id,
        "event_type": "meter_reading",
        "meter_reading": {
            "timestamp": timestamp,
            "kwh_produced": kwh,
            "validation_proof": {
                "proof_type": "IoT_Signature",
                "signature": "test_signature_12345",
                "validator_id": validator_id,
                "timestamp": timestamp
            },
            "reading_hash": reading_hash
        },
        "metadata": {}
    });
    
    let mint_response = client
        .post(format!("{}/submit", base_url))
        .json(&json!({
            "identity_id": identity_id,
            "sector": "Energy",
            "event_data": event_data.to_string()
        }))
        .send()
        .expect("Failed to submit event");
    
    println!("   Status: {}", mint_response.status());
    let mint_result: Value = mint_response.json().expect("Failed to parse mint response");
    println!("   Result: {}\n", mint_result);
    
    thread::sleep(Duration::from_secs(2));
    
    // Step 3-5: Three conversions
    for i in 1..=3 {
        println!("{}. Conversion #{} (100,000 tokens → 10,000 bonds)", i+2, i);
        
        let convert_response = client
            .post(format!("{}/vault/{}/convert", base_url, identity_id))
            .json(&json!({
                "from_asset": "EnergyToken",
                "amount": 100000,
                "conversion_rate": 10.0,
                "bond_sector": "Energy"
            }))
            .send()
            .expect("Failed to convert");
        
        println!("   Status: {}", convert_response.status());
        let convert_result: Value = convert_response.json().expect("Failed to parse conversion response");
        println!("   Result: {}", convert_result);
        
        if let Some(success) = convert_result.get("success").and_then(|v| v.as_bool()) {
            if success {
                println!("   ✅ Success!");
                if i == 3 {
                    println!("   🎉 THIRD CONVERSION SUCCEEDED - PERSISTENCE WORKING!");
                }
            } else {
                println!("   ❌ Failed: {}", convert_result.get("message").unwrap_or(&json!("Unknown error")));
                if i == 3 {
                    println!("   🚨 THIRD CONVERSION FAILED - PERSISTENCE NOT WORKING!");
                }
            }
        }
        
        thread::sleep(Duration::from_secs(2));
    }
    
    // Step 6: Check database
    println!("\n6. Database verification");
    println!("   Run: docker compose exec -T unykorn-postgres psql -U unykorn -d unykorn_indexer -c \"SELECT COUNT(*) FROM vaults;\"");
    
    println!("\n=== Test Complete ===");
}
