-- Create subdomains table for sovereign identity minting
-- This table stores subdomains minted under TLD roots

CREATE TABLE IF NOT EXISTS subdomains (
    id SERIAL PRIMARY KEY,
    subdomain_name VARCHAR(32) NOT NULL,
    tld VARCHAR(20) NOT NULL,
    full_domain VARCHAR(53) NOT NULL UNIQUE,  -- subdomain + tld (e.g., "myvault.gold")
    owner_address VARCHAR(42) NOT NULL,
    nft_token_id VARCHAR(66) NOT NULL UNIQUE,  -- ERC-721 token ID
    vault_address VARCHAR(42) NOT NULL UNIQUE, -- ERC-6551 vault wallet address
    payment_tx_hash VARCHAR(66) NOT NULL,      -- Payment transaction hash
    minting_tx_hash VARCHAR(66),               -- Minting transaction hash
    minted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    active BOOLEAN NOT NULL DEFAULT TRUE,
    
    -- Indexes for fast lookups
    CONSTRAINT fk_tld FOREIGN KEY (tld) REFERENCES tlds(tld_name)
);

CREATE INDEX IF NOT EXISTS idx_subdomains_owner ON subdomains(owner_address);
CREATE INDEX IF NOT EXISTS idx_subdomains_tld ON subdomains(tld);
CREATE INDEX IF NOT EXISTS idx_subdomains_full_domain ON subdomains(full_domain);
CREATE INDEX IF NOT EXISTS idx_subdomains_vault ON subdomains(vault_address);

-- Ensure TLD roots are registered first
INSERT INTO tlds (tld_name, owner_address, tier, token_id, certificate_token_id, vault_account, subdomain_quota, subdomain_count, ipfs_hash, fractionalized)
VALUES
    ('.gold', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 1, 101, '0xGOLD_VAULT', 100000, 0, 'QmGOLD', false),
    ('.reit', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 2, 102, '0xREIT_VAULT', 100000, 0, 'QmREIT', false),
    ('.energy', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 3, 103, '0xENERGY_VAULT', 100000, 0, 'QmENERGY', false),
    ('.carbon', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 4, 104, '0xCARBON_VAULT', 100000, 0, 'QmCARBON', false),
    ('.agent', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 5, 105, '0xAGENT_VAULT', 100000, 0, 'QmAGENT', false),
    ('.private', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 6, 106, '0xPRIVATE_VAULT', 100000, 0, 'QmPRIVATE', false),
    ('.vault', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 7, 107, '0xVAULT_VAULT', 100000, 0, 'QmVAULT', false),
    ('.rwa', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 8, 108, '0xRWA_VAULT', 100000, 0, 'QmRWA', false),
    ('.oil', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 2, 9, 109, '0xOIL_VAULT', 100000, 0, 'QmOIL', false)
ON CONFLICT (tld_name) DO NOTHING;

-- Grant subdomain minting quota to TLD roots (100k subdomains each)
UPDATE tlds SET subdomain_quota = 100000 WHERE tld_name IN ('.gold', '.reit', '.energy', '.carbon', '.agent', '.private', '.vault', '.rwa', '.oil');

COMMENT ON TABLE subdomains IS 'Sovereign subdomains minted under TLD roots - each subdomain is an identity NFT + ERC-6551 vault';
COMMENT ON COLUMN subdomains.full_domain IS 'Complete domain: subdomain.tld (e.g., myvault.gold)';
COMMENT ON COLUMN subdomains.nft_token_id IS 'ERC-721 identity NFT token ID';
COMMENT ON COLUMN subdomains.vault_address IS 'ERC-6551 token-bound vault wallet address';
