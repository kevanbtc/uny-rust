# Unykorn L1 Smart Contracts

Complete Solidity contracts for the Unykorn Sovereign Platform.

## Contracts

1. **TLDRegistry.sol** - Soulbound TLD NFT minting with dynamic pricing
2. **CertificateNFT.sol** - Visual certificate NFTs with IPFS metadata
3. **SubdomainFactory.sol** - Subdomain creation and management
4. **AffiliateEngine.sol** - 10-level affiliate payout system
5. **CreditLedger.sol** - On-chain HandshakeCredits with 18-month lock
6. **VaultAccountFactory.sol** - ERC-6551 token-bound accounts
7. **RWAFactory.sol** - Real-world asset NFT minting
8. **FractionalizationEngine.sol** - TLD fractionalization to ERC-20

## Setup

```bash
# Install Foundry
curl -L https://foundry.paradigm.xyz | bash
foundryup

# Install dependencies
cd contracts
forge install OpenZeppelin/openzeppelin-contracts@v5.0.0

# Compile
forge build

# Test
forge test

# Deploy locally
forge script script/Deploy.s.sol --rpc-url http://localhost:8545 --broadcast

# Deploy to Sepolia testnet
forge script script/Deploy.s.sol --rpc-url $SEPOLIA_RPC_URL --broadcast --verify
```

## Environment Variables

Create `.env`:

```bash
SEPOLIA_RPC_URL=https://ethereum-sepolia.publicnode.com
MAINNET_RPC_URL=https://ethereum.publicnode.com
ETHERSCAN_API_KEY=your_etherscan_api_key
PRIVATE_KEY=your_deployer_private_key
```

## Architecture

### TLD Minting Flow
1. User purchases TLD via `TLDRegistry.mintTLD()`
2. Soulbound TLD NFT created (non-transferrable)
3. Certificate NFT minted via `CertificateNFT.mintCertificate()`
4. ERC-6551 vault account created via `VaultAccountFactory.createVault()`
5. Subdomain factory initialized
6. Affiliate engine records purchase for commission distribution

### Affiliate Payouts
- **Level 1**: 40% direct commission
- **Levels 2-10**: 10%, 8%, 6%, 5%, 4%, 3%, 2%, 1%, 1% overrides
- Applies to: TLD mints, credit purchases, subdomain sales, RWA mints, PoF certs

### Credit Economy
- 1 credit = $0.01 USD
- Purchase tiers: $500-$100K with 0-20% bonuses
- 18-month lock before HSK token conversion
- Used for: TLDs, subdomains, RWA minting, PoF generation

## Gas Optimization

- Uses OpenZeppelin v5.0 (minimal proxy patterns)
- Struct packing for storage efficiency
- ReentrancyGuard on payment functions
- Events indexed for fast queries

## Security

- All contracts use Ownable for admin functions
- Soulbound TLDs prevent transfers (except mint)
- Affiliate engine prevents self-referrals
- Credit ledger enforces 18-month lock period
- RWA verification requires owner approval

## License

MIT
