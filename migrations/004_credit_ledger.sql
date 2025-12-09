-- HandshakeCredits Ledger Schema

-- Credit balances (one row per owner)
CREATE TABLE IF NOT EXISTS credit_balances (
    owner VARCHAR(255) PRIMARY KEY,
    total_credits TEXT NOT NULL,          -- u128 stored as string
    consumed_credits TEXT NOT NULL,        -- u128 stored as string
    available_credits TEXT NOT NULL,       -- u128 stored as string
    purchase_date BIGINT NOT NULL,
    conversion_eligible_at BIGINT NOT NULL,
    converted_to_hsk BOOLEAN DEFAULT FALSE,
    last_updated BIGINT NOT NULL
);

-- Credit transaction log (append-only)
CREATE TABLE IF NOT EXISTS credit_transactions (
    tx_id BIGINT PRIMARY KEY,
    owner VARCHAR(255) NOT NULL,
    tx_type VARCHAR(50) NOT NULL,         -- Purchase, Consumption, Refund, Conversion, AdminMint
    amount_credits TEXT NOT NULL,         -- u128 stored as string
    service VARCHAR(100),                 -- Which service consumed credits
    reference_id VARCHAR(255),            -- Stripe payment ID, USDC tx, etc.
    metadata_json JSONB,
    timestamp BIGINT NOT NULL
);

-- Indexes for fast queries
CREATE INDEX IF NOT EXISTS idx_credit_tx_owner ON credit_transactions(owner);
CREATE INDEX IF NOT EXISTS idx_credit_tx_type ON credit_transactions(tx_type);
CREATE INDEX IF NOT EXISTS idx_credit_tx_timestamp ON credit_transactions(timestamp);
CREATE INDEX IF NOT EXISTS idx_credit_balance_eligible ON credit_balances(conversion_eligible_at);

-- Service rates (configurable pricing)
CREATE TABLE IF NOT EXISTS service_rates (
    service_name VARCHAR(100) PRIMARY KEY,
    display_name VARCHAR(255) NOT NULL,
    base_cost_credits BIGINT NOT NULL,
    variable_cost_per_unit BIGINT DEFAULT 0,
    active BOOLEAN DEFAULT TRUE,
    updated_at BIGINT NOT NULL
);

-- Insert default service rates
INSERT INTO service_rates (service_name, display_name, base_cost_credits, variable_cost_per_unit, active, updated_at)
VALUES 
    ('notary_basic', 'Notary Certificate (Basic)', 900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('notary_enterprise', 'Notary Certificate (Enterprise)', 9900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('ip_basic', 'IP Registration (Basic)', 999, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('ip_standard', 'IP Registration (Standard)', 4900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('ip_premium', 'IP Registration (Premium)', 19900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('pof_basic', 'Proof-of-Funds Certificate', 4900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('pof_enterprise', 'Proof-of-Funds (Enterprise)', 29900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('liquidity_window', 'Liquidity Window (Flash Vault)', 49900, 0, TRUE, EXTRACT(EPOCH FROM NOW())),
    ('settlement_vault', 'Settlement Vault (Monthly)', 49900, 0, TRUE, EXTRACT(EPOCH FROM NOW()))
ON CONFLICT (service_name) DO NOTHING;
