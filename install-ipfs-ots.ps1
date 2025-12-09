# ==============================================================================
# IPFS + OPENTIMESTAMPS INSTALLER FOR WINDOWS
# ==============================================================================
# 
# Purpose: Install IPFS and OpenTimestamps CLI tools for IP anchoring
# Author: Unykorn Sovereign Systems
# Date: December 9, 2025
# 
# ==============================================================================

$ErrorActionPreference = "Stop"

function Write-Header { 
    param([string]$Text)
    Write-Host "`n==============================================================================" -ForegroundColor Cyan
    Write-Host " $Text" -ForegroundColor Cyan
    Write-Host "==============================================================================" -ForegroundColor Cyan
}

function Write-Success { 
    param([string]$Text)
    Write-Host "[OK] $Text" -ForegroundColor Green 
}

function Write-Warning { 
    param([string]$Text)
    Write-Host "[WARN] $Text" -ForegroundColor Yellow 
}

function Write-Error { 
    param([string]$Text)
    Write-Host "[ERROR] $Text" -ForegroundColor Red 
}

function Write-Info { 
    param([string]$Text)
    Write-Host "[INFO] $Text" -ForegroundColor Blue 
}

function Write-Step { 
    param([string]$Text)
    Write-Host "`n>> $Text" -ForegroundColor Magenta 
}

Write-Header "IPFS + OPENTIMESTAMPS INSTALLER"

# ==============================================================================
# PHASE 1: INSTALL IPFS
# ==============================================================================

Write-Header "PHASE 1: IPFS INSTALLATION"

$ipfsExists = Get-Command ipfs -ErrorAction SilentlyContinue

if ($ipfsExists) {
    Write-Success "IPFS already installed"
    $version = ipfs --version
    Write-Info "Version: $version"
} else {
    Write-Step "Downloading IPFS Desktop installer..."
    
    $ipfsUrl = "https://github.com/ipfs/ipfs-desktop/releases/download/v0.38.1/IPFS-Desktop-Setup-0.38.1.exe"
    $ipfsInstaller = "$env:TEMP\ipfs-desktop-setup.exe"
    
    try {
        Invoke-WebRequest -Uri $ipfsUrl -OutFile $ipfsInstaller -UseBasicParsing
        Write-Success "Downloaded IPFS Desktop installer"
        
        Write-Step "Installing IPFS Desktop..."
        Write-Warning "This will open an installer window - please follow the prompts"
        Write-Info "After installation, you may need to restart this script"
        
        Start-Process -FilePath $ipfsInstaller -Wait
        
        Write-Success "IPFS Desktop installation completed"
        Write-Warning "You may need to restart PowerShell for PATH changes to take effect"
        Write-Info "After restart, run: ipfs --version"
        
    } catch {
        Write-Error "Failed to download/install IPFS: $_"
        Write-Info "Manual installation: Download from https://github.com/ipfs/ipfs-desktop/releases"
    }
}

Write-Step "Checking IPFS initialization..."

$ipfsPath = "$env:USERPROFILE\.ipfs"
if (Test-Path $ipfsPath) {
    Write-Success "IPFS repository already initialized at $ipfsPath"
} else {
    try {
        Write-Step "Initializing IPFS repository..."
        ipfs init
        Write-Success "IPFS repository initialized"
    } catch {
        Write-Warning "Could not initialize IPFS - may need to restart PowerShell after installation"
    }
}

# ==============================================================================
# PHASE 2: INSTALL PYTHON
# ==============================================================================

Write-Header "PHASE 2: PYTHON CHECK"

$pythonExists = Get-Command python -ErrorAction SilentlyContinue

if ($pythonExists) {
    $pythonVersion = python --version 2>&1
    Write-Success "Python already installed: $pythonVersion"
} else {
    Write-Warning "Python not found - OpenTimestamps requires Python"
    Write-Info "Installing Python via Microsoft Store package..."
    
    try {
        Start-Process "ms-windows-store://pdp/?ProductId=9NRWMJP3717K"
        Write-Info "Python installer opened - please complete installation"
        Write-Warning "After installing Python, restart PowerShell and run this script again"
    } catch {
        Write-Error "Could not open Microsoft Store"
        Write-Info "Manual installation: Download from https://www.python.org/downloads/"
    }
}

