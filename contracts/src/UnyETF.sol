// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title UnyETF
 * @notice Basket token for Unykorn RWA ecosystem
 * 
 * This is NOT a DeFi index fund. This is an institutional ETF primitive:
 * 
 * Examples:
 * - UNY-REIT-ALPHA: Basket of top .reit vaults (Sunside, Miami Beach, Dubai Marina)
 * - UNY-GOLD-INDEX: Multiple gold vaults across jurisdictions
 * - UNY-INFRA-ENERGY: Energy + carbon vaults + yield tokens
 * - UNY-SOVEREIGN-MIX: Diversified across REIT, GOLD, ENERGY, short-term debt
 * 
 * Key features:
 * - Tracks basket of tokens (RWA fractionals, yield tokens, stablecoins)
 * - Weighted allocation with rebalancing rules
 * - Only whitelisted, compliant tokens
 * - Hierarchical compliance (Root → TLD)
 * - NAV tracking per share
 * - Transparent basket composition
 * 
 * Users:
 * - Swap UNYUSD/other assets → get UnyETF tokens
 * - Hold, trade, use as collateral
 * - Redeem for underlying basket (or UNYUSD equivalent)
 * 
 * Secondary markets:
 * - Public DEX for retail/reg-friendly ETFs
 * - RFQ/dark pool for institutional blocks
 */

interface IRootComplianceRegistry {
    function checkCompliance(address addr, string calldata action) external view returns (bool);
}

interface ITLDAuthority {
    function checkHierarchicalCompliance(address addr, string calldata tld) external view returns (bool);
}

interface IPriceOracle {
    function getPrice(address token) external view returns (uint256); // USD with 6 decimals
}

