// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

interface IUnykornReserveAuthority {
    function isProperlyCollateralized(string memory currencyCode) external view returns (bool);
    function getCollateralRatioFor(string memory currencyCode) external view returns (uint256);
    function updateLiability(string memory currencyCode, uint256 newAmount) external;
}

interface IRootComplianceRegistry {
    function checkCompliance(address entity) external view returns (bool passed, string memory reason);
}

interface ITLDAuthority {
    function checkHierarchicalCompliance(address entity) external view returns (bool passed, string memory reason);
}

interface IJurisdictionShell {
    function authorizeTransaction(address from, address to, uint256 amount) external view returns (bool);
}

/**
 * @title UnykornStableBase
 * @notice Base contract for all Unykorn-native stablecoins
 * @dev This is NOT a generic ERC-20 copy. Every mint/burn/transfer runs through:
 *      - Reserve collateral checks
 *      - Hierarchical compliance (Root → TLD → Jurisdiction)
 *      - Monetary policy hooks
 *
 * This is sovereign monetary infrastructure, not DeFi speculation.
 */
abstract contract UnykornStableBase is ERC20, AccessControl, ReentrancyGuard {
    
    bytes32 public constant MONETARY_COUNCIL_ROLE = keccak256("MONETARY_COUNCIL_ROLE");
    bytes32 public constant MINTER_ROLE = keccak256("MINTER_ROLE");
    bytes32 public constant BURNER_ROLE = keccak256("BURNER_ROLE");
    
    /// @notice Monetary identity
    string public currencyCode;        // "UNYUSD", "UNY-GOLD", etc.
    uint8 private _decimals;           // 2 for money units (cents)
    
    /// @notice Core references
    IUnykornReserveAuthority public immutable reserve;
    IRootComplianceRegistry public immutable root;
    address public hierarchicalEngine;  // Off-chain Rust caller / event link
    address public monetaryCouncil;    // Unykorn "central bank" multisig
    
    /// @notice Invariants
    uint256 public minCollateralRatioBps;   // e.g. 12000 = 120%
    uint256 public maxSupplyCap;           // Hard cap per line, optional
    
    /// @notice TLD Authority (optional, for specialized stablecoins)
    ITLDAuthority public tldAuthority;
    
    /// @notice Jurisdiction Shell (optional, for accredited-only stablecoins)
    IJurisdictionShell public jurisdictionShell;
    
    /// @notice Compliance enforcement
    bool public complianceRequired = true;
    bool public collateralCheckRequired = true;
    
    /// Events
    event Minted(address indexed to, uint256 amount, uint256 timestamp);
    event Burned(address indexed from, uint256 amount, uint256 timestamp);
    event ComplianceCheckPassed(address indexed entity, string reason);
    event ComplianceCheckFailed(address indexed entity, string reason);
    event CollateralCheckPassed(uint256 ratio, uint256 required);
    event CollateralCheckFailed(uint256 ratio, uint256 required);
    event SupplyCapUpdated(uint256 oldCap, uint256 newCap);
    event CollateralRatioUpdated(uint256 oldRatio, uint256 newRatio);
    
    constructor(
        string memory name,
        string memory symbol,
        string memory _currencyCode,
        uint8 decimalsValue,
        address _reserve,
        address _root,
        address _monetaryCouncil,
        uint256 _minCollateralRatioBps
    ) ERC20(name, symbol) {
        currencyCode = _currencyCode;
        _decimals = decimalsValue;
        reserve = IUnykornReserveAuthority(_reserve);
        root = IRootComplianceRegistry(_root);
        monetaryCouncil = _monetaryCouncil;
        minCollateralRatioBps = _minCollateralRatioBps;
        
        _grantRole(DEFAULT_ADMIN_ROLE, _monetaryCouncil);
        _grantRole(MONETARY_COUNCIL_ROLE, _monetaryCouncil);
    }
    
    /**
     * @notice Override decimals to use 2 (cents) for money
     */
    function decimals() public view virtual override returns (uint8) {
        return _decimals;
    }
    
    /**
     * @notice Set TLD Authority for hierarchical compliance
     * @param _tldAuthority TLD Authority address
     */
    function setTLDAuthority(address _tldAuthority) external onlyRole(MONETARY_COUNCIL_ROLE) {
        tldAuthority = ITLDAuthority(_tldAuthority);
    }
    
    /**
     * @notice Set Jurisdiction Shell for transaction authorization
     * @param _jurisdictionShell Jurisdiction Shell address
     */
    function setJurisdictionShell(address _jurisdictionShell) external onlyRole(MONETARY_COUNCIL_ROLE) {
        jurisdictionShell = IJurisdictionShell(_jurisdictionShell);
    }
    
    /**
     * @notice Set hierarchical engine address
     * @param _engine Engine address
     */
    function setHierarchicalEngine(address _engine) external onlyRole(MONETARY_COUNCIL_ROLE) {
        hierarchicalEngine = _engine;
    }
    
    /**
     * @notice Update supply cap
     * @param newCap New maximum supply
     */
    function setSupplyCap(uint256 newCap) external onlyRole(MONETARY_COUNCIL_ROLE) {
        uint256 oldCap = maxSupplyCap;
        maxSupplyCap = newCap;
        emit SupplyCapUpdated(oldCap, newCap);
    }
    
    /**
     * @notice Update minimum collateral ratio
     * @param newRatio New ratio in basis points
     */
    function setMinCollateralRatio(uint256 newRatio) external onlyRole(MONETARY_COUNCIL_ROLE) {
        require(newRatio >= 10000, "Ratio must be >= 100%");
        uint256 oldRatio = minCollateralRatioBps;
        minCollateralRatioBps = newRatio;
        emit CollateralRatioUpdated(oldRatio, newRatio);
    }
    
    /**
     * @notice Toggle compliance enforcement
     * @param required True to require compliance checks
     */
    function setComplianceRequired(bool required) external onlyRole(MONETARY_COUNCIL_ROLE) {
        complianceRequired = required;
    }
    
    /**
     * @notice Toggle collateral check enforcement
     * @param required True to require collateral checks
     */
    function setCollateralCheckRequired(bool required) external onlyRole(MONETARY_COUNCIL_ROLE) {
        collateralCheckRequired = required;
    }
    
    /**
     * @notice Mint new stablecoins (with full checks)
     * @param to Recipient address
     * @param amount Amount to mint
     */
    function mint(address to, uint256 amount) external nonReentrant onlyRole(MINTER_ROLE) {
        require(to != address(0), "Invalid recipient");
        require(amount > 0, "Amount must be positive");
        
        // Check supply cap
        if (maxSupplyCap > 0) {
            require(totalSupply() + amount <= maxSupplyCap, "Supply cap exceeded");
        }
        
        // Run before-mint hook (can be overridden)
        _beforeMint(to, amount);
        
        // Check compliance
        if (complianceRequired) {
            _checkCompliance(to);
        }
        
        // Check collateral
        if (collateralCheckRequired) {
            _checkCollateral();
        }
        
        // Mint
        _mint(to, amount);
        
        // Update liability in reserve authority
        reserve.updateLiability(currencyCode, totalSupply());
        
        // Run after-mint hook
        _afterMint(to, amount);
        
        emit Minted(to, amount, block.timestamp);
    }
    
    /**
     * @notice Burn stablecoins (redemption)
     * @param from Address to burn from
     * @param amount Amount to burn
     */
    function burn(address from, uint256 amount) external nonReentrant onlyRole(BURNER_ROLE) {
        require(from != address(0), "Invalid address");
        require(amount > 0, "Amount must be positive");
        require(balanceOf(from) >= amount, "Insufficient balance");
        
        // Run before-burn hook
        _beforeBurn(from, amount);
        
        // Burn
        _burn(from, amount);
        
        // Update liability in reserve authority
        reserve.updateLiability(currencyCode, totalSupply());
        
        // Run after-burn hook
        _afterBurn(from, amount);
        
        emit Burned(from, amount, block.timestamp);
    }
    
    /**
     * @notice Override transfer to enforce compliance
     */
    function transfer(address to, uint256 amount) public virtual override returns (bool) {
        _beforeTransfer(msg.sender, to, amount);
        
        if (complianceRequired) {
            _checkCompliance(msg.sender);
            _checkCompliance(to);
        }
        
        if (address(jurisdictionShell) != address(0)) {
            require(
                jurisdictionShell.authorizeTransaction(msg.sender, to, amount),
                "Jurisdiction blocked transaction"
            );
        }
        
        bool result = super.transfer(to, amount);
        _afterTransfer(msg.sender, to, amount);
        return result;
    }
    
    /**
     * @notice Override transferFrom to enforce compliance
     */
    function transferFrom(address from, address to, uint256 amount) public virtual override returns (bool) {
        _beforeTransfer(from, to, amount);
        
        if (complianceRequired) {
            _checkCompliance(from);
            _checkCompliance(to);
        }
        
        if (address(jurisdictionShell) != address(0)) {
            require(
                jurisdictionShell.authorizeTransaction(from, to, amount),
                "Jurisdiction blocked transaction"
            );
        }
        
        bool result = super.transferFrom(from, to, amount);
        _afterTransfer(from, to, amount);
        return result;
    }
    
    /**
     * @notice Check compliance for entity
     * @param entity Address to check
     */
    function _checkCompliance(address entity) internal {
        // Check root compliance
        (bool rootPassed, string memory rootReason) = root.checkCompliance(entity);
        if (!rootPassed) {
            emit ComplianceCheckFailed(entity, rootReason);
            revert(string(abi.encodePacked("Root compliance failed: ", rootReason)));
        }
        
        // Check TLD-level compliance (if set)
        if (address(tldAuthority) != address(0)) {
            (bool tldPassed, string memory tldReason) = tldAuthority.checkHierarchicalCompliance(entity);
            if (!tldPassed) {
                emit ComplianceCheckFailed(entity, tldReason);
                revert(string(abi.encodePacked("TLD compliance failed: ", tldReason)));
            }
        }
        
        emit ComplianceCheckPassed(entity, "All compliance checks passed");
    }
    
    /**
     * @notice Check collateral backing
     */
    function _checkCollateral() internal {
        // Check if properly collateralized
        bool isCollateralized = reserve.isProperlyCollateralized(currencyCode);
        uint256 currentRatio = reserve.getCollateralRatioFor(currencyCode);
        
        if (!isCollateralized) {
            emit CollateralCheckFailed(currentRatio, minCollateralRatioBps);
            revert("Insufficient collateral");
        }
        
        emit CollateralCheckPassed(currentRatio, minCollateralRatioBps);
    }
    
    /**
     * @notice Get current collateral ratio
     */
    function getCollateralRatio() external view returns (uint256) {
        return reserve.getCollateralRatioFor(currencyCode);
    }
    
    /**
     * @notice Check if properly collateralized
     */
    function isCollateralized() external view returns (bool) {
        return reserve.isProperlyCollateralized(currencyCode);
    }
    
    // ========== HOOKS (can be overridden by child contracts) ==========
    
    /**
     * @notice Hook before minting
     * @param to Recipient
     * @param amount Amount
     */
    function _beforeMint(address to, uint256 amount) internal virtual {}
    
    /**
     * @notice Hook after minting
     * @param to Recipient
     * @param amount Amount
     */
    function _afterMint(address to, uint256 amount) internal virtual {}
    
    /**
     * @notice Hook before burning
     * @param from Burner
     * @param amount Amount
     */
    function _beforeBurn(address from, uint256 amount) internal virtual {}
    
    /**
     * @notice Hook after burning
     * @param from Burner
     * @param amount Amount
     */
    function _afterBurn(address from, uint256 amount) internal virtual {}
    
    /**
     * @notice Hook before transfer
     * @param from Sender
     * @param to Recipient
     * @param amount Amount
     */
    function _beforeTransfer(address from, address to, uint256 amount) internal virtual {}
    
    /**
     * @notice Hook after transfer
     * @param from Sender
     * @param to Recipient
     * @param amount Amount
     */
    function _afterTransfer(address from, address to, uint256 amount) internal virtual {}
}
