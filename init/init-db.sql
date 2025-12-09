-- Unykorn L1 Complete Database Schema

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Indexed Blocks
CREATE TABLE IF NOT EXISTS indexed_blocks (
    id SERIAL PRIMARY KEY,
    height BIGINT NOT NULL UNIQUE,
    protocol_revenue BIGINT NOT NULL,
    total_fees BIGINT NOT NULL,
    mempool_size INTEGER NOT NULL,
    indexed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_height ON indexed_blocks(height DESC);
CREATE INDEX IF NOT EXISTS idx_indexed_at ON indexed_blocks(indexed_at DESC);

-- TLDs (Top-Level Domains)
CREATE TABLE IF NOT EXISTS tlds (
    tld VARCHAR(100) PRIMARY KEY,
    owner VARCHAR(255) NOT NULL,
    pricing_model VARCHAR(50) NOT NULL DEFAULT 'fixed',
    base_price NUMERIC(20,0) NOT NULL DEFAULT 100000000000,
    is_sovereign BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Unyk Identities (complete citizen/entity records)
CREATE TABLE IF NOT EXISTS unyk_identities (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    public_key VARCHAR(255) NOT NULL UNIQUE,
    owner_address VARCHAR(255) NOT NULL,
    identity_type VARCHAR(50) NOT NULL,
    subdomain_name VARCHAR(255),
    tld VARCHAR(100),
    full_domain VARCHAR(356) UNIQUE,
    vault_id UUID,
    compliance_profile JSONB,
    metadata JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_unyk_identities_owner ON unyk_identities(owner_address);
CREATE INDEX IF NOT EXISTS idx_unyk_identities_domain ON unyk_identities(full_domain);
CREATE INDEX IF NOT EXISTS idx_unyk_identities_type ON unyk_identities(identity_type);

-- Unyk Vaults (multi-asset accounts)
CREATE TABLE IF NOT EXISTS unyk_vaults (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    owner_identity_id UUID NOT NULL REFERENCES unyk_identities(id),
    vault_type VARCHAR(50) NOT NULL,
    balances JSONB NOT NULL DEFAULT '{}',
    rules JSONB NOT NULL DEFAULT '{}',
    compliance_state JSONB NOT NULL DEFAULT '{"status":"pending"}',
    permissions JSONB NOT NULL DEFAULT '[]',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_unyk_vaults_owner ON unyk_vaults(owner_identity_id);
CREATE INDEX IF NOT EXISTS idx_unyk_vaults_type ON unyk_vaults(vault_type);

-- Unyk Subdomains (TLD minting records)
CREATE TABLE IF NOT EXISTS unyk_subdomains (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    subdomain_name VARCHAR(255) NOT NULL,
    tld VARCHAR(100) NOT NULL REFERENCES tlds(tld),
    full_domain VARCHAR(356) NOT NULL UNIQUE,
    identity_id UUID REFERENCES unyk_identities(id),
    vault_id UUID REFERENCES unyk_vaults(id),
    owner_identity_id UUID REFERENCES unyk_identities(id),
    payment_reference VARCHAR(255),
    mint_tx_reference VARCHAR(255),
    price_paid_unyk NUMERIC(20,0) NOT NULL,
    compliance_verified BOOLEAN NOT NULL DEFAULT false,
    kyc_verified BOOLEAN NOT NULL DEFAULT false,
    sanctions_risk INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    minted_at TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_unyk_subdomains_tld ON unyk_subdomains(tld);
CREATE INDEX IF NOT EXISTS idx_unyk_subdomains_owner ON unyk_subdomains(owner_identity_id);
CREATE INDEX IF NOT EXISTS idx_unyk_subdomains_domain ON unyk_subdomains(full_domain);

-- Sanctions Checks
CREATE TABLE IF NOT EXISTS unyk_sanctions_checks (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    identity_id UUID NOT NULL REFERENCES unyk_identities(id),
    risk_score INTEGER NOT NULL,
    status VARCHAR(50) NOT NULL,
    checked_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sanctions_identity ON unyk_sanctions_checks(identity_id);

-- Compliance Events
CREATE TABLE IF NOT EXISTS compliance_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    vault_id UUID NOT NULL REFERENCES unyk_vaults(id),
    event_type VARCHAR(100) NOT NULL,
    event_data JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_compliance_vault ON compliance_events(vault_id);
CREATE INDEX IF NOT EXISTS idx_compliance_created ON compliance_events(created_at DESC);

-- Vault Transactions
CREATE TABLE IF NOT EXISTS vault_transactions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    vault_id UUID NOT NULL REFERENCES unyk_vaults(id),
    tx_type VARCHAR(50) NOT NULL,
    asset_id VARCHAR(100) NOT NULL,
    amount NUMERIC(30,0) NOT NULL,
    counterparty VARCHAR(255),
    metadata JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_vault_tx_vault ON vault_transactions(vault_id);
CREATE INDEX IF NOT EXISTS idx_vault_tx_created ON vault_transactions(created_at DESC);

-- Legacy identities table for compatibility
CREATE TABLE IF NOT EXISTS identities (
    id SERIAL PRIMARY KEY,
    identity_id VARCHAR(255) NOT NULL UNIQUE,
    sector VARCHAR(50) NOT NULL,
    token_balance BIGINT NOT NULL DEFAULT 0,
    reputation_score BIGINT NOT NULL DEFAULT 0,
    registered_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_activity TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_sector ON identities(sector);
CREATE INDEX IF NOT EXISTS idx_registered_at ON identities(registered_at DESC);

-- Legacy sector events
CREATE TABLE IF NOT EXISTS sector_events (
    id SERIAL PRIMARY KEY,
    identity_id VARCHAR(255) NOT NULL,
    sector VARCHAR(50) NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    tokens_minted BIGINT NOT NULL,
    event_data JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_sector_events_identity ON sector_events(identity_id);
CREATE INDEX IF NOT EXISTS idx_sector_events_sector ON sector_events(sector);
CREATE INDEX IF NOT EXISTS idx_sector_events_created ON sector_events(created_at DESC);

-- Legacy vaults
CREATE TABLE IF NOT EXISTS vaults (
    identity_id VARCHAR(255) PRIMARY KEY,
    vault_data JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_vaults_updated ON vaults(updated_at DESC);

-- Insert initial data
INSERT INTO identities (identity_id, sector, token_balance, reputation_score, registered_at)
VALUES 
    ('solar_farm_1.energy', 'Energy', 0, 0, NOW()),
    ('amazon_reforest.carbon', 'Carbon', 0, 0, NOW())
ON CONFLICT (identity_id) DO NOTHING;

-- Grant permissions
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO unykorn;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO unykorn;
