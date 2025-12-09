-- ================================================================
-- UNYKORN NATIVE IDENTITY SYSTEM
-- Replaces ALL Ethereum ERC-721/6551 references with sovereign objects
-- ================================================================

-- Drop old Ethereum-style subdomains table if exists
DROP TABLE IF EXISTS subdomains CASCADE;

-- ================================================================
-- UNYK-ID: Sovereign Identity Objects (replaces ERC-721)
-- ================================================================
CREATE TABLE unyk_identities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Identity metadata
    public_key VARCHAR(66) NOT NULL UNIQUE,
    owner_address VARCHAR(66) NOT NULL,
    identity_type VARCHAR(20) NOT NULL CHECK (identity_type IN ('subdomain', 'agent', 'vault', 'entity', 'device')),
    
    -- Namespace binding (for subdomain identities)
    subdomain_name VARCHAR(64),
    tld VARCHAR(20),
    full_domain VARCHAR(90) UNIQUE,
    
    -- Linked vault
    vault_id UUID UNIQUE,
    
    -- Compliance profile
    compliance_profile JSONB NOT NULL DEFAULT '{
        "kyc_verified": false,
        "sanctions_risk": 0,
        "jurisdiction": "global",
        "asset_class": null,
        "rules": []
    }',
    
    -- Status
    active BOOLEAN NOT NULL DEFAULT TRUE,
    frozen BOOLEAN NOT NULL DEFAULT FALSE,
    blacklisted BOOLEAN NOT NULL DEFAULT FALSE,
    
    -- Metadata
    metadata JSONB DEFAULT '{}',
    
    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    -- Ensure subdomain identities have namespace
    CONSTRAINT chk_subdomain_namespace CHECK (
        (identity_type = 'subdomain' AND subdomain_name IS NOT NULL AND tld IS NOT NULL AND full_domain IS NOT NULL)
        OR identity_type != 'subdomain'
    ),
    
    -- Foreign key to TLD roots
    CONSTRAINT fk_tld FOREIGN KEY (tld) REFERENCES tlds(tld)
);

-- ================================================================
-- UNYK-VAULT: Sovereign Vault Objects (replaces ERC-6551)
-- ================================================================
CREATE TABLE unyk_vaults (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Ownership
    owner_identity_id UUID NOT NULL,
    
    -- Vault type
    vault_type VARCHAR(20) NOT NULL CHECK (vault_type IN ('identity', 'custody', 'multisig', 'agent', 'treasury')),
    
    -- Balances (native assets)
    balances JSONB NOT NULL DEFAULT '{
        "UNYK": 0,
        "U-USD": 0,
        "U-GOLD": 0,
        "U-CARBON": 0,
        "U-ENERGY": 0
    }',
    
    -- Programmable rules
    rules JSONB NOT NULL DEFAULT '{
        "spending_limit": null,
        "withdrawal_delay": 0,
        "multisig_threshold": 1,
        "authorized_agents": []
    }',
    
    -- Compliance state
    compliance_state JSONB NOT NULL DEFAULT '{
        "frozen": false,
        "sanctions_blocked": false,
        "transfer_restrictions": []
    }',
    
    -- Permissions
    permissions JSONB NOT NULL DEFAULT '{
        "agent_access": false,
        "staking_enabled": true,
        "minting_enabled": false,
        "governance_rights": true
    }',
    
    -- Status
    active BOOLEAN NOT NULL DEFAULT TRUE,
    
    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    -- Foreign key to identity
    CONSTRAINT fk_owner_identity FOREIGN KEY (owner_identity_id) REFERENCES unyk_identities(id)
);

-- ================================================================
-- UNYK-SUB: Subdomain Registry (replaces ENS)
-- ================================================================
CREATE TABLE unyk_subdomains (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Subdomain components
    subdomain_name VARCHAR(64) NOT NULL,
    tld VARCHAR(20) NOT NULL,
    full_domain VARCHAR(90) NOT NULL UNIQUE,
    
    -- Linked sovereign identity
    identity_id UUID NOT NULL UNIQUE,
    
    -- Linked sovereign vault
    vault_id UUID NOT NULL UNIQUE,
    
    -- Owner
    owner_identity_id UUID NOT NULL,
    
    -- Minting metadata
    payment_reference VARCHAR(128) NOT NULL,
    mint_tx_reference VARCHAR(128),
    price_paid_unyk BIGINT NOT NULL,
    
    -- Compliance verification
    compliance_verified BOOLEAN NOT NULL DEFAULT FALSE,
    kyc_verified BOOLEAN NOT NULL DEFAULT FALSE,
    sanctions_risk INTEGER NOT NULL DEFAULT 0,
    
    -- Renewal
    expires_at TIMESTAMP,
    auto_renew BOOLEAN NOT NULL DEFAULT TRUE,
    
    -- Status
    active BOOLEAN NOT NULL DEFAULT TRUE,
    
    -- Timestamps
    minted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    -- Foreign keys
    CONSTRAINT fk_tld FOREIGN KEY (tld) REFERENCES tlds(tld),
    CONSTRAINT fk_identity FOREIGN KEY (identity_id) REFERENCES unyk_identities(id),
    CONSTRAINT fk_vault FOREIGN KEY (vault_id) REFERENCES unyk_vaults(id),
    CONSTRAINT fk_owner FOREIGN KEY (owner_identity_id) REFERENCES unyk_identities(id)
);

