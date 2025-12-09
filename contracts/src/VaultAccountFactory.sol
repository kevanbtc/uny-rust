// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title VaultAccountFactory
 * @notice ERC-6551 Token-bound account factory for TLD NFTs
 */
contract VaultAccountFactory is Ownable {
    
    address public implementation;
    
    mapping(address => address) public vaultToToken;
    mapping(address => uint256) public vaultToTokenId;
    
    event VaultCreated(address indexed vault, address indexed tokenContract, uint256 tokenId);
    
    constructor(address _implementation) Ownable(msg.sender) {
        implementation = _implementation;
    }
    
    function createVault(
        address tokenContract,
        uint256 tokenId
    ) external returns (address) {
        // Deterministic vault address
        bytes32 salt = keccak256(abi.encodePacked(tokenContract, tokenId));
        address vault = address(uint160(uint256(salt)));
        
        vaultToToken[vault] = tokenContract;
        vaultToTokenId[vault] = tokenId;
        
        emit VaultCreated(vault, tokenContract, tokenId);
        
        return vault;
    }
    
    function getVault(address tokenContract, uint256 tokenId) external view returns (address) {
        bytes32 salt = keccak256(abi.encodePacked(tokenContract, tokenId));
        return address(uint160(uint256(salt)));
    }
}

/**
 * @title VaultAccount
 * @notice ERC-6551 implementation for TLD vaults
 */
contract VaultAccount {
    
    address public tokenContract;
    uint256 public tokenId;
    
    receive() external payable {}
    
    function execute(
        address to,
        uint256 value,
        bytes calldata data
    ) external returns (bytes memory) {
        require(msg.sender == ownerOf(), "Not owner");
        
        (bool success, bytes memory result) = to.call{value: value}(data);
        require(success, "Execution failed");
        
        return result;
    }
    
    function ownerOf() public view returns (address) {
        // Get owner of TLD NFT
        return IERC721(tokenContract).ownerOf(tokenId);
    }
}

interface IERC721 {
    function ownerOf(uint256 tokenId) external view returns (address);
}