# ==============================================================================
# PHASE 3: INSTALL OPENTIMESTAMPS
# ==============================================================================

Write-Header "PHASE 3: OPENTIMESTAMPS INSTALLATION"

if ($pythonExists) {
    Write-Step "Installing OpenTimestamps client via pip..."
    
    try {
        python -m pip install --upgrade pip
        python -m pip install opentimestamps-client
        Write-Success "OpenTimestamps client installed"
        
        $otsVersion = ots --version 2>&1
        Write-Info "OTS Version: $otsVersion"
        
    } catch {
        Write-Warning "Failed to install OpenTimestamps: $_"
        Write-Info "Manual installation: python -m pip install opentimestamps-client"
    }
} else {
    Write-Warning "Skipping OpenTimestamps - Python not available"
    Write-Info "Install Python first, then run: python -m pip install opentimestamps-client"
}

# ==============================================================================
# PHASE 4: VERIFICATION
# ==============================================================================

Write-Header "INSTALLATION VERIFICATION"

$checks = @()

$ipfsCheck = Get-Command ipfs -ErrorAction SilentlyContinue
if ($ipfsCheck) {
    $ipfsVer = ipfs --version 2>&1
    $checks += [PSCustomObject]@{
        Tool = "IPFS"
        Status = "[OK] Installed"
        Version = $ipfsVer
    }
} else {
    $checks += [PSCustomObject]@{
        Tool = "IPFS"
        Status = "[MISSING] Not Found"
        Version = "N/A"
    }
}

$pythonCheck = Get-Command python -ErrorAction SilentlyContinue
if ($pythonCheck) {
    $pyVer = python --version 2>&1
    $checks += [PSCustomObject]@{
        Tool = "Python"
        Status = "[OK] Installed"
        Version = $pyVer
    }
} else {
    $checks += [PSCustomObject]@{
        Tool = "Python"
        Status = "[MISSING] Not Found"
        Version = "N/A"
    }
}

$otsCheck = Get-Command ots -ErrorAction SilentlyContinue
if ($otsCheck) {
    $otsVer = ots --version 2>&1
    $checks += [PSCustomObject]@{
        Tool = "OpenTimestamps"
        Status = "[OK] Installed"
        Version = $otsVer
    }
} else {
    $checks += [PSCustomObject]@{
        Tool = "OpenTimestamps"
        Status = "[MISSING] Not Found"
        Version = "N/A"
    }
}

Write-Host "`n"
$checks | Format-Table -AutoSize

# ==============================================================================
# NEXT STEPS
# ==============================================================================

Write-Header "NEXT STEPS"

Write-Host ""
Write-Info "If installations completed successfully:"
Write-Host ""
Write-Host "1. Start IPFS daemon:" -ForegroundColor Yellow
Write-Host "   ipfs daemon" -ForegroundColor White
Write-Host ""
Write-Host "2. Test IPFS:" -ForegroundColor Yellow
Write-Host "   ipfs add README.md" -ForegroundColor White
Write-Host ""
Write-Host "3. Generate IP certificate:" -ForegroundColor Yellow
Write-Host "   .\generate-ip-certificate.ps1" -ForegroundColor White
Write-Host ""
Write-Host "4. Anchor IP to IPFS/Arweave/Bitcoin:" -ForegroundColor Yellow
Write-Host "   .\anchor-ip-supreme.ps1" -ForegroundColor White
Write-Host ""
Write-Warning "If any tools show MISSING, you may need to:"
Write-Host "  - Restart PowerShell" -ForegroundColor White
Write-Host "  - Complete installation steps" -ForegroundColor White
Write-Host "  - Add tools to PATH manually" -ForegroundColor White
Write-Host ""
Write-Host "==============================================================================" -ForegroundColor Cyan
