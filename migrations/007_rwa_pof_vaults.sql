-- Migration 007: RWA and PoF Tables
-- Creates tables for Real-World Assets and Proof-of-Funds certificates

CREATE TABLE IF NOT EXISTS rwa_assets (
    id SERIAL PRIMARY KEY,
    token_id BIGINT UNIQUE NOT NULL,
    owner_address VARCHAR(66) NOT NULL,
    asset_type VARCHAR(50) NOT NULL CHECK (asset_type IN ('RealEstate', 'IntellectualProperty', 'Commodity', 'BusinessEquity', 'Art')),
    name VARCHAR(200) NOT NULL,
    description TEXT,
    estimated_value DECIMAL(18,2),
    ipfs_documents JSONB DEFAULT '[]'::jsonb,
    verified BOOLEAN DEFAULT FALSE,
    verifier_address VARCHAR(66),
    fractionalized BOOLEAN DEFAULT FALSE,
    fractionalized_token_address VARCHAR(66),
    minted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_rwa_owner ON rwa_assets(owner_address);
CREATE INDEX idx_rwa_type ON rwa_assets(asset_type);
CREATE INDEX idx_rwa_verified ON rwa_assets(verified);

CREATE TABLE IF NOT EXISTS pof_certificates (
    id SERIAL PRIMARY KEY,
    cert_id VARCHAR(100) UNIQUE NOT NULL,
    owner_address VARCHAR(66) NOT NULL,
    flash_wallet_address VARCHAR(66) NOT NULL,
    amount_usd DECIMAL(18,2) NOT NULL,
    asset_type VARCHAR(50) NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    ipfs_hash TEXT NOT NULL,
    verified BOOLEAN DEFAULT TRUE,
    revoked BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_pof_owner ON pof_certificates(owner_address);
CREATE INDEX idx_pof_flash_wallet ON pof_certificates(flash_wallet_address);
CREATE INDEX idx_pof_expires ON pof_certificates(expires_at);
CREATE INDEX idx_pof_verified ON pof_certificates(verified);

CREATE TABLE IF NOT EXISTS vault_accounts (
    id SERIAL PRIMARY KEY,
    address VARCHAR(66) UNIQUE NOT NULL,
    tld_token_id BIGINT NOT NULL REFERENCES tlds(token_id),
    owner_address VARCHAR(66) NOT NULL,
    eth_balance DECIMAL(18,6) DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_vaults_owner ON vault_accounts(owner_address);
CREATE INDEX idx_vaults_tld ON vault_accounts(tld_token_id);
