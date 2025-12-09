// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/access/Ownable.sol";
import "./UnykornIPCertificate.sol";

/**
 * @title UnykornIPVault
 * @notice ERC-6551 Token-Bound Account for IP Certificate management
 * @dev This vault is controlled by the IP Certificate NFT holder
 * 
 * The vault enables:
 * - Licensing agreements stored on-chain
 * - Royalty collection from IP usage
 * - Sub-licensing management
 * - IP transfer coordination
 * - Patent/trademark filing records
 * - Legal dispute documentation
 */
contract UnykornIPVault is Ownable {
    
    // ============================================
    // State Variables
    // ============================================
    
    // The IP Certificate NFT that controls this vault
    address public immutable certificateContract;
    uint256 public immutable certificateTokenId;
    
    // Licensing tracking
    struct License {
        address licensee;           // Who has the license
        string license_type;        // "Commercial", "Research", "Educational", etc.
        uint256 granted_at;         // When license was granted
        uint256 expires_at;         // Expiration timestamp (0 = perpetual)
        uint256 royalty_rate_bps;   // Royalty rate in basis points (100 = 1%)
        bool is_active;             // License status
        string terms_uri;           // URI to license terms document
    }
    
    // License ID => License data
    mapping(uint256 => License) public licenses;
    uint256 private _nextLicenseId;
    
    // Licensee address => list of their license IDs
    mapping(address => uint256[]) public licensesByLicensee;
    
    // Royalty payments tracking
    struct RoyaltyPayment {
        address payer;
        uint256 amount;
        uint256 timestamp;
        uint256 license_id;
        string description;
    }
    
    RoyaltyPayment[] public royaltyHistory;
    
    // Patent/trademark filing records
    struct LegalFiling {
        string filing_type;         // "Patent", "Trademark", "Copyright"
        string filing_number;       // Patent/trademark number
        string jurisdiction;        // "US", "EU", "International", etc.
        uint256 filed_at;
        string status;              // "Pending", "Granted", "Rejected"
        string document_uri;        // URI to filing documents
    }
    
    LegalFiling[] public legalFilings;
    
    // IP updates tracking (version history)
    struct IPUpdate {
        bytes32 new_manifest_hash;
        string ipfs_cid;
        uint256 updated_at;
        string description;
    }
    
    IPUpdate[] public ipUpdates;
    
    // ============================================
    // Events
    // ============================================
    
    event LicenseGranted(
        uint256 indexed license_id,
        address indexed licensee,
        string license_type,
        uint256 royalty_rate_bps
    );
    
    event LicenseRevoked(uint256 indexed license_id, string reason);
    event RoyaltyReceived(address indexed payer, uint256 amount, uint256 license_id);
    event LegalFilingAdded(string filing_type, string filing_number, string jurisdiction);
    event IPVersionUpdated(bytes32 new_manifest_hash, string ipfs_cid);
    
    // ============================================
    // Modifiers
    // ============================================
    
    /**
     * @notice Only the holder of the IP Certificate NFT can execute
     */
    modifier onlyCertificateHolder() {
        address holder = UnykornIPCertificate(certificateContract).ownerOf(certificateTokenId);
        require(msg.sender == holder, "Not IP Certificate holder");
        _;
    }
    
    // ============================================
    // Constructor
    // ============================================
    
    constructor(
        address _certificateContract,
        uint256 _certificateTokenId,
        address initialOwner
    ) Ownable(initialOwner) {
        require(_certificateContract != address(0), "Invalid certificate contract");
        certificateContract = _certificateContract;
        certificateTokenId = _certificateTokenId;
        _nextLicenseId = 1;
    }
    
    // ============================================
    // Licensing Functions
    // ============================================
    
    /**
     * @notice Grant a license to use the IP
     * @param licensee Address receiving the license
     * @param license_type Type of license ("Commercial", "Research", etc.)
     * @param expires_at Expiration timestamp (0 for perpetual)
     * @param royalty_rate_bps Royalty rate in basis points
     * @param terms_uri URI to license agreement document
     */
    function grantLicense(
        address licensee,
        string memory license_type,
        uint256 expires_at,
        uint256 royalty_rate_bps,
        string memory terms_uri
    ) external onlyCertificateHolder returns (uint256) {
        require(licensee != address(0), "Invalid licensee");
        require(royalty_rate_bps <= 10000, "Royalty rate cannot exceed 100%");
        
        uint256 licenseId = _nextLicenseId++;
        
        licenses[licenseId] = License({
            licensee: licensee,
            license_type: license_type,
            granted_at: block.timestamp,
            expires_at: expires_at,
            royalty_rate_bps: royalty_rate_bps,
            is_active: true,
            terms_uri: terms_uri
        });
        
        licensesByLicensee[licensee].push(licenseId);
        
        emit LicenseGranted(licenseId, licensee, license_type, royalty_rate_bps);
        
        return licenseId;
    }
    
    /**
     * @notice Revoke a license
     */
    function revokeLicense(uint256 license_id, string memory reason) 
        external 
        onlyCertificateHolder 
    {
        require(licenses[license_id].is_active, "License not active");
        licenses[license_id].is_active = false;
        
        emit LicenseRevoked(license_id, reason);
    }
    
    /**
     * @notice Check if a license is currently valid
     */
    function isLicenseValid(uint256 license_id) external view returns (bool) {
        License memory license = licenses[license_id];
        
        if (!license.is_active) return false;
        if (license.expires_at == 0) return true; // Perpetual
        return block.timestamp < license.expires_at;
    }
    
    /**
     * @notice Get all licenses for a licensee
     */
    function getLicensesByLicensee(address licensee) 
        external 
        view 
        returns (uint256[] memory) 
    {
        return licensesByLicensee[licensee];
    }
    
    // ============================================
    // Royalty Functions
    // ============================================
    
    /**
     * @notice Receive royalty payment for IP usage
     * @param license_id The license this payment is for
     * @param description Description of what this payment covers
     */
    function payRoyalty(uint256 license_id, string memory description) 
        external 
        payable 
    {
        require(msg.value > 0, "Payment required");
        require(licenses[license_id].is_active, "License not active");
        
        royaltyHistory.push(RoyaltyPayment({
            payer: msg.sender,
            amount: msg.value,
            timestamp: block.timestamp,
            license_id: license_id,
            description: description
        }));
        
        emit RoyaltyReceived(msg.sender, msg.value, license_id);
    }
    
    /**
     * @notice Withdraw accumulated royalties
     */
    function withdrawRoyalties(address payable recipient) 
        external 
        onlyCertificateHolder 
    {
        uint256 balance = address(this).balance;
        require(balance > 0, "No royalties to withdraw");
        
        (bool success, ) = recipient.call{value: balance}("");
        require(success, "Transfer failed");
    }
    
    /**
     * @notice Get total royalties received
     */
    function getTotalRoyalties() external view returns (uint256) {
        uint256 total = 0;
        for (uint256 i = 0; i < royaltyHistory.length; i++) {
            total += royaltyHistory[i].amount;
        }
        return total;
    }
    
    /**
     * @notice Get royalty payment history
     */
    function getRoyaltyHistory() external view returns (RoyaltyPayment[] memory) {
        return royaltyHistory;
    }
    
    // ============================================
    // Legal Filing Functions
    // ============================================
    
    /**
     * @notice Record a patent, trademark, or copyright filing
     */
    function addLegalFiling(
        string memory filing_type,
        string memory filing_number,
        string memory jurisdiction,
        string memory status,
        string memory document_uri
    ) external onlyCertificateHolder {
        legalFilings.push(LegalFiling({
            filing_type: filing_type,
            filing_number: filing_number,
            jurisdiction: jurisdiction,
            filed_at: block.timestamp,
            status: status,
            document_uri: document_uri
        }));
        
        emit LegalFilingAdded(filing_type, filing_number, jurisdiction);
    }
    
    /**
     * @notice Update status of a legal filing
     */
    function updateFilingStatus(uint256 filing_index, string memory new_status) 
        external 
        onlyCertificateHolder 
    {
        require(filing_index < legalFilings.length, "Invalid filing index");
        legalFilings[filing_index].status = new_status;
    }
    
    /**
     * @notice Get all legal filings
     */
    function getLegalFilings() external view returns (LegalFiling[] memory) {
        return legalFilings;
    }
    
    // ============================================
    // IP Version Management
    // ============================================
    
    /**
     * @notice Record an update to the IP (new version)
     * @dev This creates a version history while maintaining original certificate
     */
    function recordIPUpdate(
        bytes32 new_manifest_hash,
        string memory ipfs_cid,
        string memory description
    ) external onlyCertificateHolder {
        ipUpdates.push(IPUpdate({
            new_manifest_hash: new_manifest_hash,
            ipfs_cid: ipfs_cid,
            updated_at: block.timestamp,
            description: description
        }));
        
        emit IPVersionUpdated(new_manifest_hash, ipfs_cid);
    }
    
    /**
     * @notice Get IP update history
     */
    function getIPUpdates() external view returns (IPUpdate[] memory) {
        return ipUpdates;
    }
    
    /**
     * @notice Get the latest version of the IP
     */
    function getLatestVersion() external view returns (IPUpdate memory) {
        require(ipUpdates.length > 0, "No updates recorded");
        return ipUpdates[ipUpdates.length - 1];
    }
    
    // ============================================
    // Vault Info Functions
    // ============================================
    
    /**
     * @notice Get comprehensive vault statistics
     */
    function getVaultStats() external view returns (
        uint256 total_licenses,
        uint256 active_licenses,
        uint256 total_royalties,
        uint256 vault_balance,
        uint256 total_filings,
        uint256 total_updates
    ) {
        // Count active licenses
        uint256 active = 0;
        for (uint256 i = 1; i < _nextLicenseId; i++) {
            if (licenses[i].is_active) active++;
        }
        
        // Calculate total royalties
        uint256 royalties = 0;
        for (uint256 i = 0; i < royaltyHistory.length; i++) {
            royalties += royaltyHistory[i].amount;
        }
        
        return (
            _nextLicenseId - 1,
            active,
            royalties,
            address(this).balance,
            legalFilings.length,
            ipUpdates.length
        );
    }
    
    /**
     * @notice Get the current IP Certificate holder
     */
    function getCertificateHolder() external view returns (address) {
        return UnykornIPCertificate(certificateContract).ownerOf(certificateTokenId);
    }
    
    // ============================================
    // Fallback
    // ============================================
    
    /**
     * @notice Accept ETH deposits for royalty payments
     */
    receive() external payable {
        // Accept payments
    }
}
