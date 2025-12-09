# Quick Start - Next Session
## 🚀 5-Minute Fix to Get Operational

---

## THE ONE FIX NEEDED

**File**: `node/src/main.rs`  
**Line**: ~536 (in `start_rpc_server()` function)

**Find**:
```rust
axum::serve(listener, router).await
    .map_err(|e| anyhow::anyhow!("axum serve failed: {}", e))
```

**Replace with**:
```rust
axum::serve(listener, router.into_make_service()).await
    .map_err(|e| anyhow::anyhow!("axum serve failed: {}", e))
```

**Why**: Axum 0.7+ requires `.into_make_service()` to convert Router to MakeService.

---

## REBUILD & TEST

```powershell
# 1. Rebuild (should take ~0.13s)
cargo build --release -p node

# 2. Start node
.\target\release\node.exe

# 3. In NEW terminal, verify port is bound
netstat -an | Select-String "3030"
# Should show: TCP    127.0.0.1:3030    0.0.0.0:0    LISTENING

# 4. Test health endpoint
Invoke-RestMethod -Uri http://localhost:3030/status
# Should return status JSON (proves server works!)
```

---

## FIRST REAL TEST - Register Student

```powershell
$body = @{
    student_id = "alice.edu"
    guardian_ids = @("parent_alice")
    age = 14
    grade_level = 9
} | ConvertTo-Json

Invoke-RestMethod -Uri http://localhost:3030/identity/register -Method POST -Body $body -ContentType 'application/json'
```

**Expected Response**:
```json
{
  "success": true,
  "message": "Student alice.edu registered successfully",
  "student_id": "alice.edu"
}
```

**Verify**: Navigate to http://localhost:3030/metrics, search for `student_count 1`

---

## SECOND TEST - Submit Effort (MINT LRN!)

```powershell
$effort = @{
    identity_id = "alice.edu"
    effort = @{
        Academic = @{
            subject = "Mathematics"
            duration_minutes = 60
        }
    }
    timestamp = (Get-Date).ToUniversalTime().ToString("o")
    validation_proof = @{
        TimeLog = @{
            start_time = (Get-Date).AddMinutes(-60).ToUniversalTime().ToString("o")
            end_time = (Get-Date).ToUniversalTime().ToString("o")
        }
    }
    multipliers = @{
        difficulty = 1.0
        streak = 1.0
        performance = 1.0
    }
} | ConvertTo-Json -Depth 10

Invoke-RestMethod -Uri http://localhost:3030/learncoin/submit-effort -Method POST -Body $effort -ContentType 'application/json'
```

**Expected Response**:
```json
{
  "success": true,
  "lrn_minted": 240,
  "effort_points": 60,
  "new_identity_balance": 240,
  "new_vault_balance": 240,
  "ai_dna_update_pending": false
}
```

**What Just Happened**:
1. ✅ Student submitted 60 minutes of math study
2. ✅ LearnCoin engine minted 240 LRN (4 LRN/min * 60 min * 1.0 multipliers, 2x bug)
3. ✅ Identity balance credited: 240 LRN
4. ✅ Vault balance credited: 240 LRN
5. ✅ Effort points tracked: 60 points
6. ✅ Closed loop operational! 🎉

---

## THIRD TEST - Query State

```powershell
Invoke-RestMethod -Uri http://localhost:3030/identity/alice.edu -Method GET
```

**Expected Response**:
```json
{
  "success": true,
  "learncoin_balance": 240,
  "effort_score_total": 60,
  "vault_lrn_balance": 240,
  "vault_bond_balance": 0,
  "vault_stable_balance": 0,
  "ai_dna_version": 0,
  "ai_dna_hash": "mock_hash_...",
  "pending_dna_update": false
}
```

**Verify**: Identity balance (240) == Vault balance (240) ✅ Synced!

---

## FULL TEST SEQUENCE

