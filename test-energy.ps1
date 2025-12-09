Write-Host "`n=== ENERGY SECTOR TEST ===" -ForegroundColor Cyan

$baseUrl = "http://localhost:3030"

# 1. Check node
Write-Host "`n[1] Node status..." -ForegroundColor Yellow
$status = Invoke-RestMethod -Uri "$baseUrl/status"
Write-Host "[OK] Block $($status.height), Revenue: $($status.protocol_revenue)" -ForegroundColor Green

# 2. Register identity
Write-Host "`n[2] Registering wind_farm_test.energy..." -ForegroundColor Yellow
$regBody = @{
    identity_id = "wind_farm_test.energy"
    sector = "Energy"
    controller_ids = @("wind_farm_test.energy")
    age_restricted = $false
} | ConvertTo-Json

try {
    $reg = Invoke-RestMethod -Uri "$baseUrl/identity/register" -Method POST -ContentType "application/json" -Body $regBody
    Write-Host "[OK] $($reg.message)" -ForegroundColor Green
} catch {
    Write-Host "[SKIP] Already registered or error" -ForegroundColor Yellow
}

# 3. Submit meter reading
Write-Host "`n[3] Submitting 150 kWh reading..." -ForegroundColor Yellow
$ts = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ss.fffZ")

$eventData = @{
    identity_id = "wind_farm_test.energy"
    event_type = "meter_reading"
    meter_reading = @{
        timestamp = $ts
        kwh_produced = 150
        validation_proof = @{
            proof_type = "Oracle_Attestation"
            signature = "test_sig_$(Get-Random)"
            validator_id = "oracle_1"
            timestamp = $ts
        }
        reading_hash = ""
    }
    metadata = @{}
} | ConvertTo-Json -Depth 5 -Compress

$body = @{
    identity_id = "wind_farm_test.energy"
    event_data = $eventData
} | ConvertTo-Json -Depth 5

try {
    $result = Invoke-RestMethod -Uri "$baseUrl/sector/Energy/submit-event" -Method POST -ContentType "application/json" -Body $body
    Write-Host "[OK] $($result.message)" -ForegroundColor Green
    if ($result.tokens_minted) {
        Write-Host "     Tokens: $($result.tokens_minted)" -ForegroundColor Cyan
        Write-Host "     Asset: $($result.asset_type)" -ForegroundColor Cyan
        Write-Host "     Balance: $($result.new_balance)" -ForegroundColor Cyan
        if ($result.tokens_minted -eq 150000) {
            Write-Host "     [VERIFIED] 150 kWh * 1000 = 150,000 tokens" -ForegroundColor Green
        }
    }
} catch {
    Write-Host "[ERROR] $($_.Exception.Message)" -ForegroundColor Red
}

# 4. Test rate limiting
Write-Host "`n[4] Testing rate limit (immediate second reading)..." -ForegroundColor Yellow
Start-Sleep -Seconds 2

$ts2 = (Get-Date).ToUniversalTime().ToString("yyyy-MM-ddTHH:mm:ss.fffZ")
$eventData2 = @{
    identity_id = "wind_farm_test.energy"
    event_type = "meter_reading"
    meter_reading = @{
        timestamp = $ts2
        kwh_produced = 200
        validation_proof = @{
            proof_type = "Oracle_Attestation"
            signature = "test_sig_$(Get-Random)"
            validator_id = "oracle_1"
            timestamp = $ts2
        }
        reading_hash = ""
    }
    metadata = @{}
} | ConvertTo-Json -Depth 5 -Compress

$body2 = @{
    identity_id = "wind_farm_test.energy"
    event_data = $eventData2
} | ConvertTo-Json -Depth 5

try {
    $result2 = Invoke-RestMethod -Uri "$baseUrl/sector/Energy/submit-event" -Method POST -ContentType "application/json" -Body $body2
    Write-Host "[WARN] Rate limiting not working - accepted second reading" -ForegroundColor Yellow
} catch {
    if ($_.Exception.Message -like "*too frequent*") {
        Write-Host "[OK] Rate limiting working (15-min window)" -ForegroundColor Green
    } else {
        Write-Host "[INFO] Rejected: $($_.Exception.Message)" -ForegroundColor Gray
    }
}

# 5. Summary
Write-Host "`n=== SUMMARY ===" -ForegroundColor Cyan
$finalStatus = Invoke-RestMethod -Uri "$baseUrl/status"
Write-Host "Block: $($finalStatus.height)" -ForegroundColor Gray
Write-Host "Revenue: $($finalStatus.protocol_revenue)" -ForegroundColor Gray
Write-Host ""
