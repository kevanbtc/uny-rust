-- Migration 005: TLD Registry Tables
-- Creates tables for TLD soulbound NFTs, subdomains, and certificates

CREATE TABLE IF NOT EXISTS tlds (
    id SERIAL PRIMARY KEY,
    tld_name VARCHAR(20) UNIQUE NOT NULL,
    owner_address VARCHAR(66) NOT NULL,
    tier SMALLINT NOT NULL CHECK (tier IN (0, 1, 2)), -- 0=Standard, 1=Professional, 2=Premium
    token_id BIGINT NOT NULL UNIQUE,
    certificate_token_id BIGINT NOT NULL,
    vault_account VARCHAR(66) NOT NULL,
    subdomain_quota INT NOT NULL,
    subdomain_count INT DEFAULT 0,
    minted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ipfs_hash TEXT,
    fractionalized BOOLEAN DEFAULT FALSE,
    fractionalized_token_address VARCHAR(66),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_tlds_owner ON tlds(owner_address);
CREATE INDEX idx_tlds_tier ON tlds(tier);
CREATE INDEX idx_tlds_vault ON tlds(vault_account);

CREATE TABLE IF NOT EXISTS subdomains (
    id SERIAL PRIMARY KEY,
    parent_tld VARCHAR(20) NOT NULL REFERENCES tlds(tld_name),
    subdomain_name VARCHAR(50) NOT NULL,
    full_name VARCHAR(71) UNIQUE NOT NULL, -- subdomain.tld
    owner_address VARCHAR(66) NOT NULL,
    price_usd DECIMAL(10,2) DEFAULT 9.99,
    minted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_subdomains_parent ON subdomains(parent_tld);
CREATE INDEX idx_subdomains_owner ON subdomains(owner_address);
CREATE INDEX idx_subdomains_full_name ON subdomains(full_name);

CREATE TABLE IF NOT EXISTS certificates (
    id SERIAL PRIMARY KEY,
    token_id BIGINT UNIQUE NOT NULL,
    tld_name VARCHAR(20) NOT NULL REFERENCES tlds(tld_name),
    owner_address VARCHAR(66) NOT NULL,
    tier SMALLINT NOT NULL,
    ipfs_hash TEXT NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    validator_signatures JSONB DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_certificates_tld ON certificates(tld_name);
CREATE INDEX idx_certificates_owner ON certificates(owner_address);
