// SPDX-License-Identifier: MIT
pragma solidity ^0.8.20;

import "./UnykornStableBase.sol";

/**
 * @title UNYUSD
 * @notice Unykorn USD - Primary retail stablecoin
 * @dev Backed by diversified vault portfolio (cash, short-term securities, gold)
 *      Lower minimums, wide access. Tight compliance but not hyper-institutional.
 */
contract UNYUSD is UnykornStableBase {
    constructor(
        address _reserve,
        address _root,
        address _monetaryCouncil
    ) UnykornStableBase(
        "Unykorn USD",
        "UNYUSD",
        "UNYUSD",
        2,  // 2 decimals (cents)
        _reserve,
        _root,
        _monetaryCouncil,
        12000  // 120% collateral ratio
    ) {}
}

/**
 * @title UNY_GOLD
 * @notice Unykorn Gold - Gold-pegged unit
 * @dev Issued ONLY by .gold TLD vaults
 *      Every mint requires assay cert proof + vault custodian + insurance
 */
contract UNY_GOLD is UnykornStableBase {
    constructor(
        address _reserve,
        address _root,
        address _monetaryCouncil
    ) UnykornStableBase(
        "Unykorn Gold",
        "UNY-GOLD",
        "UNY-GOLD",
        2,
        _reserve,
        _root,
        _monetaryCouncil,
        11000  // 110% collateral ratio (gold-backed)
    ) {}
    
    /**
     * @notice Override before-mint to require .gold TLD authority
     */
    function _beforeMint(address to, uint256 amount) internal virtual override {
        require(address(tldAuthority) != address(0), ".gold TLD authority required");
        // Additional gold-specific validations would go here
    }
}

/**
 * @title UNY_REIT
 * @notice Unykorn Real Estate - REIT-style unit
 * @dev Minted only via .reit TLD with deed + appraisal proof
 *      Could be interest-bearing later
 */
contract UNY_REIT is UnykornStableBase {
    constructor(
        address _reserve,
        address _root,
        address _monetaryCouncil
    ) UnykornStableBase(
        "Unykorn Real Estate",
        "UNY-REIT",
        "UNY-REIT",
        2,
        _reserve,
        _root,
        _monetaryCouncil,
        15000  // 150% collateral ratio (real estate)
    ) {}
    
    /**
     * @notice Override before-mint to require .reit TLD authority
     */
    function _beforeMint(address to, uint256 amount) internal virtual override {
        require(address(tldAuthority) != address(0), ".reit TLD authority required");
        // Additional real estate-specific validations would go here
    }
}

/**
 * @title UNY_ENERGY
 * @notice Unykorn Energy - Energy/infrastructure unit
 * @dev Issued under .energy with meter + carbon rules
 *      Bridges financial & sustainability rails
 */
contract UNY_ENERGY is UnykornStableBase {
    constructor(
        address _reserve,
        address _root,
        address _monetaryCouncil
    ) UnykornStableBase(
        "Unykorn Energy",
        "UNY-ENERGY",
        "UNY-ENERGY",
        2,
        _reserve,
        _root,
        _monetaryCouncil,
        13000  // 130% collateral ratio (energy)
    ) {}
    
    /**
     * @notice Override before-mint to require .energy TLD authority
     */
    function _beforeMint(address to, uint256 amount) internal virtual override {
        require(address(tldAuthority) != address(0), ".energy TLD authority required");
        // Additional energy-specific validations would go here
    }
}
