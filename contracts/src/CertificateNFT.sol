// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title CertificateNFT
 * @notice Visual certificate NFTs for TLDs with IPFS metadata
 * @dev Transferrable, displays validator signatures and trust indicators
 */
contract CertificateNFT is ERC721, Ownable {
    
    struct Certificate {
        uint256 tokenId;
        string tldName;
        address tldOwner;
        uint8 tier;
        string ipfsHash;          // Certificate image + metadata
        uint256 issuedAt;
        string[] validatorSignatures; // 6 validator class signatures
    }
    
    mapping(uint256 => Certificate) public certificates;
    uint256 private _tokenIdCounter;
    
    address public tldRegistry;
    
    event CertificateMinted(uint256 indexed tokenId, string tldName, address owner, string ipfsHash);
    
    constructor() ERC721("Unykorn TLD Certificate", "CERT") Ownable(msg.sender) {}
    
    function mintCertificate(
        address to,
        string memory tldName,
        uint8 tier
    ) external returns (uint256) {
        require(msg.sender == tldRegistry || msg.sender == owner(), "Unauthorized");
        
        uint256 tokenId = _tokenIdCounter++;
        _safeMint(to, tokenId);
        
        certificates[tokenId] = Certificate({
            tokenId: tokenId,
            tldName: tldName,
            tldOwner: to,
            tier: tier,
            ipfsHash: "",
            issuedAt: block.timestamp,
            validatorSignatures: new string[](0)
        });
        
        emit CertificateMinted(tokenId, tldName, to, "");
        
        return tokenId;
    }
    
    function updateIPFSHash(uint256 tokenId, string memory ipfsHash) external {
        require(msg.sender == tldRegistry || msg.sender == owner(), "Unauthorized");
        certificates[tokenId].ipfsHash = ipfsHash;
    }
    
    function addValidatorSignature(uint256 tokenId, string memory signature) external {
        require(msg.sender == tldRegistry || msg.sender == owner(), "Unauthorized");
        certificates[tokenId].validatorSignatures.push(signature);
    }
    
    function setTLDRegistry(address _tldRegistry) external onlyOwner {
        tldRegistry = _tldRegistry;
    }
    
    function getCertificate(uint256 tokenId) external view returns (Certificate memory) {
        return certificates[tokenId];
    }
}
