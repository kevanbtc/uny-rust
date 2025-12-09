// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title RootComplianceRegistry
 * @notice The ROOT NEURON of the Unykorn Financial Neural Network
 * @dev This is the global compliance authority that all TLDs inherit from
 * 
 * Architecture:
 * Root (this contract) → TLD Authorities → Jurisdiction Shells → Sub-Authorities
 * 
 * This is NOT a domain registry.
 * This is a SOVEREIGN FINANCIAL REGULATORY AUTHORITY.
 */
contract RootComplianceRegistry is Ownable {
    
    // ============================================
    // STATE: Global Compliance Rules
    // ============================================
    
    struct GlobalRule {
        string ruleId;          // e.g., "FATF-R16", "SEC-17a-4", "GDPR-ART6"
        string category;        // "KYC", "AML", "SANCTIONS", "DATA_PRIVACY", "CAPITAL"
        string description;
        bool mandatory;         // If true, ALL TLDs must enforce
        uint256 activatedAt;
        uint256 expiresAt;      // 0 = never expires
        address proposedBy;
        bool active;
    }
    
    struct SanctionedEntity {
        address entityAddress;
        string entityType;      // "WALLET", "CONTRACT", "NATION", "INDIVIDUAL"
        string reason;
        uint256 sanctionedAt;
        bool active;
    }
    
    struct KYCProvider {
        address providerAddress;
        string providerName;
        bool approved;
        uint256 approvedAt;
    }
    
    struct ComplianceSignal {
        string signalType;      // "SANCTION_HIT", "RISK_ALERT", "FRAUD_DETECTED"
        address originTLD;      // Which TLD detected this
        address targetEntity;
        string metadata;        // JSON payload
        uint256 timestamp;
        uint256 severity;       // 1-10
    }
    
    // ============================================
    // STORAGE
    // ============================================
    
    mapping(string => GlobalRule) public globalRules;
    string[] public globalRuleIds;
    
    mapping(address => SanctionedEntity) public sanctionedEntities;
    address[] public sanctionsList;
    
    mapping(address => KYCProvider) public kycProviders;
    address[] public approvedKYCProviders;
    
    mapping(address => bool) public approvedTLDAuthorities;
    address[] public tldAuthorityList;
    
    ComplianceSignal[] public complianceSignals;
    
    // Minimum capital requirements for different TLD tiers
    mapping(string => uint256) public minCapitalRequirements; // tier => amount in wei
    
    // Global fee structure (propagates to all TLDs)
    uint256 public globalTransactionFeeBps = 10; // 0.1% default
    uint256 public globalComplianceFee = 0.001 ether;
    
    // ============================================
    // EVENTS: Neural Network Signal Propagation
    // ============================================
    
    event GlobalRuleActivated(string indexed ruleId, string category, bool mandatory);
    event GlobalRuleDeactivated(string indexed ruleId);
    event EntitySanctioned(address indexed entity, string entityType, string reason);
    event SanctionLifted(address indexed entity);
    event KYCProviderApproved(address indexed provider, string name);
    event TLDAuthorityRegistered(address indexed tldAuthority, string tldName);
    event ComplianceSignalPropagated(string signalType, address indexed origin, address indexed target, uint256 severity);
    event CapitalRequirementUpdated(string tier, uint256 amount);
    
    // ============================================
    // CONSTRUCTOR
    // ============================================
    
    constructor() Ownable(msg.sender) {
        // Initialize default global rules
        _initializeGlobalRules();
        _initializeCapitalRequirements();
    }
    
    // ============================================
    // GLOBAL RULE MANAGEMENT
    // ============================================
    
    function addGlobalRule(
        string memory ruleId,
        string memory category,
        string memory description,
        bool mandatory,
        uint256 expiresAt
    ) external onlyOwner {
        require(bytes(globalRules[ruleId].ruleId).length == 0, "Rule already exists");
        
        globalRules[ruleId] = GlobalRule({
            ruleId: ruleId,
            category: category,
            description: description,
            mandatory: mandatory,
            activatedAt: block.timestamp,
            expiresAt: expiresAt,
            proposedBy: msg.sender,
            active: true
        });
        
        globalRuleIds.push(ruleId);
        
        emit GlobalRuleActivated(ruleId, category, mandatory);
    }
    
    function deactivateGlobalRule(string memory ruleId) external onlyOwner {
        require(globalRules[ruleId].active, "Rule not active");
        globalRules[ruleId].active = false;
        emit GlobalRuleDeactivated(ruleId);
    }
    
    function getGlobalRule(string memory ruleId) external view returns (GlobalRule memory) {
        return globalRules[ruleId];
    }
    
    function getAllGlobalRules() external view returns (string[] memory) {
        return globalRuleIds;
    }
    
    // ============================================
    // SANCTIONS MANAGEMENT (Global Blacklist)
    // ============================================
    
    function sanctionEntity(
        address entity,
        string memory entityType,
        string memory reason
    ) external onlyOwner {
        require(!sanctionedEntities[entity].active, "Already sanctioned");
        
        sanctionedEntities[entity] = SanctionedEntity({
            entityAddress: entity,
            entityType: entityType,
            reason: reason,
            sanctionedAt: block.timestamp,
            active: true
        });
        
        sanctionsList.push(entity);
        
        emit EntitySanctioned(entity, entityType, reason);
    }
    
    function liftSanction(address entity) external onlyOwner {
        require(sanctionedEntities[entity].active, "Not sanctioned");
        sanctionedEntities[entity].active = false;
        emit SanctionLifted(entity);
    }
    
    function isSanctioned(address entity) public view returns (bool) {
        return sanctionedEntities[entity].active;
    }
    
    function getSanctionsList() external view returns (address[] memory) {
        return sanctionsList;
    }
    
    // ============================================
    // KYC PROVIDER REGISTRY
    // ============================================
    
    function approveKYCProvider(address provider, string memory name) external onlyOwner {
        require(!kycProviders[provider].approved, "Already approved");
        
        kycProviders[provider] = KYCProvider({
            providerAddress: provider,
            providerName: name,
            approved: true,
            approvedAt: block.timestamp
        });
        
        approvedKYCProviders.push(provider);
        
        emit KYCProviderApproved(provider, name);
    }
    
    function isApprovedKYCProvider(address provider) public view returns (bool) {
        return kycProviders[provider].approved;
    }
    
    // ============================================
    // TLD AUTHORITY REGISTRATION
    // ============================================
    
    function registerTLDAuthority(address tldAuthority, string memory tldName) external onlyOwner {
        require(!approvedTLDAuthorities[tldAuthority], "TLD already registered");
        
        approvedTLDAuthorities[tldAuthority] = true;
        tldAuthorityList.push(tldAuthority);
        
        emit TLDAuthorityRegistered(tldAuthority, tldName);
    }
    
    function isTLDAuthorityApproved(address tldAuthority) public view returns (bool) {
        return approvedTLDAuthorities[tldAuthority];
    }
    
    function getTLDAuthorities() external view returns (address[] memory) {
        return tldAuthorityList;
    }
    
    // ============================================
    // NEURAL NETWORK: SIGNAL PROPAGATION
    // ============================================
    
    /**
     * @notice Propagate compliance signal through the network
     * @dev This is how the neural network communicates risk/fraud/sanctions
     * TLDs call this to broadcast signals to the entire network
     */
    function propagateComplianceSignal(
        string memory signalType,
        address targetEntity,
        string memory metadata,
        uint256 severity
    ) external {
        require(approvedTLDAuthorities[msg.sender], "Only approved TLDs can propagate signals");
        require(severity >= 1 && severity <= 10, "Severity must be 1-10");
        
        complianceSignals.push(ComplianceSignal({
            signalType: signalType,
            originTLD: msg.sender,
            targetEntity: targetEntity,
            metadata: metadata,
            timestamp: block.timestamp,
            severity: severity
        }));
        
        emit ComplianceSignalPropagated(signalType, msg.sender, targetEntity, severity);
        
        // Auto-sanction if severity is critical (9-10)
        if (severity >= 9 && !sanctionedEntities[targetEntity].active) {
            sanctionedEntities[targetEntity] = SanctionedEntity({
                entityAddress: targetEntity,
                entityType: "AUTO_FLAGGED",
                reason: string(abi.encodePacked("Critical signal: ", signalType)),
                sanctionedAt: block.timestamp,
                active: true
            });
            sanctionsList.push(targetEntity);
            emit EntitySanctioned(targetEntity, "AUTO_FLAGGED", signalType);
        }
    }
    
    function getRecentSignals(uint256 count) external view returns (ComplianceSignal[] memory) {
        uint256 total = complianceSignals.length;
        uint256 returnCount = count > total ? total : count;
        
        ComplianceSignal[] memory recent = new ComplianceSignal[](returnCount);
        for (uint256 i = 0; i < returnCount; i++) {
            recent[i] = complianceSignals[total - returnCount + i];
        }
        return recent;
    }
    
    // ============================================
    // CAPITAL REQUIREMENTS (Basel III style)
    // ============================================
    
    function setMinCapitalRequirement(string memory tier, uint256 amount) external onlyOwner {
        minCapitalRequirements[tier] = amount;
        emit CapitalRequirementUpdated(tier, amount);
    }
    
    function getMinCapitalRequirement(string memory tier) external view returns (uint256) {
        return minCapitalRequirements[tier];
    }
    
    // ============================================
    // GLOBAL FEE STRUCTURE
    // ============================================
    
    function setGlobalTransactionFee(uint256 bps) external onlyOwner {
        require(bps <= 1000, "Max 10%");
        globalTransactionFeeBps = bps;
    }
    
    function setGlobalComplianceFee(uint256 fee) external onlyOwner {
        globalComplianceFee = fee;
    }
    
    // ============================================
    // COMPLIANCE CHECKS (Called by TLDs)
    // ============================================
    
    function checkCompliance(address entity) external view returns (
        bool passed,
        string memory reason
    ) {
        // Check sanctions
        if (sanctionedEntities[entity].active) {
            return (false, "Entity is sanctioned");
        }
        
        // Check if TLD authority is approved
        if (approvedTLDAuthorities[msg.sender] == false) {
            return (false, "TLD not approved");
        }
        
        return (true, "");
    }
    
    // ============================================
    // INITIALIZATION HELPERS
    // ============================================
    
    function _initializeGlobalRules() internal {
        // FATF Recommendation 16 - Wire Transfers
        globalRules["FATF-R16"] = GlobalRule({
            ruleId: "FATF-R16",
            category: "AML",
            description: "Require originator and beneficiary information for wire transfers",
            mandatory: true,
            activatedAt: block.timestamp,
            expiresAt: 0,
            proposedBy: msg.sender,
            active: true
        });
        globalRuleIds.push("FATF-R16");
        
        // SEC Rule 17a-4 - Recordkeeping
        globalRules["SEC-17a-4"] = GlobalRule({
            ruleId: "SEC-17a-4",
            category: "RECORDKEEPING",
            description: "Maintain records of all transactions for 6 years",
            mandatory: true,
            activatedAt: block.timestamp,
            expiresAt: 0,
            proposedBy: msg.sender,
            active: true
        });
        globalRuleIds.push("SEC-17a-4");
        
        // KYC Requirement
        globalRules["GLOBAL-KYC"] = GlobalRule({
            ruleId: "GLOBAL-KYC",
            category: "KYC",
            description: "Know Your Customer - Identity verification required",
            mandatory: true,
            activatedAt: block.timestamp,
            expiresAt: 0,
            proposedBy: msg.sender,
            active: true
        });
        globalRuleIds.push("GLOBAL-KYC");
    }
    
    function _initializeCapitalRequirements() internal {
        // Basel III style capital requirements
        minCapitalRequirements["TIER1"] = 100 ether;    // Major institutions
        minCapitalRequirements["TIER2"] = 10 ether;     // Medium institutions
        minCapitalRequirements["TIER3"] = 1 ether;      // Small institutions
    }
}
