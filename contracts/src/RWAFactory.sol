// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/token/ERC721/ERC721.sol";

/**
 * @title RWAFactory
 * @notice Real-World Asset NFT minting with verification
 */
contract RWAFactory is ERC721, Ownable {
    
    enum AssetType {
        RealEstate,
        IntellectualProperty,
        Commodity,
        BusinessEquity,
        Art
    }
    
    struct RWAAsset {
        uint256 tokenId;
        address owner;
        AssetType assetType;
        string name;
        string description;
        uint256 estimatedValue;
        string[] ipfsDocuments;
        bool verified;
        bool fractionalized;
        uint256 mintedAt;
    }
    
    mapping(uint256 => RWAAsset) public assets;
    mapping(address => uint256[]) public ownerAssets;
    uint256 private _tokenIdCounter;
    
    address public creditLedger;
    uint256 public constant MINT_COST_CREDITS = 4900;
    
    event RWAMinted(uint256 indexed tokenId, address owner, AssetType assetType, string name);
    event RWAVerified(uint256 indexed tokenId, address verifier);
    
    constructor(address _creditLedger) ERC721("Unykorn RWA", "RWA") Ownable(msg.sender) {
        creditLedger = _creditLedger;
    }
    
    function mintRWA(
        address owner,
        AssetType assetType,
        string memory name,
        string memory description,
        uint256 estimatedValue,
        string[] memory ipfsDocuments
    ) external returns (uint256) {
        // In production, consume credits from owner
        // ICreditLedger(creditLedger).consumeCredits(owner, MINT_COST_CREDITS, "rwa_mint", "");
        
        uint256 tokenId = _tokenIdCounter++;
        _safeMint(owner, tokenId);
        
        assets[tokenId] = RWAAsset({
            tokenId: tokenId,
            owner: owner,
            assetType: assetType,
            name: name,
            description: description,
            estimatedValue: estimatedValue,
            ipfsDocuments: ipfsDocuments,
            verified: false,
            fractionalized: false,
            mintedAt: block.timestamp
        });
        
        ownerAssets[owner].push(tokenId);
        
        emit RWAMinted(tokenId, owner, assetType, name);
        
        return tokenId;
    }
    
    function verifyRWA(uint256 tokenId) external onlyOwner {
        require(assets[tokenId].tokenId == tokenId, "Asset does not exist");
        assets[tokenId].verified = true;
        emit RWAVerified(tokenId, msg.sender);
    }
    
    function getAsset(uint256 tokenId) external view returns (RWAAsset memory) {
        return assets[tokenId];
    }
    
    function getOwnerAssets(address owner) external view returns (uint256[] memory) {
        return ownerAssets[owner];
    }
}
