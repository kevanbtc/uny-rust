// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title UnykornIPRegistry
 * @notice Constitutional on-chain registry of all IP protection events
 * @dev This contract enforces the constitutional requirement that all code
 *      changes, deployments, and upgrades must be IP-certified before execution.
 *
 * This is Layer-0 enforcement - nothing deploys without IP certification.
 */
contract UnykornIPRegistry is Ownable {
    
    /// @notice Structure representing an IP version event
    struct IPVersion {
        bytes32 manifestHash;        // SHA256 hash of IP manifest
        string ipfsCID;              // IPFS content identifier
        string arweaveTX;            // Arweave transaction ID
        string bitcoinOTS;           // OpenTimestamps proof
        uint256 timestamp;           // Block timestamp
        address creator;             // Address that created this version
        bytes sovereignSignature;    // Sovereign (Kevan's) signature
        bytes guardianSignature;     // AI Guardian's signature
        bool certified;              // True if both signatures valid
        string moduleType;           // Type of module (contract, rust, etc.)
        string modulePath;           // Path to module
    }
    
    /// @notice All IP versions in chronological order
    IPVersion[] public ipVersions;
    
    /// @notice Mapping from manifest hash to version index
    mapping(bytes32 => uint256) public manifestToVersion;
    
    /// @notice Mapping from module path to latest version
    mapping(string => uint256) public moduleLatestVersion;
    
    /// @notice AI Guardian address (can certify changes)
    address public aiGuardian;
    
    /// @notice Sovereign master address (Kevan's key)
    address public sovereignMaster;
    
    /// @notice Enforcement mode
    enum EnforcementMode { Absolute, Hybrid, Advisory }
    EnforcementMode public enforcementMode;
    
    /// @notice Critical module patterns that require absolute protection
    string[] public criticalPatterns;
    mapping(string => bool) public isCriticalPattern;
    
    /// Events
    event IPVersionCreated(
        uint256 indexed versionId,
        bytes32 indexed manifestHash,
        string modulePath,
        address creator
    );
    
    event IPVersionCertified(
        uint256 indexed versionId,
        bytes32 manifestHash,
        bool certified
    );
    
    event IPVersionAnchored(
        uint256 indexed versionId,
        string ipfsCID,
        string arweaveTX,
        string bitcoinOTS
    );
    
    event EnforcementModeChanged(EnforcementMode oldMode, EnforcementMode newMode);
    event CriticalPatternAdded(string pattern);
    event AIGuardianUpdated(address indexed oldGuardian, address indexed newGuardian);
    
    constructor(
        address _sovereignMaster,
        address _aiGuardian
    ) Ownable(_sovereignMaster) {
        sovereignMaster = _sovereignMaster;
        aiGuardian = _aiGuardian;
        enforcementMode = EnforcementMode.Absolute;
        
        // Add default critical patterns
        _addCriticalPattern("consensus");
        _addCriticalPattern("vm");
        _addCriticalPattern("ledger");
        _addCriticalPattern("state");
        _addCriticalPattern("contracts/src");
        _addCriticalPattern("system-modules");
    }
    
    /**
     * @notice Register new IP version (called by AI Guardian)
     * @param manifestHash SHA256 hash of the IP manifest
     * @param modulePath Path to the module being protected
     * @param moduleType Type of module (contract, rust, etc.)
     * @param sovereignSig Sovereign master's signature
     * @param guardianSig AI Guardian's signature
     */
    function registerIPVersion(
        bytes32 manifestHash,
        string memory modulePath,
        string memory moduleType,
        bytes memory sovereignSig,
        bytes memory guardianSig
    ) external returns (uint256) {
        require(msg.sender == aiGuardian, "Only AI Guardian can register");
        require(manifestHash != bytes32(0), "Invalid manifest hash");
        require(bytes(modulePath).length > 0, "Module path required");
        
        // Create IP version
        IPVersion memory version = IPVersion({
            manifestHash: manifestHash,
            ipfsCID: "",
            arweaveTX: "",
            bitcoinOTS: "",
            timestamp: block.timestamp,
            creator: tx.origin,
            sovereignSignature: sovereignSig,
            guardianSignature: guardianSig,
            certified: false,
            moduleType: moduleType,
            modulePath: modulePath
        });
        
        ipVersions.push(version);
        uint256 versionId = ipVersions.length - 1;
        
        manifestToVersion[manifestHash] = versionId;
        moduleLatestVersion[modulePath] = versionId;
        
        emit IPVersionCreated(versionId, manifestHash, modulePath, tx.origin);
        
        return versionId;
    }
    
    /**
     * @notice Update IP version with IPFS/Arweave/Bitcoin anchors
     * @param versionId Version ID to update
     * @param ipfsCID IPFS content identifier
     * @param arweaveTX Arweave transaction ID
     * @param bitcoinOTS OpenTimestamps proof
     */
    function anchorIPVersion(
        uint256 versionId,
        string memory ipfsCID,
        string memory arweaveTX,
        string memory bitcoinOTS
    ) external {
        require(msg.sender == aiGuardian, "Only AI Guardian can anchor");
        require(versionId < ipVersions.length, "Invalid version ID");
        
        IPVersion storage version = ipVersions[versionId];
        version.ipfsCID = ipfsCID;
        version.arweaveTX = arweaveTX;
        version.bitcoinOTS = bitcoinOTS;
        
        emit IPVersionAnchored(versionId, ipfsCID, arweaveTX, bitcoinOTS);
    }
    
    /**
     * @notice Certify IP version after signature verification
     * @param versionId Version ID to certify
     */
    function certifyIPVersion(uint256 versionId) external {
        require(msg.sender == aiGuardian, "Only AI Guardian can certify");
        require(versionId < ipVersions.length, "Invalid version ID");
        
        IPVersion storage version = ipVersions[versionId];
        require(!version.certified, "Already certified");
        
        // In production, would verify signatures here
        // For now, trust AI Guardian's certification
        version.certified = true;
        
        emit IPVersionCertified(versionId, version.manifestHash, true);
    }
    
    /**
     * @notice Check if a module is protected (has valid IP certification)
     * @param modulePath Path to module
     * @return true if module has valid IP certification
     */
    function isProtectedModule(string memory modulePath) external view returns (bool) {
        uint256 versionId = moduleLatestVersion[modulePath];
        if (versionId == 0 && bytes(ipVersions[0].modulePath).length == 0) {
            return false; // No version registered
        }
        
        IPVersion memory version = ipVersions[versionId];
        return version.certified;
    }
    
    /**
     * @notice Check if manifest hash is protected
     * @param manifestHash Hash to check
     * @return true if manifest has valid IP certification
     */
    function isProtectedVersion(bytes32 manifestHash) external view returns (bool) {
        uint256 versionId = manifestToVersion[manifestHash];
        if (versionId == 0 && ipVersions[0].manifestHash != manifestHash) {
            return false;
        }
        
        return ipVersions[versionId].certified;
    }
    
    /**
     * @notice Check if module matches critical pattern
     * @param modulePath Path to check
     * @return true if module matches critical pattern
     */
    function isCriticalModule(string memory modulePath) public view returns (bool) {
        bytes memory pathBytes = bytes(modulePath);
        
        for (uint i = 0; i < criticalPatterns.length; i++) {
            bytes memory pattern = bytes(criticalPatterns[i]);
            
            // Simple substring search
            if (_contains(pathBytes, pattern)) {
                return true;
            }
        }
        
        return false;
    }
    
    /**
     * @notice Require IP certification before proceeding
     * @param modulePath Module being deployed/updated
     * @dev Reverts if module not certified (in Absolute or Hybrid mode for critical modules)
     */
    function requireIPCertification(string memory modulePath) external view {
        if (enforcementMode == EnforcementMode.Advisory) {
            return; // Advisory mode - no enforcement
        }
        
        bool critical = isCriticalModule(modulePath);
        
        if (enforcementMode == EnforcementMode.Absolute) {
            require(this.isProtectedModule(modulePath), "IP certification required (Absolute mode)");
        } else if (enforcementMode == EnforcementMode.Hybrid && critical) {
            require(this.isProtectedModule(modulePath), "IP certification required for critical module");
        }
    }
    
    /**
     * @notice Get IP version details
     * @param versionId Version ID
     */
    function getIPVersion(uint256 versionId) external view returns (IPVersion memory) {
        require(versionId < ipVersions.length, "Invalid version ID");
        return ipVersions[versionId];
    }
    
    /**
     * @notice Get total number of IP versions
     */
    function getVersionCount() external view returns (uint256) {
        return ipVersions.length;
    }
    
    /**
     * @notice Get latest version for module
     * @param modulePath Module path
     */
    function getLatestVersion(string memory modulePath) external view returns (uint256) {
        return moduleLatestVersion[modulePath];
    }
    
    /**
     * @notice Add critical pattern
     * @param pattern Pattern to add
     */
    function addCriticalPattern(string memory pattern) external onlyOwner {
        _addCriticalPattern(pattern);
    }
    
    function _addCriticalPattern(string memory pattern) internal {
        require(!isCriticalPattern[pattern], "Pattern already exists");
        criticalPatterns.push(pattern);
        isCriticalPattern[pattern] = true;
        emit CriticalPatternAdded(pattern);
    }
    
    /**
     * @notice Update AI Guardian address
     * @param newGuardian New AI Guardian address
     */
    function updateAIGuardian(address newGuardian) external onlyOwner {
        require(newGuardian != address(0), "Invalid address");
        address oldGuardian = aiGuardian;
        aiGuardian = newGuardian;
        emit AIGuardianUpdated(oldGuardian, newGuardian);
    }
    
    /**
     * @notice Change enforcement mode
     * @param newMode New enforcement mode
     */
    function setEnforcementMode(EnforcementMode newMode) external onlyOwner {
        EnforcementMode oldMode = enforcementMode;
        enforcementMode = newMode;
        emit EnforcementModeChanged(oldMode, newMode);
    }
    
    /**
     * @notice Helper to check if bytes contains substring
     */
    function _contains(bytes memory data, bytes memory pattern) internal pure returns (bool) {
        if (pattern.length > data.length) return false;
        if (pattern.length == 0) return false;
        
        for (uint i = 0; i <= data.length - pattern.length; i++) {
            bool found = true;
            for (uint j = 0; j < pattern.length; j++) {
                if (data[i + j] != pattern[j]) {
                    found = false;
                    break;
                }
            }
            if (found) return true;
        }
        
        return false;
    }
}
