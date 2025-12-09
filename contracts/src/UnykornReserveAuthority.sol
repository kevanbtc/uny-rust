// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title UnykornReserveAuthority
 * @notice Central bank balance sheet on-chain
 * @dev This contract manages the reserve backing for all Unykorn stablecoins.
 *      It tracks vaults (gold, real estate, energy, cash) and enforces Basel-style
 *      capital rules with overcollateralization requirements.
 *
 * This is not a "DeFi protocol" - this is sovereign monetary infrastructure.
 */
contract UnykornReserveAuthority is AccessControl, ReentrancyGuard {
    
    bytes32 public constant MONETARY_COUNCIL_ROLE = keccak256("MONETARY_COUNCIL_ROLE");
    bytes32 public constant VAULT_MANAGER_ROLE = keccak256("VAULT_MANAGER_ROLE");
    bytes32 public constant AUDITOR_ROLE = keccak256("AUDITOR_ROLE");
    
    /// @notice Vault types in the reserve system
    enum VaultType {
        Cash,           // Cash equivalents, bank deposits
        Gold,           // Physical gold with assay certs
        RealEstate,     // Property with deed proofs
        Energy,         // Energy credits, carbon offsets
        Securities      // Government bonds, T-bills
    }
    
    /// @notice Structure representing a reserve vault
    struct ReserveVault {
        VaultType vaultType;
        string vaultId;              // Unique identifier
        uint256 valueUSD;            // Current USD value (6 decimals)
        uint256 lastUpdated;         // Last valuation timestamp
        string proofIPFS;            // IPFS proof (assay, deed, etc.)
        string custodian;            // Custodian/auditor name
        bool active;                 // Active in reserve calculations
        address manager;             // Vault manager address
    }
    
    /// @notice All vaults in the system
    ReserveVault[] public vaults;
    
    /// @notice Mapping from vault ID to vault index
    mapping(string => uint256) public vaultIdToIndex;
    
    /// @notice Stablecoin liabilities (per currency code)
    mapping(string => uint256) public liabilities; // e.g. "UNYUSD" => total supply
    
    /// @notice Collateral ratios per stablecoin (basis points, e.g. 12000 = 120%)
    mapping(string => uint256) public minCollateralRatioBps;
    
    /// @notice Reserve allocations per stablecoin
    mapping(string => uint256[]) public stablecoinVaults; // currency => vault indices
    
    /// @notice Global reserve metrics
    uint256 public totalReservesUSD;
    uint256 public totalLiabilitiesUSD;
    
    /// @notice Minimum global collateral ratio (basis points)
    uint256 public globalMinCollateralRatioBps = 12000; // 120%
    
    /// Events
    event VaultRegistered(
        uint256 indexed vaultIndex,
        string vaultId,
        VaultType vaultType,
        uint256 valueUSD
    );
    
    event VaultUpdated(
        uint256 indexed vaultIndex,
        uint256 oldValue,
        uint256 newValue,
        uint256 timestamp
    );
    
    event VaultActivated(uint256 indexed vaultIndex);
    event VaultDeactivated(uint256 indexed vaultIndex);
    
    event LiabilityUpdated(
        string indexed currencyCode,
        uint256 oldAmount,
        uint256 newAmount
    );
    
    event CollateralRatioUpdated(
        string indexed currencyCode,
        uint256 oldRatio,
        uint256 newRatio
    );
    
    event GlobalCollateralRatioUpdated(uint256 oldRatio, uint256 newRatio);
    
    constructor(address monetaryCouncil) {
        _grantRole(DEFAULT_ADMIN_ROLE, monetaryCouncil);
        _grantRole(MONETARY_COUNCIL_ROLE, monetaryCouncil);
        
        // Set default collateral ratios for initial stablecoins
        minCollateralRatioBps["UNYUSD"] = 12000;   // 120%
        minCollateralRatioBps["UNY-GOLD"] = 11000;  // 110% (gold-backed)
        minCollateralRatioBps["UNY-REIT"] = 15000;  // 150% (real estate)
        minCollateralRatioBps["UNY-ENERGY"] = 13000; // 130% (energy)
    }
    
    /**
     * @notice Register new vault in reserve system
     * @param vaultType Type of vault
     * @param vaultId Unique identifier
     * @param valueUSD Initial USD value (6 decimals)
     * @param proofIPFS IPFS hash of proof documents
     * @param custodian Custodian/auditor name
     */
    function registerVault(
        VaultType vaultType,
        string memory vaultId,
        uint256 valueUSD,
        string memory proofIPFS,
        string memory custodian
    ) external onlyRole(VAULT_MANAGER_ROLE) returns (uint256) {
        require(bytes(vaultId).length > 0, "Vault ID required");
        require(valueUSD > 0, "Value must be positive");
        require(bytes(proofIPFS).length > 0, "Proof required");
        
        // Check for duplicate vault ID
        if (vaults.length > 0) {
            uint256 existingIndex = vaultIdToIndex[vaultId];
            if (existingIndex > 0 || (existingIndex == 0 && keccak256(bytes(vaults[0].vaultId)) == keccak256(bytes(vaultId)))) {
                revert("Vault ID already exists");
            }
        }
        
        ReserveVault memory vault = ReserveVault({
            vaultType: vaultType,
            vaultId: vaultId,
            valueUSD: valueUSD,
            lastUpdated: block.timestamp,
            proofIPFS: proofIPFS,
            custodian: custodian,
            active: true,
            manager: msg.sender
        });
        
        vaults.push(vault);
        uint256 vaultIndex = vaults.length - 1;
        vaultIdToIndex[vaultId] = vaultIndex;
        
        // Update total reserves
        totalReservesUSD += valueUSD;
        
        emit VaultRegistered(vaultIndex, vaultId, vaultType, valueUSD);
        
        return vaultIndex;
    }
    
    /**
     * @notice Update vault valuation
     * @param vaultIndex Vault index
     * @param newValueUSD New USD value (6 decimals)
     * @param proofIPFS Updated proof IPFS hash
     */
    function updateVaultValue(
        uint256 vaultIndex,
        uint256 newValueUSD,
        string memory proofIPFS
    ) external onlyRole(VAULT_MANAGER_ROLE) {
        require(vaultIndex < vaults.length, "Invalid vault index");
        require(newValueUSD > 0, "Value must be positive");
        
        ReserveVault storage vault = vaults[vaultIndex];
        require(vault.active, "Vault not active");
        
        uint256 oldValue = vault.valueUSD;
        
        // Update total reserves
        totalReservesUSD = totalReservesUSD - oldValue + newValueUSD;
        
        vault.valueUSD = newValueUSD;
        vault.lastUpdated = block.timestamp;
        if (bytes(proofIPFS).length > 0) {
            vault.proofIPFS = proofIPFS;
        }
        
        emit VaultUpdated(vaultIndex, oldValue, newValueUSD, block.timestamp);
    }
    
    /**
     * @notice Activate vault (include in reserve calculations)
     * @param vaultIndex Vault index
     */
    function activateVault(uint256 vaultIndex) external onlyRole(VAULT_MANAGER_ROLE) {
        require(vaultIndex < vaults.length, "Invalid vault index");
        ReserveVault storage vault = vaults[vaultIndex];
        require(!vault.active, "Already active");
        
        vault.active = true;
        totalReservesUSD += vault.valueUSD;
        
        emit VaultActivated(vaultIndex);
    }
    
    /**
     * @notice Deactivate vault (exclude from reserve calculations)
     * @param vaultIndex Vault index
     */
    function deactivateVault(uint256 vaultIndex) external onlyRole(VAULT_MANAGER_ROLE) {
        require(vaultIndex < vaults.length, "Invalid vault index");
        ReserveVault storage vault = vaults[vaultIndex];
        require(vault.active, "Already inactive");
        
        vault.active = false;
        totalReservesUSD -= vault.valueUSD;
        
        emit VaultDeactivated(vaultIndex);
    }
    
    /**
     * @notice Allocate vault to stablecoin's reserve backing
     * @param currencyCode Currency code (e.g. "UNYUSD")
     * @param vaultIndex Vault index to allocate
     */
    function allocateVault(
        string memory currencyCode,
        uint256 vaultIndex
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        require(vaultIndex < vaults.length, "Invalid vault index");
        require(vaults[vaultIndex].active, "Vault not active");
        
        stablecoinVaults[currencyCode].push(vaultIndex);
    }
    
    /**
     * @notice Update stablecoin liability (called by stablecoin contracts)
     * @param currencyCode Currency code
     * @param newAmount New total supply (in smallest unit)
     */
    function updateLiability(
        string memory currencyCode,
        uint256 newAmount
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        uint256 oldAmount = liabilities[currencyCode];
        
        // Update total liabilities
        totalLiabilitiesUSD = totalLiabilitiesUSD - oldAmount + newAmount;
        
        liabilities[currencyCode] = newAmount;
        
        emit LiabilityUpdated(currencyCode, oldAmount, newAmount);
    }
    
    /**
     * @notice Set minimum collateral ratio for stablecoin
     * @param currencyCode Currency code
     * @param ratioBps Ratio in basis points (e.g. 12000 = 120%)
     */
    function setCollateralRatio(
        string memory currencyCode,
        uint256 ratioBps
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        require(ratioBps >= 10000, "Ratio must be >= 100%");
        
        uint256 oldRatio = minCollateralRatioBps[currencyCode];
        minCollateralRatioBps[currencyCode] = ratioBps;
        
        emit CollateralRatioUpdated(currencyCode, oldRatio, ratioBps);
    }
    
    /**
     * @notice Set global minimum collateral ratio
     * @param ratioBps Ratio in basis points
     */
    function setGlobalCollateralRatio(
        uint256 ratioBps
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        require(ratioBps >= 10000, "Ratio must be >= 100%");
        
        uint256 oldRatio = globalMinCollateralRatioBps;
        globalMinCollateralRatioBps = ratioBps;
        
        emit GlobalCollateralRatioUpdated(oldRatio, ratioBps);
    }
    
    /**
     * @notice Calculate reserve value for specific stablecoin
     * @param currencyCode Currency code
     * @return Total USD value of allocated vaults
     */
    function getReservesFor(string memory currencyCode) public view returns (uint256) {
        uint256[] memory vaultIndices = stablecoinVaults[currencyCode];
        uint256 totalValue = 0;
        
        for (uint i = 0; i < vaultIndices.length; i++) {
            uint256 vaultIndex = vaultIndices[i];
            if (vaultIndex < vaults.length) {
                ReserveVault memory vault = vaults[vaultIndex];
                if (vault.active) {
                    totalValue += vault.valueUSD;
                }
            }
        }
        
        return totalValue;
    }
    
    /**
     * @notice Calculate collateral ratio for specific stablecoin
     * @param currencyCode Currency code
     * @return Ratio in basis points (e.g. 12000 = 120%)
     */
    function getCollateralRatioFor(string memory currencyCode) public view returns (uint256) {
        uint256 liability = liabilities[currencyCode];
        if (liability == 0) return type(uint256).max; // No liability = infinite ratio
        
        uint256 reserves = getReservesFor(currencyCode);
        return (reserves * 10000) / liability;
    }
    
    /**
     * @notice Get global collateral ratio
     * @return Ratio in basis points
     */
    function getGlobalCollateralRatio() public view returns (uint256) {
        if (totalLiabilitiesUSD == 0) return type(uint256).max;
        return (totalReservesUSD * 10000) / totalLiabilitiesUSD;
    }
    
    /**
     * @notice Check if stablecoin is properly collateralized
     * @param currencyCode Currency code
     * @return true if collateral ratio meets minimum
     */
    function isProperlyCollateralized(string memory currencyCode) external view returns (bool) {
        uint256 currentRatio = getCollateralRatioFor(currencyCode);
        uint256 minRatio = minCollateralRatioBps[currencyCode];
        if (minRatio == 0) minRatio = globalMinCollateralRatioBps;
        
        return currentRatio >= minRatio;
    }
    
    /**
     * @notice Check if system is globally collateralized
     * @return true if global ratio meets minimum
     */
    function isGloballyCollateralized() external view returns (bool) {
        return getGlobalCollateralRatio() >= globalMinCollateralRatioBps;
    }
    
    /**
     * @notice Get vault details
     * @param vaultIndex Vault index
     */
    function getVault(uint256 vaultIndex) external view returns (ReserveVault memory) {
        require(vaultIndex < vaults.length, "Invalid vault index");
        return vaults[vaultIndex];
    }
    
    /**
     * @notice Get total number of vaults
     */
    function getVaultCount() external view returns (uint256) {
        return vaults.length;
    }
    
    /**
     * @notice Get all vault indices allocated to stablecoin
     * @param currencyCode Currency code
     */
    function getStablecoinVaults(string memory currencyCode) external view returns (uint256[] memory) {
        return stablecoinVaults[currencyCode];
    }
    
    /**
     * @notice Get total reserves in USD
     */
    function getTotalReserves() external view returns (uint256) {
        return totalReservesUSD;
    }
    
    /**
     * @notice Get total liabilities in USD
     */
    function getTotalLiabilities() external view returns (uint256) {
        return totalLiabilitiesUSD;
    }
}
