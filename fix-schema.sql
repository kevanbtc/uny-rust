-- Fix TLDs table
DROP TABLE IF EXISTS tlds CASCADE;
CREATE TABLE tlds (
    tld VARCHAR(100) PRIMARY KEY,
    owner VARCHAR(255) NOT NULL,
    pricing_model JSONB NOT NULL DEFAULT '{"base_price": 100000000000}',
    base_price NUMERIC(20,0) NOT NULL DEFAULT 100000000000,
    is_sovereign BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Insert sovereign TLDs for testing
INSERT INTO tlds (tld, owner, is_sovereign) VALUES
('.unyk', 'system', true),
('.energy', 'system', true),
('.carbon', 'system', true)
ON CONFLICT DO NOTHING;
