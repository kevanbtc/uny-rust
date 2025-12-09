// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/token/ERC721/ERC721.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@openzeppelin/contracts/utils/ReentrancyGuard.sol";

/**
 * @title TLDRegistry
 * @notice Soulbound TLD NFT Registry with dynamic pricing and affiliate payouts
 * @dev Each TLD is non-transferrable after mint, creates vault account, deploys subdomain factory
 */
contract TLDRegistry is ERC721, Ownable, ReentrancyGuard {
    
    // ============ Structs ============
    
    struct TLD {
        string name;              // e.g., "agent"
        address owner;            // Current owner (soulbound)
        uint8 tier;               // 0=Standard, 1=Professional, 2=Premium
        uint256 tokenId;          // TLD NFT token ID
        uint256 certificateTokenId; // Certificate NFT token ID
        address vaultAccount;     // ERC-6551 vault address
        uint256 subdomainQuota;   // 500, 2000, or 5000
        uint256 subdomainCount;   // Current subdomain count
        uint256 mintedAt;         // Block timestamp
        string ipfsHash;          // Certificate IPFS hash
        bool fractionalized;      // Has been fractionalized
    }
    
    struct Tier {
        uint256 basePrice;        // Base price in wei
        uint256 currentPrice;     // Current dynamic price
        uint256 subdomainQuota;   // Max subdomains
        uint256 mintCount;        // Total minted in this tier
        uint256 priceIncrement;   // Price increase per 10 mints
    }
    
    // ============ State Variables ============
    
    uint256 private _tokenIdCounter;
    
    mapping(string => bool) public tldExists;
    mapping(string => TLD) public tlds;
    mapping(uint256 => string) public tokenIdToTld;
    mapping(address => string[]) public ownerTlds;
    
    Tier[3] public tiers; // Standard, Professional, Premium
    
    address public certificateNFT;
    address public subdomainFactory;
    address public vaultFactory;
    address public affiliateEngine;
    
    uint256 public constant PRICE_INCREMENT_INTERVAL = 10;
    
    // ============ Events ============
    
    event TLDMinted(
        string indexed tldName,
        address indexed owner,
        uint8 tier,
        uint256 tldTokenId,
        uint256 certificateTokenId,
        address vaultAccount,
        uint256 price
    );
    
    event TLDTransferAttempted(string tldName, address from, address to);
    event PriceUpdated(uint8 tier, uint256 oldPrice, uint256 newPrice);
    event SubdomainCreated(string tldName, string subdomain, address owner);
    
    // ============ Constructor ============
    
    constructor(
        address _certificateNFT,
        address _subdomainFactory,
        address _vaultFactory,
        address _affiliateEngine
    ) ERC721("Unykorn TLD", "TLD") Ownable(msg.sender) {
        certificateNFT = _certificateNFT;
        subdomainFactory = _subdomainFactory;
        vaultFactory = _vaultFactory;
        affiliateEngine = _affiliateEngine;
        
        // Initialize tiers
        tiers[0] = Tier({
            basePrice: 0.25 ether,      // $499 at $2000 ETH
            currentPrice: 0.25 ether,
            subdomainQuota: 500,
            mintCount: 0,
            priceIncrement: 0.025 ether // +$50 per 10 mints
        });
        
        tiers[1] = Tier({
            basePrice: 1.5 ether,       // $2,999 at $2000 ETH
            currentPrice: 1.5 ether,
            subdomainQuota: 2000,
            mintCount: 0,
            priceIncrement: 0.15 ether
        });
        
        tiers[2] = Tier({
            basePrice: 5 ether,         // $9,999 at $2000 ETH
            currentPrice: 5 ether,
            subdomainQuota: 5000,
            mintCount: 0,
            priceIncrement: 0.5 ether
        });
    }
    
    // ============ Modifiers ============
    
    modifier validTLD(string memory name) {
        require(bytes(name).length >= 2 && bytes(name).length <= 20, "Invalid TLD length");
        require(!tldExists[name], "TLD already minted");
        _;
    }
    
    modifier validTier(uint8 tier) {
        require(tier <= 2, "Invalid tier");
        _;
    }
    
    // ============ Main Functions ============
    
    /**
     * @notice Mint a new TLD with soulbound property
     * @param name TLD name (without dot)
     * @param tier Tier level (0, 1, or 2)
     * @param referrer Optional affiliate referrer address
     */
    function mintTLD(
        string memory name,
        uint8 tier,
        address referrer
    ) external payable nonReentrant validTLD(name) validTier(tier) {
        Tier storage tierData = tiers[tier];
        
        require(msg.value >= tierData.currentPrice, "Insufficient payment");
        
        // Mint soulbound TLD NFT
        uint256 tldTokenId = _tokenIdCounter++;
        _safeMint(msg.sender, tldTokenId);
        
        // Mint certificate NFT
        uint256 certTokenId = ICertificateNFT(certificateNFT).mintCertificate(
            msg.sender,
            name,
            tier
        );
        
        // Create ERC-6551 vault account
        address vaultAccount = IVaultFactory(vaultFactory).createVault(
            address(this),
            tldTokenId
        );
        
        // Store TLD data
        TLD storage tld = tlds[name];
        tld.name = name;
        tld.owner = msg.sender;
        tld.tier = tier;
        tld.tokenId = tldTokenId;
        tld.certificateTokenId = certTokenId;
        tld.vaultAccount = vaultAccount;
        tld.subdomainQuota = tierData.subdomainQuota;
        tld.subdomainCount = 0;
        tld.mintedAt = block.timestamp;
        tld.fractionalized = false;
        
        tldExists[name] = true;
        tokenIdToTld[tldTokenId] = name;
        ownerTlds[msg.sender].push(name);
        
        // Handle affiliate payouts
        if (referrer != address(0) && referrer != msg.sender) {
            IAffiliateEngine(affiliateEngine).registerPurchase(
                msg.sender,
                referrer,
                msg.value,
                "TLD"
            );
        }
        
        // Update dynamic pricing
        tierData.mintCount++;
        if (tierData.mintCount % PRICE_INCREMENT_INTERVAL == 0) {
            uint256 oldPrice = tierData.currentPrice;
            tierData.currentPrice += tierData.priceIncrement;
            emit PriceUpdated(tier, oldPrice, tierData.currentPrice);
        }
        
        emit TLDMinted(
            name,
            msg.sender,
            tier,
            tldTokenId,
            certTokenId,
            vaultAccount,
            msg.value
        );
    }
    
    /**
     * @notice Create a subdomain under owned TLD
     * @param tldName Parent TLD name
     * @param subdomain Subdomain name
     * @param subdomainOwner Address to receive subdomain
     */
    function createSubdomain(
        string memory tldName,
        string memory subdomain,
        address subdomainOwner
    ) external {
        require(tldExists[tldName], "TLD does not exist");
        TLD storage tld = tlds[tldName];
        require(tld.owner == msg.sender, "Not TLD owner");
        require(tld.subdomainCount < tld.subdomainQuota, "Subdomain quota exceeded");
        
        // Call subdomain factory
        ISubdomainFactory(subdomainFactory).createSubdomain(
            tldName,
            subdomain,
            subdomainOwner
        );
        
        tld.subdomainCount++;
        
        emit SubdomainCreated(tldName, subdomain, subdomainOwner);
    }
    
    /**
     * @notice Override transfer to make TLDs soulbound
     */
    function _update(
        address to,
        uint256 tokenId,
        address auth
    ) internal virtual override returns (address) {
        address from = _ownerOf(tokenId);
        
        // Allow minting (from == address(0))
        // Block transfers (from != address(0))
        if (from != address(0)) {
            string memory tldName = tokenIdToTld[tokenId];
            emit TLDTransferAttempted(tldName, from, to);
            revert("TLD is soulbound");
        }
        
        return super._update(to, tokenId, auth);
    }
    
    // ============ View Functions ============
    
    function getTLD(string memory name) external view returns (TLD memory) {
        require(tldExists[name], "TLD does not exist");
        return tlds[name];
    }
    
    function getTierPrice(uint8 tier) external view validTier(tier) returns (uint256) {
        return tiers[tier].currentPrice;
    }
    
    function getOwnerTLDs(address owner) external view returns (string[] memory) {
        return ownerTlds[owner];
    }
    
    function isAvailable(string memory name) external view returns (bool) {
        return !tldExists[name];
    }
    
    // ============ Admin Functions ============
    
    function withdraw() external onlyOwner {
        uint256 balance = address(this).balance;
        require(balance > 0, "No balance to withdraw");
        payable(owner()).transfer(balance);
    }
    
    function updateContracts(
        address _certificateNFT,
        address _subdomainFactory,
        address _vaultFactory,
        address _affiliateEngine
    ) external onlyOwner {
        if (_certificateNFT != address(0)) certificateNFT = _certificateNFT;
        if (_subdomainFactory != address(0)) subdomainFactory = _subdomainFactory;
        if (_vaultFactory != address(0)) vaultFactory = _vaultFactory;
        if (_affiliateEngine != address(0)) affiliateEngine = _affiliateEngine;
    }
}

// ============ Interfaces ============

interface ICertificateNFT {
    function mintCertificate(address to, string memory tldName, uint8 tier) external returns (uint256);
}

interface IVaultFactory {
    function createVault(address tokenContract, uint256 tokenId) external returns (address);
}

interface ISubdomainFactory {
    function createSubdomain(string memory tld, string memory subdomain, address owner) external;
}

interface IAffiliateEngine {
    function registerPurchase(address buyer, address referrer, uint256 amount, string memory productType) external;
}