-- ================================================================
-- UNYK-SIG: Signature Registry (sovereign signatures)
-- ================================================================
CREATE TABLE unyk_signatures (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Signature data
    signature_type VARCHAR(20) NOT NULL CHECK (signature_type IN ('ed25519', 'secp256k1', 'bls')),
    signature_data BYTEA NOT NULL,
    public_key VARCHAR(66) NOT NULL,
    
    -- Signed payload
    payload_hash VARCHAR(64) NOT NULL,
    payload_data JSONB,
    
    -- Compliance envelope
    compliance_envelope JSONB DEFAULT '{
        "travel_rule_data": null,
        "jurisdiction": null,
        "timestamp": null
    }',
    
    -- Verification
    verified BOOLEAN NOT NULL DEFAULT FALSE,
    verified_at TIMESTAMP,
    
    -- Timestamps
    created_at TIMESTAMP NOT NULL DEFAULT NOW()
);

-- ================================================================
-- UNYK-KYC: KYC Verification Records
-- ================================================================
CREATE TABLE unyk_kyc_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Identity link
    identity_id UUID NOT NULL,
    
    -- KYC level
    kyc_level VARCHAR(20) NOT NULL CHECK (kyc_level IN ('none', 'basic', 'verified', 'institutional')),
    
    -- Verification data (encrypted)
    verification_data JSONB NOT NULL DEFAULT '{}',
    
    -- Status
    status VARCHAR(20) NOT NULL CHECK (status IN ('pending', 'approved', 'rejected', 'expired')),
    verified_by VARCHAR(100),
    
    -- Timestamps
    submitted_at TIMESTAMP NOT NULL DEFAULT NOW(),
    verified_at TIMESTAMP,
    expires_at TIMESTAMP,
    
    -- Foreign key
    CONSTRAINT fk_identity FOREIGN KEY (identity_id) REFERENCES unyk_identities(id)
);

-- ================================================================
-- UNYK-SANCTIONS: Sanctions Screening Records
-- ================================================================
CREATE TABLE unyk_sanctions_checks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    
    -- Identity link
    identity_id UUID NOT NULL,
    
    -- Risk score (0-100)
    risk_score INTEGER NOT NULL DEFAULT 0 CHECK (risk_score >= 0 AND risk_score <= 100),
    
    -- Match data
    matches JSONB DEFAULT '[]',
    
    -- Status
    status VARCHAR(20) NOT NULL CHECK (status IN ('clear', 'flagged', 'blocked')),
    
    -- Timestamps
    checked_at TIMESTAMP NOT NULL DEFAULT NOW(),
    
    -- Foreign key
    CONSTRAINT fk_identity FOREIGN KEY (identity_id) REFERENCES unyk_identities(id)
);

-- ================================================================
-- INDEXES
-- ================================================================

-- Identities
CREATE INDEX idx_unyk_identities_owner ON unyk_identities(owner_address);
CREATE INDEX idx_unyk_identities_type ON unyk_identities(identity_type);
CREATE INDEX idx_unyk_identities_full_domain ON unyk_identities(full_domain);
CREATE INDEX idx_unyk_identities_public_key ON unyk_identities(public_key);
CREATE INDEX idx_unyk_identities_active ON unyk_identities(active) WHERE active = true;

-- Vaults
CREATE INDEX idx_unyk_vaults_owner ON unyk_vaults(owner_identity_id);
CREATE INDEX idx_unyk_vaults_type ON unyk_vaults(vault_type);
CREATE INDEX idx_unyk_vaults_active ON unyk_vaults(active) WHERE active = true;

-- Subdomains
CREATE INDEX idx_unyk_subdomains_full_domain ON unyk_subdomains(full_domain);
CREATE INDEX idx_unyk_subdomains_tld ON unyk_subdomains(tld);
CREATE INDEX idx_unyk_subdomains_owner ON unyk_subdomains(owner_identity_id);
CREATE INDEX idx_unyk_subdomains_identity ON unyk_subdomains(identity_id);
CREATE INDEX idx_unyk_subdomains_vault ON unyk_subdomains(vault_id);

