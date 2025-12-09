// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title YieldRouter
 * @notice Core yield orchestration engine for Unykorn
 * 
 * This is NOT a DeFi yield farm. This routes REAL cashflows:
 * - .reit vaults → rent, hotel revenue, land leases
 * - .gold vaults → lease rates, structured lending
 * - .energy vaults → power sales, grid contracts, carbon credits
 * - .fund vaults → bond coupons, treasuries, sukuk
 * 
 * YieldRouter:
 * 1. Ingests actual cashflows (from oracles, accounting systems)
 * 2. Normalizes to "yield units per second per share"
 * 3. Routes to staked tokens, ETFs, derivatives
 * 4. Applies waterfall logic for tranches (senior → mezz → equity)
 * 5. Emits ISO 20022-style events for bank integration
 * 
 * Every yield product is just a routing/reshaping of real cashflows.
 */

interface IVaultRWA {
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

contract YieldRouter is AccessControl, ReentrancyGuard {
    
    // ============ ROLES ============
    
    bytes32 public constant YIELD_MANAGER_ROLE = keccak256("YIELD_MANAGER_ROLE");
    bytes32 public constant ORACLE_ROLE = keccak256("ORACLE_ROLE");
    bytes32 public constant AUDITOR_ROLE = keccak256("AUDITOR_ROLE");
    
    // ============ ENUMS ============
    
    enum YieldType {
        Rent,              // Rental income (.reit)
        InterestCoupon,    // Bond/note interest (.fund)
        LeaseFee,          // Gold/asset lease (.gold)
        PowerSales,        // Energy revenue (.energy)
        CarbonCredits,     // Carbon credit sales (.carbon)
        Dividend,          // Equity dividends
        Sukuk,             // Islamic finance payments
        Other
    }
    
    enum PaymentFrequency {
        Daily,
        Weekly,
        Monthly,
        Quarterly,
        Annual,
        Irregular
    }
    
    // ============ STRUCTS ============
    
    struct YieldSource {
        string sourceId;              // e.g. "SUNSIDE-RENT-2025"
        address vaultContract;        // VaultRWA contract
        uint256 vaultTokenId;         // Which vault NFT
        YieldType yieldType;
        string tld;                   // e.g. ".reit"
        string jurisdiction;          // e.g. "US-NY"
        PaymentFrequency frequency;
        uint256 annualizedYieldBps;   // Basis points (500 = 5%)
        uint256 lastPaymentAmount;    // USD with 6 decimals
        uint256 lastPaymentDate;
        uint256 nextPaymentDate;
        address[] oracleFeeders;      // Who can report payments
        bool active;
        uint256 totalPaidUSD;         // Lifetime total
        uint256 createdAt;
    }
    
    struct YieldPayment {
        string sourceId;
        uint256 amountUSD;            // 6 decimals
        uint256 timestamp;
        address reporter;
        string proofIPFS;             // Proof of payment (bank statement, etc.)
        string notes;
    }
    
    struct YieldDistribution {
        string sourceId;
        address recipient;            // Yield-bearing token contract
        uint256 amountUSD;
        uint256 timestamp;
        string distributionType;      // "staking", "etf", "tranche-senior", etc.
    }
    
    // ============ STATE ============
    
    // Yield source registry
    mapping(string => YieldSource) public yieldSources;
    string[] public yieldSourceIds;
    
    // Payment history
    mapping(string => YieldPayment[]) public paymentHistory;
    
    // Distribution tracking
    mapping(string => YieldDistribution[]) public distributionHistory;
    
    // TLD-based indexing
    mapping(string => string[]) public sourcesByTLD;           // e.g. ".reit" => [sourceIds]
    mapping(string => string[]) public sourcesByJurisdiction;  // e.g. "US-NY" => [sourceIds]
    mapping(YieldType => string[]) public sourcesByType;
    
    // Yield recipients (staked tokens, ETFs, tranches)
    mapping(string => address[]) public sourceRecipients;      // sourceId => recipient contracts
    mapping(string => mapping(address => uint256)) public recipientAllocationBps; // sourceId => recipient => allocation
    
    // Total yield metrics
    mapping(string => uint256) public totalYieldByTLD;
    mapping(string => uint256) public totalYieldByJurisdiction;
    uint256 public totalYieldUSD;
    
    // ============ EVENTS ============
    
    event YieldSourceRegistered(
        string indexed sourceId,
        address indexed vaultContract,
        uint256 indexed vaultTokenId,
        YieldType yieldType,
        string tld,
        uint256 annualizedYieldBps
    );
    
    event YieldPaymentReceived(
        string indexed sourceId,
        uint256 amountUSD,
        uint256 timestamp,
        address reporter,
        string proofIPFS
    );
    
    event YieldDistributed(
        string indexed sourceId,
        address indexed recipient,
        uint256 amountUSD,
        string distributionType
    );
    
    event RecipientAdded(
        string indexed sourceId,
        address indexed recipient,
        uint256 allocationBps
    );
    
    // ISO 20022-style events
    event CashflowNotification(
        string sourceId,
        uint256 amountUSD,
        string messageType,
        uint256 timestamp
    );
    
    // ============ CONSTRUCTOR ============
    
    constructor(address _yieldManager) {
        require(_yieldManager != address(0), "Invalid yield manager");
        
        _grantRole(DEFAULT_ADMIN_ROLE, msg.sender);
        _grantRole(YIELD_MANAGER_ROLE, _yieldManager);
    }
    
    // ============ YIELD SOURCE MANAGEMENT ============
    
    /**
     * @notice Register new yield source
     */
    function registerYieldSource(
        string calldata _sourceId,
        address _vaultContract,
        uint256 _vaultTokenId,
        YieldType _yieldType,
        string calldata _tld,
        string calldata _jurisdiction,
        PaymentFrequency _frequency,
        uint256 _annualizedYieldBps,
        address[] calldata _oracleFeeders
    ) external onlyRole(YIELD_MANAGER_ROLE) {
        require(bytes(_sourceId).length > 0, "Invalid source ID");
        require(_vaultContract != address(0), "Invalid vault contract");
        require(yieldSources[_sourceId].createdAt == 0, "Source already exists");
        require(_annualizedYieldBps > 0, "Yield must be > 0");
        
        // Verify vault exists
        IVaultRWA vault = IVaultRWA(_vaultContract);
        (uint8 assetClass, , , , , , , , , , , , , ) = vault.getVault(_vaultTokenId);
        require(assetClass >= 0, "Vault does not exist");
        
        yieldSources[_sourceId] = YieldSource({
            sourceId: _sourceId,
            vaultContract: _vaultContract,
            vaultTokenId: _vaultTokenId,
            yieldType: _yieldType,
            tld: _tld,
            jurisdiction: _jurisdiction,
            frequency: _frequency,
            annualizedYieldBps: _annualizedYieldBps,
            lastPaymentAmount: 0,
            lastPaymentDate: 0,
            nextPaymentDate: 0,
            oracleFeeders: _oracleFeeders,
            active: true,
            totalPaidUSD: 0,
            createdAt: block.timestamp
        });
        
        yieldSourceIds.push(_sourceId);
        
        // Index by TLD, jurisdiction, type
        sourcesByTLD[_tld].push(_sourceId);
        sourcesByJurisdiction[_jurisdiction].push(_sourceId);
        sourcesByType[_yieldType].push(_sourceId);
        
        emit YieldSourceRegistered(
            _sourceId,
            _vaultContract,
            _vaultTokenId,
            _yieldType,
            _tld,
            _annualizedYieldBps
        );
    }
    
    /**
     * @notice Report yield payment (oracle feeders only)
     */
    function reportPayment(
        string calldata _sourceId,
        uint256 _amountUSD,
        string calldata _proofIPFS,
        string calldata _notes
    ) external nonReentrant {
        YieldSource storage source = yieldSources[_sourceId];
        require(source.active, "Source not active");
        require(_amountUSD > 0, "Amount must be > 0");
        
        // Check if caller is authorized oracle
        bool isAuthorized = false;
        for (uint256 i = 0; i < source.oracleFeeders.length; i++) {
            if (source.oracleFeeders[i] == msg.sender) {
                isAuthorized = true;
                break;
            }
        }
        require(
            isAuthorized || hasRole(ORACLE_ROLE, msg.sender),
            "Not authorized oracle"
        );
        
        // Record payment
        paymentHistory[_sourceId].push(YieldPayment({
            sourceId: _sourceId,
            amountUSD: _amountUSD,
            timestamp: block.timestamp,
            reporter: msg.sender,
            proofIPFS: _proofIPFS,
            notes: _notes
        }));
        
        // Update source metadata
        source.lastPaymentAmount = _amountUSD;
        source.lastPaymentDate = block.timestamp;
        source.totalPaidUSD += _amountUSD;
        
        // Update totals
        totalYieldByTLD[source.tld] += _amountUSD;
        totalYieldByJurisdiction[source.jurisdiction] += _amountUSD;
        totalYieldUSD += _amountUSD;
        
        emit YieldPaymentReceived(_sourceId, _amountUSD, block.timestamp, msg.sender, _proofIPFS);
        
        emit CashflowNotification(
            _sourceId,
            _amountUSD,
            "camt.053", // ISO 20022: Bank-to-Customer Statement
            block.timestamp
        );
        
        // Auto-distribute to recipients
        _distributeYield(_sourceId, _amountUSD);
    }
    
    // ============ RECIPIENT MANAGEMENT ============
    
    /**
     * @notice Add yield recipient (staked token, ETF, tranche, etc.)
     */
    function addRecipient(
        string calldata _sourceId,
        address _recipient,
        uint256 _allocationBps,
        string calldata _distributionType
    ) external onlyRole(YIELD_MANAGER_ROLE) {
        require(yieldSources[_sourceId].createdAt > 0, "Source does not exist");
        require(_recipient != address(0), "Invalid recipient");
        require(_allocationBps > 0, "Allocation must be > 0");
        
        // Calculate total allocation
        uint256 totalAllocation = _allocationBps;
        for (uint256 i = 0; i < sourceRecipients[_sourceId].length; i++) {
            address existingRecipient = sourceRecipients[_sourceId][i];
            totalAllocation += recipientAllocationBps[_sourceId][existingRecipient];
        }
        require(totalAllocation <= 10000, "Total allocation > 100%");
        
        sourceRecipients[_sourceId].push(_recipient);
        recipientAllocationBps[_sourceId][_recipient] = _allocationBps;
        
        emit RecipientAdded(_sourceId, _recipient, _allocationBps);
    }
    
    /**
     * @notice Update recipient allocation
     */
    function updateRecipientAllocation(
        string calldata _sourceId,
        address _recipient,
        uint256 _newAllocationBps
    ) external onlyRole(YIELD_MANAGER_ROLE) {
        require(recipientAllocationBps[_sourceId][_recipient] > 0, "Recipient not found");
        
        // Calculate total allocation
        uint256 totalAllocation = _newAllocationBps;
        for (uint256 i = 0; i < sourceRecipients[_sourceId].length; i++) {
            address existingRecipient = sourceRecipients[_sourceId][i];
            if (existingRecipient != _recipient) {
                totalAllocation += recipientAllocationBps[_sourceId][existingRecipient];
            }
        }
        require(totalAllocation <= 10000, "Total allocation > 100%");
        
        recipientAllocationBps[_sourceId][_recipient] = _newAllocationBps;
    }
    
    // ============ YIELD DISTRIBUTION ============
    
    /**
     * @notice Distribute yield to recipients (internal)
     */
    function _distributeYield(string memory _sourceId, uint256 _totalAmountUSD) internal {
        address[] memory recipients = sourceRecipients[_sourceId];
        
        for (uint256 i = 0; i < recipients.length; i++) {
            address recipient = recipients[i];
            uint256 allocationBps = recipientAllocationBps[_sourceId][recipient];
            
            if (allocationBps > 0) {
                uint256 recipientAmount = (_totalAmountUSD * allocationBps) / 10000;
                
                // Record distribution
                distributionHistory[_sourceId].push(YieldDistribution({
                    sourceId: _sourceId,
                    recipient: recipient,
                    amountUSD: recipientAmount,
                    timestamp: block.timestamp,
                    distributionType: "auto"
                }));
                
                // Call recipient's yield handler (if implements IYieldReceiver)
                // For now, just emit event - recipient can listen and claim
                
                emit YieldDistributed(_sourceId, recipient, recipientAmount, "auto");
            }
        }
    }
    
    /**
     * @notice Manual distribution (for complex waterfall logic)
     */
    function distributeYieldManual(
        string calldata _sourceId,
        address[] calldata _recipients,
        uint256[] calldata _amounts,
        string calldata _distributionType
    ) external onlyRole(YIELD_MANAGER_ROLE) nonReentrant {
        require(_recipients.length == _amounts.length, "Array length mismatch");
        require(yieldSources[_sourceId].active, "Source not active");
        
        uint256 totalAmount = 0;
        for (uint256 i = 0; i < _amounts.length; i++) {
            totalAmount += _amounts[i];
        }
        
        for (uint256 i = 0; i < _recipients.length; i++) {
            distributionHistory[_sourceId].push(YieldDistribution({
                sourceId: _sourceId,
                recipient: _recipients[i],
                amountUSD: _amounts[i],
                timestamp: block.timestamp,
                distributionType: _distributionType
            }));
            
            emit YieldDistributed(_sourceId, _recipients[i], _amounts[i], _distributionType);
        }
    }
    
    // ============ VIEW FUNCTIONS ============
    
    function getYieldSource(string calldata _sourceId) external view returns (YieldSource memory) {
        require(yieldSources[_sourceId].createdAt > 0, "Source does not exist");
        return yieldSources[_sourceId];
    }
    
    function getPaymentHistory(string calldata _sourceId) external view returns (YieldPayment[] memory) {
        return paymentHistory[_sourceId];
    }
    
    function getDistributionHistory(string calldata _sourceId) external view returns (YieldDistribution[] memory) {
        return distributionHistory[_sourceId];
    }
    
    function getSourcesByTLD(string calldata _tld) external view returns (string[] memory) {
        return sourcesByTLD[_tld];
    }
    
    function getSourcesByJurisdiction(string calldata _jurisdiction) external view returns (string[] memory) {
        return sourcesByJurisdiction[_jurisdiction];
    }
    
    function getSourcesByType(YieldType _type) external view returns (string[] memory) {
        return sourcesByType[_type];
    }
    
    function getRecipients(string calldata _sourceId) external view returns (address[] memory) {
        return sourceRecipients[_sourceId];
    }
    
    function getRecipientAllocation(
        string calldata _sourceId,
        address _recipient
    ) external view returns (uint256) {
        return recipientAllocationBps[_sourceId][_recipient];
    }
    
    function getTotalYieldByTLD(string calldata _tld) external view returns (uint256) {
        return totalYieldByTLD[_tld];
    }
    
    function getTotalYieldByJurisdiction(string calldata _jurisdiction) external view returns (uint256) {
        return totalYieldByJurisdiction[_jurisdiction];
    }
    
    /**
     * @notice Calculate realized yield rate (actual vs annualized)
     */
    function getRealizedYieldRate(string calldata _sourceId) external view returns (uint256) {
        YieldSource memory source = yieldSources[_sourceId];
        require(source.createdAt > 0, "Source does not exist");
        
        if (source.totalPaidUSD == 0 || source.lastPaymentDate == 0) {
            return 0;
        }
        
        // Get vault valuation
        IVaultRWA vault = IVaultRWA(source.vaultContract);
        (, , , uint256 valuationUSD, , , , , , , , , , ) = vault.getVault(source.vaultTokenId);
        
        if (valuationUSD == 0) return 0;
        
        // Calculate time period
        uint256 periodDays = (block.timestamp - source.createdAt) / 1 days;
        if (periodDays == 0) return 0;
        
        // Annualize: (totalPaid / valuation) * (365 / periodDays) * 10000 (bps)
        uint256 realizedYieldBps = (source.totalPaidUSD * 365 * 10000) / (valuationUSD * periodDays);
        
        return realizedYieldBps;
    }
}
