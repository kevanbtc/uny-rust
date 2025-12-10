// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/token/ERC20/extensions/ERC20Burnable.sol";
import "@openzeppelin/contracts/token/ERC20/extensions/ERC20Pausable.sol";
import "@openzeppelin/contracts/access/AccessControl.sol";

/**
 * @title OptimaToken
 * @dev OPTIMA stablecoin - USD-pegged institutional settlement instrument
 * @notice Backed by €200M Santander promissory notes with 150% reserve ratio
 * Symbol: OPTIMA
 * Decimals: 6 (matches USDC/USDT institutional standard)
 */
contract OptimaToken is ERC20, ERC20Burnable, ERC20Pausable, AccessControl {
    bytes32 public constant MINTER_ROLE = keccak256("MINTER_ROLE");
    bytes32 public constant PAUSER_ROLE = keccak256("PAUSER_ROLE");
    bytes32 public constant COMPLIANCE_ROLE = keccak256("COMPLIANCE_ROLE");
    
    // 6 decimals for institutional compatibility
    uint8 private constant DECIMALS = 6;
    
    // Maximum supply cap (€200M * 0.6668 haircut * 0.6667 reserve ratio = ~$88M)
    uint256 public constant MAX_SUPPLY = 88_000_000 * (10 ** DECIMALS);
    
    // Reserve ratio requirements (150% = 66.67% LTV)
    uint256 public constant RESERVE_RATIO_BASIS_POINTS = 15000; // 150%
    
    // Compliance: frozen accounts
    mapping(address => bool) public frozenAccounts;
    
    // Mint capacity tracking
    uint256 public totalReserveValueUSD;
    
    event AccountFrozen(address indexed account);
    event AccountUnfrozen(address indexed account);
    event ReserveValueUpdated(uint256 newReserveValue);
    event MintCapacityCalculated(uint256 capacity, uint256 reserveValue);
    
    constructor() ERC20("Optima Global Stablecoin", "OPTIMA") {
        _grantRole(DEFAULT_ADMIN_ROLE, msg.sender);
        _grantRole(MINTER_ROLE, msg.sender);
        _grantRole(PAUSER_ROLE, msg.sender);
        _grantRole(COMPLIANCE_ROLE, msg.sender);
    }
    
    /**
     * @dev Returns 6 decimals for institutional compatibility
     */
    function decimals() public pure override returns (uint8) {
        return DECIMALS;
    }
    
    /**
     * @dev Update total reserve value (called by oracle/custodian)
     * @param newReserveValueUSD New reserve value in USD cents (e.g., 9169875000 = $91,698,750)
     */
    function updateReserveValue(uint256 newReserveValueUSD) public onlyRole(MINTER_ROLE) {
        totalReserveValueUSD = newReserveValueUSD;
        emit ReserveValueUpdated(newReserveValueUSD);
    }
    
    /**
     * @dev Calculate current mint capacity based on reserve ratio
     * @return capacity Maximum OPTIMA that can be minted (in 6 decimals)
     */
    function calculateMintCapacity() public view returns (uint256) {
        // Convert reserve value from cents to 6-decimal token amount
        // Reserve in cents / 100 * 10^6 = reserve in 6-decimal tokens
        uint256 reserveInTokens = (totalReserveValueUSD * (10 ** DECIMALS)) / 100;
        
        // Apply reserve ratio: capacity = reserve / (ratio / 10000)
        // 150% ratio means max supply = reserve / 1.5 = reserve * 10000 / 15000
        uint256 capacity = (reserveInTokens * 10000) / RESERVE_RATIO_BASIS_POINTS;
        
        return capacity;
    }
    
    /**
     * @dev Mint new OPTIMA tokens (restricted to authorized minters)
     * @param to Address to receive tokens
     * @param amount Amount in 6-decimal format
     */
    function mint(address to, uint256 amount) public onlyRole(MINTER_ROLE) {
        require(totalSupply() + amount <= MAX_SUPPLY, "Exceeds max supply");
        require(totalSupply() + amount <= calculateMintCapacity(), "Insufficient reserve backing");
        require(!frozenAccounts[to], "Recipient account is frozen");
        
        _mint(to, amount);
        
        emit MintCapacityCalculated(calculateMintCapacity(), totalReserveValueUSD);
    }
    
    /**
     * @dev Pause all token transfers (emergency use)
     */
    function pause() public onlyRole(PAUSER_ROLE) {
        _pause();
    }
    
    /**
     * @dev Unpause token transfers
     */
    function unpause() public onlyRole(PAUSER_ROLE) {
        _unpause();
    }
    
    /**
     * @dev Freeze an account (compliance action)
     * @param account Address to freeze
     */
    function freezeAccount(address account) public onlyRole(COMPLIANCE_ROLE) {
        require(!frozenAccounts[account], "Account already frozen");
        frozenAccounts[account] = true;
        emit AccountFrozen(account);
    }
    
    /**
     * @dev Unfreeze an account
     * @param account Address to unfreeze
     */
    function unfreezeAccount(address account) public onlyRole(COMPLIANCE_ROLE) {
        require(frozenAccounts[account], "Account not frozen");
        frozenAccounts[account] = false;
        emit AccountUnfrozen(account);
    }
    
    /**
     * @dev Override transfer to check for frozen accounts
     */
    function _beforeTokenTransfer(
        address from,
        address to,
        uint256 amount
    ) internal override(ERC20, ERC20Pausable) {
        require(!frozenAccounts[from], "Sender account is frozen");
        require(!frozenAccounts[to], "Recipient account is frozen");
        super._beforeTokenTransfer(from, to, amount);
    }
}
