# 🚀 One-Click Cloudflare Deploy Script
# Run this script to deploy Unykorn Explorer to Cloudflare Pages

Write-Host "`n🦄 UNYKORN L1 - CLOUDFLARE DEPLOYMENT`n" -ForegroundColor Cyan
Write-Host "=" * 60 -ForegroundColor Cyan

# Step 1: Check prerequisites
Write-Host "`n[1/6] Checking prerequisites..." -ForegroundColor Yellow

if (-not (Get-Command wrangler -ErrorAction SilentlyContinue)) {
    Write-Host "❌ Wrangler CLI not found. Installing..." -ForegroundColor Red
    npm install -g wrangler
} else {
    Write-Host "✅ Wrangler CLI found" -ForegroundColor Green
}

# Step 2: Verify we're in the right directory
Write-Host "`n[2/6] Verifying directory..." -ForegroundColor Yellow
if (-not (Test-Path "explorer\package.json")) {
    Write-Host "❌ Error: Not in Unykorn L1 root directory" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Directory verified" -ForegroundColor Green

# Step 3: Build the explorer
Write-Host "`n[3/6] Building production explorer..." -ForegroundColor Yellow
cd explorer
npm run build
if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Build failed" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Build successful" -ForegroundColor Green

# Step 4: Set Cloudflare API token
Write-Host "`n[4/6] Configuring Cloudflare authentication..." -ForegroundColor Yellow
$env:CLOUDFLARE_API_TOKEN = "iwdId_5-vrxzehNQwtw9st4Bp4HKqiT2nrbotR7o"
Write-Host "✅ API token configured" -ForegroundColor Green

# Step 5: Deploy to Cloudflare Pages
Write-Host "`n[5/6] Deploying to Cloudflare Pages..." -ForegroundColor Yellow
Write-Host "    Project: unykorn-l1-explorer" -ForegroundColor Cyan

npx wrangler pages deploy .next --project-name=unykorn-l1-explorer

if ($LASTEXITCODE -ne 0) {
    Write-Host "❌ Deployment failed" -ForegroundColor Red
    exit 1
}

Write-Host "✅ Deployment successful!" -ForegroundColor Green

# Step 6: Display next steps
Write-Host "`n[6/6] Next Steps:" -ForegroundColor Yellow
Write-Host ""
Write-Host "📍 Your explorer is live at:" -ForegroundColor Cyan
Write-Host "   https://unykorn-l1-explorer.pages.dev`n" -ForegroundColor White

Write-Host "🌐 To add a custom domain:" -ForegroundColor Cyan
Write-Host "   Option 1 - Via CLI:" -ForegroundColor Gray
Write-Host "   wrangler pages domain add l1.unykorn.org --project-name=unykorn-l1-explorer`n" -ForegroundColor Gray

Write-Host "   Option 2 - Via Dashboard:" -ForegroundColor Gray
Write-Host "   1. Go to https://dash.cloudflare.com" -ForegroundColor Gray
Write-Host "   2. Pages → unykorn-l1-explorer → Custom Domains" -ForegroundColor Gray
Write-Host "   3. Add: l1.unykorn.org or explorer.unykorn.energy`n" -ForegroundColor Gray

Write-Host "⚙️  To configure environment variables:" -ForegroundColor Cyan
Write-Host "   Pages → unykorn-l1-explorer → Settings → Environment Variables" -ForegroundColor Gray
Write-Host "   Add: NEXT_PUBLIC_NODE_URL, DATABASE_URL`n" -ForegroundColor Gray

Write-Host "🎉 Deployment Complete!`n" -ForegroundColor Magenta
Write-Host "=" * 60 -ForegroundColor Cyan

cd ..
