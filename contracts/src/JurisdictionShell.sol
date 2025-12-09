// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "./TLDAuthority.sol";

/**
 * @title JurisdictionShell
 * @notice LAYER 3 NEURON - Client-specific authority (Nation/Bank/Fund)
 * @dev Each client (UAE bank, Singapore fund, US institution) gets their own shell
 * 
 * Architecture:
 * RootComplianceRegistry (global: KYC, AML, sanctions)
 *     ↓
 * TLDAuthority (asset-specific: gold needs assay, real estate needs deed)
 *     ↓
 * JurisdictionShell (client-specific: UAE bank has UAE rules, US firm has SEC rules)
 *     ↓
 * SubAuthority (fractal: bank branches, fund portfolios, vault accounts)
 * 
 * THIS IS WHERE THE NEURAL NETWORK BECOMES FRACTAL
 */
contract JurisdictionShell {
    
    // ============================================
    // STATE
    // ============================================
    
    TLDAuthority public immutable tldAuthority;
    
    string public jurisdictionName;     // "UAE-DMCC", "Singapore-MAS", "US-Delaware"
    string public clientType;           // "BANK", "FUND", "NATION", "CORPORATION"
    address public clientOperator;
    bool public active;
    
    struct LocalRule {
        string ruleId;
        string category;
        string description;
        bool mandatory;
        uint256 activatedAt;
        bool active;
    }
    
    struct SubAuthority {
        address subAuthorityContract;
        string subAuthorityName;    // "Branch-Dubai", "Portfolio-Tech", "Vault-Premium"
        string subType;             // "BRANCH", "PORTFOLIO", "VAULT", "DEPARTMENT"
        bool active;
        uint256 registeredAt;
    }
    
    struct ClientAccount {
        address accountAddress;
        string accountType;         // "INSTITUTIONAL", "RETAIL", "ACCREDITED"
        bool kycVerified;
        address kycProvider;
        uint256 kycVerifiedAt;
        bool active;
    }
    
    // ============================================
    // STORAGE
    // ============================================
    
    mapping(string => LocalRule) public localRules;
    string[] public localRuleIds;
    
    mapping(address => SubAuthority) public subAuthorities;
    address[] public registeredSubAuthorities;
    
    mapping(address => ClientAccount) public clientAccounts;
    address[] public accountList;
    
    // Jurisdiction-specific limits
    uint256 public maxTransactionSize;
    uint256 public dailyTransactionLimit;
    uint256 public kycRefreshPeriod;            // How often KYC must be renewed (seconds)
    bool public requireAccreditedInvestor;
    
    // Local fee structure (on top of root + TLD fees)
    uint256 public jurisdictionFeeBps;
    
    // ============================================
    // EVENTS
    // ============================================
    
    event LocalRuleActivated(string indexed ruleId, string category);
    event SubAuthorityRegistered(address indexed subAuthority, string name, string subType);
    event ClientAccountRegistered(address indexed account, string accountType);
    event KYCVerified(address indexed account, address indexed provider);
    event TransactionApproved(address indexed from, address indexed to, uint256 amount);
    event TransactionBlocked(address indexed from, address indexed to, uint256 amount, string reason);
    
    // ============================================
    // MODIFIERS
    // ============================================
    
    modifier onlyOperator() {
        require(msg.sender == clientOperator, "Only client operator");
        _;
    }
    
    modifier onlyActiveAccount(address account) {
        require(clientAccounts[account].active, "Account not active");
        require(clientAccounts[account].kycVerified, "KYC not verified");
        _;
    }
    
    // ============================================
    // CONSTRUCTOR
    // ============================================
    
    constructor(
        address _tldAuthority,
        string memory _jurisdictionName,
        string memory _clientType,
        address _operator
    ) {
        tldAuthority = TLDAuthority(_tldAuthority);
        jurisdictionName = _jurisdictionName;
        clientType = _clientType;
        clientOperator = _operator;
        active = true;
        
        // Initialize jurisdiction-specific rules
        _initializeLocalRules();
    }
    
    // ============================================
    // LOCAL RULE MANAGEMENT
    // ============================================
    
    function addLocalRule(
        string memory ruleId,
        string memory category,
        string memory description,
        bool mandatory
    ) external onlyOperator {
        require(bytes(localRules[ruleId].ruleId).length == 0, "Rule exists");
        
        localRules[ruleId] = LocalRule({
            ruleId: ruleId,
            category: category,
            description: description,
            mandatory: mandatory,
            activatedAt: block.timestamp,
            active: true
        });
        
        localRuleIds.push(ruleId);
        emit LocalRuleActivated(ruleId, category);
    }
    
    // ============================================
    // SUB-AUTHORITY MANAGEMENT (Fractal Layer)
    // ============================================
    
    function registerSubAuthority(
        address subAuthorityContract,
        string memory subAuthorityName,
        string memory subType
    ) external onlyOperator {
        require(!subAuthorities[subAuthorityContract].active, "Already registered");
        
        subAuthorities[subAuthorityContract] = SubAuthority({
            subAuthorityContract: subAuthorityContract,
            subAuthorityName: subAuthorityName,
            subType: subType,
            active: true,
            registeredAt: block.timestamp
        });
        
        registeredSubAuthorities.push(subAuthorityContract);
        emit SubAuthorityRegistered(subAuthorityContract, subAuthorityName, subType);
    }
    
    function getSubAuthorities() external view returns (address[] memory) {
        return registeredSubAuthorities;
    }
    
    // ============================================
    // CLIENT ACCOUNT MANAGEMENT
    // ============================================
    
    function registerClientAccount(
        address accountAddress,
        string memory accountType
    ) external onlyOperator {
        require(!clientAccounts[accountAddress].active, "Account exists");
        
        clientAccounts[accountAddress] = ClientAccount({
            accountAddress: accountAddress,
            accountType: accountType,
            kycVerified: false,
            kycProvider: address(0),
            kycVerifiedAt: 0,
            active: true
        });
        
        accountList.push(accountAddress);
        emit ClientAccountRegistered(accountAddress, accountType);
    }
    
    function verifyKYC(
        address accountAddress,
        address kycProvider
    ) external onlyOperator {
        require(clientAccounts[accountAddress].active, "Account not active");
        
        // Verify KYC provider is approved at root level
        RootComplianceRegistry rootRegistry = tldAuthority.rootRegistry();
        require(rootRegistry.isApprovedKYCProvider(kycProvider), "KYC provider not approved");
        
        clientAccounts[accountAddress].kycVerified = true;
        clientAccounts[accountAddress].kycProvider = kycProvider;
        clientAccounts[accountAddress].kycVerifiedAt = block.timestamp;
        
        emit KYCVerified(accountAddress, kycProvider);
    }
    
    function isKYCValid(address accountAddress) public view returns (bool) {
        ClientAccount memory account = clientAccounts[accountAddress];
        if (!account.kycVerified) return false;
        
        // Check if KYC needs refresh
        if (kycRefreshPeriod > 0 && block.timestamp > account.kycVerifiedAt + kycRefreshPeriod) {
            return false;
        }
        
        return true;
    }
    
    // ============================================
    // FULL HIERARCHICAL COMPLIANCE CHECK
    // ============================================
    
    /**
     * @notice Check compliance at ALL levels: Root → TLD → Jurisdiction → Local
     * @dev This is the COMPLETE neural network compliance check
     */
    function checkFullHierarchicalCompliance(address entity) public returns (
        bool passed,
        string memory reason
    ) {
        // LAYER 1: Check Root compliance
        RootComplianceRegistry rootRegistry = tldAuthority.rootRegistry();
        (bool rootPassed, string memory rootReason) = rootRegistry.checkCompliance(entity);
        if (!rootPassed) {
            return (false, string(abi.encodePacked("Root: ", rootReason)));
        }
        
        // LAYER 2: Check TLD compliance
        (bool tldPassed, string memory tldReason) = tldAuthority.checkHierarchicalCompliance(entity);
        if (!tldPassed) {
            return (false, string(abi.encodePacked("TLD: ", tldReason)));
        }
        
        // LAYER 3: Check Jurisdiction compliance
        if (!clientAccounts[entity].active) {
            return (false, "Account not registered in jurisdiction");
        }
        
        if (!isKYCValid(entity)) {
            return (false, "KYC not valid or expired");
        }
        
        // All layers passed
        return (true, "Passed full hierarchical compliance");
    }
    
    // ============================================
    // TRANSACTION AUTHORIZATION
    // ============================================
    
    function authorizeTransaction(
        address from,
        address to,
        uint256 amount
    ) external returns (bool) {
        // Check full hierarchical compliance for both parties
        (bool fromPassed, string memory fromReason) = checkFullHierarchicalCompliance(from);
        if (!fromPassed) {
            emit TransactionBlocked(from, to, amount, fromReason);
            return false;
        }
        
        (bool toPassed, string memory toReason) = checkFullHierarchicalCompliance(to);
        if (!toPassed) {
            emit TransactionBlocked(from, to, amount, toReason);
            return false;
        }
        
        // Check transaction size limits
        if (maxTransactionSize > 0 && amount > maxTransactionSize) {
            emit TransactionBlocked(from, to, amount, "Exceeds max transaction size");
            return false;
        }
        
        // Check if accredited investor required
        if (requireAccreditedInvestor) {
            if (keccak256(bytes(clientAccounts[from].accountType)) != keccak256(bytes("ACCREDITED"))) {
                emit TransactionBlocked(from, to, amount, "Accredited investor required");
                return false;
            }
        }
        
        emit TransactionApproved(from, to, amount);
        return true;
    }
    
    // ============================================
    // SIGNAL PROPAGATION UP THE HIERARCHY
    // ============================================
    
    /**
     * @notice Propagate risk signal UP through TLD to Root
     * @dev This is neural network backpropagation for compliance
     */
    function propagateRiskSignalToNetwork(
        address targetEntity,
        string memory signalType,
        string memory metadata,
        uint256 severity
    ) external onlyOperator {
        // Send signal up to TLD, which will propagate to Root
        tldAuthority.propagateRiskSignal(
            targetEntity,
            signalType,
            string(abi.encodePacked(jurisdictionName, ": ", metadata)),
            severity
        );
    }
    
    // ============================================
    // JURISDICTION PARAMETERS
    // ============================================
    
    function setMaxTransactionSize(uint256 amount) external onlyOperator {
        maxTransactionSize = amount;
    }
    
    function setDailyTransactionLimit(uint256 amount) external onlyOperator {
        dailyTransactionLimit = amount;
    }
    
    function setKYCRefreshPeriod(uint256 period) external onlyOperator {
        kycRefreshPeriod = period;
    }
    
    function setRequireAccreditedInvestor(bool required) external onlyOperator {
        requireAccreditedInvestor = required;
    }
    
    function setJurisdictionFee(uint256 bps) external onlyOperator {
        require(bps <= 100, "Max 1% jurisdiction fee");
        jurisdictionFeeBps = bps;
    }
    
    // ============================================
    // VIEW FUNCTIONS
    // ============================================
    
    function getJurisdictionInfo() external view returns (
        string memory,
        string memory,
        bool,
        uint256,
        uint256
    ) {
        return (
            jurisdictionName,
            clientType,
            active,
            maxTransactionSize,
            accountList.length
        );
    }
    
    function getClientAccounts() external view returns (address[] memory) {
        return accountList;
    }
    
    // ============================================
    // INITIALIZATION
    // ============================================
    
    function _initializeLocalRules() internal {
        // Jurisdiction-specific rules based on client type
        if (keccak256(bytes(clientType)) == keccak256(bytes("BANK"))) {
            // Banking-specific rules
            localRules["BANK-CAPITAL"] = LocalRule({
                ruleId: "BANK-CAPITAL",
                category: "CAPITAL",
                description: "Maintain minimum capital ratio per Basel III",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            localRuleIds.push("BANK-CAPITAL");
            
            maxTransactionSize = 1000 ether;
            kycRefreshPeriod = 365 days;
            requireAccreditedInvestor = false;
            
        } else if (keccak256(bytes(clientType)) == keccak256(bytes("FUND"))) {
            // Fund-specific rules
            localRules["FUND-ACCREDITED"] = LocalRule({
                ruleId: "FUND-ACCREDITED",
                category: "INVESTOR",
                description: "Only accredited investors permitted",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            localRuleIds.push("FUND-ACCREDITED");
            
            maxTransactionSize = 10000 ether;
            kycRefreshPeriod = 180 days;
            requireAccreditedInvestor = true;
            
        } else if (keccak256(bytes(clientType)) == keccak256(bytes("NATION"))) {
            // Nation-state rules
            localRules["NATION-SOVEREIGNTY"] = LocalRule({
                ruleId: "NATION-SOVEREIGNTY",
                category: "SOVEREIGNTY",
                description: "Sovereign immunity and national security protocols",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            localRuleIds.push("NATION-SOVEREIGNTY");
            
            maxTransactionSize = 0; // No limit for nations
            kycRefreshPeriod = 0;   // Nations don't need KYC refresh
            requireAccreditedInvestor = false;
        }
    }
}
