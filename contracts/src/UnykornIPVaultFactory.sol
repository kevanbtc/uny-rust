// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "./UnykornIPCertificate.sol";
import "./UnykornIPVault.sol";

/**
 * @title UnykornIPVaultFactory
 * @notice Factory for deploying IP Vaults tied to IP Certificate NFTs (ERC-6551 pattern)
 * @dev Each IP Certificate can have its own vault for licensing, royalties, and IP management
 */
contract UnykornIPVaultFactory {
    
    // ============================================
    // State Variables
    // ============================================
    
    address public immutable certificateContract;
    
    // Certificate Token ID => Vault Address
    mapping(uint256 => address) public vaults;
    
    // Vault Address => Token ID (reverse lookup)
    mapping(address => uint256) public vaultToToken;
    
    // Track all deployed vaults
    address[] public allVaults;
    
    // ============================================
    // Events
    // ============================================
    
    event VaultCreated(
        uint256 indexed tokenId,
        address indexed vault,
        address indexed creator
    );
    
    // ============================================
    // Constructor
    // ============================================
    
    constructor(address _certificateContract) {
        require(_certificateContract != address(0), "Invalid certificate contract");
        certificateContract = _certificateContract;
    }
    
    // ============================================
    // Vault Creation
    // ============================================
    
    /**
     * @notice Create an IP Vault for an IP Certificate
     * @param tokenId The IP Certificate token ID
     * @return vault Address of the newly created vault
     */
    function createVault(uint256 tokenId) external returns (address vault) {
        // Verify token exists and caller is owner
        address owner = UnykornIPCertificate(certificateContract).ownerOf(tokenId);
        require(owner != address(0), "Token does not exist");
        require(msg.sender == owner, "Only certificate holder can create vault");
        require(vaults[tokenId] == address(0), "Vault already exists for this certificate");
        
        // Deploy new vault
        UnykornIPVault newVault = new UnykornIPVault(
            certificateContract,
            tokenId,
            owner
        );
        
        vault = address(newVault);
        
        // Store vault address
        vaults[tokenId] = vault;
        vaultToToken[vault] = tokenId;
        allVaults.push(vault);
        
        emit VaultCreated(tokenId, vault, owner);
        
        return vault;
    }
    
    /**
     * @notice Get vault address for a certificate token ID
     */
    function getVault(uint256 tokenId) external view returns (address) {
        return vaults[tokenId];
    }
    
    /**
     * @notice Check if a vault exists for a token ID
     */
    function hasVault(uint256 tokenId) external view returns (bool) {
        return vaults[tokenId] != address(0);
    }
    
    /**
     * @notice Get token ID for a vault address
     */
    function getTokenIdForVault(address vault) external view returns (uint256) {
        return vaultToToken[vault];
    }
    
    /**
     * @notice Get all deployed vaults
     */
    function getAllVaults() external view returns (address[] memory) {
        return allVaults;
    }
    
    /**
     * @notice Get total number of vaults deployed
     */
    function getTotalVaults() external view returns (uint256) {
        return allVaults.length;
    }
}
