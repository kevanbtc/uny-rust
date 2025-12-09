#!/usr/bin/env pwsh
# Deploy IP Certificate System to Unykorn L1
# Generated: December 9, 2025

param(
    [string]$Network = "mainnet",  # "mainnet" or "testnet"
    [string]$DeployerKey = "",     # Private key for deployment
    [string]$RpcUrl = "http://localhost:8545"
)

Write-Host ""
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host "  UNYKORN IP CERTIFICATE DEPLOYMENT - SOVEREIGN L1" -ForegroundColor Cyan
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host ""

# Configuration
$ContractsDir = "c:\Users\Kevan\uny-L1 Rust\contracts"
$DossierDir = "c:\Users\Kevan\unykorn-ip-dossier"

if ($Network -eq "testnet") {
    $RpcUrl = "http://localhost:8546"
    Write-Host "Network: Unykorn Testnet (Chain ID: 9001)" -ForegroundColor Yellow
} else {
    Write-Host "Network: Unykorn Mainnet (Chain ID: 1337)" -ForegroundColor Green
}

Write-Host "RPC URL: $RpcUrl" -ForegroundColor White
Write-Host ""

# Load manifest data
Write-Host "Loading IP Dossier Data..." -ForegroundColor Yellow
$manifestPath = "$DossierDir\UNYKORN-IP-MANIFEST.json"
if (Test-Path $manifestPath) {
    $manifest = Get-Content $manifestPath | ConvertFrom-Json
    Write-Host "  Manifest Hash: SHA256" -ForegroundColor Green
    Write-Host "  File Count: $($manifest.components.Count)" -ForegroundColor Green
    Write-Host "  Creator: $($manifest.creator)" -ForegroundColor Green
    Write-Host "  Timestamp: $($manifest.timestamp)" -ForegroundColor Green
} else {
    Write-Host "  ERROR: Manifest not found at $manifestPath" -ForegroundColor Red
    exit 1
}
Write-Host ""

# Check if Foundry is installed
Write-Host "Checking Deployment Tools..." -ForegroundColor Yellow
$foundryCheck = Get-Command forge -ErrorAction SilentlyContinue
if ($null -eq $foundryCheck) {
    Write-Host "  Foundry not installed. Install from: https://getfoundry.sh" -ForegroundColor Red
    Write-Host "  Alternative: Use Remix IDE at https://remix.ethereum.org" -ForegroundColor Yellow
    Write-Host ""
}

# Deployment sequence
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host "  DEPLOYMENT SEQUENCE" -ForegroundColor Cyan
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "Step 1: Deploy UnykornIPCertificate" -ForegroundColor Yellow
Write-Host "  Contract: $ContractsDir\src\UnykornIPCertificate.sol" -ForegroundColor White
Write-Host "  Constructor args: [deployer_address]" -ForegroundColor White
Write-Host ""

Write-Host "Step 2: Deploy UnykornIPVaultFactory" -ForegroundColor Yellow
Write-Host "  Contract: $ContractsDir\src\UnykornIPVaultFactory.sol" -ForegroundColor White
Write-Host "  Constructor args: [certificate_contract_address]" -ForegroundColor White
Write-Host ""

Write-Host "Step 3: Mint IP Certificate" -ForegroundColor Yellow
Write-Host "  Function: mintUnykornIPCertificate()" -ForegroundColor White
Write-Host "  Args:" -ForegroundColor White
Write-Host "    - creator: [your_address]" -ForegroundColor Gray
Write-Host "    - manifest_hash: 0x5BE59F4E6ED187C6E9CFA2DB37A71FB867E10B20FC6A3D9FD627ACF88DCD298D" -ForegroundColor Gray
Write-Host "    - file_count: 70" -ForegroundColor Gray
Write-Host "    - ipfs_cid: [to be added after IPFS upload]" -ForegroundColor Gray
Write-Host ""

Write-Host "Step 4: Create IP Vault" -ForegroundColor Yellow
Write-Host "  Function: factory.createVault(token_id)" -ForegroundColor White
Write-Host ""

# Generate Foundry deployment script
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host "  GENERATING DEPLOYMENT SCRIPTS" -ForegroundColor Cyan
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host ""

$deployScript = @"
// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "forge-std/Script.sol";
import "../src/UnykornIPCertificate.sol";
import "../src/UnykornIPVaultFactory.sol";

/**
 * @title DeployIPSystem
 * @notice Deploy complete IP Certificate system to Unykorn L1
 */