contract UnyETF is ERC20, AccessControl, ReentrancyGuard {
    
    // ============ ROLES ============
    
    bytes32 public constant FUND_MANAGER_ROLE = keccak256("FUND_MANAGER_ROLE");
    bytes32 public constant REBALANCER_ROLE = keccak256("REBALANCER_ROLE");
    bytes32 public constant COMPLIANCE_OFFICER_ROLE = keccak256("COMPLIANCE_OFFICER_ROLE");
    
    // ============ STRUCTS ============
    
    struct BasketEntry {
        address tokenAddress;
        uint256 targetWeightBps;      // Target weight in basis points (10000 = 100%)
        uint256 minWeightBps;          // Minimum allowed weight (for drift)
        uint256 maxWeightBps;          // Maximum allowed weight (for drift)
        string tokenType;              // "RWA", "YIELD", "STABLE", "ETF"
        string tld;                    // Associated TLD (e.g. ".reit")
        bool active;
    }
    
    struct RebalanceRule {
        uint256 maxDriftBps;           // Max allowed deviation before rebalance (e.g. 500 = 5%)
        uint256 rebalanceFrequency;    // Min seconds between rebalances
        uint256 lastRebalanceTime;
        bool autoRebalanceEnabled;
    }
    
    struct NAVSnapshot {
        uint256 timestamp;
        uint256 navPerShare;           // USD with 6 decimals
        uint256 totalNetAssets;
        address recorder;
    }
    
    // ============ STATE ============
    
    // Compliance integrations (immutable)
    IRootComplianceRegistry public immutable rootCompliance;
    ITLDAuthority public immutable tldAuthority;
    IPriceOracle public immutable priceOracle;
    
    // ETF metadata
    string public etfCode;                // e.g. "UNY-REIT-ALPHA"
    string public strategy;               // e.g. "Top 5 .reit vaults by NAV"
    string[] public associatedTLDs;       // e.g. [".reit", ".gold"]
    
    // Basket composition
    BasketEntry[] public basket;
    mapping(address => uint256) public tokenIndex; // tokenAddress => basket index (+ 1, 0 = not in basket)
    
    // Rebalancing
    RebalanceRule public rebalanceRule;
    
    // NAV tracking
    NAVSnapshot[] public navHistory;
    uint256 public lastNAVUpdate;
    
    // Holdings (actual token balances)
    mapping(address => uint256) public holdings;
    
    // Issuance/redemption controls
    bool public issuanceEnabled;
    bool public redemptionEnabled;
    uint256 public minIssuanceAmount;
    uint256 public minRedemptionAmount;
    
    // Fee structure (basis points)
    uint256 public managementFeeBps;      // Annual management fee (e.g. 50 = 0.5%)
    uint256 public issuanceFeeBps;        // Fee on creation (e.g. 10 = 0.1%)
    uint256 public redemptionFeeBps;      // Fee on redemption (e.g. 10 = 0.1%)
    address public feeRecipient;
    
    // Performance tracking
    uint256 public lifetimeIssuance;
    uint256 public lifetimeRedemption;
    uint256 public lifetimeFeesCollected;
    
    // ============ EVENTS ============
    
    event BasketTokenAdded(
        address indexed tokenAddress,
        uint256 targetWeightBps,
        string tokenType,
        string tld
    );
    
    event BasketTokenRemoved(
        address indexed tokenAddress,
        string reason
    );
    
    event BasketRebalanced(
        uint256 timestamp,
        uint256 navBefore,
        uint256 navAfter,
        address rebalancer
    );
    
    event ETFIssued(
        address indexed user,
        uint256 etfAmount,
        uint256 usdValue,
        uint256 navPerShare,
        uint256 timestamp
    );
    
    event ETFRedeemed(
        address indexed user,
        uint256 etfAmount,
        uint256 usdValue,
        uint256 navPerShare,
        uint256 timestamp
    );
    
    event NAVUpdated(
        uint256 timestamp,
        uint256 navPerShare,
        uint256 totalNetAssets
    );
    
    event FeeCollected(
        address indexed payer,
        uint256 feeAmount,
        string feeType
    );
    
    // ============ CONSTRUCTOR ============
    
    constructor(
        string memory _name,
        string memory _symbol,
        string memory _etfCode,
        string memory _strategy,
        address _rootCompliance,
        address _tldAuthority,
        address _priceOracle,
        address _fundManager
    ) ERC20(_name, _symbol) {
        require(bytes(_etfCode).length > 0, "Invalid ETF code");
        require(_rootCompliance != address(0), "Invalid root compliance");
        require(_tldAuthority != address(0), "Invalid TLD authority");
        require(_priceOracle != address(0), "Invalid price oracle");
        require(_fundManager != address(0), "Invalid fund manager");
        
        etfCode = _etfCode;
        strategy = _strategy;
        
        rootCompliance = IRootComplianceRegistry(_rootCompliance);
        tldAuthority = ITLDAuthority(_tldAuthority);
        priceOracle = IPriceOracle(_priceOracle);
        
        _grantRole(DEFAULT_ADMIN_ROLE, msg.sender);
        _grantRole(FUND_MANAGER_ROLE, _fundManager);
        
        // Default settings
        issuanceEnabled = false;      // Must be explicitly enabled
        redemptionEnabled = false;
        minIssuanceAmount = 100 * 1e6;    // $100 minimum
        minRedemptionAmount = 100 * 1e6;
        
        managementFeeBps = 50;        // 0.5% annual
        issuanceFeeBps = 10;          // 0.1%
        redemptionFeeBps = 10;        // 0.1%
        feeRecipient = msg.sender;
        
        rebalanceRule = RebalanceRule({
            maxDriftBps: 500,         // 5% max drift
            rebalanceFrequency: 7 days,
            lastRebalanceTime: block.timestamp,
            autoRebalanceEnabled: false
        });
    }
    
    // ============ BASKET MANAGEMENT ============
    
    /**
     * @notice Add token to basket
     */
    function addBasketToken(
        address _tokenAddress,
        uint256 _targetWeightBps,
        uint256 _minWeightBps,
        uint256 _maxWeightBps,
        string calldata _tokenType,
        string calldata _tld
    ) external onlyRole(FUND_MANAGER_ROLE) {
        require(_tokenAddress != address(0), "Invalid token");
        require(tokenIndex[_tokenAddress] == 0, "Token already in basket");
        require(_targetWeightBps > 0 && _targetWeightBps <= 10000, "Invalid target weight");
        require(_minWeightBps <= _targetWeightBps, "Min > target");
        require(_maxWeightBps >= _targetWeightBps, "Max < target");
        
        // Calculate total weight
        uint256 totalWeight = _targetWeightBps;
        for (uint256 i = 0; i < basket.length; i++) {
            if (basket[i].active) {
                totalWeight += basket[i].targetWeightBps;
            }
        }
        require(totalWeight <= 10000, "Total weight > 100%");
        
        basket.push(BasketEntry({
            tokenAddress: _tokenAddress,
            targetWeightBps: _targetWeightBps,
            minWeightBps: _minWeightBps,
            maxWeightBps: _maxWeightBps,
            tokenType: _tokenType,
            tld: _tld,
            active: true
        }));
        
        tokenIndex[_tokenAddress] = basket.length; // Store index + 1
        
        // Add TLD if not already tracked
        bool tldExists = false;
        for (uint256 i = 0; i < associatedTLDs.length; i++) {
            if (keccak256(bytes(associatedTLDs[i])) == keccak256(bytes(_tld))) {
                tldExists = true;
                break;
            }
        }
        if (!tldExists && bytes(_tld).length > 0) {
            associatedTLDs.push(_tld);
        }
        
        emit BasketTokenAdded(_tokenAddress, _targetWeightBps, _tokenType, _tld);
    }
    
    /**
     * @notice Remove token from basket
     */
    function removeBasketToken(
        address _tokenAddress,
        string calldata _reason
    ) external onlyRole(FUND_MANAGER_ROLE) {
        uint256 idx = tokenIndex[_tokenAddress];
        require(idx > 0, "Token not in basket");
        
        basket[idx - 1].active = false;
        
        emit BasketTokenRemoved(_tokenAddress, _reason);
    }
    
    /**
     * @notice Update token target weight
     */
    function updateTargetWeight(
        address _tokenAddress,
        uint256 _newTargetWeightBps
    ) external onlyRole(FUND_MANAGER_ROLE) {
        uint256 idx = tokenIndex[_tokenAddress];
        require(idx > 0, "Token not in basket");
        require(_newTargetWeightBps > 0 && _newTargetWeightBps <= 10000, "Invalid weight");
        
        BasketEntry storage entry = basket[idx - 1];
        require(entry.active, "Token not active");
        
        // Recalculate total weight
        uint256 totalWeight = _newTargetWeightBps;
        for (uint256 i = 0; i < basket.length; i++) {
            if (i != idx - 1 && basket[i].active) {
                totalWeight += basket[i].targetWeightBps;
            }
        }
        require(totalWeight <= 10000, "Total weight > 100%");
        
        entry.targetWeightBps = _newTargetWeightBps;
    }
    
    // ============ NAV CALCULATION ============
    
    /**
     * @notice Calculate total net assets (all holdings valued in USD)
     */
    function calculateTotalNetAssets() public view returns (uint256 totalUSD) {
        totalUSD = 0;
        
        for (uint256 i = 0; i < basket.length; i++) {
            if (basket[i].active) {
                address token = basket[i].tokenAddress;
                uint256 balance = holdings[token];
                
                if (balance > 0) {
                    uint256 price = priceOracle.getPrice(token); // USD with 6 decimals
                    totalUSD += (balance * price) / 1e18; // Assuming 18 decimal tokens
                }
            }
        }
        
        return totalUSD;
    }
    
    /**
     * @notice Calculate NAV per share
     */
    function navPerShare() public view returns (uint256) {
        uint256 supply = totalSupply();
        if (supply == 0) return 1e6; // $1.00 initially
        
        uint256 totalAssets = calculateTotalNetAssets();
        return (totalAssets * 1e18) / supply; // Result has 6 decimals (USD)
    }
    
    /**
     * @notice Update NAV snapshot
     */
    function updateNAV() external returns (uint256 nav) {
        nav = navPerShare();
        uint256 totalAssets = calculateTotalNetAssets();
        
        navHistory.push(NAVSnapshot({
            timestamp: block.timestamp,
            navPerShare: nav,
            totalNetAssets: totalAssets,
            recorder: msg.sender
        }));
        
        lastNAVUpdate = block.timestamp;
        
        emit NAVUpdated(block.timestamp, nav, totalAssets);
        
        return nav;
    }
    
    // ============ REBALANCING ============
    
    /**
     * @notice Check if rebalance is needed
     */
    function needsRebalance() public view returns (bool) {
        uint256 totalAssets = calculateTotalNetAssets();
        if (totalAssets == 0) return false;
        
        for (uint256 i = 0; i < basket.length; i++) {
            if (basket[i].active) {
                address token = basket[i].tokenAddress;
                uint256 balance = holdings[token];
                
                if (balance > 0) {
                    uint256 price = priceOracle.getPrice(token);
                    uint256 tokenValueUSD = (balance * price) / 1e18;
                    uint256 currentWeightBps = (tokenValueUSD * 10000) / totalAssets;
                    
                    // Check if outside drift bounds
                    if (currentWeightBps < basket[i].minWeightBps ||
                        currentWeightBps > basket[i].maxWeightBps) {
                        return true;
                    }
                }
            }
        }
        
        return false;
    }
    
    /**
     * @notice Rebalance basket to target weights
     * @dev This is a simplified version - production would need DEX/swap integration
     */
    function rebalance() external onlyRole(REBALANCER_ROLE) nonReentrant {
        require(
            block.timestamp >= rebalanceRule.lastRebalanceTime + rebalanceRule.rebalanceFrequency,
            "Rebalance frequency not met"
        );
        
        uint256 navBefore = navPerShare();
        
        // [Rebalancing logic would go here]
        // In production:
        // 1. Calculate current weights
        // 2. Calculate required swaps to reach target weights
        // 3. Execute swaps via DEX/RFQ
        // 4. Update holdings
        
        rebalanceRule.lastRebalanceTime = block.timestamp;
        
        uint256 navAfter = navPerShare();
        
        emit BasketRebalanced(block.timestamp, navBefore, navAfter, msg.sender);
    }
    
    // ============ ISSUANCE (CREATION) ============
    
    /**
     * @notice Issue new ETF tokens (mint)
     * @dev User provides UNYUSD, receives ETF tokens at current NAV
     */
    function issue(
        uint256 _usdAmount
    ) external nonReentrant returns (uint256 etfAmount) {
        require(issuanceEnabled, "Issuance disabled");
        require(_usdAmount >= minIssuanceAmount, "Below minimum issuance");
        
        // Check compliance
        require(
            rootCompliance.checkCompliance(msg.sender, "ISSUE_ETF"),
            "Root compliance failed"
        );
        
        // Check TLD compliance for all associated TLDs
        for (uint256 i = 0; i < associatedTLDs.length; i++) {
            require(
                tldAuthority.checkHierarchicalCompliance(msg.sender, associatedTLDs[i]),
                "TLD compliance failed"
            );
        }
        
        // Calculate issuance fee
        uint256 feeAmount = (_usdAmount * issuanceFeeBps) / 10000;
        uint256 netAmount = _usdAmount - feeAmount;
        
        // Calculate ETF tokens to mint (based on current NAV)
        uint256 nav = navPerShare();
        etfAmount = (netAmount * 1e18) / nav; // ETF has 18 decimals
        
        // [In production: would accept UNYUSD and buy basket tokens]
        // For now, just mint ETF tokens
        
        _mint(msg.sender, etfAmount);
        lifetimeIssuance += _usdAmount;
        
        // Collect fee
        if (feeAmount > 0) {
            lifetimeFeesCollected += feeAmount;
            emit FeeCollected(msg.sender, feeAmount, "issuance");
        }
        
        emit ETFIssued(msg.sender, etfAmount, netAmount, nav, block.timestamp);
        
        return etfAmount;
    }
    
    // ============ REDEMPTION ============
    
    /**
     * @notice Redeem ETF tokens for underlying basket (or UNYUSD equivalent)
     */
    function redeem(
        uint256 _etfAmount
    ) external nonReentrant returns (uint256 usdValue) {
        require(redemptionEnabled, "Redemption disabled");
        require(balanceOf(msg.sender) >= _etfAmount, "Insufficient balance");
        
        // Calculate USD value
        uint256 nav = navPerShare();
        usdValue = (_etfAmount * nav) / 1e18;
        
        require(usdValue >= minRedemptionAmount, "Below minimum redemption");
        
        // Check compliance
        require(
            rootCompliance.checkCompliance(msg.sender, "REDEEM_ETF"),
            "Root compliance failed"
        );
        
        // Calculate redemption fee
        uint256 feeAmount = (usdValue * redemptionFeeBps) / 10000;
        uint256 netAmount = usdValue - feeAmount;
        
        // Burn ETF tokens
        _burn(msg.sender, _etfAmount);
        lifetimeRedemption += usdValue;
        
        // [In production: would sell basket tokens and return UNYUSD]
        
        // Collect fee
        if (feeAmount > 0) {
            lifetimeFeesCollected += feeAmount;
            emit FeeCollected(msg.sender, feeAmount, "redemption");
        }
        
        emit ETFRedeemed(msg.sender, _etfAmount, netAmount, nav, block.timestamp);
        
        return netAmount;
    }
    
    // ============ ADMIN FUNCTIONS ============
    
    function setIssuanceEnabled(bool _enabled) external onlyRole(FUND_MANAGER_ROLE) {
        issuanceEnabled = _enabled;
    }
    
    function setRedemptionEnabled(bool _enabled) external onlyRole(FUND_MANAGER_ROLE) {
        redemptionEnabled = _enabled;
    }
    
    function setMinIssuanceAmount(uint256 _amount) external onlyRole(FUND_MANAGER_ROLE) {
        minIssuanceAmount = _amount;
    }
    
    function setMinRedemptionAmount(uint256 _amount) external onlyRole(FUND_MANAGER_ROLE) {
        minRedemptionAmount = _amount;
    }
    
    function setManagementFee(uint256 _feeBps) external onlyRole(FUND_MANAGER_ROLE) {
        require(_feeBps <= 500, "Fee too high"); // Max 5%
        managementFeeBps = _feeBps;
    }
    
    function setIssuanceFee(uint256 _feeBps) external onlyRole(FUND_MANAGER_ROLE) {
        require(_feeBps <= 100, "Fee too high"); // Max 1%
        issuanceFeeBps = _feeBps;
    }
    
    function setRedemptionFee(uint256 _feeBps) external onlyRole(FUND_MANAGER_ROLE) {
        require(_feeBps <= 100, "Fee too high"); // Max 1%
        redemptionFeeBps = _feeBps;
    }
    
    function setFeeRecipient(address _recipient) external onlyRole(FUND_MANAGER_ROLE) {
        require(_recipient != address(0), "Invalid recipient");
        feeRecipient = _recipient;
    }
    
    // ============ VIEW FUNCTIONS ============
    
    function getBasket() external view returns (BasketEntry[] memory) {
        return basket;
    }
    
    function getActiveBasket() external view returns (BasketEntry[] memory) {
        uint256 activeCount = 0;
        for (uint256 i = 0; i < basket.length; i++) {
            if (basket[i].active) activeCount++;
        }
        
        BasketEntry[] memory active = new BasketEntry[](activeCount);
        uint256 idx = 0;
        for (uint256 i = 0; i < basket.length; i++) {
            if (basket[i].active) {
                active[idx] = basket[i];
                idx++;
            }
        }
        
        return active;
    }
    
    function getNAVHistory() external view returns (NAVSnapshot[] memory) {
        return navHistory;
    }
    
    function getAssociatedTLDs() external view returns (string[] memory) {
        return associatedTLDs;
    }
    
    function getTotalNetAssets() external view returns (uint256) {
        return calculateTotalNetAssets();
    }
}
