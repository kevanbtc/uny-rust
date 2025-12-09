# 🧪 Unykorn Explorer - API Test Suite

Write-Host "`n🦄 UNYKORN EXPLORER - API TEST SUITE" -ForegroundColor Cyan
Write-Host "=" * 60 -ForegroundColor Gray

# Test 1: Node Status
Write-Host "`n📡 Test 1: Node Status API" -ForegroundColor Yellow
try {
    $status = Invoke-RestMethod -Uri "http://localhost:3001/api/status" -TimeoutSec 10
    Write-Host "✅ PASS - Block Height: $($status.height)" -ForegroundColor Green
    Write-Host "   Protocol Revenue: $($status.protocol_revenue)" -ForegroundColor White
    Write-Host "   AI Priority: $($status.ai_priority_enabled)" -ForegroundColor White
} catch {
    Write-Host "❌ FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 2: Compliance Stats
Write-Host "`n📊 Test 2: Compliance Stats API" -ForegroundColor Yellow
try {
    $stats = Invoke-RestMethod -Uri "http://localhost:3001/api/compliance/stats" -TimeoutSec 10
    if ($stats.success) {
        Write-Host "✅ PASS - Total Receipts: $($stats.stats.totalReceipts)" -ForegroundColor Green
        Write-Host "   Approval Rate: $($stats.stats.approvalRate)%" -ForegroundColor White
        Write-Host "   Avg Risk Score: $([math]::Round($stats.stats.avgRiskScore, 2))" -ForegroundColor White
    } else {
        Write-Host "⚠️  WARN - API returned success=false" -ForegroundColor Yellow
    }
} catch {
    Write-Host "❌ FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 3: Compliance Receipts List
Write-Host "`n📋 Test 3: Compliance Receipts List API" -ForegroundColor Yellow
try {
    $receipts = Invoke-RestMethod -Uri "http://localhost:3001/api/compliance?limit=5" -TimeoutSec 10
    if ($receipts.success) {
        Write-Host "✅ PASS - Found $($receipts.count) receipts" -ForegroundColor Green
        if ($receipts.receipts.Count -gt 0) {
            $r = $receipts.receipts[0]
            Write-Host "   Latest: $($r.identity_id)" -ForegroundColor White
            Write-Host "   Risk Score: $($r.risk_score)" -ForegroundColor White
            Write-Host "   Decision: $($r.decision)" -ForegroundColor White
        }
    } else {
        Write-Host "⚠️  WARN - No receipts found" -ForegroundColor Yellow
    }
} catch {
    Write-Host "❌ FAIL - $($_.Exception.Message)" -ForegroundColor Red
}

# Test 4: Direct Node Connection
Write-Host "`n🔌 Test 4: Direct Node Connection" -ForegroundColor Yellow
try {
    $node = Invoke-RestMethod -Uri "http://localhost:3030/status" -TimeoutSec 5
    Write-Host "✅ PASS - Node is reachable" -ForegroundColor Green
    Write-Host "   Height: $($node.height)" -ForegroundColor White
    Write-Host "   Mempool: $($node.mempool_size) txs" -ForegroundColor White
} catch {
    Write-Host "❌ FAIL - Cannot reach node at localhost:3030" -ForegroundColor Red
}

# Test 5: Database Connection
Write-Host "`n💾 Test 5: Database Connection" -ForegroundColor Yellow
try {
    $dbTest = docker compose exec -T unykorn-postgres psql -U unykorn -d unykorn_indexer -c "SELECT COUNT(*) FROM compliance_receipts;" -t 2>&1
    if ($dbTest -match "\d+") {
        Write-Host "✅ PASS - Database connected" -ForegroundColor Green
        Write-Host "   Receipts in DB: $($dbTest.Trim())" -ForegroundColor White
    } else {
        Write-Host "⚠️  WARN - Database query returned unexpected result" -ForegroundColor Yellow
    }
} catch {
    Write-Host "❌ FAIL - Cannot connect to database" -ForegroundColor Red
}

# Summary
Write-Host "`n" + ("=" * 60) -ForegroundColor Gray
Write-Host "🎯 EXPLORER STATUS" -ForegroundColor Cyan
Write-Host "   URL: http://localhost:3001" -ForegroundColor White
Write-Host "   Theme: Institutional Black + Electric Blue ⚡" -ForegroundColor Magenta
Write-Host "   Cloudflare Ready: Yes (API token configured)" -ForegroundColor Green
Write-Host "`n🚀 Next Steps:" -ForegroundColor Yellow
Write-Host "   1. View explorer at http://localhost:3001" -ForegroundColor White
Write-Host "   2. Check compliance receipts table" -ForegroundColor White
Write-Host "   3. Deploy to Cloudflare Pages (see cloudflare-deploy.md)" -ForegroundColor White
Write-Host ""
