-- ============================================================================
-- UNYKORN L1 SOVEREIGN DATABASE SCHEMA
-- Complete initialization for TLDs, RWAs, Stablecoins, and Contracts
-- ============================================================================

-- ========== EXISTING TABLES (Keep for compatibility) ==========

CREATE TABLE IF NOT EXISTS indexed_blocks (
    id SERIAL PRIMARY KEY,
    height BIGINT NOT NULL UNIQUE,
    protocol_revenue BIGINT NOT NULL,
    total_fees BIGINT NOT NULL,
    mempool_size INTEGER NOT NULL,
    indexed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_height ON indexed_blocks(height DESC);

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

CREATE TABLE IF NOT EXISTS vaults (
    identity_id VARCHAR(255) PRIMARY KEY,
    vault_data JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ========== TLD REGISTRY ==========

CREATE TABLE IF NOT EXISTS tlds (
    id SERIAL PRIMARY KEY,
    tld VARCHAR(255) NOT NULL UNIQUE,
    owner VARCHAR(255) NOT NULL,
    description TEXT,
    pricing_model JSONB,
    metadata JSONB,
    is_sovereign BOOLEAN DEFAULT false,
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_tlds_owner ON tlds(owner);
CREATE INDEX IF NOT EXISTS idx_tlds_sovereign ON tlds(is_sovereign) WHERE is_sovereign = true;

-- ========== TLD DOMAIN REGISTRATIONS ==========

CREATE TABLE IF NOT EXISTS domains (
    id SERIAL PRIMARY KEY,
    full_domain VARCHAR(255) NOT NULL UNIQUE,
    tld VARCHAR(255) NOT NULL,
    name VARCHAR(255) NOT NULL,
    owner VARCHAR(255) NOT NULL,
    registrant_data JSONB,
    expiry_date TIMESTAMPTZ,
    ipfs_cid VARCHAR(255),
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (tld) REFERENCES tlds(tld)
);

CREATE INDEX IF NOT EXISTS idx_domains_tld ON domains(tld);
CREATE INDEX IF NOT EXISTS idx_domains_owner ON domains(owner);

-- ========== RWA VAULTS ==========

CREATE TABLE IF NOT EXISTS rwa_vaults (
    vault_id VARCHAR(255) PRIMARY KEY,
    asset_type VARCHAR(100) NOT NULL,
    nav BIGINT NOT NULL,
    nav_currency VARCHAR(10) DEFAULT 'USD',
    proof_cid VARCHAR(255),
    appraisal_cid VARCHAR(255),
    custodian VARCHAR(255),
    owner VARCHAR(255) NOT NULL,
    metadata JSONB,
    last_audit TIMESTAMPTZ,
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_rwa_vaults_owner ON rwa_vaults(owner);
CREATE INDEX IF NOT EXISTS idx_rwa_vaults_asset_type ON rwa_vaults(asset_type);

-- ========== VAULT ALLOWANCES ==========

CREATE TABLE IF NOT EXISTS vault_allowances (
    id SERIAL PRIMARY KEY,
    vault_id VARCHAR(255) NOT NULL,
    token_symbol VARCHAR(50) NOT NULL,
    allowance BIGINT NOT NULL,
    utilization BIGINT DEFAULT 0,
    l2_chain VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (vault_id) REFERENCES rwa_vaults(vault_id),
    UNIQUE(vault_id, token_symbol, l2_chain)
);

CREATE INDEX IF NOT EXISTS idx_vault_allowances_vault ON vault_allowances(vault_id);
CREATE INDEX IF NOT EXISTS idx_vault_allowances_token ON vault_allowances(token_symbol);

-- ========== STABLECOIN REGISTRY ==========

CREATE TABLE IF NOT EXISTS stablecoins (
    symbol VARCHAR(50) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    decimals INTEGER DEFAULT 2,
    total_supply BIGINT DEFAULT 0,
    backed_by JSONB,
    issuer VARCHAR(255) NOT NULL,
    metadata JSONB,
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ========== STABLECOIN SUPPLY TRACKING ==========

CREATE TABLE IF NOT EXISTS stablecoin_supply (
    id SERIAL PRIMARY KEY,
    symbol VARCHAR(50) NOT NULL,
    supply BIGINT NOT NULL,
    minted BIGINT DEFAULT 0,
    burned BIGINT DEFAULT 0,
    block_height BIGINT,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (symbol) REFERENCES stablecoins(symbol)
);

CREATE INDEX IF NOT EXISTS idx_stablecoin_supply_symbol ON stablecoin_supply(symbol);
CREATE INDEX IF NOT EXISTS idx_stablecoin_supply_timestamp ON stablecoin_supply(timestamp DESC);

-- ========== RWA TOKENS ==========

CREATE TABLE IF NOT EXISTS rwa_tokens (
    symbol VARCHAR(50) PRIMARY KEY,
    name VARCHAR(255) NOT NULL,
    token_type VARCHAR(50) NOT NULL,
    vault_id VARCHAR(255),
    total_supply BIGINT DEFAULT 0,
    decimals INTEGER DEFAULT 2,
    metadata JSONB,
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (vault_id) REFERENCES rwa_vaults(vault_id)
);

-- ========== CONTRACT REGISTRY ==========

CREATE TABLE IF NOT EXISTS contracts (
    id SERIAL PRIMARY KEY,
    contract_name VARCHAR(255) NOT NULL UNIQUE,
    contract_type VARCHAR(100) NOT NULL,
    address VARCHAR(255) UNIQUE,
    deployed_by VARCHAR(255),
    code_hash VARCHAR(255),
    metadata JSONB,
    status VARCHAR(50) DEFAULT 'active',
    deployed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_contracts_type ON contracts(contract_type);

-- ========== VALIDATOR STATUS ==========

CREATE TABLE IF NOT EXISTS validator_status (
    id SERIAL PRIMARY KEY,
    validator_id VARCHAR(255) NOT NULL UNIQUE,
    jurisdiction VARCHAR(50),
    subnet VARCHAR(50),
    peer_id VARCHAR(255),
    endpoint VARCHAR(255),
    status VARCHAR(50) DEFAULT 'active',
    last_block_validated BIGINT,
    last_seen TIMESTAMPTZ,
    metadata JSONB,
    registered_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_validator_jurisdiction ON validator_status(jurisdiction);
CREATE INDEX IF NOT EXISTS idx_validator_subnet ON validator_status(subnet);

-- ========== PROOF OF RESERVES ==========

CREATE TABLE IF NOT EXISTS proof_of_reserves (
    id SERIAL PRIMARY KEY,
    vault_id VARCHAR(255) NOT NULL,
    proof_type VARCHAR(50) NOT NULL,
    proof_hash VARCHAR(255) NOT NULL,
    ipfs_cid VARCHAR(255),
    auditor VARCHAR(255),
    audit_date TIMESTAMPTZ NOT NULL,
    nav_at_audit BIGINT,
    metadata JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (vault_id) REFERENCES rwa_vaults(vault_id)
);

CREATE INDEX IF NOT EXISTS idx_por_vault ON proof_of_reserves(vault_id);
CREATE INDEX IF NOT EXISTS idx_por_audit_date ON proof_of_reserves(audit_date DESC);

-- ========== CROSS-CHAIN CHECKPOINTS ==========

CREATE TABLE IF NOT EXISTS l2_checkpoints (
    id SERIAL PRIMARY KEY,
    l2_chain VARCHAR(100) NOT NULL,
    block_height BIGINT NOT NULL,
    state_root VARCHAR(255) NOT NULL,
    l1_block_height BIGINT NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(l2_chain, block_height)
);

CREATE INDEX IF NOT EXISTS idx_l2_checkpoints_chain ON l2_checkpoints(l2_chain);
CREATE INDEX IF NOT EXISTS idx_l2_checkpoints_timestamp ON l2_checkpoints(timestamp DESC);

-- ============================================================================
-- INITIAL SOVEREIGN DATA
-- ============================================================================

-- Sovereign TLDs
INSERT INTO tlds (tld, owner, description, is_sovereign, status) VALUES
    ('.agent', 'unykorn_system', 'AI Agent Registry Domain', true, 'active'),
    ('.private', 'unykorn_system', 'Private Network Domain', true, 'active'),
    ('.oil', 'unykorn_system', 'Oil & Energy Sector Domain', true, 'active'),
    ('.mainnet', 'unykorn_system', 'Mainnet Public Domain', true, 'active'),
    ('.energy', 'unykorn_system', 'Energy Sector Domain', true, 'active'),
    ('.carbon', 'unykorn_system', 'Carbon Credits Domain', true, 'active'),
    ('.gold', 'unykorn_system', 'Gold & Precious Metals Domain', true, 'active'),
    ('.3', 'unykorn_system', 'Third Generation Domain', true, 'active'),
    ('.u', 'unykorn_system', 'Universal Unykorn Domain', true, 'active'),
    ('.rwa', 'unykorn_system', 'Real World Assets Domain', true, 'active'),
    ('.vault', 'unykorn_system', 'Vault Registry Domain', true, 'active')
ON CONFLICT (tld) DO NOTHING;

-- Core Contracts
INSERT INTO contracts (contract_name, contract_type, address, deployed_by, status) VALUES
    ('VaultProofNFT', 'nft', '0xVault000000000000000000000000001', 'unykorn_system', 'active'),
    ('StablecoinModule', 'token', '0xStable00000000000000000000000002', 'unykorn_system', 'active'),
    ('RWARegistry', 'registry', '0xRWA0000000000000000000000000003', 'unykorn_system', 'active'),
    ('TLDRegistry', 'registry', '0xTLD0000000000000000000000000004', 'unykorn_system', 'active'),
    ('IdentityModule', 'identity', '0xIdentity000000000000000000005', 'unykorn_system', 'active'),
    ('PoREngine', 'verification', '0xPoR0000000000000000000000000006', 'unykorn_system', 'active'),
    ('BridgeAdapter', 'bridge', '0xBridge000000000000000000000007', 'unykorn_system', 'active')
ON CONFLICT (contract_name) DO NOTHING;

-- Initial Stablecoins
INSERT INTO stablecoins (symbol, name, decimals, issuer, status) VALUES
    ('OPTUSD', 'Optima USD Stablecoin', 2, 'optima_system', 'active'),
    ('TGUSD', 'TrustGold USD Stablecoin', 2, 'trustgold_system', 'active'),
    ('UNYUSD', 'Unykorn USD Stablecoin', 2, 'unykorn_system', 'active')
ON CONFLICT (symbol) DO NOTHING;

-- Initial supply tracking
INSERT INTO stablecoin_supply (symbol, supply, minted, burned, block_height)
SELECT symbol, 0, 0, 0, 0 FROM stablecoins
ON CONFLICT DO NOTHING;

-- Sample identities
INSERT INTO identities (identity_id, sector, token_balance, reputation_score, registered_at)
VALUES 
    ('solar_farm_1.energy', 'Energy', 0, 0, NOW()),
    ('amazon_reforest.carbon', 'Carbon', 0, 0, NOW()),
    ('gold_vault_001.gold', 'Gold', 0, 0, NOW()),
    ('optima_system.mainnet', 'System', 0, 0, NOW())
ON CONFLICT (identity_id) DO NOTHING;

-- ============================================================================
-- GRANT PERMISSIONS
-- ============================================================================

GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO unykorn;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO unykorn;

-- ============================================================================
-- VERIFICATION QUERIES
-- ============================================================================

-- Show sovereign TLDs
SELECT tld, owner, is_sovereign FROM tlds WHERE is_sovereign = true ORDER BY tld;

-- Show registered contracts
SELECT contract_name, contract_type, status FROM contracts ORDER BY contract_name;

-- Show stablecoins
SELECT symbol, name, total_supply FROM stablecoins ORDER BY symbol;
