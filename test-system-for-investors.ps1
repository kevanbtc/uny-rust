# UNYKORN L1 - INVESTOR VERIFICATION TEST SUITE
# Purpose: Automated proof of system capabilities
# Run this script to verify all claims in legal package

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "  UNYKORN L1 - INVESTOR TEST SUITE     " -ForegroundColor Cyan
Write-Host "  Honest, Automated, Verifiable        " -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$testResults = @()
$passCount = 0
$failCount = 0

function Test-Component {
    param(
        [string]$TestName,
        [scriptblock]$TestScript,
        [string]$SuccessCriteria
    )
    
    Write-Host "Testing: $TestName..." -ForegroundColor Yellow
    
    try {
        $result = & $TestScript
        
        if ($result) {
            Write-Host "  ✅ PASS - $SuccessCriteria" -ForegroundColor Green
            $script:passCount++
            $script:testResults += [PSCustomObject]@{
                Test = $TestName
                Status = "PASS"
                Details = $SuccessCriteria
            }
        } else {
            Write-Host "  ❌ FAIL - Did not meet criteria" -ForegroundColor Red
            $script:failCount++
            $script:testResults += [PSCustomObject]@{
                Test = $TestName
                Status = "FAIL"
                Details = "Criteria not met"
            }
        }
    } catch {
        Write-Host "  ❌ ERROR - $($_.Exception.Message)" -ForegroundColor Red
        $script:failCount++
        $script:testResults += [PSCustomObject]@{
            Test = $TestName
            Status = "ERROR"
            Details = $_.Exception.Message
        }
    }
    
    Write-Host ""
}

# ===== CATEGORY A: INFRASTRUCTURE TESTS =====

Write-Host "CATEGORY A: INFRASTRUCTURE TESTS" -ForegroundColor Magenta
Write-Host "-----------------------------------" -ForegroundColor Magenta
Write-Host ""

Test-Component -TestName "Docker Desktop Running" -TestScript {
    $dockerInfo = docker info 2>&1
    return $dockerInfo -notmatch "error"
} -SuccessCriteria "Docker daemon is operational"

Test-Component -TestName "Unykorn Node Container Running" -TestScript {
    $container = docker ps --filter "name=unykorn-node" --format "{{.Names}}"
    return $container -eq "unykorn-node"
} -SuccessCriteria "unykorn-node container is running"

Test-Component -TestName "PostgreSQL Container Healthy" -TestScript {
    $status = docker ps --filter "name=unykorn-postgres" --format "{{.Status}}"
    return $status -match "healthy"
} -SuccessCriteria "unykorn-postgres is healthy"

Test-Component -TestName "AI Policy Container Running" -TestScript {
    $container = docker ps --filter "name=unykorn-ai-policy" --format "{{.Names}}"
    return $container -eq "unykorn-ai-policy"
} -SuccessCriteria "unykorn-ai-policy container is running"

Test-Component -TestName "Blockchain Producing Blocks" -TestScript {
    $logs = docker logs unykorn-node --tail 50 2>&1 | Select-String "block produced"
    return $logs.Count -gt 0
} -SuccessCriteria "Found block production evidence in logs"

# ===== CATEGORY B: DATA INTEGRITY TESTS =====

Write-Host "CATEGORY B: DATA INTEGRITY TESTS" -ForegroundColor Magenta
Write-Host "-----------------------------------" -ForegroundColor Magenta
Write-Host ""

Test-Component -TestName "Database Connection" -TestScript {
    $result = docker exec unykorn-postgres psql -U unykorn -d unykorn -c "\l" 2>&1
    return $result -match "unykorn"
} -SuccessCriteria "Database 'unykorn' exists and is accessible"

Test-Component -TestName "TLD Registry Has 28 Entries" -TestScript {
    $count = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "SELECT COUNT(*) FROM tlds;" 2>&1
    $count = $count.Trim()
    Write-Host "    Found $count TLDs" -ForegroundColor Gray
    return [int]$count -eq 28
} -SuccessCriteria "Exactly 28 TLDs registered"

Test-Component -TestName "Citizen Tables Exist" -TestScript {
    $tables = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "\dt" 2>&1 | Select-String "citizen_"
    return $tables.Count -ge 10
} -SuccessCriteria "Citizen onboarding tables present (10+)"

Test-Component -TestName "TLD Asset Tables Exist" -TestScript {
    $tables = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "\dt" 2>&1 | Select-String "tld_"
    return $tables.Count -ge 5
} -SuccessCriteria "TLD engine tables present (5+)"

Test-Component -TestName "Stablecoin Infrastructure Exists" -TestScript {
    $count = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "SELECT COUNT(*) FROM stablecoins;" 2>&1
    $count = $count.Trim()
    Write-Host "    Found $count stablecoins" -ForegroundColor Gray
    return [int]$count -ge 3
} -SuccessCriteria "Stablecoin table has entries (3+)"

Test-Component -TestName "Database Schema Version" -TestScript {
    $tables = docker exec unykorn-postgres psql -U unykorn -d unykorn -t -c "\dt" 2>&1
    $tableCount = ($tables | Measure-Object).Count
    Write-Host "    Found $tableCount total tables" -ForegroundColor Gray
    return $tableCount -ge 35
} -SuccessCriteria "Complete schema deployed (35+ tables)"

# ===== CATEGORY C: CODE VERIFICATION TESTS =====

Write-Host "CATEGORY C: CODE VERIFICATION TESTS" -ForegroundColor Magenta
Write-Host "-----------------------------------" -ForegroundColor Magenta
Write-Host ""

