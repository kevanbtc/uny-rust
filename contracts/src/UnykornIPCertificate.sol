// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/token/ERC721/extensions/ERC721URIStorage.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title UnykornIPCertificate
 * @notice ERC-721 NFT representing cryptographic proof of intellectual property ownership
 * @dev Immutable IP certificates with permanent IPFS/Arweave references
 * 
 * Each certificate represents:
 * - Complete source code corpus
 * - Cryptographic hash manifest (SHA-256)
 * - Timestamp proof of creation
 * - Legal authorship declaration
 * - Permanent IPFS/Arweave storage links
 * 
 * This is NOT transferable by default - it represents authorship proof, not ownership transfer.
 * Transfers require explicit authorization to maintain chain of custody.
 */
contract UnykornIPCertificate is ERC721, ERC721URIStorage, Ownable {
    
    // ============================================
    // State Variables
    // ============================================
    
    uint256 private _nextTokenId;
    
    struct IPCertificate {
        string ipfs_cid;              // IPFS content identifier
        string arweave_tx;            // Arweave transaction ID
        bytes32 manifest_hash;        // SHA-256 hash of IP manifest
        uint256 file_count;           // Number of files in corpus
        uint256 timestamp;            // Block timestamp of minting
        address creator;              // Original creator address
        string legal_declaration_uri; // URI to legal declaration document
        bool transfer_locked;         // If true, cannot be transferred (soulbound)
    }
    
    // Token ID => IP Certificate data
    mapping(uint256 => IPCertificate) public certificates;
    
    // Creator address => list of their certificate token IDs
    mapping(address => uint256[]) public creatorCertificates;
    
    // Manifest hash => token ID (prevents duplicate certificates)
    mapping(bytes32 => uint256) public manifestToToken;
    
    // ============================================
    // Events
    // ============================================
    
    event IPCertificateMinted(
        uint256 indexed tokenId,
        address indexed creator,
        bytes32 manifest_hash,
        string ipfs_cid,
        uint256 file_count,
        uint256 timestamp
    );
    
    event IPFSCIDUpdated(uint256 indexed tokenId, string new_cid);
    event ArweaveTXUpdated(uint256 indexed tokenId, string new_tx);
    event TransferLockToggled(uint256 indexed tokenId, bool locked);
    event LegalDeclarationUpdated(uint256 indexed tokenId, string new_uri);
    
    // ============================================
    // Constructor
    // ============================================
    
    constructor(address initialOwner) 
        ERC721("Unykorn IP Certificate", "UNYIP") 
        Ownable(initialOwner) 
    {
        _nextTokenId = 1; // Start at token ID 1
    }
    
    // ============================================
    // Minting Functions
    // ============================================
    
    /**
     * @notice Mint a new IP Certificate NFT
     * @param creator Address of the IP creator
     * @param manifest_hash SHA-256 hash of the IP manifest file
     * @param file_count Number of files in the IP corpus
     * @param ipfs_cid IPFS content identifier (can be empty initially)
     * @param arweave_tx Arweave transaction ID (can be empty initially)
     * @param legal_declaration_uri URI to legal declaration document
     * @param transfer_locked If true, certificate is soulbound (non-transferable)
     * @return tokenId The ID of the newly minted certificate
     */
    function mintIPCertificate(
        address creator,
        bytes32 manifest_hash,
        uint256 file_count,
        string memory ipfs_cid,
        string memory arweave_tx,
        string memory legal_declaration_uri,
        bool transfer_locked
    ) external onlyOwner returns (uint256) {
        require(creator != address(0), "Invalid creator address");
        require(manifest_hash != bytes32(0), "Invalid manifest hash");
        require(manifestToToken[manifest_hash] == 0, "IP already certified with this manifest");
        
        uint256 tokenId = _nextTokenId++;
        
        // Mint NFT to creator
        _safeMint(creator, tokenId);
        
        // Store certificate data
        certificates[tokenId] = IPCertificate({
            ipfs_cid: ipfs_cid,
            arweave_tx: arweave_tx,
            manifest_hash: manifest_hash,
            file_count: file_count,
            timestamp: block.timestamp,
            creator: creator,
            legal_declaration_uri: legal_declaration_uri,
            transfer_locked: transfer_locked
        });
        
        // Track certificate for creator
        creatorCertificates[creator].push(tokenId);
        
        // Prevent duplicate manifests
        manifestToToken[manifest_hash] = tokenId;
        
        emit IPCertificateMinted(
            tokenId,
            creator,
            manifest_hash,
            ipfs_cid,
            file_count,
            block.timestamp
        );
        
        return tokenId;
    }
    
    /**
     * @notice Mint IP Certificate for Kevan Burns - Unykorn Financial Operating System
     * @dev Convenience function with pre-filled Unykorn system data
     */
    function mintUnykornIPCertificate(
        address creator,
        bytes32 manifest_hash,
        uint256 file_count,
        string memory ipfs_cid
    ) external onlyOwner returns (uint256) {
        return mintIPCertificate(
            creator,
            manifest_hash,
            file_count,
            ipfs_cid,
            "", // Arweave TX to be added later
            "", // Legal declaration URI to be added later
            true // Transfer locked (soulbound authorship proof)
        );
    }
    
    // ============================================
    // Update Functions
    // ============================================
    
    /**
     * @notice Update IPFS CID for a certificate (e.g., after uploading to IPFS)
     */
    function updateIPFSCID(uint256 tokenId, string memory new_cid) external {
        require(_exists(tokenId), "Token does not exist");
        require(
            msg.sender == certificates[tokenId].creator || msg.sender == owner(),
            "Only creator or contract owner can update"
        );
        
        certificates[tokenId].ipfs_cid = new_cid;
        emit IPFSCIDUpdated(tokenId, new_cid);
    }
    
    /**
     * @notice Update Arweave transaction ID for a certificate
     */
    function updateArweaveTX(uint256 tokenId, string memory new_tx) external {
        require(_exists(tokenId), "Token does not exist");
        require(
            msg.sender == certificates[tokenId].creator || msg.sender == owner(),
            "Only creator or contract owner can update"
        );
        
        certificates[tokenId].arweave_tx = new_tx;
        emit ArweaveTXUpdated(tokenId, new_tx);
    }
    
    /**
     * @notice Update legal declaration URI
     */
    function updateLegalDeclaration(uint256 tokenId, string memory new_uri) external {
        require(_exists(tokenId), "Token does not exist");
        require(
            msg.sender == certificates[tokenId].creator || msg.sender == owner(),
            "Only creator or contract owner can update"
        );
        
        certificates[tokenId].legal_declaration_uri = new_uri;
        emit LegalDeclarationUpdated(tokenId, new_uri);
    }
    
    /**
     * @notice Toggle transfer lock (soulbound status)
     * @dev Only creator or owner can unlock for licensing/transfer purposes
     */
    function toggleTransferLock(uint256 tokenId) external {
        require(_exists(tokenId), "Token does not exist");
        require(
            msg.sender == certificates[tokenId].creator || msg.sender == owner(),
            "Only creator or contract owner can toggle lock"
        );
        
        certificates[tokenId].transfer_locked = !certificates[tokenId].transfer_locked;
        emit TransferLockToggled(tokenId, certificates[tokenId].transfer_locked);
    }
    
    // ============================================
    // Query Functions
    // ============================================
    
    /**
     * @notice Get complete certificate data for a token
     */
    function getCertificate(uint256 tokenId) external view returns (IPCertificate memory) {
        require(_exists(tokenId), "Token does not exist");
        return certificates[tokenId];
    }
    
    /**
     * @notice Get all certificate IDs for a creator
     */
    function getCertificatesByCreator(address creator) external view returns (uint256[] memory) {
        return creatorCertificates[creator];
    }
    
    /**
     * @notice Check if a manifest hash has already been certified
     */
    function isManifestCertified(bytes32 manifest_hash) external view returns (bool) {
        return manifestToToken[manifest_hash] != 0;
    }
    
    /**
     * @notice Get token ID for a manifest hash
     */
    function getTokenByManifest(bytes32 manifest_hash) external view returns (uint256) {
        return manifestToToken[manifest_hash];
    }
    
    /**
     * @notice Verify that a certificate is authentic and matches expected data
     */
    function verifyCertificate(
        uint256 tokenId,
        bytes32 expected_manifest_hash
    ) external view returns (bool) {
        if (!_exists(tokenId)) return false;
        return certificates[tokenId].manifest_hash == expected_manifest_hash;
    }
    
    // ============================================
    // Transfer Override (Soulbound Logic)
    // ============================================
    
    /**
     * @dev Override transfer to enforce soulbound logic when transfer_locked is true
     */
    function _update(
        address to,
        uint256 tokenId,
        address auth
    ) internal virtual override returns (address) {
        address from = _ownerOf(tokenId);
        
        // Allow minting (from == address(0))
        if (from == address(0)) {
            return super._update(to, tokenId, auth);
        }
        
        // Check if transfer is locked
        if (certificates[tokenId].transfer_locked) {
            require(
                msg.sender == owner() || msg.sender == certificates[tokenId].creator,
                "IP Certificate is transfer-locked (soulbound)"
            );
        }
        
        return super._update(to, tokenId, auth);
    }
    
    // ============================================
    // Metadata Functions
    // ============================================
    
    /**
     * @notice Generate metadata URI for a certificate
     * @dev Override to provide custom metadata structure
     */
    function tokenURI(uint256 tokenId)
        public
        view
        override(ERC721, ERC721URIStorage)
        returns (string memory)
    {
        require(_exists(tokenId), "Token does not exist");
        
        // If IPFS CID exists, return it
        if (bytes(certificates[tokenId].ipfs_cid).length > 0) {
            return string(abi.encodePacked("ipfs://", certificates[tokenId].ipfs_cid));
        }
        
        // Otherwise return default URI
        return super.tokenURI(tokenId);
    }
    
    /**
     * @notice Check if token exists
     */
    function _exists(uint256 tokenId) internal view returns (bool) {
        return _ownerOf(tokenId) != address(0);
    }
    
    /**
     * @dev Required override for ERC721URIStorage
     */
    function supportsInterface(bytes4 interfaceId)
        public
        view
        override(ERC721, ERC721URIStorage)
        returns (bool)
    {
        return super.supportsInterface(interfaceId);
    }
}
