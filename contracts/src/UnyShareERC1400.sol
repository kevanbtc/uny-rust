// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title UnyShareERC1400
 * @notice Fractional security token standard for Unykorn RWA ecosystem
 * 
 * This is NOT a generic ERC-20. This implements ERC-1400-inspired
 * security token semantics:
 * 
 * - References one or more VaultRWA NFTs as backing
 * - Enforces hierarchical compliance (Root → TLD → Jurisdiction)
 * - Supports investor classes (retail, accredited, institutional)
 * - Tracks transfer restrictions and lockups
 * - Emits ISO 20022-compatible events
 * 
 * Examples:
 * - REIT-SUNSIDE-A (1 million shares, backed by Sunside resort vault)
 * - GOLD-VAULT-001-A (fractional gold ownership)
 * - ENERGY-GRID-TX-2026 (Texas energy infrastructure claim)
 * 
 * Each series is a separate deployment with specific:
 * - Backing vault(s)
 * - TLD authority (.reit, .gold, .energy)
 * - Investor class restrictions
 * - Transfer rules
 */

interface IRootComplianceRegistry {
    function checkCompliance(address addr, string calldata action) external view returns (bool);
}

interface ITLDAuthority {
    function checkHierarchicalCompliance(address addr, string calldata tld) external view returns (bool);
}

interface IJurisdictionShell {
    function authorizeTransaction(address from, address to, string calldata action) external view returns (bool);
}

interface IVaultRWA {
    function ownerOf(uint256 tokenId) external view returns (address);
    function getVault(uint256 tokenId) external view returns (
        uint8 assetClass,
        string memory tld,
        string memory jurisdiction,
        uint256 valuationUSD,
        uint256 lastValuationDate,
        string memory legalDocumentIPFS,
        string memory proofChainIPFS,
        string memory arweaveTX,
        string memory bitcoinOTS,
        address custodian,
        address appraiser,
        uint8 status,
        uint256 createdAt,
        uint256 lastUpdatedAt
    );
}