contract DeployIPSystem is Script {
    
    function run() external {
        // Get deployer from environment or keystore
        uint256 deployerPrivateKey = vm.envUint("PRIVATE_KEY");
        address deployer = vm.addr(deployerPrivateKey);
        
        console.log("Deploying to Unykorn L1...");
        console.log("Deployer:", deployer);
        
        vm.startBroadcast(deployerPrivateKey);
        
        // 1. Deploy IP Certificate
        console.log("\n1. Deploying UnykornIPCertificate...");
        UnykornIPCertificate certificate = new UnykornIPCertificate(deployer);
        console.log("   Certificate deployed at:", address(certificate));
        
        // 2. Deploy Vault Factory
        console.log("\n2. Deploying UnykornIPVaultFactory...");
        UnykornIPVaultFactory factory = new UnykornIPVaultFactory(address(certificate));
        console.log("   Factory deployed at:", address(factory));
        
        // 3. Mint IP Certificate for Unykorn system
        console.log("\n3. Minting IP Certificate...");
        bytes32 manifestHash = 0x5BE59F4E6ED187C6E9CFA2DB37A71FB867E10B20FC6A3D9FD627ACF88DCD298D;
        uint256 tokenId = certificate.mintUnykornIPCertificate(
            deployer,
            manifestHash,
            70,  // file count from dossier
            ""   // IPFS CID to be added later
        );
        console.log("   Token ID:", tokenId);
        console.log("   Manifest Hash:", vm.toString(manifestHash));
        
        // 4. Create IP Vault
        console.log("\n4. Creating IP Vault...");
        address vault = factory.createVault(tokenId);
        console.log("   Vault created at:", vault);
        
        vm.stopBroadcast();
        
        // Summary
        console.log("\n========================================");
        console.log("DEPLOYMENT COMPLETE");
        console.log("========================================");
        console.log("Certificate Contract:", address(certificate));
        console.log("Factory Contract:", address(factory));
        console.log("IP Certificate Token ID:", tokenId);
        console.log("IP Vault Address:", vault);
        console.log("\nNext Steps:");
        console.log("1. Upload IP dossier to IPFS");
        console.log("2. Update certificate with IPFS CID");
        console.log("3. Register vault in compliance engine");
    }
}
"@

$deployScriptPath = "$ContractsDir\script\DeployIPSystem.s.sol"
New-Item -ItemType Directory -Path "$ContractsDir\script" -Force -ErrorAction SilentlyContinue | Out-Null
$deployScript | Out-File -FilePath $deployScriptPath -Encoding UTF8

Write-Host "Created: $deployScriptPath" -ForegroundColor Green
Write-Host ""

# Generate deployment commands
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host "  DEPLOYMENT COMMANDS" -ForegroundColor Cyan
Write-Host "========================================================================" -ForegroundColor Cyan
Write-Host ""

Write-Host "To deploy using Foundry:" -ForegroundColor Yellow
Write-Host ""
Write-Host "cd `"$ContractsDir`"" -ForegroundColor White
Write-Host "forge script script/DeployIPSystem.s.sol --rpc-url $RpcUrl --broadcast" -ForegroundColor White
Write-Host ""

Write-Host "To deploy using cast (manual):" -ForegroundColor Yellow
Write-Host ""
Write-Host "# 1. Deploy Certificate" -ForegroundColor Gray
Write-Host "forge create src/UnykornIPCertificate.sol:UnykornIPCertificate --rpc-url $RpcUrl --constructor-args [YOUR_ADDRESS]" -ForegroundColor White
Write-Host ""
Write-Host "# 2. Deploy Factory" -ForegroundColor Gray
Write-Host "forge create src/UnykornIPVaultFactory.sol:UnykornIPVaultFactory --rpc-url $RpcUrl --constructor-args [CERTIFICATE_ADDRESS]" -ForegroundColor White
Write-Host ""

# Save deployment info
$deploymentInfo = @{
    network = $Network
    chain_id = if ($Network -eq "testnet") { 9001 } else { 1337 }
    rpc_url = $RpcUrl
    manifest_hash = "0x5BE59F4E6ED187C6E9CFA2DB37A71FB867E10B20FC6A3D9FD627ACF88DCD298D"
    file_count = 70
    creator = "Kevan Burns"
    system = "Unykorn Financial Operating Network"
    deployment_date = (Get-Date -Format "yyyy-MM-dd")
    contracts = @{
        UnykornIPCertificate = "[To be filled after deployment]"
        UnykornIPVaultFactory = "[To be filled after deployment]"
        IPCertificateTokenId = "[To be filled after minting]"
        IPVaultAddress = "[To be filled after creation]"
    }
}

$deploymentInfoPath = "$ContractsDir\deployment-info-$Network.json"
$deploymentInfo | ConvertTo-Json -Depth 10 | Out-File -FilePath $deploymentInfoPath -Encoding UTF8

Write-Host "Deployment info saved: $deploymentInfoPath" -ForegroundColor Green
Write-Host ""

Write-Host "========================================================================" -ForegroundColor Green
Write-Host "  READY TO DEPLOY TO UNYKORN L1" -ForegroundColor Green
Write-Host "========================================================================" -ForegroundColor Green
Write-Host ""
Write-Host "Your IP Certificate system is ready to deploy on YOUR sovereign chain." -ForegroundColor White
Write-Host "No testnets required. No external dependencies. Full sovereignty." -ForegroundColor White
Write-Host ""
