-- ============================================================================
-- CITIZEN ONBOARDING & SOVEREIGN IDENTITY SYSTEM
-- ERC-6551 NFT citizens with complete worlds, voice signatures, compliance
-- ============================================================================

-- ========== CITIZEN IDENTITIES (ERC-6551 NFT Accounts) ==========

CREATE TABLE IF NOT EXISTS citizens (
    citizen_id VARCHAR(255) PRIMARY KEY,           -- NFT token ID
    full_domain VARCHAR(255) NOT NULL UNIQUE,      -- bob.land, alice.newyork.land
    wallet_address VARCHAR(255) NOT NULL UNIQUE,   -- 0xBob123...
    erc6551_vault VARCHAR(255) NOT NULL UNIQUE,    -- ERC-6551 vault address
    jurisdiction VARCHAR(100) NOT NULL,            -- New York, Dubai, etc.
    kyc_status VARCHAR(50) DEFAULT 'pending',      -- pending, verified, rejected
    kyc_hash VARCHAR(255),                         -- IPFS hash of KYC docs
    accredited_investor BOOLEAN DEFAULT false,
    onboarding_complete BOOLEAN DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_login TIMESTAMPTZ,
    FOREIGN KEY (full_domain) REFERENCES domains(full_domain)
);

CREATE INDEX IF NOT EXISTS idx_citizens_jurisdiction ON citizens(jurisdiction);
CREATE INDEX IF NOT EXISTS idx_citizens_wallet ON citizens(wallet_address);
CREATE INDEX IF NOT EXISTS idx_citizens_kyc ON citizens(kyc_status);

-- ========== ONBOARDING AGREEMENTS (Legal Signatures) ==========

