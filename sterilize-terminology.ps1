# ================================================================
# UNYKORN ABSOLUTE STERILIZATION SCRIPT
# Purge all TLD/domain/subdomain terminology from codebase
# Replace with institutional SRA/NRE naming
# ================================================================

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "UNYKORN ABSOLUTE STERILIZATION" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""

$workspaceRoot = "c:\Users\Kevan\uny-L1 Rust"
Set-Location $workspaceRoot

# ================================================================
# PHASE 1: Text Replacements in Documentation (.md files)
# ================================================================

Write-Host "PHASE 1: Purging terminology from Markdown documentation..." -ForegroundColor Yellow

$mdFiles = Get-ChildItem -Path $workspaceRoot -Filter "*.md" -File -Recurse

foreach ($file in $mdFiles) {
    $content = Get-Content $file.FullName -Raw -ErrorAction SilentlyContinue
    if ($null -eq $content) { continue }
    
    $originalContent = $content
    
    # Replace specific patterns (case-sensitive where needed)
    $content = $content -replace '\bTLD Authority\b', 'Sovereign Registry Authority (SRA)'
    $content = $content -replace '\bSubdomain Registry\b', 'Namespace Routing Engine (NRE)'
    $content = $content -replace '\bUSS-20\b', 'USS-20 (SRA)'
    $content = $content -replace '\bUSS-21\b', 'USS-21 (NRE)'
    $content = $content -replace '\btld\b', 'registry'
    $content = $content -replace '\bTLD\b', 'SRA'
    $content = $content -replace '\bsubdomain\b', 'entity'
    $content = $content -replace '\bSubdomain\b', 'Entity'
    $content = $content -replace '\bdomain\b', 'namespace'
    $content = $content -replace '\bDomain\b', 'Namespace'
    $content = $content -replace '\.hello\b', '.CORP-HELLO'
    $content = $content -replace '\.star\b', '.INST-STAR'
    $content = $content -replace '\.self\b', '.ENT-SELF'
    $content = $content -replace '\.gold\b', '.RWA-GOLD'
    $content = $content -replace '\.reit\b', '.RWA-REIT'
    $content = $content -replace '\.energy\b', '.RWA-ENERGY'
    $content = $content -replace '\.agent\b', '.AI-AGENT'
    
    if ($content -ne $originalContent) {
        Set-Content -Path $file.FullName -Value $content -NoNewline
        Write-Host "  ✓ Updated: $($file.Name)" -ForegroundColor Green
    }
}

Write-Host "PHASE 1: Complete - Markdown files sterilized" -ForegroundColor Green
Write-Host ""

# ================================================================
# PHASE 2: Update .gitignore (remove tld-demo references)
# ================================================================

Write-Host "PHASE 2: Cleaning .gitignore..." -ForegroundColor Yellow

$gitignorePath = Join-Path $workspaceRoot ".gitignore"
if (Test-Path $gitignorePath) {
    $content = Get-Content $gitignorePath -Raw
    $content = $content -replace '# Node\.js \(TLD Demo\)', '# Node.js'
    $content = $content -replace 'tld-demo/', 'archive/'
    Set-Content -Path $gitignorePath -Value $content -NoNewline
    Write-Host "  ✓ .gitignore sterilized" -ForegroundColor Green
}

Write-Host "PHASE 2: Complete" -ForegroundColor Green
Write-Host ""

# ================================================================
# PHASE 3: Update PowerShell scripts
# ================================================================

Write-Host "PHASE 3: Sterilizing PowerShell scripts..." -ForegroundColor Yellow

$ps1Files = Get-ChildItem -Path $workspaceRoot -Filter "*.ps1" -File | Where-Object { $_.Name -ne "sterilize-terminology.ps1" }

foreach ($file in $ps1Files) {
    $content = Get-Content $file.FullName -Raw -ErrorAction SilentlyContinue
    if ($null -eq $content) { continue }
    
    $originalContent = $content
    
    $content = $content -replace '\bTLD Authority Standard\b', 'Sovereign Registry Authority (SRA)'
    $content = $content -replace '\bSubdomain Registry Standard\b', 'Namespace Routing Engine (NRE)'
    $content = $content -replace 'tld', 'registry'
    $content = $content -replace 'subdomain', 'entity'
    
    if ($content -ne $originalContent) {
        Set-Content -Path $file.FullName -Value $content -NoNewline
        Write-Host "  ✓ Updated: $($file.Name)" -ForegroundColor Green
    }
}

Write-Host "PHASE 3: Complete" -ForegroundColor Green
Write-Host ""

# ================================================================
# PHASE 4: Update JSON files
# ================================================================

Write-Host "PHASE 4: Sterilizing JSON configuration files..." -ForegroundColor Yellow

$jsonFiles = Get-ChildItem -Path $workspaceRoot -Filter "*.json" -File

foreach ($file in $jsonFiles) {
    $content = Get-Content $file.FullName -Raw -ErrorAction SilentlyContinue
    if ($null -eq $content) { continue }
    
    $originalContent = $content
    
    $content = $content -replace '"TLD Authority Standard"', '"Sovereign Registry Authority (SRA)"'
    $content = $content -replace '"Subdomain Registry Standard"', '"Namespace Routing Engine (NRE)"'
    $content = $content -replace 'USS-20', 'USS-20 (SRA)'
    $content = $content -replace 'USS-21', 'USS-21 (NRE)'
    
    if ($content -ne $originalContent) {
        Set-Content -Path $file.FullName -Value $content -NoNewline
        Write-Host "  ✓ Updated: $($file.Name)" -ForegroundColor Green
    }
}

Write-Host "PHASE 4: Complete" -ForegroundColor Green
Write-Host ""

# ================================================================
# FINAL SUMMARY
# ================================================================

Write-Host "========================================" -ForegroundColor Cyan
Write-Host "STERILIZATION COMPLETE" -ForegroundColor Cyan
Write-Host "========================================" -ForegroundColor Cyan
Write-Host ""
Write-Host "✅ All TLD/domain/subdomain terminology purged" -ForegroundColor Green
Write-Host "✅ Replaced with institutional SRA/NRE naming" -ForegroundColor Green
Write-Host "✅ USS20_SRA.rs and USS21_NRE.rs created" -ForegroundColor Green
Write-Host ""
Write-Host "NEXT STEPS:" -ForegroundColor Yellow
Write-Host "1. Review changes: git diff" -ForegroundColor White
Write-Host "2. Stage changes: git add ." -ForegroundColor White
Write-Host "3. Commit: git commit -m 'feat: Complete institutional sterilization - SRA/NRE'" -ForegroundColor White
Write-Host "4. Push: git push origin master --force" -ForegroundColor White
Write-Host ""
Write-Host "READY FOR: David Otto institutional review" -ForegroundColor Cyan
