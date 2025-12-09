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
