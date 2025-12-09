// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title FractionalizationEngine
 * @notice Convert TLD ownership to fractional ERC-20 tokens
 */
contract FractionalizationEngine is Ownable {
    
    struct FractionalTLD {
        string tldName;
        address originalOwner;
        address tokenAddress;
        uint256 totalSupply;
        uint256 ownerReserved;
        uint256 publicOffering;
        uint256 pricePerToken;
        bool active;
        uint256 createdAt;
    }
    
    mapping(string => FractionalTLD) public fractionalTLDs;
    mapping(address => string) public tokenToTLD;
    
    address public tldRegistry;
    
    event TLDFractionalized(string tldName, address tokenAddress, uint256 totalSupply);
    event TokensPurchased(string tldName, address buyer, uint256 amount);
    
    constructor(address _tldRegistry) Ownable(msg.sender) {
        tldRegistry = _tldRegistry;
    }
    
    function fractionalizeTLD(
        string memory tldName,
        uint256 totalSupply,
        uint256 ownerReserved,
        uint256 pricePerToken
    ) external returns (address) {
        require(!fractionalTLDs[tldName].active, "Already fractionalized");
        
        // Deploy ERC-20 token
        FractionalToken token = new FractionalToken(
            string(abi.encodePacked("Fractional ", tldName)),
            string(abi.encodePacked("f", tldName)),
            totalSupply
        );
        
        address tokenAddress = address(token);
        
        fractionalTLDs[tldName] = FractionalTLD({
            tldName: tldName,
            originalOwner: msg.sender,
            tokenAddress: tokenAddress,
            totalSupply: totalSupply,
            ownerReserved: ownerReserved,
            publicOffering: totalSupply - ownerReserved,
            pricePerToken: pricePerToken,
            active: true,
            createdAt: block.timestamp
        });
        
        tokenToTLD[tokenAddress] = tldName;
        
        // Transfer reserved tokens to owner
        token.transfer(msg.sender, ownerReserved);
        
        emit TLDFractionalized(tldName, tokenAddress, totalSupply);
        
        return tokenAddress;
    }
    
    function purchaseTokens(string memory tldName, uint256 amount) external payable {
        FractionalTLD storage ftld = fractionalTLDs[tldName];
        require(ftld.active, "Not fractionalized");
        require(msg.value >= ftld.pricePerToken * amount, "Insufficient payment");
        
        FractionalToken token = FractionalToken(ftld.tokenAddress);
        token.transfer(msg.sender, amount);
        
        emit TokensPurchased(tldName, msg.sender, amount);
    }
}

contract FractionalToken is ERC20 {
    constructor(
        string memory name,
        string memory symbol,
        uint256 totalSupply
    ) ERC20(name, symbol) {
        _mint(msg.sender, totalSupply * 10**decimals());
    }
}
