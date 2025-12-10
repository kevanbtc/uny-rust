// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/token/ERC721/extensions/ERC721URIStorage.sol";
import "@openzeppelin/contracts/access/AccessControl.sol";
import "@openzeppelin/contracts/utils/Counters.sol";

/**
 * @title OptimaGlobalVaults
 * @dev NFT collection representing €200M Santander promissory note vault series
 * @notice Each NFT represents legal ownership of physical promissory notes held in custody
 */
contract OptimaGlobalVaults is ERC721, ERC721URIStorage, AccessControl {
    using Counters for Counters.Counter;
    
    bytes32 public constant MINTER_ROLE = keccak256("MINTER_ROLE");
    bytes32 public constant CUSTODIAN_ROLE = keccak256("CUSTODIAN_ROLE");
    
    Counters.Counter private _tokenIdCounter;
    
    // Vault metadata structure
    struct VaultMetadata {
        string vaultId;           // e.g., "VAULT-SAN-001"
        string instrumentType;    // "Promissory Note"
        string serialNumber;      // Santander serial number
        uint256 faceValueEUR;     // Face value in EUR cents (20000000000 = €200M)
        string issuerBIC;         // BSCHESMM (Santander Spain)
        string custodianName;     // Physical custodian
        uint256 maturityDate;     // Unix timestamp
        bool isNotarized;         // Notarization status
        bool hasApostille;        // Apostille status
        string ipfsDocumentHash;  // IPFS CID of physical document scan
    }
    
    // Token ID => Vault metadata
    mapping(uint256 => VaultMetadata) public vaults;
    
    // Vault ID => Token ID (reverse lookup)
    mapping(string => uint256) public vaultIdToTokenId;
    
    // Total face value of all vaults in EUR cents
    uint256 public totalFaceValue;
    
    event VaultMinted(
        uint256 indexed tokenId,
        string vaultId,
        uint256 faceValueEUR,
        address indexed owner
    );
    
    event VaultMetadataUpdated(
        uint256 indexed tokenId,
        string ipfsDocumentHash
    );
    
    constructor() ERC721("Optima Global Santander Vault Series 2026", "OPT-VAULT") {
        _grantRole(DEFAULT_ADMIN_ROLE, msg.sender);
        _grantRole(MINTER_ROLE, msg.sender);
        _grantRole(CUSTODIAN_ROLE, msg.sender);
    }
    
    /**
     * @dev Mint new vault NFT with metadata
     * @param to Address to receive the NFT
     * @param vaultId Unique vault identifier (e.g., "VAULT-SAN-001")
     * @param metadata Complete vault metadata
     * @param tokenURI IPFS URI for NFT metadata JSON
     */
    function mintVault(
        address to,
        string memory vaultId,
        VaultMetadata memory metadata,
        string memory tokenURI
    ) public onlyRole(MINTER_ROLE) returns (uint256) {
        require(bytes(vaultId).length > 0, "Invalid vault ID");
        require(vaultIdToTokenId[vaultId] == 0, "Vault already minted");
        require(metadata.faceValueEUR > 0, "Invalid face value");
        
        uint256 tokenId = _tokenIdCounter.current();
        _tokenIdCounter.increment();
        
        _safeMint(to, tokenId);
        _setTokenURI(tokenId, tokenURI);
        
        vaults[tokenId] = metadata;
        vaultIdToTokenId[vaultId] = tokenId;
        totalFaceValue += metadata.faceValueEUR;
        
        emit VaultMinted(tokenId, vaultId, metadata.faceValueEUR, to);
        
        return tokenId;
    }
    
    /**
     * @dev Update IPFS document hash for a vault (when physical docs are uploaded)
     * @param tokenId Token ID of the vault
     * @param ipfsHash New IPFS CID for document
     */
    function updateDocumentHash(
        uint256 tokenId,
        string memory ipfsHash
    ) public onlyRole(CUSTODIAN_ROLE) {
        require(_exists(tokenId), "Vault does not exist");
        require(bytes(ipfsHash).length > 0, "Invalid IPFS hash");
        
        vaults[tokenId].ipfsDocumentHash = ipfsHash;
        
        emit VaultMetadataUpdated(tokenId, ipfsHash);
    }
    
    /**
     * @dev Get complete vault metadata
     * @param tokenId Token ID of the vault
     */
    function getVaultMetadata(uint256 tokenId) public view returns (VaultMetadata memory) {
        require(_exists(tokenId), "Vault does not exist");
        return vaults[tokenId];
    }
    
    /**
     * @dev Get token ID from vault ID
     * @param vaultId Vault identifier (e.g., "VAULT-SAN-001")
     */
    function getTokenIdByVaultId(string memory vaultId) public view returns (uint256) {
        uint256 tokenId = vaultIdToTokenId[vaultId];
        require(tokenId > 0 || (tokenId == 0 && _exists(0)), "Vault not found");
        return tokenId;
    }
    
    /**
     * @dev Get total number of minted vaults
     */
    function totalSupply() public view returns (uint256) {
        return _tokenIdCounter.current();
    }
    
    /**
     * @dev Prevent token transfers (vaults are non-transferable institutional assets)
     */
    function _beforeTokenTransfer(
        address from,
        address to,
        uint256 tokenId,
        uint256 batchSize
    ) internal virtual override {
        require(from == address(0) || to == address(0), "Vaults are non-transferable");
        super._beforeTokenTransfer(from, to, tokenId, batchSize);
    }
    
    // Override required functions
    function _burn(uint256 tokenId) internal override(ERC721, ERC721URIStorage) {
        super._burn(tokenId);
    }
    
    function tokenURI(uint256 tokenId) public view override(ERC721, ERC721URIStorage) returns (string memory) {
        return super.tokenURI(tokenId);
    }
    
    function supportsInterface(bytes4 interfaceId) public view override(ERC721, ERC721URIStorage, AccessControl) returns (bool) {
        return super.supportsInterface(interfaceId);
    }
}