contract UnyShareERC1400 is ERC20, AccessControl, ReentrancyGuard {
    
    // ============ ROLES ============
    
    bytes32 public constant CONTROLLER_ROLE = keccak256("CONTROLLER_ROLE");
    bytes32 public constant ISSUER_ROLE = keccak256("ISSUER_ROLE");
    bytes32 public constant COMPLIANCE_OFFICER_ROLE = keccak256("COMPLIANCE_OFFICER_ROLE");
    
    // ============ ENUMS ============
    
    enum InvestorClass {
        None,           // Not whitelisted
        Retail,         // Retail investors (lower minimums)
        Accredited,     // Accredited investors (SEC/jurisdiction rules)
        Institutional,  // Funds, banks, pensions
        Sovereign       // Governments, sovereign wealth funds
    }
    
    enum TransferRestriction {
        Unrestricted,       // No restrictions
        WhitelistOnly,      // Only whitelisted addresses
        LockupPeriod,       // Time-based lockup
        ApprovalRequired,   // Manual approval per transfer
        Frozen              // All transfers blocked
    }
    
    // ============ STRUCTS ============
    
    struct InvestorProfile {
        InvestorClass investorClass;
        uint256 lockupEndDate;
        uint256 maxHoldingAmount;
        bool isWhitelisted;
        string jurisdiction;
        uint256 lastComplianceCheck;
    }
    
    struct VaultBacking {
        address vaultContract;
        uint256 vaultTokenId;
        uint256 allocationBps; // Basis points (10000 = 100%)
    }
    
    // ============ STATE ============
    
    // Compliance integrations (immutable)
    IRootComplianceRegistry public immutable rootCompliance;
    ITLDAuthority public immutable tldAuthority;
    IJurisdictionShell public immutable jurisdictionShell;
    
    // Series metadata
    string public seriesCode;              // e.g. "REIT-SUNSIDE-A"
    string public tld;                     // e.g. ".reit"
    InvestorClass public minInvestorClass; // Minimum class required
    TransferRestriction public transferRestriction;
    
    // Backing vaults
    VaultBacking[] public backingVaults;
    uint256 public totalBackingBps; // Should sum to 10000 (100%)
    
    // Investor registry
    mapping(address => InvestorProfile) public investors;
    address[] public investorList;
    
    // Transfer controls
    mapping(address => mapping(address => uint256)) public approvedTransfers; // from => to => amount
    bool public transfersEnabled;
    
    // Decimals override (default 18, but can be set to 2 for "shares")
    uint8 private _decimalsOverride;
    
    // Total value tracking (linked to vault valuations)
    uint256 public lastKnownVaultValueUSD; // 6 decimals
    uint256 public lastVaultUpdateTime;
    
    // ============ EVENTS ============
    
    event InvestorWhitelisted(
        address indexed investor,
        InvestorClass investorClass,
        string jurisdiction
    );
    
    event InvestorRemoved(
        address indexed investor,
        string reason
    );
    
    event TransferRestrictionChanged(
        TransferRestriction oldRestriction,
        TransferRestriction newRestriction
    );
    
    event TransferApproved(
        address indexed from,
        address indexed to,
        uint256 amount,
        address indexed approver
    );
    
    event VaultBackingAdded(
        address indexed vaultContract,
        uint256 indexed vaultTokenId,
        uint256 allocationBps
    );
    
    event VaultValueUpdated(
        uint256 oldValueUSD,
        uint256 newValueUSD,
        uint256 timestamp
    );
    
    // ISO 20022-style events
    event SecuritiesIssuance(
        string seriesCode,
        address indexed recipient,
        uint256 amount,
        uint256 timestamp,
        string messageType // "sese.025" style
    );
    
    event SecuritiesTransfer(
        string seriesCode,
        address indexed from,
        address indexed to,
        uint256 amount,
        uint256 timestamp,
        string messageType
    );
    
    // ============ CONSTRUCTOR ============
    
    constructor(
        string memory _name,
        string memory _symbol,
        string memory _seriesCode,
        string memory _tld,
        uint8 _decimals,
        InvestorClass _minInvestorClass,
        address _rootCompliance,
        address _tldAuthority,
        address _jurisdictionShell,
        address _controller
    ) ERC20(_name, _symbol) {
        require(bytes(_seriesCode).length > 0, "Invalid series code");
        require(bytes(_tld).length > 0, "Invalid TLD");
        require(_rootCompliance != address(0), "Invalid root compliance");
        require(_tldAuthority != address(0), "Invalid TLD authority");
        require(_jurisdictionShell != address(0), "Invalid jurisdiction shell");
        require(_controller != address(0), "Invalid controller");
        
        seriesCode = _seriesCode;
        tld = _tld;
        _decimalsOverride = _decimals;
        minInvestorClass = _minInvestorClass;
        transferRestriction = TransferRestriction.WhitelistOnly; // Default: whitelist only
        transfersEnabled = false; // Must be explicitly enabled
        
        rootCompliance = IRootComplianceRegistry(_rootCompliance);
        tldAuthority = ITLDAuthority(_tldAuthority);
        jurisdictionShell = IJurisdictionShell(_jurisdictionShell);
        
        _grantRole(DEFAULT_ADMIN_ROLE, msg.sender);
        _grantRole(CONTROLLER_ROLE, _controller);
        _grantRole(ISSUER_ROLE, msg.sender);
    }
    
    // ============ INVESTOR MANAGEMENT ============
    
    /**
     * @notice Whitelist investor with compliance check
     */
    function whitelistInvestor(
        address _investor,
        InvestorClass _class,
        string calldata _jurisdiction,
        uint256 _lockupEndDate,
        uint256 _maxHoldingAmount
    ) external onlyRole(COMPLIANCE_OFFICER_ROLE) {
        require(_investor != address(0), "Invalid investor");
        require(uint8(_class) >= uint8(minInvestorClass), "Investor class too low");
        
        // Check root compliance
        require(
            rootCompliance.checkCompliance(_investor, "WHITELIST_INVESTOR"),
            "Root compliance failed"
        );
        
        // Check TLD compliance
        require(
            tldAuthority.checkHierarchicalCompliance(_investor, tld),
            "TLD compliance failed"
        );
        
        // Add to registry
        if (investors[_investor].investorClass == InvestorClass.None) {
            investorList.push(_investor);
        }
        
        investors[_investor] = InvestorProfile({
            investorClass: _class,
            lockupEndDate: _lockupEndDate,
            maxHoldingAmount: _maxHoldingAmount,
            isWhitelisted: true,
            jurisdiction: _jurisdiction,
            lastComplianceCheck: block.timestamp
        });
        
        emit InvestorWhitelisted(_investor, _class, _jurisdiction);
    }
    
    /**
     * @notice Remove investor from whitelist
     */
    function removeInvestor(
        address _investor,
        string calldata _reason
    ) external onlyRole(COMPLIANCE_OFFICER_ROLE) {
        require(investors[_investor].isWhitelisted, "Investor not whitelisted");
        
        investors[_investor].isWhitelisted = false;
        
        emit InvestorRemoved(_investor, _reason);
    }
    
    // ============ VAULT BACKING ============
    
    /**
     * @notice Add vault backing (link to VaultRWA NFT)
     */
    function addVaultBacking(
        address _vaultContract,
        uint256 _vaultTokenId,
        uint256 _allocationBps
    ) external onlyRole(CONTROLLER_ROLE) {
        require(_vaultContract != address(0), "Invalid vault contract");
        require(_allocationBps > 0, "Allocation must be > 0");
        require(totalBackingBps + _allocationBps <= 10000, "Total allocation > 100%");
        
        // Verify vault exists
        IVaultRWA vault = IVaultRWA(_vaultContract);
        require(vault.ownerOf(_vaultTokenId) != address(0), "Vault does not exist");
        
        backingVaults.push(VaultBacking({
            vaultContract: _vaultContract,
            vaultTokenId: _vaultTokenId,
            allocationBps: _allocationBps
        }));
        
        totalBackingBps += _allocationBps;
        
        emit VaultBackingAdded(_vaultContract, _vaultTokenId, _allocationBps);
    }
    
    /**
     * @notice Update total vault value (pulls from VaultRWA contracts)
     */
    function updateVaultValue() external returns (uint256 totalValueUSD) {
        totalValueUSD = 0;
        
        for (uint256 i = 0; i < backingVaults.length; i++) {
            VaultBacking memory backing = backingVaults[i];
            IVaultRWA vault = IVaultRWA(backing.vaultContract);
            
            (, , , uint256 valuationUSD, , , , , , , , , , ) = vault.getVault(backing.vaultTokenId);
            
            // Calculate proportional value (allocation * valuation)
            uint256 allocatedValue = (valuationUSD * backing.allocationBps) / 10000;
            totalValueUSD += allocatedValue;
        }
        
        uint256 oldValue = lastKnownVaultValueUSD;
        lastKnownVaultValueUSD = totalValueUSD;
        lastVaultUpdateTime = block.timestamp;
        
        emit VaultValueUpdated(oldValue, totalValueUSD, block.timestamp);
        
        return totalValueUSD;
    }
    
    /**
     * @notice Calculate net asset value per share
     */
    function navPerShare() external view returns (uint256) {
        uint256 supply = totalSupply();
        if (supply == 0) return 0;
        
        // NAV = total vault value / total supply
        // Result in USD with 6 decimals
        return (lastKnownVaultValueUSD * (10 ** decimals())) / supply;
    }
    
    // ============ ISSUANCE ============
    
    /**
     * @notice Issue new shares (mint)
     */
    function issue(
        address _to,
        uint256 _amount
    ) external onlyRole(ISSUER_ROLE) nonReentrant {
        require(_to != address(0), "Invalid recipient");
        require(_amount > 0, "Amount must be > 0");
        
        // Check investor whitelist
        InvestorProfile memory profile = investors[_to];
        require(profile.isWhitelisted, "Investor not whitelisted");
        
        // Check max holding
        if (profile.maxHoldingAmount > 0) {
            require(
                balanceOf(_to) + _amount <= profile.maxHoldingAmount,
                "Exceeds max holding"
            );
        }
        
        _mint(_to, _amount);
        
        emit SecuritiesIssuance(
            seriesCode,
            _to,
            _amount,
            block.timestamp,
            "sese.025" // ISO 20022: Securities Settlement
        );
    }
    
    /**
     * @notice Redeem shares (burn)
     */
    function redeem(
        address _from,
        uint256 _amount
    ) external onlyRole(ISSUER_ROLE) nonReentrant {
        require(_from != address(0), "Invalid holder");
        require(_amount > 0, "Amount must be > 0");
        require(balanceOf(_from) >= _amount, "Insufficient balance");
        
        _burn(_from, _amount);
    }
    
    // ============ TRANSFER CONTROLS ============
    
    /**
     * @notice Set transfer restriction level
     */
    function setTransferRestriction(
        TransferRestriction _restriction
    ) external onlyRole(CONTROLLER_ROLE) {
        TransferRestriction oldRestriction = transferRestriction;
        transferRestriction = _restriction;
        
        emit TransferRestrictionChanged(oldRestriction, _restriction);
    }
    
    /**
     * @notice Enable/disable all transfers
     */
    function setTransfersEnabled(bool _enabled) external onlyRole(CONTROLLER_ROLE) {
        transfersEnabled = _enabled;
    }
    
    /**
     * @notice Approve specific transfer (for ApprovalRequired mode)
     */
    function approveTransfer(
        address _from,
        address _to,
        uint256 _amount
    ) external onlyRole(COMPLIANCE_OFFICER_ROLE) {
        approvedTransfers[_from][_to] = _amount;
        
        emit TransferApproved(_from, _to, _amount, msg.sender);
    }
    
    // ============ TRANSFER ENFORCEMENT ============
    
    /**
     * @notice Override transfer to enforce compliance + restrictions
     */
    function _update(
        address from,
        address to,
        uint256 amount
    ) internal override {
        // Allow minting (from == address(0)) and burning (to == address(0))
        if (from != address(0) && to != address(0)) {
            // Check if transfers enabled
            require(transfersEnabled, "Transfers disabled");
            
            // Check transfer restriction mode
            if (transferRestriction == TransferRestriction.Frozen) {
                revert("Transfers frozen");
            }
            
            // Check whitelist
            if (transferRestriction == TransferRestriction.WhitelistOnly ||
                transferRestriction == TransferRestriction.LockupPeriod ||
                transferRestriction == TransferRestriction.ApprovalRequired) {
                
                InvestorProfile memory fromProfile = investors[from];
                InvestorProfile memory toProfile = investors[to];
                
                require(fromProfile.isWhitelisted, "Sender not whitelisted");
                require(toProfile.isWhitelisted, "Recipient not whitelisted");
                
                // Check sender lockup
                if (fromProfile.lockupEndDate > 0) {
                    require(block.timestamp >= fromProfile.lockupEndDate, "Sender in lockup period");
                }
                
                // Check recipient max holding
                if (toProfile.maxHoldingAmount > 0) {
                    require(
                        balanceOf(to) + amount <= toProfile.maxHoldingAmount,
                        "Recipient exceeds max holding"
                    );
                }
            }
            
            // Check approval requirement
            if (transferRestriction == TransferRestriction.ApprovalRequired) {
                require(
                    approvedTransfers[from][to] >= amount,
                    "Transfer not approved"
                );
                approvedTransfers[from][to] -= amount;
            }
            
            // Check root compliance
            require(
                rootCompliance.checkCompliance(to, "TRANSFER_SHARE"),
                "Root compliance failed for recipient"
            );
            
            // Check TLD compliance
            require(
                tldAuthority.checkHierarchicalCompliance(to, tld),
                "TLD compliance failed for recipient"
            );
            
            // Check jurisdiction authorization
            require(
                jurisdictionShell.authorizeTransaction(from, to, "TRANSFER_SHARE"),
                "Jurisdiction authorization failed"
            );
            
            emit SecuritiesTransfer(
                seriesCode,
                from,
                to,
                amount,
                block.timestamp,
                "sese.023" // ISO 20022: Securities Transfer
            );
        }
        
        super._update(from, to, amount);
    }
    
    // ============ VIEW FUNCTIONS ============
    
    function decimals() public view virtual override returns (uint8) {
        return _decimalsOverride;
    }
    
    function getInvestor(address _investor) external view returns (InvestorProfile memory) {
        return investors[_investor];
    }
    
    function getBackingVaults() external view returns (VaultBacking[] memory) {
        return backingVaults;
    }
    
    function getInvestorCount() external view returns (uint256) {
        return investorList.length;
    }
    
    function getInvestorList() external view returns (address[] memory) {
        return investorList;
    }
}