Test-Component -TestName "TLD Engine Binary Compiled" -TestScript {
    $path = "c:\Users\Kevan\uny-L1 Rust\target\release\tld-engine.exe"
    $exists = Test-Path $path
    if ($exists) {
        $size = (Get-Item $path).Length / 1MB
        Write-Host "    Binary size: $([math]::Round($size, 2)) MB" -ForegroundColor Gray
    }
    return $exists
} -SuccessCriteria "tld-engine.exe exists in release/"

Test-Component -TestName "Citizen Onboarding Binary Compiled" -TestScript {
    $path = "c:\Users\Kevan\uny-L1 Rust\target\release\citizen-onboarding.exe"
    $exists = Test-Path $path
    if ($exists) {
        $size = (Get-Item $path).Length / 1MB
        Write-Host "    Binary size: $([math]::Round($size, 2)) MB" -ForegroundColor Gray
    }
    return $exists
} -SuccessCriteria "citizen-onboarding.exe exists in release/"

Test-Component -TestName "Frontend SDK Source Code" -TestScript {
    $path = "c:\Users\Kevan\uny-L1 Rust\frontend-sdk\src\index.ts"
    $exists = Test-Path $path
    if ($exists) {
        $lines = (Get-Content $path | Measure-Object -Line).Lines
        Write-Host "    TypeScript lines: $lines" -ForegroundColor Gray
    }
    return $exists
} -SuccessCriteria "Frontend SDK TypeScript source exists"

Test-Component -TestName "Workspace Cargo Configuration" -TestScript {
    $path = "c:\Users\Kevan\uny-L1 Rust\Cargo.toml"
    $exists = Test-Path $path
    if ($exists) {
        $content = Get-Content $path -Raw
        $memberCount = ([regex]::Matches($content, '\"[\w-]+\"')).Count
        Write-Host "    Workspace members: $memberCount" -ForegroundColor Gray
    }
    return $exists
} -SuccessCriteria "Workspace Cargo.toml configured"

# ===== CATEGORY D: INTEGRATION TESTS (MANUAL VERIFICATION) =====

Write-Host "CATEGORY D: INTEGRATION TESTS (MANUAL)" -ForegroundColor Magenta
Write-Host "-----------------------------------" -ForegroundColor Magenta
Write-Host ""

Write-Host "⚠️  Manual Verification Required:" -ForegroundColor Yellow
Write-Host "    These tests require manual execution during live demo" -ForegroundColor Gray
Write-Host ""

Write-Host "  [ ] Test D1: Start TLD Engine manually" -ForegroundColor Cyan
Write-Host "      Command: .\target\release\tld-engine.exe" -ForegroundColor Gray
Write-Host "      Expected: Binds to port 3000, logs 'TLD Engine starting'" -ForegroundColor Gray
Write-Host ""

Write-Host "  [ ] Test D2: Query TLD Engine API" -ForegroundColor Cyan
Write-Host "      Command: curl http://localhost:3000/api/tlds" -ForegroundColor Gray
Write-Host "      Expected: JSON array with 28 TLDs" -ForegroundColor Gray
Write-Host ""

Write-Host "  [ ] Test D3: Start Citizen Onboarding manually" -ForegroundColor Cyan
Write-Host "      Command: .\target\release\citizen-onboarding.exe" -ForegroundColor Gray
Write-Host "      Expected: Binds to port 8889, logs 'Citizen service starting'" -ForegroundColor Gray
Write-Host ""

Write-Host "  [ ] Test D4: Test AI Policy Recommendation" -ForegroundColor Cyan
Write-Host "      Command: See INVESTOR-TEST-SUITE.md for full JSON payload" -ForegroundColor Gray
Write-Host "      Expected: JSON with recommended_fee_multiplier, confidence" -ForegroundColor Gray
Write-Host ""

# ===== TEST SUMMARY =====

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "           TEST SUMMARY                 " -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Total Tests Run: $($passCount + $failCount)" -ForegroundColor White
Write-Host "Passed: $passCount" -ForegroundColor Green
Write-Host "Failed: $failCount" -ForegroundColor Red
Write-Host ""

$passRate = if (($passCount + $failCount) -gt 0) { 
    [math]::Round(($passCount / ($passCount + $failCount)) * 100, 1) 
} else { 
    0 
}

Write-Host "Pass Rate: $passRate%" -ForegroundColor $(if ($passRate -ge 80) { "Green" } elseif ($passRate -ge 60) { "Yellow" } else { "Red" })
Write-Host ""

# Display detailed results
Write-Host "Detailed Results:" -ForegroundColor Cyan
$testResults | Format-Table -AutoSize

# Save results to file
$timestamp = Get-Date -Format "yyyy-MM-dd_HH-mm-ss"
$reportPath = "test-results-$timestamp.json"
$testResults | ConvertTo-Json | Out-File $reportPath
Write-Host "Results saved to: $reportPath" -ForegroundColor Gray
Write-Host ""

# Final assessment
if ($failCount -eq 0) {
    Write-Host "🎉 ALL TESTS PASSED - System ready for investor demo" -ForegroundColor Green
} elseif ($passRate -ge 80) {
    Write-Host "⚠️  MOSTLY PASSING - Review failures before demo" -ForegroundColor Yellow
} else {
    Write-Host "❌ SIGNIFICANT FAILURES - System not demo-ready" -ForegroundColor Red
}

Write-Host ""
Write-Host "Next Steps:" -ForegroundColor Cyan
Write-Host "  1. Review any failures above" -ForegroundColor White
Write-Host "  2. Run manual integration tests (Category D)" -ForegroundColor White
Write-Host "  3. Record video demonstration" -ForegroundColor White
Write-Host "  4. Prepare for investor Q&A" -ForegroundColor White
Write-Host ""
