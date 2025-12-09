-- Unykorn L1 Explorer - Complete Database Schema
-- Run this after init-db.sql to add explorer-specific tables

-- Validators table
CREATE TABLE IF NOT EXISTS validators (
    validator_id VARCHAR(255) PRIMARY KEY,
    pubkey VARCHAR(255) NOT NULL UNIQUE,
    voting_power BIGINT NOT NULL DEFAULT 0,
    commission_rate DECIMAL(5,2) NOT NULL DEFAULT 5.0,
    status VARCHAR(50) NOT NULL DEFAULT 'Active',
    blocks_signed BIGINT NOT NULL DEFAULT 0,
    last_heartbeat TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    uptime_percentage DECIMAL(5,2) NOT NULL DEFAULT 100.0,
    role VARCHAR(100),
    location VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_validators_status ON validators(status);
CREATE INDEX IF NOT EXISTS idx_validators_voting_power ON validators(voting_power DESC);
CREATE INDEX IF NOT EXISTS idx_validators_last_heartbeat ON validators(last_heartbeat DESC);

-- Blocks table (expanded from indexed_blocks)
CREATE TABLE IF NOT EXISTS blocks (
    block_id BIGSERIAL PRIMARY KEY,
    height BIGINT NOT NULL UNIQUE,
    block_hash VARCHAR(255) NOT NULL UNIQUE,
    parent_hash VARCHAR(255) NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL,
    proposer_id VARCHAR(255),
    transaction_count INTEGER NOT NULL DEFAULT 0,
    total_fees BIGINT NOT NULL DEFAULT 0,
    protocol_revenue BIGINT NOT NULL DEFAULT 0,
    gas_used BIGINT NOT NULL DEFAULT 0,
    gas_limit BIGINT NOT NULL DEFAULT 0,
    state_root VARCHAR(255),
    size_bytes INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (proposer_id) REFERENCES validators(validator_id)
);

CREATE INDEX IF NOT EXISTS idx_blocks_height ON blocks(height DESC);
CREATE INDEX IF NOT EXISTS idx_blocks_timestamp ON blocks(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_blocks_proposer ON blocks(proposer_id);
CREATE INDEX IF NOT EXISTS idx_blocks_hash ON blocks(block_hash);

-- Transactions table
CREATE TABLE IF NOT EXISTS transactions (
    tx_id BIGSERIAL PRIMARY KEY,
    tx_hash VARCHAR(255) NOT NULL UNIQUE,
    block_height BIGINT NOT NULL,
    tx_index INTEGER NOT NULL,
    from_address VARCHAR(255) NOT NULL,
    to_address VARCHAR(255),
    value BIGINT NOT NULL DEFAULT 0,
    gas_used BIGINT NOT NULL DEFAULT 0,
    gas_price BIGINT NOT NULL DEFAULT 0,
    nonce BIGINT NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'success',
    tx_type VARCHAR(50) NOT NULL,
    data JSONB,
    timestamp TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (block_height) REFERENCES blocks(height)
);

CREATE INDEX IF NOT EXISTS idx_transactions_hash ON transactions(tx_hash);
CREATE INDEX IF NOT EXISTS idx_transactions_block ON transactions(block_height DESC);
CREATE INDEX IF NOT EXISTS idx_transactions_from ON transactions(from_address);
CREATE INDEX IF NOT EXISTS idx_transactions_to ON transactions(to_address);
CREATE INDEX IF NOT EXISTS idx_transactions_timestamp ON transactions(timestamp DESC);

-- Compliance receipts table
CREATE TABLE IF NOT EXISTS compliance_receipts (
    receipt_id BIGSERIAL PRIMARY KEY,
    identity_id VARCHAR(255) NOT NULL,
    tx_hash VARCHAR(255) NOT NULL,
    compliance_type VARCHAR(100) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'Verified',
    risk_score DECIMAL(5,2) NOT NULL DEFAULT 0.0,
    jurisdiction VARCHAR(100),
    receipt_hash VARCHAR(255) NOT NULL UNIQUE,
    metadata JSONB,
    verified_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (identity_id) REFERENCES identities(identity_id)
);

CREATE INDEX IF NOT EXISTS idx_compliance_identity ON compliance_receipts(identity_id);
CREATE INDEX IF NOT EXISTS idx_compliance_type ON compliance_receipts(compliance_type);
CREATE INDEX IF NOT EXISTS idx_compliance_status ON compliance_receipts(status);
CREATE INDEX IF NOT EXISTS idx_compliance_verified ON compliance_receipts(verified_at DESC);

-- AI decisions table
CREATE TABLE IF NOT EXISTS ai_decisions (
    decision_id BIGSERIAL PRIMARY KEY,
    block_height BIGINT NOT NULL,
    decision_type VARCHAR(100) NOT NULL,
    input_data JSONB NOT NULL,
    output_result JSONB NOT NULL,
    confidence_score DECIMAL(5,2) NOT NULL DEFAULT 0.0,
    processing_time_ms INTEGER NOT NULL DEFAULT 0,
    model_version VARCHAR(50),
    status VARCHAR(50) NOT NULL DEFAULT 'Completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (block_height) REFERENCES blocks(height)
);

CREATE INDEX IF NOT EXISTS idx_ai_decisions_block ON ai_decisions(block_height DESC);
CREATE INDEX IF NOT EXISTS idx_ai_decisions_type ON ai_decisions(decision_type);
CREATE INDEX IF NOT EXISTS idx_ai_decisions_created ON ai_decisions(created_at DESC);

-- Nodes table
CREATE TABLE IF NOT EXISTS nodes (
    node_id VARCHAR(255) PRIMARY KEY,
    node_name VARCHAR(255) NOT NULL,
    node_type VARCHAR(50) NOT NULL,
    version VARCHAR(50) NOT NULL,
    status VARCHAR(50) NOT NULL DEFAULT 'Online',
    ip_address INET,
    port INTEGER,
    location VARCHAR(100),
    last_seen TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    uptime_seconds BIGINT NOT NULL DEFAULT 0,
    peer_count INTEGER NOT NULL DEFAULT 0,
    sync_status VARCHAR(50) NOT NULL DEFAULT 'Synced',
    current_height BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_nodes_status ON nodes(status);
CREATE INDEX IF NOT EXISTS idx_nodes_type ON nodes(node_type);
CREATE INDEX IF NOT EXISTS idx_nodes_last_seen ON nodes(last_seen DESC);

-- Update identities table to match explorer requirements
ALTER TABLE identities 
    ADD COLUMN IF NOT EXISTS identity_type VARCHAR(50),
    ADD COLUMN IF NOT EXISTS vault_address VARCHAR(255),
    ADD COLUMN IF NOT EXISTS compliance_status VARCHAR(50) DEFAULT 'Pending',
    ADD COLUMN IF NOT EXISTS metadata JSONB,
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

CREATE INDEX IF NOT EXISTS idx_identities_type ON identities(identity_type);
CREATE INDEX IF NOT EXISTS idx_identities_compliance ON identities(compliance_status);

-- Sector statistics view
CREATE OR REPLACE VIEW sector_stats AS
SELECT 
    sector,
    COUNT(DISTINCT identity_id) as active_identities,
    SUM(token_balance) as total_volume,
    AVG(reputation_score) as avg_reputation,
    COUNT(DISTINCT se.id) as total_transactions
FROM identities i
LEFT JOIN sector_events se ON i.identity_id = se.identity_id
GROUP BY sector;

-- Validator statistics view
CREATE OR REPLACE VIEW validator_stats AS
SELECT 
    COUNT(*) as total_validators,
    COUNT(*) FILTER (WHERE status = 'Active') as active_validators,
    SUM(voting_power) as total_voting_power,
    AVG(uptime_percentage) as avg_uptime,
    SUM(blocks_signed) as total_blocks_signed
FROM validators;

-- Insert sample data for testing
INSERT INTO validators (validator_id, pubkey, voting_power, commission_rate, status, blocks_signed, role, location)
VALUES 
    ('val_1', '0x1a2b3c4d5e6f7890abcdef1234567890abcdef1234567890abcdef1234567890', 1000000, 5.0, 'Active', 1250, 'AI Priority', 'US-East'),
    ('val_2', '0x2b3c4d5e6f7890abcdef1234567890abcdef1234567890abcdef1234567890ab', 850000, 7.0, 'Active', 1180, 'MEV Guardian', 'EU-West'),
    ('val_3', '0x3c4d5e6f7890abcdef1234567890abcdef1234567890abcdef1234567890abcd', 750000, 6.0, 'Syncing', 890, 'Policy Oracle', 'Asia-Pacific')
ON CONFLICT (validator_id) DO NOTHING;

-- Insert sample blocks
INSERT INTO blocks (height, block_hash, parent_hash, timestamp, proposer_id, transaction_count, total_fees, protocol_revenue)
VALUES 
    (1, '0xblock_hash_1', '0xgenesis', NOW() - INTERVAL '10 minutes', 'val_1', 45, 125000, 12500),
    (2, '0xblock_hash_2', '0xblock_hash_1', NOW() - INTERVAL '8 minutes', 'val_2', 38, 98000, 9800),
    (3, '0xblock_hash_3', '0xblock_hash_2', NOW() - INTERVAL '6 minutes', 'val_1', 52, 156000, 15600)
ON CONFLICT (height) DO NOTHING;

-- Insert sample nodes
INSERT INTO nodes (node_id, node_name, node_type, version, status, location, peer_count, current_height)
VALUES 
    ('node_1', 'Unykorn-Validator-US-1', 'Validator', 'v1.0.0', 'Online', 'US-East', 45, 3),
    ('node_2', 'Unykorn-RPC-EU-1', 'RPC', 'v1.0.0', 'Online', 'EU-West', 32, 3),
    ('node_3', 'Unykorn-Archive-AP-1', 'Archive', 'v1.0.0', 'Online', 'Asia-Pacific', 28, 3)
ON CONFLICT (node_id) DO NOTHING;

-- Grant permissions
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO unykorn;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO unykorn;
GRANT ALL PRIVILEGES ON ALL VIEWS IN SCHEMA public TO unykorn;

-- Create update trigger for updated_at columns
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ language 'plpgsql';

CREATE TRIGGER update_validators_updated_at BEFORE UPDATE ON validators
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_identities_updated_at BEFORE UPDATE ON identities
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_nodes_updated_at BEFORE UPDATE ON nodes
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