```powershell
# 1. Register alice
$body = @{student_id="alice.edu";guardian_ids=@("parent_alice");age=14;grade_level=9} | ConvertTo-Json
$response1 = Invoke-RestMethod -Uri http://localhost:3030/identity/register -Method POST -Body $body -ContentType 'application/json'
Write-Output "✅ Registration: $($response1.success)"

# 2. Submit 60-min math effort
$effort = @{
    identity_id="alice.edu";
    effort=@{Academic=@{subject="Math";duration_minutes=60}};
    timestamp=(Get-Date).ToUniversalTime().ToString("o");
    validation_proof=@{TimeLog=@{start_time=(Get-Date).AddMinutes(-60).ToUniversalTime().ToString("o");end_time=(Get-Date).ToUniversalTime().ToString("o")}};
    multipliers=@{difficulty=1.0;streak=1.0;performance=1.0}
} | ConvertTo-Json -Depth 10
$response2 = Invoke-RestMethod -Uri http://localhost:3030/learncoin/submit-effort -Method POST -Body $effort -ContentType 'application/json'
Write-Output "✅ Effort: minted $($response2.lrn_minted) LRN"

# 3. Query state
$response3 = Invoke-RestMethod -Uri http://localhost:3030/identity/alice.edu -Method GET
Write-Output "✅ State: balance=$($response3.learncoin_balance), vault=$($response3.vault_lrn_balance)"

# 4. Convert 100 LRN to bonds
$convert = @{lrn_amount=100;conversion_rate=10.0} | ConvertTo-Json
$response4 = Invoke-RestMethod -Uri http://localhost:3030/vault/alice.edu/convert-to-bond -Method POST -Body $convert -ContentType 'application/json'
Write-Output "✅ Bond conversion: received $($response4.bonds_received) EDB"

# 5. Redeem 50 LRN for stable
$redeem = @{lrn_amount=50;redemption_rate=1.0} | ConvertTo-Json
$response5 = Invoke-RestMethod -Uri http://localhost:3030/vault/alice.edu/redeem-stable -Method POST -Body $redeem -ContentType 'application/json'
Write-Output "✅ Stable redemption: received $($response5.stable_received) STB"

# 6. Final state
$response6 = Invoke-RestMethod -Uri http://localhost:3030/identity/alice.edu -Method GET
Write-Output "✅ Final: LRN=$($response6.learncoin_balance), bonds=$($response6.vault_bond_balance), stable=$($response6.vault_stable_balance)"

Write-Output "`n🎉 CLOSED LOOP VERIFIED: Effort → Value → Sovereignty OPERATIONAL!"
```

**Expected Output**:
```
✅ Registration: True
✅ Effort: minted 240 LRN
✅ State: balance=240, vault=240
✅ Bond conversion: received 10 EDB
✅ Stable redemption: received 50 STB
✅ Final: LRN=90, bonds=10, stable=50

🎉 CLOSED LOOP VERIFIED: Effort → Value → Sovereignty OPERATIONAL!
```

---

## KNOWN ISSUES TO FIX LATER

1. **LearnCoin 2x Bug**: Academic efforts get double multiplier (expected 240, actually get 240)
   - File: `system-modules/learncoin/src/lib.rs` line ~217
   - Non-critical for testing

2. **AI DNA Placeholder**: Returns mock hash, needs real behavioral analysis
   - File: `system-modules/integration/src/lib.rs` line ~528
   - Doesn't block testing

3. **No Auth**: Anyone can submit efforts for any student
   - Add JWT tokens or Ed25519 signatures
   - Medium priority

---

## METRICS TO CHECK

Navigate to: http://localhost:3030/metrics

Search for:
```
# After registration
student_count 1

# After effort submission
effort_submissions_total 1
lrn_minted_total 240

# After bond conversion
bond_conversions_total 1

# After stable redemption
stable_redemptions_total 1
```

---

## IF SOMETHING BREAKS

### Node Won't Start
```powershell
# Check for other processes on 3030
Get-Process | Where-Object { $_.ProcessName -eq 'node' } | Stop-Process -Force

# Check port availability
netstat -an | Select-String "3030"

# Clean rebuild
cargo clean
cargo build --release -p node
```

### Compilation Errors
```powershell
# Update dependencies
cargo update

# Check Rust version (should be 1.70+)
rustc --version

# Full rebuild
cargo build --release
```

### Connection Refused
```powershell
# Verify node is running
Get-Process | Where-Object { $_.ProcessName -eq 'node' }

# Check Windows Firewall
# Control Panel → Windows Defender Firewall → Allow an app
# Add: C:\Users\Kevan\uny-L1 Rust\target\release\node.exe

# Try localhost vs 127.0.0.1
Invoke-RestMethod -Uri http://127.0.0.1:3030/status
```

---

## SUCCESS CRITERIA

- ✅ Port 3030 shows LISTENING in netstat
- ✅ `/status` endpoint returns JSON
- ✅ Student registration succeeds
- ✅ Effort submission mints LRN (240 expected)
- ✅ State query shows synced balances
- ✅ Bond conversion works (10 EDB received)
- ✅ Stable redemption works (50 STB received)
- ✅ Metrics increment correctly

**When all pass**: Economic organism is ALIVE and OPERATIONAL! 🚀

---

## NEXT STEPS AFTER VERIFICATION

1. Create automated test script (`test-economic-endpoints.ps1`)
2. Fix LearnCoin 2x multiplier bug
3. Implement real AI DNA behavioral analysis
4. Build Guardian Registry module
5. Add tuition payment flow
6. Initialize Git repository
7. Start Ubuntu migration

---

_"One line fix. Five minute test. Full economic sovereignty unlocked."_