CREATE TABLE IF NOT EXISTS onboarding_agreements (
    agreement_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    agreement_type VARCHAR(100) NOT NULL,          -- TOS, RWA_TOKENIZATION, CUSTODY, etc.
    agreement_text TEXT NOT NULL,
    ipfs_hash VARCHAR(255) NOT NULL,               -- Full agreement stored on IPFS
    signature_type VARCHAR(50) NOT NULL,           -- voice, digital, biometric
    signature_data JSONB NOT NULL,                 -- Voice hash, signature bytes, etc.
    signed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ip_address VARCHAR(50),
    is_valid BOOLEAN DEFAULT true,
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_agreements_citizen ON onboarding_agreements(citizen_id);
CREATE INDEX IF NOT EXISTS idx_agreements_type ON onboarding_agreements(agreement_type);

-- ========== VOICE SIGNATURES (Legally Binding) ==========

CREATE TABLE IF NOT EXISTS voice_signatures (
    signature_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    voice_phrase TEXT NOT NULL,                    -- What they said
    audio_hash VARCHAR(255) NOT NULL,              -- IPFS hash of audio file
    voiceprint_hash VARCHAR(255) NOT NULL,         -- Biometric voiceprint
    timestamp_utc TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    context VARCHAR(255) NOT NULL,                 -- What they were signing
    verification_status VARCHAR(50) DEFAULT 'valid', -- valid, disputed, revoked
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_voice_signatures_citizen ON voice_signatures(citizen_id);
CREATE INDEX IF NOT EXISTS idx_voice_signatures_timestamp ON voice_signatures(timestamp_utc DESC);

-- ========== CITIZEN ASSETS (What they own) ==========

CREATE TABLE IF NOT EXISTS citizen_assets (
    asset_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    asset_type VARCHAR(100) NOT NULL,              -- land, gold, stablecoin, nft, etc.
    asset_identifier VARCHAR(255) NOT NULL,        -- LAND-001, OGLD-001, etc.
    quantity BIGINT NOT NULL DEFAULT 1,
    current_value_usd BIGINT NOT NULL,
    acquisition_date TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ipfs_documentation VARCHAR(255),               -- Deed, appraisal, etc.
    status VARCHAR(50) DEFAULT 'active',
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_citizen_assets_citizen ON citizen_assets(citizen_id);
CREATE INDEX IF NOT EXISTS idx_citizen_assets_type ON citizen_assets(asset_type);

-- ========== CITIZEN VAULT BALANCES (ERC-6551 Treasury) ==========

CREATE TABLE IF NOT EXISTS citizen_balances (
    balance_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    token_symbol VARCHAR(50) NOT NULL,             -- UNY, NYUSD, OPTUSD, etc.
    balance BIGINT NOT NULL DEFAULT 0,
    last_updated TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(citizen_id, token_symbol),
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_citizen_balances_citizen ON citizen_balances(citizen_id);

-- ========== CITIZEN COMMUNICATIONS (Internal Messaging) ==========

CREATE TABLE IF NOT EXISTS citizen_messages (
    message_id SERIAL PRIMARY KEY,
    from_citizen VARCHAR(255) NOT NULL,            -- bob.land
    to_citizen VARCHAR(255) NOT NULL,              -- alice.land
    subject VARCHAR(255),
    body TEXT NOT NULL,
    attachments JSONB,                             -- IPFS hashes of contracts, docs
    read_status BOOLEAN DEFAULT false,
    sent_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (from_citizen) REFERENCES citizens(citizen_id),
    FOREIGN KEY (to_citizen) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_messages_to ON citizen_messages(to_citizen, read_status);
CREATE INDEX IF NOT EXISTS idx_messages_from ON citizen_messages(from_citizen);

-- ========== CITIZEN NOTIFICATIONS ==========

CREATE TABLE IF NOT EXISTS citizen_notifications (
    notification_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    notification_type VARCHAR(100) NOT NULL,       -- revenue, vote, alert, message
    title VARCHAR(255) NOT NULL,
    body TEXT NOT NULL,
    action_url TEXT,                               -- Deep link to action
    read_status BOOLEAN DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_notifications_citizen ON citizen_notifications(citizen_id, read_status);

-- ========== CITIZEN AI ASSISTANTS ==========

CREATE TABLE IF NOT EXISTS citizen_ai_assistants (
    assistant_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL UNIQUE,
    assistant_name VARCHAR(255) NOT NULL,          -- "Bob's Financial AI"
    voice_model VARCHAR(100),                      -- Which TTS voice
    personality_config JSONB,                      -- Conversational style
    training_data JSONB,                           -- Portfolio-specific knowledge
    status VARCHAR(50) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

-- ========== CITIZEN COMPLIANCE TRACKING ==========

CREATE TABLE IF NOT EXISTS citizen_compliance (
    compliance_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    compliance_type VARCHAR(100) NOT NULL,         -- KYC, AML, ACCREDITED, TAX
    status VARCHAR(50) NOT NULL,                   -- current, expired, pending_review
    last_check TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    next_check TIMESTAMPTZ,
    jurisdiction VARCHAR(100) NOT NULL,
    documents JSONB,                               -- IPFS hashes of compliance docs
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_compliance_citizen ON citizen_compliance(citizen_id);
CREATE INDEX IF NOT EXISTS idx_compliance_status ON citizen_compliance(status);

-- ========== CITIZEN REVENUE STREAMS ==========

CREATE TABLE IF NOT EXISTS citizen_revenue (
    revenue_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    source VARCHAR(100) NOT NULL,                  -- rental, staking, appreciation, etc.
    amount BIGINT NOT NULL,
    currency VARCHAR(50) NOT NULL,
    period_start TIMESTAMPTZ NOT NULL,
    period_end TIMESTAMPTZ NOT NULL,
    paid_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    transaction_hash VARCHAR(255),
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_revenue_citizen ON citizen_revenue(citizen_id);
CREATE INDEX IF NOT EXISTS idx_revenue_period ON citizen_revenue(period_end DESC);

-- ========== CITIZEN DAO VOTES ==========

CREATE TABLE IF NOT EXISTS citizen_votes (
    vote_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    proposal_id VARCHAR(255) NOT NULL,
    vote VARCHAR(50) NOT NULL,                     -- yes, no, abstain
    vote_weight BIGINT NOT NULL,                   -- Based on holdings
    vote_method VARCHAR(50) NOT NULL,              -- voice, click, signature
    voted_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_votes_citizen ON citizen_votes(citizen_id);
CREATE INDEX IF NOT EXISTS idx_votes_proposal ON citizen_votes(proposal_id);

-- ========== CITIZEN ACTIVITY LOG ==========

CREATE TABLE IF NOT EXISTS citizen_activity (
    activity_id SERIAL PRIMARY KEY,
    citizen_id VARCHAR(255) NOT NULL,
    activity_type VARCHAR(100) NOT NULL,           -- login, transaction, vote, message
    description TEXT,
    metadata JSONB,
    ip_address VARCHAR(50),
    user_agent TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    FOREIGN KEY (citizen_id) REFERENCES citizens(citizen_id)
);

CREATE INDEX IF NOT EXISTS idx_activity_citizen ON citizen_activity(citizen_id);
CREATE INDEX IF NOT EXISTS idx_activity_timestamp ON citizen_activity(created_at DESC);

-- ========== JURISDICTION RULES (AI Compliance per Region) ==========

CREATE TABLE IF NOT EXISTS jurisdiction_rules (
    jurisdiction VARCHAR(100) PRIMARY KEY,
    kyc_required BOOLEAN DEFAULT true,
    accredited_only BOOLEAN DEFAULT false,
    max_investment BIGINT,                         -- NULL = no limit
    tax_reporting_rules JSONB,
    securities_regulations JSONB,
    sharia_compliant BOOLEAN DEFAULT false,
    regulatory_authority VARCHAR(255),
    contact_info JSONB
);

-- ========== INSERT DEFAULT JURISDICTIONS ==========

INSERT INTO jurisdiction_rules (jurisdiction, kyc_required, accredited_only, max_investment, regulatory_authority, sharia_compliant) VALUES
('New York, USA', true, false, NULL, 'NYSDFS', false),
('Dubai, UAE', true, false, NULL, 'VARA', true),
('Turkey', true, false, NULL, 'CMB', true),
('Jordan', true, false, NULL, 'CBJ', true),
('Cayman Islands', true, true, NULL, 'CIMA', false),
('Singapore', true, false, NULL, 'MAS', false)
ON CONFLICT (jurisdiction) DO NOTHING;

-- ========== VIEWS FOR CITIZEN DASHBOARD ==========

CREATE OR REPLACE VIEW citizen_portfolio AS
SELECT 
    c.citizen_id,
    c.full_domain,
    c.wallet_address,
    c.erc6551_vault,
    c.jurisdiction,
    COALESCE(SUM(ca.current_value_usd), 0) as total_assets_usd,
    COUNT(DISTINCT ca.asset_id) as asset_count,
    COALESCE(SUM(CASE WHEN cb.token_symbol = 'NYUSD' THEN cb.balance ELSE 0 END), 0) as nyusd_balance,
    COALESCE(SUM(CASE WHEN cb.token_symbol = 'OPTUSD' THEN cb.balance ELSE 0 END), 0) as optusd_balance,
    COALESCE(SUM(CASE WHEN cb.token_symbol = 'UNY' THEN cb.balance ELSE 0 END), 0) as uny_balance
FROM citizens c
LEFT JOIN citizen_assets ca ON c.citizen_id = ca.citizen_id AND ca.status = 'active'
LEFT JOIN citizen_balances cb ON c.citizen_id = cb.citizen_id
GROUP BY c.citizen_id, c.full_domain, c.wallet_address, c.erc6551_vault, c.jurisdiction;

CREATE OR REPLACE VIEW citizen_monthly_revenue AS
SELECT 
    citizen_id,
    source,
    SUM(amount) as total_amount,
    currency,
    DATE_TRUNC('month', period_end) as month
FROM citizen_revenue
GROUP BY citizen_id, source, currency, DATE_TRUNC('month', period_end);

-- ========== FUNCTIONS FOR ONBOARDING ==========

CREATE OR REPLACE FUNCTION create_citizen(
    p_full_domain VARCHAR,
    p_wallet_address VARCHAR,
    p_erc6551_vault VARCHAR,
    p_jurisdiction VARCHAR
) RETURNS VARCHAR AS $$
DECLARE
    v_citizen_id VARCHAR;
BEGIN
    -- Generate citizen ID (NFT token ID)
    v_citizen_id := 'CIT-' || UPPER(SUBSTRING(MD5(RANDOM()::TEXT) FROM 1 FOR 16));
    
    INSERT INTO citizens (
        citizen_id, full_domain, wallet_address, erc6551_vault, 
        jurisdiction, kyc_status, onboarding_complete
    ) VALUES (
        v_citizen_id, p_full_domain, p_wallet_address, p_erc6551_vault,
        p_jurisdiction, 'pending', false
    );
    
    RETURN v_citizen_id;
END;
$$ LANGUAGE plpgsql;

CREATE OR REPLACE FUNCTION record_voice_signature(
    p_citizen_id VARCHAR,
    p_voice_phrase TEXT,
    p_audio_hash VARCHAR,
    p_voiceprint_hash VARCHAR,
    p_context VARCHAR
) RETURNS BOOLEAN AS $$
BEGIN
    INSERT INTO voice_signatures (
        citizen_id, voice_phrase, audio_hash, voiceprint_hash, 
        context, verification_status
    ) VALUES (
        p_citizen_id, p_voice_phrase, p_audio_hash, p_voiceprint_hash,
        p_context, 'valid'
    );
    
    RETURN true;
END;
$$ LANGUAGE plpgsql;

-- ========== INDEXES FOR PERFORMANCE ==========

CREATE INDEX IF NOT EXISTS idx_citizens_onboarding ON citizens(onboarding_complete, kyc_status);
CREATE INDEX IF NOT EXISTS idx_messages_unread ON citizen_messages(to_citizen) WHERE read_status = false;
CREATE INDEX IF NOT EXISTS idx_notifications_unread ON citizen_notifications(citizen_id) WHERE read_status = false;

COMMENT ON TABLE citizens IS 'ERC-6551 NFT-based citizen identities with sovereign domains';
COMMENT ON TABLE voice_signatures IS 'Legally binding voice signatures with biometric verification';
COMMENT ON TABLE citizen_ai_assistants IS 'Personalized AI assistants for each citizen';
COMMENT ON TABLE jurisdiction_rules IS 'Compliance rules enforced per geographic jurisdiction';
