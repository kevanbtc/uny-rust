// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title AffiliateEngine
 * @notice 10-level affiliate payout system with 40% direct + overrides
 * @dev Handles referral tracking, payout calculation, and withdrawal
 */
contract AffiliateEngine is Ownable, ReentrancyGuard {
    
    // ============ Structs ============
    
    struct Affiliate {
        address affiliateAddress;
        address referrer;              // Who referred this affiliate
        uint256 level;                 // Level in tree (1-10)
        uint256 totalReferrals;        // Direct referrals count
        uint256 totalEarnings;         // All-time earnings
        uint256 pendingPayout;         // Available to withdraw
        uint256 joinedAt;              // Registration timestamp
        string rank;                   // Bronze, Silver, Gold, Diamond, Crown
    }
    
    struct Purchase {
        address buyer;
        address referrer;
        uint256 amount;
        string productType;            // TLD, Credits, RWA, Subdomain, etc.
        uint256 timestamp;
    }
    
    // ============ State Variables ============
    
    mapping(address => Affiliate) public affiliates;
    mapping(address => address[]) public referralTree; // address => direct referrals
    mapping(address => Purchase[]) public purchaseHistory;
    
    uint256 public totalAffiliates;
    uint256 public totalPayouts;
    
    // Payout percentages (in basis points, 10000 = 100%)
    uint256[10] public levelCommissions = [
        4000,  // Level 1: 40%
        1000,  // Level 2: 10%
        800,   // Level 3: 8%
        600,   // Level 4: 6%
        500,   // Level 5: 5%
        400,   // Level 6: 4%
        300,   // Level 7: 3%
        200,   // Level 8: 2%
        100,   // Level 9: 1%
        100    // Level 10: 1%
    ];
    
    // Rank thresholds (total volume)
    uint256 public constant SILVER_THRESHOLD = 10000 ether;   // $20K
    uint256 public constant GOLD_THRESHOLD = 50000 ether;     // $100K
    uint256 public constant DIAMOND_THRESHOLD = 100000 ether; // $200K
    uint256 public constant CROWN_THRESHOLD = 500000 ether;   // $1M
    
    mapping(address => bool) public authorizedCallers; // TLDRegistry, Credits, etc.
    
    // ============ Events ============
    
    event AffiliateRegistered(address indexed affiliate, address indexed referrer, uint256 level);
    event PurchaseRecorded(address indexed buyer, address indexed referrer, uint256 amount, string productType);
    event CommissionPaid(address indexed affiliate, uint256 amount, uint256 level);
    event PayoutWithdrawn(address indexed affiliate, uint256 amount);
    event RankUpgraded(address indexed affiliate, string oldRank, string newRank);
    
    // ============ Constructor ============
    
    constructor() Ownable(msg.sender) {
        authorizedCallers[msg.sender] = true;
    }
    
    // ============ Modifiers ============
    
    modifier onlyAuthorized() {
        require(authorizedCallers[msg.sender], "Not authorized");
        _;
    }
    
    // ============ Main Functions ============
    
    /**
     * @notice Register a new affiliate or update referrer relationship
     * @param affiliate The affiliate address
     * @param referrer Who referred them
     */
    function registerAffiliate(address affiliate, address referrer) external onlyAuthorized {
        require(affiliate != address(0), "Invalid affiliate");
        require(affiliate != referrer, "Cannot refer self");
        
        // If already registered, don't change referrer
        if (affiliates[affiliate].affiliateAddress != address(0)) {
            return;
        }
        
        // Calculate level (1 if no referrer, else referrer's level + 1, max 10)
        uint256 level = 1;
        if (referrer != address(0) && affiliates[referrer].affiliateAddress != address(0)) {
            level = affiliates[referrer].level + 1;
            if (level > 10) level = 10;
            
            // Add to referrer's tree
            referralTree[referrer].push(affiliate);
            affiliates[referrer].totalReferrals++;
        }
        
        affiliates[affiliate] = Affiliate({
            affiliateAddress: affiliate,
            referrer: referrer,
            level: level,
            totalReferrals: 0,
            totalEarnings: 0,
            pendingPayout: 0,
            joinedAt: block.timestamp,
            rank: "Bronze"
        });
        
        totalAffiliates++;
        
        emit AffiliateRegistered(affiliate, referrer, level);
    }
    
    /**
     * @notice Record a purchase and trigger affiliate payouts
     * @param buyer Who made the purchase
     * @param referrer Direct referrer (if any)
     * @param amount Purchase amount in wei
     * @param productType Type of product (TLD, Credits, etc.)
     */
    function registerPurchase(
        address buyer,
        address referrer,
        uint256 amount,
        string memory productType
    ) external payable onlyAuthorized {
        require(msg.value >= amount, "Insufficient payment for commissions");
        
        // Register buyer as affiliate if not already
        if (affiliates[buyer].affiliateAddress == address(0)) {
            registerAffiliate(buyer, referrer);
        }
        
        // Record purchase
        purchaseHistory[buyer].push(Purchase({
            buyer: buyer,
            referrer: referrer,
            amount: amount,
            productType: productType,
            timestamp: block.timestamp
        }));
        
        // Calculate and distribute commissions up the tree
        _distributeCommissions(buyer, amount);
        
        emit PurchaseRecorded(buyer, referrer, amount, productType);
    }
    
    /**
     * @notice Withdraw pending payouts
     */
    function withdraw() external nonReentrant {
        Affiliate storage affiliate = affiliates[msg.sender];
        require(affiliate.affiliateAddress != address(0), "Not registered");
        require(affiliate.pendingPayout > 0, "No pending payout");
        
        uint256 amount = affiliate.pendingPayout;
        affiliate.pendingPayout = 0;
        
        (bool success, ) = payable(msg.sender).call{value: amount}("");
        require(success, "Transfer failed");
        
        emit PayoutWithdrawn(msg.sender, amount);
    }
    
    // ============ Internal Functions ============
    
    /**
     * @notice Distribute commissions up the affiliate tree
     * @param buyer Starting point (buyer)
     * @param amount Purchase amount
     */
    function _distributeCommissions(address buyer, uint256 amount) internal {
        address currentAffiliate = affiliates[buyer].referrer;
        uint256 level = 0;
        
        while (currentAffiliate != address(0) && level < 10) {
            Affiliate storage affiliate = affiliates[currentAffiliate];
            
            // Calculate commission
            uint256 commission = (amount * levelCommissions[level]) / 10000;
            
            affiliate.pendingPayout += commission;
            affiliate.totalEarnings += commission;
            totalPayouts += commission;
            
            // Check for rank upgrade
            _checkRankUpgrade(currentAffiliate);
            
            emit CommissionPaid(currentAffiliate, commission, level + 1);
            
            // Move up the tree
            currentAffiliate = affiliate.referrer;
            level++;
        }
    }
    
    /**
     * @notice Check and upgrade affiliate rank based on volume
     * @param affiliate Address to check
     */
    function _checkRankUpgrade(address affiliate) internal {
        Affiliate storage aff = affiliates[affiliate];
        string memory oldRank = aff.rank;
        string memory newRank = oldRank;
        
        if (aff.totalEarnings >= CROWN_THRESHOLD) {
            newRank = "Crown";
        } else if (aff.totalEarnings >= DIAMOND_THRESHOLD) {
            newRank = "Diamond";
        } else if (aff.totalEarnings >= GOLD_THRESHOLD) {
            newRank = "Gold";
        } else if (aff.totalEarnings >= SILVER_THRESHOLD) {
            newRank = "Silver";
        }
        
        if (keccak256(bytes(newRank)) != keccak256(bytes(oldRank))) {
            aff.rank = newRank;
            emit RankUpgraded(affiliate, oldRank, newRank);
        }
    }
    
    // ============ View Functions ============
    
    function getAffiliate(address affiliate) external view returns (Affiliate memory) {
        return affiliates[affiliate];
    }
    
    function getReferralTree(address affiliate) external view returns (address[] memory) {
        return referralTree[affiliate];
    }
    
    function getPurchaseHistory(address buyer) external view returns (Purchase[] memory) {
        return purchaseHistory[buyer];
    }
    
    function getUpline(address affiliate, uint256 levels) external view returns (address[] memory) {
        address[] memory upline = new address[](levels);
        address current = affiliates[affiliate].referrer;
        
        for (uint256 i = 0; i < levels && current != address(0); i++) {
            upline[i] = current;
            current = affiliates[current].referrer;
        }
        
        return upline;
    }
    
    function estimateCommission(uint256 amount, uint256 level) external view returns (uint256) {
        if (level == 0 || level > 10) return 0;
        return (amount * levelCommissions[level - 1]) / 10000;
    }
    
    // ============ Admin Functions ============
    
    function setAuthorizedCaller(address caller, bool authorized) external onlyOwner {
        authorizedCallers[caller] = authorized;
    }
    
    function updateLevelCommission(uint256 level, uint256 basisPoints) external onlyOwner {
        require(level > 0 && level <= 10, "Invalid level");
        require(basisPoints <= 5000, "Commission too high"); // Max 50%
        levelCommissions[level - 1] = basisPoints;
    }
    
    function emergencyWithdraw() external onlyOwner {
        uint256 balance = address(this).balance;
        require(balance > 0, "No balance");
        payable(owner()).transfer(balance);
    }
    
    receive() external payable {}
}
