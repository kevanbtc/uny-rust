-- ============================================================================
-- TLD ENGINE DATABASE SCHEMA
-- Generic asset registry for all 28 TLDs
-- ============================================================================

-- ========== TLD ASSETS (Generic Registry) ==========

CREATE TABLE IF NOT EXISTS tld_assets (
    id VARCHAR(255) PRIMARY KEY,
    tld VARCHAR(255) NOT NULL,
    asset_type VARCHAR(100) NOT NULL,
    owner VARCHAR(255) NOT NULL,
    metadata JSONB NOT NULL,
    ipfs_hash VARCHAR(255),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    status VARCHAR(50) NOT NULL DEFAULT 'active',
    FOREIGN KEY (tld) REFERENCES tlds(tld)
);

CREATE INDEX IF NOT EXISTS idx_tld_assets_tld ON tld_assets(tld);
CREATE INDEX IF NOT EXISTS idx_tld_assets_owner ON tld_assets(owner);
CREATE INDEX IF NOT EXISTS idx_tld_assets_type ON tld_assets(asset_type);
CREATE INDEX IF NOT EXISTS idx_tld_assets_status ON tld_assets(status);
CREATE INDEX IF NOT EXISTS idx_tld_assets_created ON tld_assets(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_tld_assets_metadata ON tld_assets USING gin(metadata);

-- ========== TLD TRANSACTIONS ==========

CREATE TABLE IF NOT EXISTS tld_transactions (
    id SERIAL PRIMARY KEY,
    tld VARCHAR(255) NOT NULL,
    asset_id VARCHAR(255) NOT NULL,
    tx_type VARCHAR(50) NOT NULL,
    from_address VARCHAR(255) NOT NULL,
    to_address VARCHAR(255) NOT NULL,
    tx_hash VARCHAR(255),
    metadata JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (tld) REFERENCES tlds(tld),
    FOREIGN KEY (asset_id) REFERENCES tld_assets(id)
);

CREATE INDEX IF NOT EXISTS idx_tld_tx_tld ON tld_transactions(tld);
CREATE INDEX IF NOT EXISTS idx_tld_tx_asset ON tld_transactions(asset_id);
CREATE INDEX IF NOT EXISTS idx_tld_tx_from ON tld_transactions(from_address);
CREATE INDEX IF NOT EXISTS idx_tld_tx_to ON tld_transactions(to_address);
CREATE INDEX IF NOT EXISTS idx_tld_tx_created ON tld_transactions(created_at DESC);

-- ========== TLD OWNERSHIP HISTORY ==========

CREATE TABLE IF NOT EXISTS tld_ownership_history (
    id SERIAL PRIMARY KEY,
    tld VARCHAR(255) NOT NULL,
    asset_id VARCHAR(255) NOT NULL,
    previous_owner VARCHAR(255) NOT NULL,
    new_owner VARCHAR(255) NOT NULL,
    transfer_date TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    tx_hash VARCHAR(255),
    FOREIGN KEY (tld) REFERENCES tlds(tld),
    FOREIGN KEY (asset_id) REFERENCES tld_assets(id)
);

CREATE INDEX IF NOT EXISTS idx_tld_ownership_asset ON tld_ownership_history(asset_id);
CREATE INDEX IF NOT EXISTS idx_tld_ownership_date ON tld_ownership_history(transfer_date DESC);

-- ========== TLD PRICING DATA ==========

CREATE TABLE IF NOT EXISTS tld_pricing (
    id SERIAL PRIMARY KEY,
    tld VARCHAR(255) NOT NULL,
    asset_type VARCHAR(100) NOT NULL,
    price_usd BIGINT NOT NULL,
    oracle_source VARCHAR(255),
    valid_from TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    valid_until TIMESTAMPTZ,
    FOREIGN KEY (tld) REFERENCES tlds(tld)
);

CREATE INDEX IF NOT EXISTS idx_tld_pricing_tld ON tld_pricing(tld);
CREATE INDEX IF NOT EXISTS idx_tld_pricing_type ON tld_pricing(asset_type);
CREATE INDEX IF NOT EXISTS idx_tld_pricing_valid ON tld_pricing(valid_from, valid_until);

-- ========== TLD COMPLIANCE RECORDS ==========

CREATE TABLE IF NOT EXISTS tld_compliance (
    id SERIAL PRIMARY KEY,
    tld VARCHAR(255) NOT NULL,
    asset_id VARCHAR(255) NOT NULL,
    compliance_type VARCHAR(100) NOT NULL,
    status VARCHAR(50) NOT NULL,
    verifier VARCHAR(255),
    verification_date TIMESTAMPTZ,
    expires_at TIMESTAMPTZ,
    metadata JSONB,
    FOREIGN KEY (tld) REFERENCES tlds(tld),
    FOREIGN KEY (asset_id) REFERENCES tld_assets(id)
);

CREATE INDEX IF NOT EXISTS idx_tld_compliance_asset ON tld_compliance(asset_id);
CREATE INDEX IF NOT EXISTS idx_tld_compliance_status ON tld_compliance(status);
CREATE INDEX IF NOT EXISTS idx_tld_compliance_expires ON tld_compliance(expires_at);

-- ========== TLD METADATA TEMPLATES ==========

CREATE TABLE IF NOT EXISTS tld_metadata_templates (
    id SERIAL PRIMARY KEY,
    tld VARCHAR(255) NOT NULL,
    asset_type VARCHAR(100) NOT NULL,
    template_schema JSONB NOT NULL,
    required_fields TEXT[] NOT NULL,
    optional_fields TEXT[],
    validation_rules JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (tld) REFERENCES tlds(tld)
);

CREATE INDEX IF NOT EXISTS idx_tld_templates_tld ON tld_metadata_templates(tld);
CREATE INDEX IF NOT EXISTS idx_tld_templates_type ON tld_metadata_templates(asset_type);

-- ========== VIEWS FOR ANALYTICS ==========

CREATE OR REPLACE VIEW tld_statistics AS
SELECT 
    t.tld,
    t.description,
    COUNT(DISTINCT a.id) as total_assets,
    COUNT(DISTINCT CASE WHEN a.status = 'active' THEN a.id END) as active_assets,
    COUNT(DISTINCT a.owner) as unique_owners,
    COUNT(DISTINCT CASE WHEN tx.created_at > NOW() - INTERVAL '24 hours' THEN tx.id END) as recent_transactions,
    MAX(a.created_at) as last_mint_date
FROM tlds t
LEFT JOIN tld_assets a ON t.tld = a.tld
LEFT JOIN tld_transactions tx ON t.tld = tx.tld
GROUP BY t.tld, t.description;

CREATE OR REPLACE VIEW tld_asset_details AS
SELECT 
    a.id,
    a.tld,
    t.description as tld_name,
    a.asset_type,
    a.owner,
    a.metadata,
    a.ipfs_hash,
    a.status,
    a.created_at,
    a.updated_at,
    COUNT(DISTINCT tx.id) as transaction_count,
    MAX(tx.created_at) as last_transaction_date
FROM tld_assets a
JOIN tlds t ON a.tld = t.tld
LEFT JOIN tld_transactions tx ON a.id = tx.asset_id
GROUP BY a.id, a.tld, t.description, a.asset_type, a.owner, a.metadata, a.ipfs_hash, a.status, a.created_at, a.updated_at;

-- ========== FUNCTIONS ==========

CREATE OR REPLACE FUNCTION get_asset_history(p_asset_id VARCHAR)
RETURNS TABLE (
    transfer_date TIMESTAMPTZ,
    previous_owner VARCHAR,
    new_owner VARCHAR,
    tx_hash VARCHAR
) AS $$
BEGIN
    RETURN QUERY
    SELECT 
        oh.transfer_date,
        oh.previous_owner,
        oh.new_owner,
        oh.tx_hash
    FROM tld_ownership_history oh
    WHERE oh.asset_id = p_asset_id
    ORDER BY oh.transfer_date DESC;
END;
$$ LANGUAGE plpgsql;

CREATE OR REPLACE FUNCTION get_tld_leaderboard()
RETURNS TABLE (
    tld VARCHAR,
    tld_name VARCHAR,
    total_assets BIGINT,
    unique_owners BIGINT,
    recent_activity BIGINT
) AS $$
BEGIN
    RETURN QUERY
    SELECT 
        ts.tld,
        ts.description::VARCHAR as tld_name,
        ts.total_assets,
        ts.unique_owners,
        ts.recent_transactions as recent_activity
    FROM tld_statistics ts
    ORDER BY ts.total_assets DESC;
END;
$$ LANGUAGE plpgsql;

-- ========== TRIGGERS ==========

CREATE OR REPLACE FUNCTION update_tld_asset_timestamp()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = NOW();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tld_asset_update_timestamp
BEFORE UPDATE ON tld_assets
FOR EACH ROW
EXECUTE FUNCTION update_tld_asset_timestamp();

CREATE OR REPLACE FUNCTION log_ownership_change()
RETURNS TRIGGER AS $$
BEGIN
    IF OLD.owner <> NEW.owner THEN
        INSERT INTO tld_ownership_history (tld, asset_id, previous_owner, new_owner)
        VALUES (NEW.tld, NEW.id, OLD.owner, NEW.owner);
    END IF;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TRIGGER tld_asset_ownership_change
AFTER UPDATE ON tld_assets
FOR EACH ROW
WHEN (OLD.owner IS DISTINCT FROM NEW.owner)
EXECUTE FUNCTION log_ownership_change();

COMMENT ON TABLE tld_assets IS 'Generic asset registry for all 28 TLDs';
COMMENT ON TABLE tld_transactions IS 'Transaction history across all TLDs';
COMMENT ON TABLE tld_ownership_history IS 'Historical ownership records';
COMMENT ON TABLE tld_pricing IS 'Dynamic pricing data per TLD and asset type';
