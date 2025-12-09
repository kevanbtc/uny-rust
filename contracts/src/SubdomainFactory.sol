// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title SubdomainFactory
 * @notice Manages subdomain creation and pricing under TLDs
 */
contract SubdomainFactory is Ownable {
    
    struct Subdomain {
        string fullName;          // e.g., "john.agent"
        string tldName;           // e.g., "agent"
        string subdomainName;     // e.g., "john"
        address owner;
        uint256 priceUsd;         // Sale price if sold
        uint256 createdAt;
    }
    
    mapping(string => bool) public subdomainExists;
    mapping(string => Subdomain) public subdomains;
    mapping(string => string[]) public tldSubdomains;
    mapping(address => string[]) public ownerSubdomains;
    
    address public tldRegistry;
    uint256 public defaultSubdomainPrice = 999; // $9.99 in credits
    
    event SubdomainCreated(string indexed fullName, string tldName, string subdomain, address owner);
    event SubdomainTransferred(string fullName, address from, address to);
    
    constructor(address _tldRegistry) Ownable(msg.sender) {
        tldRegistry = _tldRegistry;
    }
    
    function createSubdomain(
        string memory tldName,
        string memory subdomainName,
        address owner
    ) external {
        require(msg.sender == tldRegistry, "Only TLD Registry");
        
        string memory fullName = string(abi.encodePacked(subdomainName, ".", tldName));
        require(!subdomainExists[fullName], "Subdomain already exists");
        
        subdomains[fullName] = Subdomain({
            fullName: fullName,
            tldName: tldName,
            subdomainName: subdomainName,
            owner: owner,
            priceUsd: defaultSubdomainPrice,
            createdAt: block.timestamp
        });
        
        subdomainExists[fullName] = true;
        tldSubdomains[tldName].push(fullName);
        ownerSubdomains[owner].push(fullName);
        
        emit SubdomainCreated(fullName, tldName, subdomainName, owner);
    }
    
    function transferSubdomain(string memory fullName, address newOwner) external {
        require(subdomainExists[fullName], "Subdomain does not exist");
        Subdomain storage sub = subdomains[fullName];
        require(sub.owner == msg.sender, "Not subdomain owner");
        
        address oldOwner = sub.owner;
        sub.owner = newOwner;
        ownerSubdomains[newOwner].push(fullName);
        
        emit SubdomainTransferred(fullName, oldOwner, newOwner);
    }
    
    function getSubdomain(string memory fullName) external view returns (Subdomain memory) {
        return subdomains[fullName];
    }
    
    function getTLDSubdomains(string memory tldName) external view returns (string[] memory) {
        return tldSubdomains[tldName];
    }
}
