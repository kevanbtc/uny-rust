// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/token/ERC721/extensions/ERC721URIStorage.sol";
import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title VaultRWA
 * @notice Root primitive for real-world assets on Unykorn L1
 * 
 * This is NOT a generic NFT. Each VaultRWA token represents:
 * - 1 legally-documented real-world asset
 * - Full compliance stack (Root → TLD → Jurisdiction)
 * - Cryptographic proof chain (IPFS/Arweave/Bitcoin)
 * - Valuation + custody trail
 * 
 * Asset classes:
 * - .reit → real estate (deeds, appraisals, rent rolls)
 * - .gold → precious metals (assay certs, vault custody, insurance)
 * - .energy → infrastructure (meters, carbon credits, grid contracts)
 * - .fund → securities (bonds, treasuries, sukuk)
 * 
 * These are the ROOTS of the financial tree. All fractional tokens,
 * yield products, ETFs, and derivatives trace back to VaultRWA NFTs.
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

contract VaultRWA is ERC721, ERC721URIStorage, AccessControl, ReentrancyGuard {
    
    // ============ ROLES ============
    
    bytes32 public constant VAULT_MANAGER_ROLE = keccak256("VAULT_MANAGER_ROLE");
    bytes32 public constant APPRAISER_ROLE = keccak256("APPRAISER_ROLE");
    bytes32 public constant CUSTODIAN_ROLE = keccak256("CUSTODIAN_ROLE");
    bytes32 public constant AUDITOR_ROLE = keccak256("AUDITOR_ROLE");
    
    // ============ ENUMS ============
    
    enum AssetClass {
        RealEstate,      // .reit
        PreciousMetals,  // .gold
        Energy,          // .energy
        Securities,      // .fund
        Infrastructure,  // .infra
        Commodities,     // .commodity
        CarbonCredits,   // .carbon
        IntellectualProperty // .ip
    }
    
    enum VaultStatus {
        Pending,       // Initial creation, awaiting verification
        Active,        // Verified, can be fractionalized
        Suspended,     // Temporarily frozen (audit, dispute, etc.)
        Liquidating,   // In process of sale/dissolution
        Closed         // Fully liquidated and closed
    }
    
    // ============ STRUCTS ============
    
    struct AssetMetadata {
        AssetClass assetClass;
        string tld;                    // e.g. ".reit", ".gold", ".energy"
        string jurisdiction;           // e.g. "US-NY", "SG", "AE-DXB"
        uint256 valuationUSD;          // 6 decimals (e.g. 1000000 = $1.00)
        uint256 lastValuationDate;
        string legalDocumentIPFS;      // Deed, title, assay cert, etc.
        string proofChainIPFS;         // Complete proof package
        string arweaveTX;              // 200-year storage
        string bitcoinOTS;             // Supreme immutability anchor
        address custodian;             // Legal custodian entity
        address appraiser;             // Last appraiser
        VaultStatus status;
        uint256 createdAt;
        uint256 lastUpdatedAt;
    }
    
    struct ValuationHistory {
        uint256 timestamp;
        uint256 valuationUSD;
        address appraiser;
        string proofIPFS;
        string notes;
    }
    
    // ============ STATE ============
    
    // Compliance integrations (immutable)
    IRootComplianceRegistry public immutable rootCompliance;
    ITLDAuthority public immutable tldAuthority;
    IJurisdictionShell public immutable jurisdictionShell;
    
    // Vault registry
    mapping(uint256 => AssetMetadata) public vaults;
    mapping(uint256 => ValuationHistory[]) public valuationHistory;
    
    // TLD-based indexing
    mapping(string => uint256[]) public vaultsByTLD;           // e.g. ".reit" => [1, 5, 12]
    mapping(string => uint256[]) public vaultsByJurisdiction;  // e.g. "US-NY" => [1, 3]
    mapping(AssetClass => uint256[]) public vaultsByClass;
    
    // Fractional token tracking (what UnyShareERC1400 tokens reference this vault)
    mapping(uint256 => address[]) public fractionalTokens;
    
    // Total value under management
    mapping(AssetClass => uint256) public totalValueByClass;
    mapping(string => uint256) public totalValueByTLD;
    uint256 public totalValueUSD;
    
    // Next token ID
    uint256 private _nextTokenId;
    
    // ============ EVENTS ============
    
    event VaultCreated(
        uint256 indexed tokenId,
        AssetClass indexed assetClass,
        string tld,
        string jurisdiction,
        uint256 valuationUSD,
        address custodian,
        string legalDocumentIPFS
    );
    
    event VaultValuationUpdated(
        uint256 indexed tokenId,
        uint256 oldValuationUSD,
        uint256 newValuationUSD,
        address appraiser,
        string proofIPFS
    );
    
    event VaultStatusChanged(
        uint256 indexed tokenId,
        VaultStatus oldStatus,
        VaultStatus newStatus,
        string reason
    );
    
    event VaultAnchored(
        uint256 indexed tokenId,
        string ipfsCID,
        string arweaveTX,
        string bitcoinOTS
    );
    
    event FractionalTokenLinked(
        uint256 indexed tokenId,
        address indexed fractionalToken,
        string tokenType
    );
    
    event CustodianChanged(
        uint256 indexed tokenId,
        address indexed oldCustodian,
        address indexed newCustodian
    );
    
    // ============ CONSTRUCTOR ============
    
    constructor(
        address _rootCompliance,
        address _tldAuthority,
        address _jurisdictionShell,
        address _vaultManager
    ) ERC721("Unykorn Vault RWA", "VAULT-RWA") {
        require(_rootCompliance != address(0), "Invalid root compliance");
        require(_tldAuthority != address(0), "Invalid TLD authority");
        require(_jurisdictionShell != address(0), "Invalid jurisdiction shell");
        require(_vaultManager != address(0), "Invalid vault manager");
        
        rootCompliance = IRootComplianceRegistry(_rootCompliance);
        tldAuthority = ITLDAuthority(_tldAuthority);
        jurisdictionShell = IJurisdictionShell(_jurisdictionShell);
        
        _grantRole(DEFAULT_ADMIN_ROLE, msg.sender);
        _grantRole(VAULT_MANAGER_ROLE, _vaultManager);
        
        _nextTokenId = 1;
    }
    
    // ============ VAULT CREATION ============
    
    /**
     * @notice Create new RWA vault NFT
     * @dev Requires Root compliance + TLD compliance + legal docs
     */
    function createVault(
        AssetClass _assetClass,
        string calldata _tld,
        string calldata _jurisdiction,
        uint256 _valuationUSD,
        string calldata _legalDocumentIPFS,
        string calldata _proofChainIPFS,
        address _custodian,
        address _owner
    ) external onlyRole(VAULT_MANAGER_ROLE) nonReentrant returns (uint256) {
        require(_valuationUSD > 0, "Valuation must be > 0");
        require(bytes(_legalDocumentIPFS).length > 0, "Legal document required");
        require(_custodian != address(0), "Invalid custodian");
        require(_owner != address(0), "Invalid owner");
        
        // Check compliance (Root + TLD)
        require(
            rootCompliance.checkCompliance(_owner, "CREATE_VAULT"),
            "Root compliance failed"
        );
        require(
            tldAuthority.checkHierarchicalCompliance(_owner, _tld),
            "TLD compliance failed"
        );
        
        uint256 tokenId = _nextTokenId++;
        
        // Mint NFT
        _safeMint(_owner, tokenId);
        
        // Set metadata
        vaults[tokenId] = AssetMetadata({
            assetClass: _assetClass,
            tld: _tld,
            jurisdiction: _jurisdiction,
            valuationUSD: _valuationUSD,
            lastValuationDate: block.timestamp,
            legalDocumentIPFS: _legalDocumentIPFS,
            proofChainIPFS: _proofChainIPFS,
            arweaveTX: "",
            bitcoinOTS: "",
            custodian: _custodian,
            appraiser: msg.sender,
            status: VaultStatus.Pending,
            createdAt: block.timestamp,
            lastUpdatedAt: block.timestamp
        });
        
        // Record initial valuation
        valuationHistory[tokenId].push(ValuationHistory({
            timestamp: block.timestamp,
            valuationUSD: _valuationUSD,
            appraiser: msg.sender,
            proofIPFS: _proofChainIPFS,
            notes: "Initial valuation"
        }));
        
        // Index by TLD, jurisdiction, class
        vaultsByTLD[_tld].push(tokenId);
        vaultsByJurisdiction[_jurisdiction].push(tokenId);
        vaultsByClass[_assetClass].push(tokenId);
        
        // Update total values
        totalValueByClass[_assetClass] += _valuationUSD;
        totalValueByTLD[_tld] += _valuationUSD;
        totalValueUSD += _valuationUSD;
        
        emit VaultCreated(
            tokenId,
            _assetClass,
            _tld,
            _jurisdiction,
            _valuationUSD,
            _custodian,
            _legalDocumentIPFS
        );
        
        return tokenId;
    }
    
    // ============ VAULT MANAGEMENT ============
    
    /**
     * @notice Update vault valuation (appraisers only)
     */
    function updateValuation(
        uint256 _tokenId,
        uint256 _newValuationUSD,
        string calldata _proofIPFS,
        string calldata _notes
    ) external onlyRole(APPRAISER_ROLE) {
        require(_exists(_tokenId), "Vault does not exist");
        require(_newValuationUSD > 0, "Valuation must be > 0");
        
        AssetMetadata storage vault = vaults[_tokenId];
        require(vault.status == VaultStatus.Active, "Vault not active");
        
        uint256 oldValuation = vault.valuationUSD;
        
        // Update valuation
        vault.valuationUSD = _newValuationUSD;
        vault.lastValuationDate = block.timestamp;
        vault.lastUpdatedAt = block.timestamp;
        
        // Record history
        valuationHistory[_tokenId].push(ValuationHistory({
            timestamp: block.timestamp,
            valuationUSD: _newValuationUSD,
            appraiser: msg.sender,
            proofIPFS: _proofIPFS,
            notes: _notes
        }));
        
        // Update totals
        totalValueByClass[vault.assetClass] = totalValueByClass[vault.assetClass] - oldValuation + _newValuationUSD;
        totalValueByTLD[vault.tld] = totalValueByTLD[vault.tld] - oldValuation + _newValuationUSD;
        totalValueUSD = totalValueUSD - oldValuation + _newValuationUSD;
        
        emit VaultValuationUpdated(_tokenId, oldValuation, _newValuationUSD, msg.sender, _proofIPFS);
    }
    
    /**
     * @notice Change vault status
     */
    function setVaultStatus(
        uint256 _tokenId,
        VaultStatus _newStatus,
        string calldata _reason
    ) external onlyRole(VAULT_MANAGER_ROLE) {
        require(_exists(_tokenId), "Vault does not exist");
        
        AssetMetadata storage vault = vaults[_tokenId];
        VaultStatus oldStatus = vault.status;
        
        vault.status = _newStatus;
        vault.lastUpdatedAt = block.timestamp;
        
        emit VaultStatusChanged(_tokenId, oldStatus, _newStatus, _reason);
    }
    
    /**
     * @notice Anchor vault to supreme immutability (Arweave + Bitcoin OTS)
     */
    function anchorVault(
        uint256 _tokenId,
        string calldata _arweaveTX,
        string calldata _bitcoinOTS
    ) external onlyRole(VAULT_MANAGER_ROLE) {
        require(_exists(_tokenId), "Vault does not exist");
        
        AssetMetadata storage vault = vaults[_tokenId];
        vault.arweaveTX = _arweaveTX;
        vault.bitcoinOTS = _bitcoinOTS;
        vault.lastUpdatedAt = block.timestamp;
        
        emit VaultAnchored(_tokenId, vault.proofChainIPFS, _arweaveTX, _bitcoinOTS);
    }
    
    /**
     * @notice Link fractional token (UnyShareERC1400) to this vault
     */
    function linkFractionalToken(
        uint256 _tokenId,
        address _fractionalToken,
        string calldata _tokenType
    ) external onlyRole(VAULT_MANAGER_ROLE) {
        require(_exists(_tokenId), "Vault does not exist");
        require(_fractionalToken != address(0), "Invalid fractional token");
        
        fractionalTokens[_tokenId].push(_fractionalToken);
        
        emit FractionalTokenLinked(_tokenId, _fractionalToken, _tokenType);
    }
    
    /**
     * @notice Change custodian
     */
    function changeCustodian(
        uint256 _tokenId,
        address _newCustodian
    ) external onlyRole(VAULT_MANAGER_ROLE) {
        require(_exists(_tokenId), "Vault does not exist");
        require(_newCustodian != address(0), "Invalid custodian");
        
        AssetMetadata storage vault = vaults[_tokenId];
        address oldCustodian = vault.custodian;
        
        vault.custodian = _newCustodian;
        vault.lastUpdatedAt = block.timestamp;
        
        emit CustodianChanged(_tokenId, oldCustodian, _newCustodian);
    }
    
    // ============ TRANSFER ENFORCEMENT ============
    
    /**
     * @notice Override transfer to enforce compliance
     */
    function _update(
        address to,
        uint256 tokenId,
        address auth
    ) internal override returns (address) {
        address from = _ownerOf(tokenId);
        
        // Allow minting (from == address(0))
        if (from != address(0) && to != address(0)) {
            AssetMetadata memory vault = vaults[tokenId];
            
            // Check root compliance
            require(
                rootCompliance.checkCompliance(to, "TRANSFER_VAULT"),
                "Root compliance failed for recipient"
            );
            
            // Check TLD compliance
            require(
                tldAuthority.checkHierarchicalCompliance(to, vault.tld),
                "TLD compliance failed for recipient"
            );
            
            // Check jurisdiction authorization
            require(
                jurisdictionShell.authorizeTransaction(from, to, "TRANSFER_VAULT"),
                "Jurisdiction authorization failed"
            );
            
            // Check vault status
            require(
                vault.status == VaultStatus.Active,
                "Vault not active for transfer"
            );
        }
        
        return super._update(to, tokenId, auth);
    }
    
    // ============ VIEW FUNCTIONS ============
    
    function getVault(uint256 _tokenId) external view returns (AssetMetadata memory) {
        require(_exists(_tokenId), "Vault does not exist");
        return vaults[_tokenId];
    }
    
    function getValuationHistory(uint256 _tokenId) external view returns (ValuationHistory[] memory) {
        require(_exists(_tokenId), "Vault does not exist");
        return valuationHistory[_tokenId];
    }
    
    function getFractionalTokens(uint256 _tokenId) external view returns (address[] memory) {
        require(_exists(_tokenId), "Vault does not exist");
        return fractionalTokens[_tokenId];
    }
    
    function getVaultsByTLD(string calldata _tld) external view returns (uint256[] memory) {
        return vaultsByTLD[_tld];
    }
    
    function getVaultsByJurisdiction(string calldata _jurisdiction) external view returns (uint256[] memory) {
        return vaultsByJurisdiction[_jurisdiction];
    }
    
    function getVaultsByClass(AssetClass _class) external view returns (uint256[] memory) {
        return vaultsByClass[_class];
    }
    
    function getTotalValueByClass(AssetClass _class) external view returns (uint256) {
        return totalValueByClass[_class];
    }
    
    function getTotalValueByTLD(string calldata _tld) external view returns (uint256) {
        return totalValueByTLD[_tld];
    }
    
    // ============ OVERRIDES ============
    
    function tokenURI(uint256 tokenId)
        public
        view
        override(ERC721, ERC721URIStorage)
        returns (string memory)
    {
        return super.tokenURI(tokenId);
    }
    
    function supportsInterface(bytes4 interfaceId)
        public
        view
        override(ERC721, ERC721URIStorage, AccessControl)
        returns (bool)
    {
        return super.supportsInterface(interfaceId);
    }
    
    function _exists(uint256 tokenId) internal view returns (bool) {
        return _ownerOf(tokenId) != address(0);
    }
}
