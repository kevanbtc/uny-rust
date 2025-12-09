# ==============================================================================
# IPFS KUBO INSTALLATION (Standalone CLI)
# ==============================================================================
# 
# This installs IPFS Kubo (go-ipfs) - the standalone CLI version
# Simpler and more reliable than IPFS Desktop for server/automation use
# 
# ==============================================================================

$ErrorActionPreference = "Stop"

Write-Host "Installing IPFS Kubo CLI..." -ForegroundColor Cyan

# Download Kubo
$kuboVersion = "v0.32.1"
$kuboUrl = "https://github.com/ipfs/kubo/releases/download/$kuboVersion/kubo_${kuboVersion}_windows-amd64.zip"
$kuboZip = "$env:TEMP\kubo.zip"
$kuboExtract = "$env:TEMP\kubo"
$installPath = "$env:USERPROFILE\ipfs-kubo"

Write-Host "Downloading Kubo $kuboVersion..." -ForegroundColor Yellow
Invoke-WebRequest -Uri $kuboUrl -OutFile $kuboZip -UseBasicParsing

Write-Host "Extracting..." -ForegroundColor Yellow
Expand-Archive -Path $kuboZip -DestinationPath $kuboExtract -Force

Write-Host "Installing to $installPath..." -ForegroundColor Yellow
if (-not (Test-Path $installPath)) {
    New-Item -ItemType Directory -Path $installPath -Force | Out-Null
}

Copy-Item "$kuboExtract\kubo\ipfs.exe" "$installPath\ipfs.exe" -Force

# Add to PATH (current session)
$env:PATH += ";$installPath"

# Add to PATH (persistent - user level)
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*$installPath*") {
    [Environment]::SetEnvironmentVariable("PATH", "$userPath;$installPath", "User")
    Write-Host "[OK] Added IPFS to user PATH" -ForegroundColor Green
}

# Initialize IPFS
Write-Host "Initializing IPFS repository..." -ForegroundColor Yellow
$ipfsPath = "$env:USERPROFILE\.ipfs"

if (-not (Test-Path $ipfsPath)) {
    & "$installPath\ipfs.exe" init
    Write-Host "[OK] IPFS initialized" -ForegroundColor Green
} else {
    Write-Host "[OK] IPFS already initialized" -ForegroundColor Green
}

# Test
Write-Host "`nTesting IPFS..." -ForegroundColor Cyan
& "$installPath\ipfs.exe" version

Write-Host "`n[OK] IPFS Kubo installation complete!" -ForegroundColor Green
Write-Host "`nTo start IPFS daemon:" -ForegroundColor Yellow
Write-Host "  ipfs daemon" -ForegroundColor White
Write-Host "`nTo add a file:" -ForegroundColor Yellow
Write-Host "  ipfs add myfile.txt" -ForegroundColor White

Write-Host "`nNOTE: You may need to restart PowerShell for PATH changes to take full effect." -ForegroundColor Cyan
