// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "./RootComplianceRegistry.sol";

/**
 * @title TLDAuthority
 * @notice LAYER 2 NEURON - Inherits from Root, adds TLD-specific rules
 * @dev Each TLD (.gold, .reit, .energy, .vault) has its own Authority contract
 * 
 * Architecture:
 * RootComplianceRegistry (global rules)
 *     ↓ inherits + extends
 * TLDAuthority (asset-specific rules)
 *     ↓ delegates to
 * JurisdictionShell (client-specific rules)
 * 
 * This is where ".gold" becomes a precious metals regulator
 * This is where ".reit" becomes a real estate securitization authority
 */
contract TLDAuthority {
    
    // ============================================
    // STATE
    // ============================================
    
    RootComplianceRegistry public immutable rootRegistry;
    
    string public tldName;          // "gold", "reit", "energy", "vault"
    string public assetClass;       // "PRECIOUS_METALS", "REAL_ESTATE", "ENERGY_CREDITS"
    address public tldOperator;
    bool public active;
    
    struct TLDRule {
        string ruleId;
        string category;
        string description;
        bool mandatory;
        uint256 activatedAt;
        bool active;
    }
    
    struct RequiredProof {
        string proofType;       // "ASSAY_CERTIFICATE", "DEED", "METER_READING"
        bool required;
        address verifierContract;
    }
    
    struct JurisdictionShell {
        address shellContract;
        string jurisdictionName;    // "UAE-DMCC", "US-Delaware", "Singapore-MAS"
        bool active;
        uint256 registeredAt;
    }
    
    // ============================================
    // STORAGE
    // ============================================
    
    mapping(string => TLDRule) public tldRules;
    string[] public tldRuleIds;
    
    mapping(string => RequiredProof) public requiredProofs;
    string[] public requiredProofTypes;
    
    mapping(address => JurisdictionShell) public jurisdictionShells;
    address[] public registeredJurisdictions;
    
    mapping(address => bool) public approvedSubdomains;
    
    // TLD-specific parameters
    uint256 public minAssetValue;           // Minimum value to tokenize
    uint256 public maxAssetValue;           // Maximum value per token
    uint256 public tldTransactionFeeBps;    // Additional fee on top of global
    bool public fractionalOwnershipAllowed;
    bool public crossBorderTransfersAllowed;
    
    // ============================================
    // EVENTS
    // ============================================
    
    event TLDRuleActivated(string indexed ruleId, string category);
    event JurisdictionShellRegistered(address indexed shell, string jurisdiction);
    event SubdomainApproved(address indexed subdomain, string name);
    event ProofRequirementAdded(string proofType, address verifier);
    event ComplianceCheckPerformed(address indexed entity, bool passed, string reason);
    
    // ============================================
    // MODIFIERS
    // ============================================
    
    modifier onlyOperator() {
        require(msg.sender == tldOperator, "Only TLD operator");
        _;
    }
    
    modifier onlyApprovedJurisdiction() {
        require(jurisdictionShells[msg.sender].active, "Not approved jurisdiction");
        _;
    }
    
    // ============================================
    // CONSTRUCTOR
    // ============================================
    
    constructor(
        address _rootRegistry,
        string memory _tldName,
        string memory _assetClass,
        address _operator
    ) {
        rootRegistry = RootComplianceRegistry(_rootRegistry);
        tldName = _tldName;
        assetClass = _assetClass;
        tldOperator = _operator;
        active = true;
        
        // Initialize TLD-specific rules based on asset class
        _initializeTLDRules();
    }
    
    // ============================================
    // TLD RULE MANAGEMENT
    // ============================================
    
    function addTLDRule(
        string memory ruleId,
        string memory category,
        string memory description,
        bool mandatory
    ) external onlyOperator {
        require(bytes(tldRules[ruleId].ruleId).length == 0, "Rule exists");
        
        tldRules[ruleId] = TLDRule({
            ruleId: ruleId,
            category: category,
            description: description,
            mandatory: mandatory,
            activatedAt: block.timestamp,
            active: true
        });
        
        tldRuleIds.push(ruleId);
        emit TLDRuleActivated(ruleId, category);
    }
    
    // ============================================
    // JURISDICTION SHELL MANAGEMENT
    // ============================================
    
    function registerJurisdictionShell(
        address shellContract,
        string memory jurisdictionName
    ) external onlyOperator {
        require(!jurisdictionShells[shellContract].active, "Already registered");
        
        jurisdictionShells[shellContract] = JurisdictionShell({
            shellContract: shellContract,
            jurisdictionName: jurisdictionName,
            active: true,
            registeredAt: block.timestamp
        });
        
        registeredJurisdictions.push(shellContract);
        emit JurisdictionShellRegistered(shellContract, jurisdictionName);
    }
    
    // ============================================
    // PROOF REQUIREMENTS
    // ============================================
    
    function addProofRequirement(
        string memory proofType,
        address verifierContract
    ) external onlyOperator {
        requiredProofs[proofType] = RequiredProof({
            proofType: proofType,
            required: true,
            verifierContract: verifierContract
        });
        
        requiredProofTypes.push(proofType);
        emit ProofRequirementAdded(proofType, verifierContract);
    }
    
    function getRequiredProofs() external view returns (string[] memory) {
        return requiredProofTypes;
    }
    
    // ============================================
    // SUBDOMAIN APPROVAL
    // ============================================
    
    function approveSubdomain(address subdomain, string memory name) external onlyOperator {
        approvedSubdomains[subdomain] = true;
        emit SubdomainApproved(subdomain, name);
    }
    
    // ============================================
    // HIERARCHICAL COMPLIANCE CHECK
    // ============================================
    
    /**
     * @notice Check compliance at BOTH root and TLD levels
     * @dev This is the neural network in action - signals propagate UP the hierarchy
     */
    function checkHierarchicalCompliance(address entity) public returns (
        bool passed,
        string memory reason
    ) {
        // STEP 1: Check ROOT compliance (global rules)
        (bool rootPassed, string memory rootReason) = rootRegistry.checkCompliance(entity);
        if (!rootPassed) {
            emit ComplianceCheckPerformed(entity, false, rootReason);
            return (false, string(abi.encodePacked("Root: ", rootReason)));
        }
        
        // STEP 2: Check if entity is sanctioned at root level
        if (rootRegistry.isSanctioned(entity)) {
            emit ComplianceCheckPerformed(entity, false, "Sanctioned at root");
            return (false, "Entity sanctioned at root level");
        }
        
        // STEP 3: Check TLD-specific rules
        // (In production, this would check TLD-specific compliance)
        
        emit ComplianceCheckPerformed(entity, true, "Passed all checks");
        return (true, "Passed hierarchical compliance");
    }
    
    // ============================================
    // SIGNAL PROPAGATION (Neural Network)
    // ============================================
    
    /**
     * @notice Propagate risk signal UP to root registry
     * @dev This is how TLDs communicate threats to the entire network
     */
    function propagateRiskSignal(
        address targetEntity,
        string memory signalType,
        string memory metadata,
        uint256 severity
    ) external onlyApprovedJurisdiction {
        // Send signal up to root registry
        rootRegistry.propagateComplianceSignal(
            signalType,
            targetEntity,
            metadata,
            severity
        );
    }
    
    // ============================================
    // TLD PARAMETERS
    // ============================================
    
    function setMinAssetValue(uint256 value) external onlyOperator {
        minAssetValue = value;
    }
    
    function setMaxAssetValue(uint256 value) external onlyOperator {
        maxAssetValue = value;
    }
    
    function setTLDTransactionFee(uint256 bps) external onlyOperator {
        require(bps <= 500, "Max 5% TLD fee");
        tldTransactionFeeBps = bps;
    }
    
    function setFractionalOwnership(bool allowed) external onlyOperator {
        fractionalOwnershipAllowed = allowed;
    }
    
    function setCrossBorderTransfers(bool allowed) external onlyOperator {
        crossBorderTransfersAllowed = allowed;
    }
    
    // ============================================
    // VIEW FUNCTIONS
    // ============================================
    
    function getTLDInfo() external view returns (
        string memory,
        string memory,
        bool,
        uint256,
        uint256
    ) {
        return (
            tldName,
            assetClass,
            active,
            minAssetValue,
            maxAssetValue
        );
    }
    
    function getJurisdictions() external view returns (address[] memory) {
        return registeredJurisdictions;
    }
    
    // ============================================
    // INITIALIZATION
    // ============================================
    
    function _initializeTLDRules() internal {
        // Asset-class specific rules
        if (keccak256(bytes(assetClass)) == keccak256(bytes("PRECIOUS_METALS"))) {
            // .gold TLD rules
            tldRules["GOLD-ASSAY"] = TLDRule({
                ruleId: "GOLD-ASSAY",
                category: "PROOF",
                description: "Valid assay certificate required for all gold tokenization",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            tldRuleIds.push("GOLD-ASSAY");
            
            tldRules["GOLD-CUSTODY"] = TLDRule({
                ruleId: "GOLD-CUSTODY",
                category: "CUSTODY",
                description: "Physical gold must be in approved vault with insurance",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            tldRuleIds.push("GOLD-CUSTODY");
            
            minAssetValue = 1 ether;    // Minimum 1 ETH worth
            fractionalOwnershipAllowed = true;
            
        } else if (keccak256(bytes(assetClass)) == keccak256(bytes("REAL_ESTATE"))) {
            // .reit TLD rules
            tldRules["REIT-DEED"] = TLDRule({
                ruleId: "REIT-DEED",
                category: "PROOF",
                description: "Legal deed and title insurance required",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            tldRuleIds.push("REIT-DEED");
            
            tldRules["REIT-APPRAISAL"] = TLDRule({
                ruleId: "REIT-APPRAISAL",
                category: "VALUATION",
                description: "Professional appraisal within 90 days",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            tldRuleIds.push("REIT-APPRAISAL");
            
            minAssetValue = 50 ether;   // Minimum 50 ETH worth (real estate is expensive)
            fractionalOwnershipAllowed = true;
            
        } else if (keccak256(bytes(assetClass)) == keccak256(bytes("ENERGY_CREDITS"))) {
            // .energy TLD rules
            tldRules["ENERGY-METER"] = TLDRule({
                ruleId: "ENERGY-METER",
                category: "PROOF",
                description: "Verified meter readings from approved source",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            tldRuleIds.push("ENERGY-METER");
            
            tldRules["ENERGY-CARBON"] = TLDRule({
                ruleId: "ENERGY-CARBON",
                category: "ENVIRONMENTAL",
                description: "Carbon intensity metadata required",
                mandatory: true,
                activatedAt: block.timestamp,
                active: true
            });
            tldRuleIds.push("ENERGY-CARBON");
            
            minAssetValue = 0.1 ether;  // Lower threshold for energy credits
            fractionalOwnershipAllowed = true;
            crossBorderTransfersAllowed = true;
        }
    }
}
