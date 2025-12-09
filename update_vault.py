import json
import subprocess
import sys

# Get identity_id from command line or use default
identity_id = sys.argv[1] if len(sys.argv) > 1 else "testfinal.energy"
amount = int(sys.argv[2]) if len(sys.argv) > 2 else 100000

vault_data = {
    "owner_id": identity_id,
    "assets": [["EnergyToken", amount]],
    "withdraw_locks": {
        "min_age_full_control": 18,
        "unlock_schedule": [[13, 0.1], [15, 0.25], [17, 0.5], [18, 1.0]]
    },
    "controllers": {},
    "pending_rewards": [],
    "daily_redemptions": []
}

vault_json = json.dumps(vault_data)
print(f"Vault JSON: {vault_json}\n")

# Update vault (upsert)
cmd = [
    "docker", "compose", "exec", "-T", "unykorn-postgres",
    "psql", "-U", "unykorn", "-d", "unykorn_indexer",
    "-c", f"""
        INSERT INTO vaults (identity_id, vault_data, updated_at) 
        VALUES ('{identity_id}', '{vault_json}'::jsonb, NOW())
        ON CONFLICT (identity_id) 
        DO UPDATE SET vault_data = '{vault_json}'::jsonb, updated_at = NOW();
    """
]

result = subprocess.run(cmd, capture_output=True, text=True)
print(f"STDOUT: {result.stdout}")
print(f"STDERR: {result.stderr}")
print(f"Return code: {result.returncode}")

if result.returncode == 0:
    print("\n✅ Vault upserted successfully!")
else:
    print("\n❌ Failed to upsert vault")
