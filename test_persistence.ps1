# Vault Persistence Test Script

Write-Host "=== Starting Vault Persistence Test ===" -ForegroundColor Cyan
$baseUrl = "http://localhost:3030"
$testId = "testdb.energy"

# Step 1: Register identity
Write-Host "`n1. Registering identity: $testId" -ForegroundColor Yellow
try {
    $regBody = @{
        identity_id = $testId
        sector = "Energy"
        controller_ids = @()
        age_restricted = $false
    } | ConvertTo-Json -Compress
    
    $regResponse = Invoke-RestMethod -Uri "$baseUrl/identity/register" `
        -Method POST `
        -ContentType "application/json" `
        -Body $regBody `
        -TimeoutSec 10
    
    Write-Host "   ✅ Registration: $($regResponse.result)" -ForegroundColor Green
} catch {
    Write-Host "   ❌ Registration failed: $_" -ForegroundColor Red
    exit 1
}

Start-Sleep -Seconds 2

# Step 2: Mint tokens
Write-Host "`n2. Minting 500,000 EnergyTokens" -ForegroundColor Yellow
try {
    # EnergyEvent requires identity_id, event_type, and meter_reading
    $eventData = @{
        identity_id = $testId
        event_type = "meter_reading"
        meter_reading = @{
            timestamp = (Get-Date).ToUniversalTime().ToString("o")
            kwh_produced = 500
            validation_proof = @{
                proof_type = "IoT_Signature"
                signature = "test_signature_12345"
                validator_id = "test_validator"
                timestamp = (Get-Date).ToUniversalTime().ToString("o")
            }
            reading_hash = "test_hash_abcdef"
        }
        metadata = @{}
    } | ConvertTo-Json -Compress -Depth 10
    
    $mintBody = @{
        identity_id = $testId
        sector = "Energy"
        event_data = $eventData
    } | ConvertTo-Json -Compress
    
    $mintResponse = Invoke-RestMethod -Uri "$baseUrl/submit" `
        -Method POST `
        -ContentType "application/json" `
        -Body $mintBody `
        -TimeoutSec 10
    
    Write-Host "   ✅ Minted: $($mintResponse.tokens_earned) tokens" -ForegroundColor Green
} catch {
    Write-Host "   ❌ Minting failed: $_" -ForegroundColor Red
    exit 1
}

Start-Sleep -Seconds 2

# Step 3: Three conversions
for ($i = 1; $i -le 3; $i++) {
    Write-Host "`n$($i+2). Conversion #$i (100,000 tokens → 10,000 bonds)" -ForegroundColor Yellow
    
    try {
        $convertBody = @{
            from_asset = "EnergyToken"
            amount = 100000
            conversion_rate = 10.0
            bond_sector = "Energy"
        } | ConvertTo-Json -Compress
        
        $convertResponse = Invoke-RestMethod -Uri "$baseUrl/vault/$testId/convert" `
            -Method POST `
            -ContentType "application/json" `
            -Body $convertBody `
            -TimeoutSec 10
        
        if ($convertResponse.success) {
            Write-Host "   ✅ Success: $($convertResponse.bonds_received) bonds received" -ForegroundColor Green
        } else {
            Write-Host "   ❌ Failed: $($convertResponse.message)" -ForegroundColor Red
            if ($i -eq 3) {
                Write-Host "   🚨 THIRD CONVERSION FAILED - PERSISTENCE NOT WORKING!" -ForegroundColor Red
            }
        }
    } catch {
        Write-Host "   ❌ Conversion failed: $_" -ForegroundColor Red
        exit 1
    }
    
    Start-Sleep -Seconds 2
}

# Step 4: Check database
Write-Host "`n5. Checking database for saved vault" -ForegroundColor Yellow
try {
    $dbCheck = docker compose exec -T unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT COUNT(*) FROM vaults;" 2>&1
    Write-Host "   Database query result:" -ForegroundColor Cyan
    Write-Host $dbCheck
} catch {
    Write-Host "   ❌ Database check failed: $_" -ForegroundColor Red
}

Write-Host "`n=== Test Complete ===" -ForegroundColor Cyan
