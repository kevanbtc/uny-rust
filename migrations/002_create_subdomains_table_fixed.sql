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
    
    -- Foreign key to TLDs table
    CONSTRAINT fk_tld FOREIGN KEY (tld) REFERENCES tlds(tld)
);

CREATE INDEX IF NOT EXISTS idx_subdomains_owner ON subdomains(owner_address);
CREATE INDEX IF NOT EXISTS idx_subdomains_tld ON subdomains(tld);
CREATE INDEX IF NOT EXISTS idx_subdomains_full_domain ON subdomains(full_domain);
CREATE INDEX IF NOT EXISTS idx_subdomains_vault ON subdomains(vault_address);

-- Ensure TLD roots are registered first (upsert to avoid errors)
INSERT INTO tlds (tld, owner, description, pricing_model, is_sovereign, status)
VALUES
    ('.gold', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Precious metal identity network backed by physical gold reserves', '{"price_unyk": 1000, "price_usd": 1000}', true, 'active'),
    ('.reit', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Tokenized real estate network for REIT participants', '{"price_unyk": 1500, "price_usd": 1500}', true, 'active'),
    ('.energy', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Energy infrastructure ecosystem', '{"price_unyk": 2000, "price_usd": 2000}', true, 'active'),
    ('.carbon', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Global carbon offset network', '{"price_unyk": 1200, "price_usd": 1200}', true, 'active'),
    ('.agent', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'AI agent identity network', '{"price_unyk": 800, "price_usd": 800}', true, 'active'),
    ('.private', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Private banking & sovereign trust network', '{"price_unyk": 5000, "price_usd": 5000}', true, 'active'),
    ('.vault', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Multi-asset digital vault system', '{"price_unyk": 3000, "price_usd": 3000}', true, 'active'),
    ('.rwa', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Global real-world asset registry', '{"price_unyk": 2500, "price_usd": 2500}', true, 'active'),
    ('.oil', '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4', 'Oil & gas asset ecosystem', '{"price_unyk": 1800, "price_usd": 1800}', true, 'active')
ON CONFLICT (tld) DO UPDATE SET
    is_sovereign = true,
    status = 'active',
    pricing_model = EXCLUDED.pricing_model,
    description = EXCLUDED.description;

COMMENT ON TABLE subdomains IS 'Sovereign subdomains minted under TLD roots - each subdomain is an identity NFT + ERC-6551 vault';
COMMENT ON COLUMN subdomains.full_domain IS 'Complete domain: subdomain.tld (e.g., myvault.gold)';
COMMENT ON COLUMN subdomains.nft_token_id IS 'ERC-721 identity NFT token ID';
COMMENT ON COLUMN subdomains.vault_address IS 'ERC-6551 token-bound vault wallet address';
