// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title CreditLedger
 * @notice On-chain HandshakeCredits with 18-month lock and HSK conversion
 * @dev Integrates with Stripe webhook for credit purchases
 */
contract CreditLedger is Ownable, ReentrancyGuard {
    
    // ============ Structs ============
    
    struct CreditBalance {
        uint256 totalCredits;
        uint256 consumedCredits;
        uint256 availableCredits;
        uint256 purchaseDate;
        uint256 conversionEligibleAt;
        bool convertedToHSK;
    }
    
    struct CreditTransaction {
        uint256 txId;
        address owner;
        TransactionType txType;
        uint256 amountCredits;
        string service;
        string referenceId;
        uint256 timestamp;
    }
    
    enum TransactionType {
        Purchase,
        Consumption,
        Refund,
        Conversion,
        AdminMint
    }
    
    // ============ State Variables ============
    
    mapping(address => CreditBalance) public balances;
    mapping(address => CreditTransaction[]) public transactions;
    
    uint256 public totalCreditsMinted;
    uint256 public totalCreditsConsumed;
    uint256 private txIdCounter;
    
    uint256 public constant CONVERSION_LOCK_PERIOD = 548 days; // 18 months
    uint256 public constant CREDITS_PER_USD = 100; // 1 credit = $0.01
    
    address public affiliateEngine;
    address public hskToken;
    
    mapping(address => bool) public authorizedConsumers; // TLDRegistry, RWA, PoF, etc.
    
    // Service pricing (in credits)
    mapping(string => uint256) public serviceRates;
    
    // ============ Events ============
    
    event CreditsPurchased(address indexed owner, uint256 amount, uint256 bonusPercent, string paymentRef);
    event CreditsConsumed(address indexed owner, uint256 amount, string service, string referenceId);
    event CreditsConverted(address indexed owner, uint256 credits, uint256 hskAmount);
    event ServiceRateUpdated(string service, uint256 oldRate, uint256 newRate);
    
    // ============ Constructor ============
    
    constructor(address _affiliateEngine) Ownable(msg.sender) {
        affiliateEngine = _affiliateEngine;
        authorizedConsumers[msg.sender] = true;
        
        // Initialize service rates
        serviceRates["tld_standard"] = 49900;      // $499
        serviceRates["tld_professional"] = 299900; // $2,999
        serviceRates["tld_premium"] = 999900;      // $9,999
        serviceRates["subdomain"] = 999;           // $9.99
        serviceRates["rwa_mint"] = 4900;           // $49
        serviceRates["pof_generate"] = 4900;       // $49
        serviceRates["notary_basic"] = 900;        // $9
        serviceRates["ip_basic"] = 999;            // $9.99
    }
    
    // ============ Modifiers ============
    
    modifier onlyAuthorized() {
        require(authorizedConsumers[msg.sender], "Not authorized");
        _;
    }
    
    // ============ Main Functions ============
    
    /**
     * @notice Purchase credits (called by backend after Stripe payment)
     * @param owner Recipient vault address
     * @param amountUsd Purchase amount in USD (e.g., 5000 for $5,000)
     * @param paymentReference Stripe payment intent ID
     * @param referrer Optional affiliate referrer
     */
    function purchaseCredits(
        address owner,
        uint256 amountUsd,
        string memory paymentReference,
        address referrer
    ) external onlyAuthorized {
        require(owner != address(0), "Invalid owner");
        require(amountUsd >= 500 && amountUsd <= 100000, "Amount must be $500-$100K");
        
        // Calculate base credits
        uint256 baseCredits = amountUsd * CREDITS_PER_USD;
        
        // Calculate bonus based on tier
        uint256 bonusPercent = _calculateBonus(amountUsd);
        uint256 bonusCredits = (baseCredits * bonusPercent) / 100;
        uint256 totalCredits = baseCredits + bonusCredits;
        
        // Update balance
        CreditBalance storage balance = balances[owner];
        
        if (balance.purchaseDate == 0) {
            // First purchase
            balance.purchaseDate = block.timestamp;
            balance.conversionEligibleAt = block.timestamp + CONVERSION_LOCK_PERIOD;
        }
        
        balance.totalCredits += totalCredits;
        balance.availableCredits += totalCredits;
        
        totalCreditsMinted += totalCredits;
        
        // Record transaction
        _recordTransaction(
            owner,
            TransactionType.Purchase,
            totalCredits,
            "",
            paymentReference
        );
        
        // Handle affiliate payout (if backend hasn't already)
        if (referrer != address(0) && affiliateEngine != address(0)) {
            // Note: Actual payout happens via Stripe webhook calling affiliate engine
        }
        
        emit CreditsPurchased(owner, totalCredits, bonusPercent, paymentReference);
    }
    
    /**
     * @notice Consume credits for a service
     * @param owner Credit owner
     * @param amount Credits to consume
     * @param service Service name
     * @param referenceId Transaction reference
     */
    function consumeCredits(
        address owner,
        uint256 amount,
        string memory service,
        string memory referenceId
    ) external onlyAuthorized {
        CreditBalance storage balance = balances[owner];
        require(balance.availableCredits >= amount, "Insufficient credits");
        
        balance.availableCredits -= amount;
        balance.consumedCredits += amount;
        
        totalCreditsConsumed += amount;
        
        _recordTransaction(
            owner,
            TransactionType.Consumption,
            amount,
            service,
            referenceId
        );
        
        emit CreditsConsumed(owner, amount, service, referenceId);
    }
    
    /**
     * @notice Convert credits to HSK tokens (after 18-month lock)
     * @param hskPriceUsd Current HSK price from oracle (e.g., 10 for $0.10)
     */
    function convertToHSK(uint256 hskPriceUsd) external nonReentrant {
        CreditBalance storage balance = balances[msg.sender];
        
        require(balance.totalCredits > 0, "No credits to convert");
        require(block.timestamp >= balance.conversionEligibleAt, "Conversion locked");
        require(!balance.convertedToHSK, "Already converted");
        require(hskToken != address(0), "HSK token not set");
        require(hskPriceUsd > 0, "Invalid HSK price");
        
        // Calculate HSK tokens: (credits / 100) / hskPrice
        // Example: 1M credits = $10,000, HSK = $0.10 → 100,000 HSK tokens
        uint256 creditValueUsd = balance.availableCredits / CREDITS_PER_USD;
        uint256 hskAmount = (creditValueUsd * 100) / hskPriceUsd; // *100 for decimals
        
        balance.convertedToHSK = true;
        balance.availableCredits = 0;
        
        _recordTransaction(
            msg.sender,
            TransactionType.Conversion,
            balance.totalCredits,
            "HSK_CONVERSION",
            ""
        );
        
        // Mint HSK tokens (requires HSK contract implementation)
        // IHSKToken(hskToken).mint(msg.sender, hskAmount);
        
        emit CreditsConverted(msg.sender, balance.totalCredits, hskAmount);
    }
    
    /**
     * @notice Admin mint credits (for testing, bonuses, etc.)
     * @param owner Recipient
     * @param amount Credits to mint
     */
    function adminMint(address owner, uint256 amount, string memory reason) external onlyOwner {
        require(owner != address(0), "Invalid owner");
        
        CreditBalance storage balance = balances[owner];
        
        if (balance.purchaseDate == 0) {
            balance.purchaseDate = block.timestamp;
            balance.conversionEligibleAt = block.timestamp + CONVERSION_LOCK_PERIOD;
        }
        
        balance.totalCredits += amount;
        balance.availableCredits += amount;
        totalCreditsMinted += amount;
        
        _recordTransaction(owner, TransactionType.AdminMint, amount, reason, "ADMIN");
    }
    
    // ============ Internal Functions ============
    
    function _calculateBonus(uint256 amountUsd) internal pure returns (uint256) {
        if (amountUsd >= 50000) return 20;      // $50K+: 20%
        if (amountUsd >= 25000) return 15;      // $25K-$49K: 15%
        if (amountUsd >= 5000) return 10;       // $5K-$24K: 10%
        if (amountUsd >= 1500) return 5;        // $1.5K-$4.9K: 5%
        return 0;                               // $500-$1.4K: 0%
    }
    
    function _recordTransaction(
        address owner,
        TransactionType txType,
        uint256 amount,
        string memory service,
        string memory referenceId
    ) internal {
        uint256 txId = txIdCounter++;
        
        transactions[owner].push(CreditTransaction({
            txId: txId,
            owner: owner,
            txType: txType,
            amountCredits: amount,
            service: service,
            referenceId: referenceId,
            timestamp: block.timestamp
        }));
    }
    
    // ============ View Functions ============
    
    function getBalance(address owner) external view returns (CreditBalance memory) {
        return balances[owner];
    }
    
    function getTransactions(address owner) external view returns (CreditTransaction[] memory) {
        return transactions[owner];
    }
    
    function checkConversionEligibility(address owner) external view returns (bool, uint256) {
        CreditBalance memory balance = balances[owner];
        if (balance.convertedToHSK) return (false, 0);
        
        bool eligible = block.timestamp >= balance.conversionEligibleAt;
        uint256 daysRemaining = eligible ? 0 : (balance.conversionEligibleAt - block.timestamp) / 1 days;
        
        return (eligible, daysRemaining);
    }
    
    function getServiceRate(string memory service) external view returns (uint256) {
        return serviceRates[service];
    }
    
    // ============ Admin Functions ============
    
    function setAuthorizedConsumer(address consumer, bool authorized) external onlyOwner {
        authorizedConsumers[consumer] = authorized;
    }
    
    function setAffiliateEngine(address _affiliateEngine) external onlyOwner {
        affiliateEngine = _affiliateEngine;
    }
    
    function setHSKToken(address _hskToken) external onlyOwner {
        hskToken = _hskToken;
    }
    
    function updateServiceRate(string memory service, uint256 rate) external onlyOwner {
        uint256 oldRate = serviceRates[service];
        serviceRates[service] = rate;
        emit ServiceRateUpdated(service, oldRate, rate);
    }
}
