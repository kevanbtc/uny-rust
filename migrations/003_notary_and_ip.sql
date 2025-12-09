-- Notary Certificates Table
CREATE TABLE IF NOT EXISTS notary_certificates (
    cert_id BIGINT PRIMARY KEY,
    owner VARCHAR(255) NOT NULL,
    cert_type VARCHAR(100) NOT NULL,
    metadata_hash VARCHAR(255) NOT NULL,
    arweave_tx VARCHAR(255),
    bundlr_tx VARCHAR(255),
    ipfs_cid VARCHAR(255),
    jurisdiction VARCHAR(10) NOT NULL,
    timestamp BIGINT NOT NULL,
    compliance_hash VARCHAR(255) NOT NULL,
    status VARCHAR(50) NOT NULL,
    cert_data JSONB NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_notary_owner ON notary_certificates(owner);
CREATE INDEX IF NOT EXISTS idx_notary_type ON notary_certificates(cert_type);
CREATE INDEX IF NOT EXISTS idx_notary_timestamp ON notary_certificates(timestamp);
CREATE INDEX IF NOT EXISTS idx_notary_jurisdiction ON notary_certificates(jurisdiction);

-- IP Registrations Table
CREATE TABLE IF NOT EXISTS ip_registrations (
    ip_id BIGINT PRIMARY KEY,
    owner VARCHAR(255) NOT NULL,
    ip_type VARCHAR(100) NOT NULL,
    content_hash VARCHAR(255) UNIQUE NOT NULL,
    description TEXT NOT NULL,
    registered_at BIGINT NOT NULL,
    appraisal_value BIGINT,
    status VARCHAR(50) NOT NULL,
    ip_data JSONB NOT NULL,
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_ip_owner ON ip_registrations(owner);
CREATE INDEX IF NOT EXISTS idx_ip_type ON ip_registrations(ip_type);
CREATE INDEX IF NOT EXISTS idx_ip_content_hash ON ip_registrations(content_hash);
CREATE INDEX IF NOT EXISTS idx_ip_registered_at ON ip_registrations(registered_at);

COMMENT ON TABLE notary_certificates IS 'On-chain legal certificate ledger (PoF, contracts, compliance receipts)';
COMMENT ON TABLE ip_registrations IS 'Sovereign intellectual property registry (patents, trade secrets, algorithms)';