-- KYC
CREATE INDEX idx_unyk_kyc_identity ON unyk_kyc_records(identity_id);
CREATE INDEX idx_unyk_kyc_status ON unyk_kyc_records(status);

-- Sanctions
CREATE INDEX idx_unyk_sanctions_identity ON unyk_sanctions_checks(identity_id);
CREATE INDEX idx_unyk_sanctions_status ON unyk_sanctions_checks(status);

-- ================================================================
-- VIEWS FOR EASY QUERYING
-- ================================================================

-- Complete subdomain view with all linked objects
CREATE OR REPLACE VIEW v_subdomain_complete AS
SELECT 
    s.id AS subdomain_id,
    s.full_domain,
    s.subdomain_name,
    s.tld,
    s.price_paid_unyk,
    s.minted_at,
    s.active AS subdomain_active,
    
    -- Identity
    i.id AS identity_id,
    i.public_key,
    i.owner_address,
    i.compliance_profile,
    i.frozen AS identity_frozen,
    i.blacklisted,
    
    -- Vault
    v.id AS vault_id,
    v.vault_type,
    v.balances AS vault_balances,
    v.rules AS vault_rules,
    v.compliance_state AS vault_compliance,
    
    -- KYC
    k.kyc_level,
    k.status AS kyc_status,
    k.verified_at AS kyc_verified_at,
    
    -- Sanctions
    sc.risk_score AS sanctions_risk_score,
    sc.status AS sanctions_status
    
FROM unyk_subdomains s
JOIN unyk_identities i ON s.identity_id = i.id
JOIN unyk_vaults v ON s.vault_id = v.id
LEFT JOIN unyk_kyc_records k ON i.id = k.identity_id AND k.status = 'approved'
LEFT JOIN unyk_sanctions_checks sc ON i.id = sc.identity_id AND sc.checked_at = (
    SELECT MAX(checked_at) FROM unyk_sanctions_checks WHERE identity_id = i.id
);

-- ================================================================
-- COMMENTS
-- ================================================================

COMMENT ON TABLE unyk_identities IS 'UNYK-ID: Sovereign identity objects (replaces ERC-721)';
COMMENT ON TABLE unyk_vaults IS 'UNYK-VAULT: Sovereign vault objects (replaces ERC-6551)';
COMMENT ON TABLE unyk_subdomains IS 'UNYK-SUB: Subdomain registry (replaces ENS)';
COMMENT ON TABLE unyk_signatures IS 'UNYK-SIG: Sovereign signature registry with compliance envelopes';
COMMENT ON TABLE unyk_kyc_records IS 'UNYK-KYC: KYC verification records';
COMMENT ON TABLE unyk_sanctions_checks IS 'UNYK-SANCTIONS: Sanctions screening records';

COMMENT ON COLUMN unyk_identities.id IS 'UUIDv7 sovereign identity (NOT ERC-721 token ID)';
COMMENT ON COLUMN unyk_vaults.id IS 'UUIDv7 sovereign vault (NOT ERC-6551 address)';
COMMENT ON COLUMN unyk_subdomains.full_domain IS 'Complete subdomain (e.g., myvault.gold)';

-- ================================================================
-- SEED DATA: Bootstrap owner identity for system
-- ================================================================

-- Create system identity
INSERT INTO unyk_identities (
    id,
    public_key,
    owner_address,
    identity_type,
    compliance_profile,
    metadata
) VALUES (
    'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    '0x0000000000000000000000000000000000000000000000000000000000000000',
    '0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4',
    'entity',
    '{"kyc_verified": true, "sanctions_risk": 0, "jurisdiction": "sovereign", "asset_class": "system"}',
    '{"name": "Unykorn System", "role": "protocol"}'
);

-- Create system vault
INSERT INTO unyk_vaults (
    id,
    owner_identity_id,
    vault_type,
    balances,
    permissions
) VALUES (
    'bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb',
    'aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa',
    'treasury',
    '{"UNYK": 1000000000000000000000000}',
    '{"agent_access": true, "staking_enabled": true, "minting_enabled": true, "governance_rights": true}'
);

-- ================================================================
-- SUCCESS
-- ================================================================

SELECT 'Unykorn Native Identity System Deployed' AS status,
       'ERC-721 ELIMINATED' AS erc721,
       'ERC-6551 ELIMINATED' AS erc6551,
       'UNYK-ID, UNYK-VAULT, UNYK-SUB Active' AS native_objects;
