# Native Mode Quick Start (No Docker Required)

This guide helps you run Unykorn L1 directly on Windows without Docker.

## Prerequisites
- ✅ Rust toolchain installed (you already have this)
- ✅ PowerShell

## 1. Build the Node

```powershell
# Full release build (optimized, takes ~3-5 minutes)
cargo build --release --bin node

# Or development build (faster, for testing)
cargo build --bin node
```

## 2. Start the L1 Node

**Option A: Release mode** (production performance):
```powershell
.\target\release\node.exe
```

**Option B: Development mode** (faster builds, debug info):
```powershell
cargo run --bin node
```

The node will start on `http://localhost:3030`

## 3. Verify Node is Running

Open a new PowerShell terminal:

```powershell
# Check status
curl http://localhost:3030/status

# Expected output:
# {"status":"operational","block_height":0,"identities":0,...}
```

## 4. Test Energy Sector

### Register an Energy Producer

```powershell
$body = @{
    identity_id = "solar_farm_test.energy"
    sector = "Energy"
    metadata = @{
        producer_type = "solar"
        capacity_kw = 5000
        location_zone = "TEST-ZONE"
    }
} | ConvertTo-Json

Invoke-WebRequest -Uri "http://localhost:3030/identity/register" `
    -Method POST `
    -ContentType "application/json" `
    -Body $body
```

### Submit Energy Reading

```powershell
# First, let's create a proper meter reading
$meterReading = @{
    timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    kwh_produced = 150
    validation_proof = @{
        proof_type = "Oracle_Attestation"
        signature = "test_oracle_sig_$(Get-Random)"
        validator_id = "test_oracle_1"
        timestamp = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ssZ")
    }
    reading_hash = ""
} | ConvertTo-Json -Compress

# Submit the event
$eventBody = @{
    identity_id = "solar_farm_test.energy"
    event_data = $meterReading
} | ConvertTo-Json

Invoke-WebRequest -Uri "http://localhost:3030/sector/Energy/submit-event" `
    -Method POST `
    -ContentType "application/json" `
    -Body $eventBody
```

Expected response:
```json
{
  "success": true,
  "tokens_minted": 150000,
  "asset_type": "EnergyToken",
  "new_balance": 150000,
  "message": "Event processed successfully"
}
```

## 5. Check Identity State

```powershell
curl http://localhost:3030/identity/solar_farm_test.energy/state
```

You should see:
- EnergyToken balance: 150,000 (150 kWh × 1,000 tokens/kWh)
- Sector: Energy
- Registration timestamp

## 6. Optional: Run AI Fee Optimizer

In a separate terminal:

```powershell
# Build
cargo build --release -p ai-fee-optimizer

# Run
.\target\release\ai-fee-optimizer.exe
```

This provides adaptive fee optimization based on network conditions.

## 7. Optional: Run Tests

```powershell
# Test Energy module
cargo test -p energy

# Test full workspace
cargo test --workspace --lib

# Test with output
cargo test -p energy -- --nocapture
```

## 8. Stop the Node

Press `Ctrl+C` in the terminal where the node is running.

## Development Workflow

### File Watching (Auto-rebuild on Changes)

Install cargo-watch:
```powershell
cargo install cargo-watch
```

Run with auto-reload:
```powershell
cargo watch -x "run --bin node"
```

### Database (Optional)

If you want to add Postgres for indexing:

1. Install Postgres for Windows: https://www.postgresql.org/download/windows/
2. Create database:
```sql
CREATE DATABASE unykorn;
CREATE USER unykorn WITH PASSWORD 'dev_password';
GRANT ALL PRIVILEGES ON DATABASE unykorn TO unykorn;
```
3. Run init script: `psql -U unykorn -d unykorn -f init/init-db.sql`

### Prometheus + Grafana (Optional)

Download Windows binaries:
- Prometheus: https://prometheus.io/download/
- Grafana: https://grafana.com/grafana/download?platform=windows

Or use Docker just for monitoring (no full stack needed).

## Comparing Docker vs Native

| Feature | Docker Stack | Native Mode |
|---------|-------------|-------------|
| **Setup Time** | 15+ min | 5 min |
| **Virtualization** | Required | Not needed |
| **Performance** | Good | Excellent |
| **Memory Usage** | ~8GB | ~2GB |
| **Services** | 12 automated | Manual |
| **Monitoring** | Full Grafana | Manual/basic |
| **Production Ready** | Yes | Yes (single node) |
| **Development Speed** | Slower builds | Faster iteration |

## Next Steps

### Add Carbon Sector
```powershell
# Carbon module will be implemented in Phase 2C
# For now, you have Energy working!
```

### Scale to Production
When you're ready for the full stack:
1. Enable virtualization in BIOS
2. Install Docker Desktop
3. Run `.\quick-start.ps1 -Build`
4. All 12 services orchestrated automatically

### Deploy to Cloud
- AWS EC2 (Ubuntu 22.04)
- Azure VM (Ubuntu 22.04)
- DigitalOcean Droplet
- Any VPS with Docker support

Follow `UBUNTU-SETUP-GUIDE.md` for Linux deployment.

## Troubleshooting

**"Port 3030 already in use"**
```powershell
# Find and kill process using port 3030
Get-Process -Id (Get-NetTCPConnection -LocalPort 3030).OwningProcess | Stop-Process -Force
```

**"Cannot find cargo"**
```powershell
# Ensure Rust is in PATH
$env:Path += ";$env:USERPROFILE\.cargo\bin"
rustc --version
```

**"Build failed"**
```powershell
# Clean and rebuild
cargo clean
cargo build --release --bin node
```

---

**You now have a fully functional sovereign L1 running natively on Windows!** 🚀

The Energy sector is operational and minting tokens. Docker is optional - you can develop and test everything in native mode.
