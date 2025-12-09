#!/usr/bin/env python3
import requests
import json
import time
from datetime import datetime
import hashlib

BASE_URL = "http://localhost:3030"
IDENTITY_ID = "pytest.energy"

def compute_reading_hash(identity_id, timestamp, kwh_produced, validator_id):
    """Compute reading hash matching the Rust implementation"""
    hasher = hashlib.sha256()
    hasher.update(identity_id.encode('utf-8'))
    hasher.update(timestamp.encode('utf-8'))
    hasher.update(str(kwh_produced).encode('utf-8'))
    hasher.update(validator_id.encode('utf-8'))
    return hasher.hexdigest()

def main():
    print("=== Vault Persistence Test ===\n")
    
    # Step 1: Register identity
    print(f"1. Registering identity: {IDENTITY_ID}")
    reg_data = {
        "identity_id": IDENTITY_ID,
        "sector": "Energy",
        "controller_ids": [],
        "age_restricted": False
    }
    response = requests.post(f"{BASE_URL}/identity/register", json=reg_data)
    print(f"   Status: {response.status_code}")
    print(f"   Result: {response.json()}\n")
    time.sleep(2)
    
    # Step 2: Mint tokens
    print("2. Minting 500,000 EnergyTokens (500 kWh)")
    timestamp = datetime.utcnow().isoformat() + "Z"
    validator_id = "test_validator"
    kwh = 500
    
    # Compute proper hash
    reading_hash = compute_reading_hash(IDENTITY_ID, timestamp, kwh, validator_id)
    
    event_data = {
        "identity_id": IDENTITY_ID,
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
    }
    
    mint_data = {
        "identity_id": IDENTITY_ID,
        "sector": "Energy",
        "event_data": json.dumps(event_data)
    }
    
    response = requests.post(f"{BASE_URL}/submit", json=mint_data)
    print(f"   Status: {response.status_code}")
    result = response.json()
    print(f"   Result: {result}\n")
    time.sleep(2)
    
    # Steps 3-5: Three conversions
    for i in range(1, 4):
        print(f"{i+2}. Conversion #{i} (100,000 tokens → 10,000 bonds)")
        
        convert_data = {
            "from_asset": "EnergyToken",
            "amount": 100000,
            "conversion_rate": 10.0,
            "bond_sector": "Energy"
        }
        
        response = requests.post(f"{BASE_URL}/vault/{IDENTITY_ID}/convert", json=convert_data)
        print(f"   Status: {response.status_code}")
        result = response.json()
        
        if result.get("success"):
            print(f"   ✅ Success: {result.get('bonds_received')} bonds received")
            if i == 3:
                print("   🎉 THIRD CONVERSION SUCCEEDED - PERSISTENCE WORKING!")
        else:
            print(f"   ❌ Failed: {result.get('message', 'Unknown error')}")
            if i == 3:
                print("   🚨 THIRD CONVERSION FAILED - PERSISTENCE NOT WORKING!")
        
        print(f"   Full response: {result}\n")
        time.sleep(2)
    
    # Step 6: Check database
    print("6. To check database, run:")
    print('   docker compose exec -T unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT COUNT(*) FROM vaults;"')
    
    print("\n=== Test Complete ===")

if __name__ == "__main__":
    main()
