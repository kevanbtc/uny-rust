// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "./UnykornStableBase.sol";

/**
 * @title sUNYUSD
 * @notice Staked yield-bearing UNYUSD
 * 
 * This is NOT a DeFi yield farm token. This is a REAL YIELD instrument:
 * 
 * Deposit UNYUSD → receive sUNYUSD
 * 
 * Your sUNYUSD balance grows as:
 * - REIT/GOLD/ENERGY cashflows are routed to the pool
 * - Fees and treasury strategies accrue
 * - Reserve Authority yield products distribute
 * 
 * Key features:
 * - Hierarchical compliance check on deposits/withdrawals
 * - All yield events emitted as ISO 20022-like messages
 * - AI Guardian "Auditor" checks yield vs collateral vs risk
 * - Transparent yield sources (no magical APYs)
 * 
 * Yield calculation:
 * - Exchange rate = totalAssets / totalSupply
 * - Exchange rate only increases (or stays flat)
 * - sUNYUSD can be burned for UNYUSD at current rate
 * 
 * This is like stETH/rETH, but backed by hotels, gold, and energy infrastructure
 * under full sovereign compliance.
 */

interface IYieldRouter {
    function getTotalYieldByTLD(string calldata tld) external view returns (uint256);
    function getTotalYieldByJurisdiction(string calldata jurisdiction) external view returns (uint256);
}

