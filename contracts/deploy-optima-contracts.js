const { ethers } = require("hardhat");

/**
 * Deploy Optima Global smart contracts to Unykorn L1
 * 
 * Prerequisites:
 * 1. Unykorn L1 node running (Chain ID 1337)
 * 2. Hardhat configured with Unykorn L1 network
 * 3. Deployer account has sufficient gas
 */

async function main() {
    console.log("🚀 Deploying Optima Global Smart Contracts");
    console.log("============================================\n");
    
    const [deployer] = await ethers.getSigners();
    console.log("Deployer address:", deployer.address);
    console.log("Deployer balance:", ethers.utils.formatEther(await deployer.getBalance()), "ETH\n");
    
    // ======================================
    // 1. Deploy OPTIMA ERC-20 Token
    // ======================================
    console.log("📄 Deploying OPTIMA Token...");
    const OptimaToken = await ethers.getContractFactory("OptimaToken");
    const optimaToken = await OptimaToken.deploy();
    await optimaToken.deployed();
    
    console.log("✅ OPTIMA Token deployed to:", optimaToken.address);
    console.log("   - Symbol: OPTIMA");
    console.log("   - Decimals: 6");
    console.log("   - Max Supply: 88,000,000 OPTIMA");
    console.log("   - Reserve Ratio: 150%\n");
    
    // Set initial reserve value ($91,698,750 in cents)
    console.log("💰 Setting initial reserve value...");
    const initialReserveUSD = 9169875000; // $91.7M in cents
    await optimaToken.updateReserveValue(initialReserveUSD);
    console.log("✅ Reserve value set to $91,698,750.00");
    
    const mintCapacity = await optimaToken.calculateMintCapacity();
    console.log("   - Current mint capacity:", ethers.utils.formatUnits(mintCapacity, 6), "OPTIMA\n");
    
    // ======================================
    // 2. Deploy Vault NFT Collection
    // ======================================
    console.log("🏦 Deploying Optima Global Vaults NFT...");
    const OptimaVaults = await ethers.getContractFactory("OptimaGlobalVaults");
    const optimaVaults = await OptimaVaults.deploy();
    await optimaVaults.deployed();
    
    console.log("✅ Vault NFT Collection deployed to:", optimaVaults.address);
    console.log("   - Name: Optima Global Santander Vault Series 2026");
    console.log("   - Symbol: OPT-VAULT");
    console.log("   - Total Vaults to Mint: 10\n");
    
    // ======================================
    // 3. Mint 10 Vault NFTs
    // ======================================
    console.log("🎨 Minting 10 Santander Vault NFTs...");
    
    const vaultData = [
        { id: "VAULT-SAN-001", faceValue: "20000000000", serial: "ES2026-SAN-0001", ipfs: "ipfs://QmVAULT001" },
        { id: "VAULT-SAN-002", faceValue: "20000000000", serial: "ES2026-SAN-0002", ipfs: "ipfs://QmVAULT002" },
        { id: "VAULT-SAN-003", faceValue: "20000000000", serial: "ES2026-SAN-0003", ipfs: "ipfs://QmVAULT003" },
        { id: "VAULT-SAN-004", faceValue: "20000000000", serial: "ES2026-SAN-0004", ipfs: "ipfs://QmVAULT004" },
        { id: "VAULT-SAN-005", faceValue: "20000000000", serial: "ES2026-SAN-0005", ipfs: "ipfs://QmVAULT005" },
        { id: "VAULT-SAN-006", faceValue: "20000000000", serial: "ES2026-SAN-0006", ipfs: "ipfs://QmVAULT006" },
        { id: "VAULT-SAN-007", faceValue: "20000000000", serial: "ES2026-SAN-0007", ipfs: "ipfs://QmVAULT007" },
        { id: "VAULT-SAN-008", faceValue: "20000000000", serial: "ES2026-SAN-0008", ipfs: "ipfs://QmVAULT008" },
        { id: "VAULT-SAN-009", faceValue: "20000000000", serial: "ES2026-SAN-0009", ipfs: "ipfs://QmVAULT009" },
        { id: "VAULT-SAN-010", faceValue: "20000000000", serial: "ES2026-SAN-0010", ipfs: "ipfs://QmVAULT010" }
    ];
    
    for (let i = 0; i < vaultData.length; i++) {
        const vault = vaultData[i];
        
        const metadata = {
            vaultId: vault.id,
            instrumentType: "Promissory Note",
            serialNumber: vault.serial,
            faceValueEUR: vault.faceValue,
            issuerBIC: "BSCHESMM",
            custodianName: "Optima Global Custody Services",
            maturityDate: Math.floor(new Date("2026-12-31").getTime() / 1000),
            isNotarized: true,
            hasApostille: true,
            ipfsDocumentHash: "" // To be updated when physical docs uploaded
        };
        
        const tx = await optimaVaults.mintVault(
            deployer.address,
            vault.id,
            metadata,
            vault.ipfs
        );
        await tx.wait();
        
        console.log(`   ✅ Minted ${vault.id} - €20M face value`);
    }
    
    const totalFaceValue = await optimaVaults.totalFaceValue();
    console.log(`\n✅ All vaults minted!`);
    console.log(`   - Total Face Value: €${ethers.utils.formatUnits(totalFaceValue, 2)}\n`);
    
    // ======================================
    // 4. Deployment Summary
    // ======================================
    console.log("============================================");
    console.log("📋 DEPLOYMENT COMPLETE");
    console.log("============================================");
    console.log(`OPTIMA Token:      ${optimaToken.address}`);
    console.log(`Vault NFT:         ${optimaVaults.address}`);
    console.log(`Reserve Value:     $91,698,750.00`);
    console.log(`Mint Capacity:     ${ethers.utils.formatUnits(mintCapacity, 6)} OPTIMA`);
    console.log(`Vaults Minted:     10 NFTs (€200M total)`);
    console.log(`Chain ID:          1337 (Unykorn L1)`);
    console.log(`Deployer:          ${deployer.address}`);
    console.log("============================================\n");
    
    // Save addresses to file for reference
    const fs = require('fs');
    const deploymentInfo = {
        chainId: 1337,
        network: "unykorn-l1",
        timestamp: new Date().toISOString(),
        deployer: deployer.address,
        contracts: {
            optimaToken: {
                address: optimaToken.address,
                symbol: "OPTIMA",
                decimals: 6,
                maxSupply: "88000000",
                reserveValue: "$91,698,750.00",
                mintCapacity: ethers.utils.formatUnits(mintCapacity, 6)
            },
            optimaVaults: {
                address: optimaVaults.address,
                name: "Optima Global Santander Vault Series 2026",
                symbol: "OPT-VAULT",
                totalVaults: 10,
                totalFaceValue: "€200,000,000.00"
            }
        }
    };
    
    fs.writeFileSync(
        'deployment-addresses.json',
        JSON.stringify(deploymentInfo, null, 2)
    );
    
    console.log("📝 Deployment info saved to: deployment-addresses.json");
    console.log("\n🎉 Optima Global is now LIVE on Unykorn L1!");
}

main()
    .then(() => process.exit(0))
    .catch((error) => {
        console.error(error);
        process.exit(1);
    });