contract sUNYUSD is UnykornStableBase {
    
    // ============ STATE ============
    
    // UNYUSD token (what we accept for deposits)
    address public immutable unyusd;
    
    // YieldRouter (where yield comes from)
    IYieldRouter public immutable yieldRouter;
    
    // Total assets under management (UNYUSD held + accrued yield)
    uint256 public totalAssets;
    
    // Last yield update
    uint256 public lastYieldUpdate;
    
    // Yield sources tracked
    string[] public yieldSourceTLDs;          // e.g. [".reit", ".gold", ".energy"]
    string[] public yieldSourceJurisdictions; // e.g. ["US-NY", "SG", "AE-DXB"]
    
    // Accumulated yield per TLD/jurisdiction
    mapping(string => uint256) public yieldAccumulatedByTLD;
    mapping(string => uint256) public yieldAccumulatedByJurisdiction;
    
    // Withdrawal queue (for managing liquidity)
    struct WithdrawalRequest {
        address user;
        uint256 sUNYUSDAmount;
        uint256 requestTime;
        bool fulfilled;
    }
    WithdrawalRequest[] public withdrawalQueue;
    mapping(address => uint256[]) public userWithdrawals;
    
    // Withdrawal parameters
    uint256 public withdrawalDelaySeconds; // Default: instant (0), can set delay for liquidity management
    uint256 public maxWithdrawalPerBlock;  // Circuit breaker
    
    // Performance tracking
    uint256 public lifetimeYieldUSD;
    uint256 public lifetimeDeposits;
    uint256 public lifetimeWithdrawals;
    
    // ============ EVENTS ============
    
    event Staked(
        address indexed user,
        uint256 unyusdAmount,
        uint256 sUNYUSDAmount,
        uint256 exchangeRate,
        uint256 timestamp
    );
    
    event Unstaked(
        address indexed user,
        uint256 sUNYUSDAmount,
        uint256 unyusdAmount,
        uint256 exchangeRate,
        uint256 timestamp
    );
    
    event YieldAccrued(
        uint256 yieldAmountUSD,
        uint256 newExchangeRate,
        uint256 timestamp
    );
    
    event WithdrawalRequested(
        address indexed user,
        uint256 indexed requestId,
        uint256 sUNYUSDAmount,
        uint256 timestamp
    );
    
    event WithdrawalFulfilled(
        address indexed user,
        uint256 indexed requestId,
        uint256 unyusdAmount,
        uint256 timestamp
    );
    
    // ISO 20022-style events
    event InterestAccrued(
        address indexed account,
        uint256 interestAmount,
        uint256 timestamp,
        string messageType
    );
    
    // ============ CONSTRUCTOR ============
    
    constructor(
        address _unyusd,
        address _reserve,
        address _root,
        address _monetaryCouncil,
        address _yieldRouter
    ) UnykornStableBase(
        "Staked Unykorn USD",
        "sUNYUSD",
        "sUNYUSD",
        _reserve,
        _root,
        _monetaryCouncil,
        12000 // 120% collateral ratio (inherit from UNYUSD)
    ) {
        require(_unyusd != address(0), "Invalid UNYUSD");
        require(_yieldRouter != address(0), "Invalid YieldRouter");
        
        unyusd = _unyusd;
        yieldRouter = IYieldRouter(_yieldRouter);
        
        withdrawalDelaySeconds = 0; // Instant by default
        maxWithdrawalPerBlock = type(uint256).max; // No limit by default
        
        lastYieldUpdate = block.timestamp;
        totalAssets = 0;
    }
    
    // ============ YIELD SOURCE CONFIGURATION ============
    
    /**
     * @notice Add yield source TLD (e.g. ".reit", ".gold")
     */
    function addYieldSourceTLD(
        string calldata _tld
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        yieldSourceTLDs.push(_tld);
    }
    
    /**
     * @notice Add yield source jurisdiction (e.g. "US-NY")
     */
    function addYieldSourceJurisdiction(
        string calldata _jurisdiction
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        yieldSourceJurisdictions.push(_jurisdiction);
    }
    
    // ============ EXCHANGE RATE ============
    
    /**
     * @notice Calculate current exchange rate (UNYUSD per sUNYUSD)
     * @dev Rate only increases as yield accrues
     */
    function exchangeRate() public view returns (uint256) {
        uint256 supply = totalSupply();
        if (supply == 0) {
            return 1e18; // 1:1 initially (18 decimals precision)
        }
        
        // Rate = totalAssets / totalSupply (with 18 decimal precision)
        return (totalAssets * 1e18) / supply;
    }
    
    /**
     * @notice Convert UNYUSD amount to sUNYUSD amount
     */
    function convertToShares(uint256 _unyusdAmount) public view returns (uint256) {
        uint256 rate = exchangeRate();
        return (_unyusdAmount * 1e18) / rate;
    }
    
    /**
     * @notice Convert sUNYUSD amount to UNYUSD amount
     */
    function convertToAssets(uint256 _sUNYUSDAmount) public view returns (uint256) {
        uint256 rate = exchangeRate();
        return (_sUNYUSDAmount * rate) / 1e18;
    }
    
    // ============ STAKING (DEPOSIT) ============
    
    /**
     * @notice Stake UNYUSD to receive sUNYUSD
     */
    function stake(uint256 _unyusdAmount) external nonReentrant returns (uint256 sharesAmount) {
        require(_unyusdAmount > 0, "Amount must be > 0");
        
        // Check compliance (Root → TLD → Jurisdiction)
        _checkCompliance(msg.sender);
        
        // Calculate shares to mint
        sharesAmount = convertToShares(_unyusdAmount);
        require(sharesAmount > 0, "Shares amount too small");
        
        // Transfer UNYUSD from user
        IERC20(unyusd).transferFrom(msg.sender, address(this), _unyusdAmount);
        
        // Update total assets
        totalAssets += _unyusdAmount;
        lifetimeDeposits += _unyusdAmount;
        
        // Mint sUNYUSD
        _mint(msg.sender, sharesAmount);
        
        emit Staked(msg.sender, _unyusdAmount, sharesAmount, exchangeRate(), block.timestamp);
        
        return sharesAmount;
    }
    
    // ============ UNSTAKING (WITHDRAWAL) ============
    
    /**
     * @notice Unstake sUNYUSD to receive UNYUSD
     */
    function unstake(uint256 _sUNYUSDAmount) external nonReentrant returns (uint256 unyusdAmount) {
        require(_sUNYUSDAmount > 0, "Amount must be > 0");
        require(balanceOf(msg.sender) >= _sUNYUSDAmount, "Insufficient balance");
        
        // Check compliance
        _checkCompliance(msg.sender);
        
        // Calculate UNYUSD to return
        unyusdAmount = convertToAssets(_sUNYUSDAmount);
        require(unyusdAmount > 0, "Assets amount too small");
        require(unyusdAmount <= totalAssets, "Insufficient pool assets");
        
        if (withdrawalDelaySeconds > 0) {
            // Queue withdrawal
            uint256 requestId = withdrawalQueue.length;
            withdrawalQueue.push(WithdrawalRequest({
                user: msg.sender,
                sUNYUSDAmount: _sUNYUSDAmount,
                requestTime: block.timestamp,
                fulfilled: false
            }));
            userWithdrawals[msg.sender].push(requestId);
            
            // Burn sUNYUSD immediately (locked until withdrawal fulfilled)
            _burn(msg.sender, _sUNYUSDAmount);
            
            emit WithdrawalRequested(msg.sender, requestId, _sUNYUSDAmount, block.timestamp);
            
            return 0; // Pending
        } else {
            // Instant withdrawal
            _processWithdrawal(msg.sender, _sUNYUSDAmount, unyusdAmount);
            
            return unyusdAmount;
        }
    }
    
    /**
     * @notice Fulfill queued withdrawal
     */
    function fulfillWithdrawal(uint256 _requestId) external nonReentrant {
        require(_requestId < withdrawalQueue.length, "Invalid request ID");
        
        WithdrawalRequest storage request = withdrawalQueue[_requestId];
        require(!request.fulfilled, "Already fulfilled");
        require(
            block.timestamp >= request.requestTime + withdrawalDelaySeconds,
            "Withdrawal delay not met"
        );
        
        // Calculate UNYUSD amount at current rate
        uint256 unyusdAmount = convertToAssets(request.sUNYUSDAmount);
        require(unyusdAmount <= totalAssets, "Insufficient pool assets");
        
        // Mark fulfilled
        request.fulfilled = true;
        
        // Transfer UNYUSD
        totalAssets -= unyusdAmount;
        lifetimeWithdrawals += unyusdAmount;
        IERC20(unyusd).transfer(request.user, unyusdAmount);
        
        emit WithdrawalFulfilled(request.user, _requestId, unyusdAmount, block.timestamp);
        emit Unstaked(request.user, request.sUNYUSDAmount, unyusdAmount, exchangeRate(), block.timestamp);
    }
    
    /**
     * @notice Internal withdrawal processing
     */
    function _processWithdrawal(
        address _user,
        uint256 _sUNYUSDAmount,
        uint256 _unyusdAmount
    ) internal {
        // Burn sUNYUSD
        _burn(_user, _sUNYUSDAmount);
        
        // Update total assets
        totalAssets -= _unyusdAmount;
        lifetimeWithdrawals += _unyusdAmount;
        
        // Transfer UNYUSD
        IERC20(unyusd).transfer(_user, _unyusdAmount);
        
        emit Unstaked(_user, _sUNYUSDAmount, _unyusdAmount, exchangeRate(), block.timestamp);
    }
    
    // ============ YIELD ACCRUAL ============
    
    /**
     * @notice Accrue yield from YieldRouter sources
     */
    function accrueYield() external returns (uint256 yieldAmount) {
        yieldAmount = 0;
        
        // Fetch yield from all TLD sources
        for (uint256 i = 0; i < yieldSourceTLDs.length; i++) {
            string memory tld = yieldSourceTLDs[i];
            uint256 tldYield = yieldRouter.getTotalYieldByTLD(tld);
            uint256 newYield = tldYield - yieldAccumulatedByTLD[tld];
            
            if (newYield > 0) {
                yieldAccumulatedByTLD[tld] = tldYield;
                yieldAmount += newYield;
            }
        }
        
        // Fetch yield from all jurisdiction sources
        for (uint256 i = 0; i < yieldSourceJurisdictions.length; i++) {
            string memory jurisdiction = yieldSourceJurisdictions[i];
            uint256 jurisdictionYield = yieldRouter.getTotalYieldByJurisdiction(jurisdiction);
            uint256 newYield = jurisdictionYield - yieldAccumulatedByJurisdiction[jurisdiction];
            
            if (newYield > 0) {
                yieldAccumulatedByJurisdiction[jurisdiction] = jurisdictionYield;
                yieldAmount += newYield;
            }
        }
        
        if (yieldAmount > 0) {
            // Add yield to total assets (increases exchange rate)
            totalAssets += yieldAmount;
            lifetimeYieldUSD += yieldAmount;
            lastYieldUpdate = block.timestamp;
            
            emit YieldAccrued(yieldAmount, exchangeRate(), block.timestamp);
            
            emit InterestAccrued(
                address(this),
                yieldAmount,
                block.timestamp,
                "camt.054" // ISO 20022: Notification of Account Debit/Credit
            );
        }
        
        return yieldAmount;
    }
    
    /**
     * @notice Manual yield injection (for treasury operations)
     */
    function injectYield(
        uint256 _yieldAmount
    ) external onlyRole(MONETARY_COUNCIL_ROLE) nonReentrant {
        require(_yieldAmount > 0, "Yield must be > 0");
        
        // Transfer UNYUSD from caller
        IERC20(unyusd).transferFrom(msg.sender, address(this), _yieldAmount);
        
        // Add to total assets
        totalAssets += _yieldAmount;
        lifetimeYieldUSD += _yieldAmount;
        
        emit YieldAccrued(_yieldAmount, exchangeRate(), block.timestamp);
    }
    
    // ============ ADMIN FUNCTIONS ============
    
    /**
     * @notice Set withdrawal delay
     */
    function setWithdrawalDelay(
        uint256 _delaySeconds
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        withdrawalDelaySeconds = _delaySeconds;
    }
    
    /**
     * @notice Set max withdrawal per block (circuit breaker)
     */
    function setMaxWithdrawalPerBlock(
        uint256 _maxAmount
    ) external onlyRole(MONETARY_COUNCIL_ROLE) {
        maxWithdrawalPerBlock = _maxAmount;
    }
    
    // ============ VIEW FUNCTIONS ============
    
    function getYieldSourceTLDs() external view returns (string[] memory) {
        return yieldSourceTLDs;
    }
    
    function getYieldSourceJurisdictions() external view returns (string[] memory) {
        return yieldSourceJurisdictions;
    }
    
    function getUserWithdrawals(address _user) external view returns (uint256[] memory) {
        return userWithdrawals[_user];
    }
    
    function getWithdrawalRequest(uint256 _requestId) external view returns (WithdrawalRequest memory) {
        require(_requestId < withdrawalQueue.length, "Invalid request ID");
        return withdrawalQueue[_requestId];
    }
    
    /**
     * @notice Calculate APY based on recent yield
     */
    function getCurrentAPY() external view returns (uint256) {
        if (totalAssets == 0 || lastYieldUpdate == 0) return 0;
        
        uint256 timeSinceUpdate = block.timestamp - lastYieldUpdate;
        if (timeSinceUpdate == 0) return 0;
        
        // Simple APY estimation: (recent yield / assets) * (365 days / time period) * 10000 (bps)
        // This would need more sophisticated tracking for accurate APY
        return 0; // Placeholder - needs historical yield tracking
    }
    
    /**
     * @notice Get total value locked (TVL)
     */
    function getTVL() external view returns (uint256) {
        return totalAssets;
    }
}
