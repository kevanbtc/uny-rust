-- Migration 006: Affiliate System Tables
-- Creates tables for affiliate tracking, genealogy, and payouts

CREATE TABLE IF NOT EXISTS affiliates (
    id SERIAL PRIMARY KEY,
    address VARCHAR(66) UNIQUE NOT NULL,
    referrer_address VARCHAR(66),
    level INT NOT NULL DEFAULT 1 CHECK (level >= 1 AND level <= 10),
    total_referrals INT DEFAULT 0,
    total_earnings DECIMAL(18,6) DEFAULT 0,
    pending_payout DECIMAL(18,6) DEFAULT 0,
    rank VARCHAR(20) DEFAULT 'Bronze' CHECK (rank IN ('Bronze', 'Silver', 'Gold', 'Diamond', 'Crown')),
    joined_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_affiliates_address ON affiliates(address);
CREATE INDEX idx_affiliates_referrer ON affiliates(referrer_address);
CREATE INDEX idx_affiliates_rank ON affiliates(rank);

CREATE TABLE IF NOT EXISTS affiliate_payouts (
    id SERIAL PRIMARY KEY,
    affiliate_address VARCHAR(66) NOT NULL REFERENCES affiliates(address),
    buyer_address VARCHAR(66) NOT NULL,
    level INT NOT NULL CHECK (level >= 1 AND level <= 10),
    amount_usd DECIMAL(10,2) NOT NULL,
    product_type VARCHAR(50) NOT NULL, -- TLD, Credits, Subdomain, RWA, PoF
    paid BOOLEAN DEFAULT FALSE,
    transaction_hash VARCHAR(66),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_affiliate_payouts_affiliate ON affiliate_payouts(affiliate_address);
CREATE INDEX idx_affiliate_payouts_buyer ON affiliate_payouts(buyer_address);
CREATE INDEX idx_affiliate_payouts_paid ON affiliate_payouts(paid);
CREATE INDEX idx_affiliate_payouts_product ON affiliate_payouts(product_type);

CREATE TABLE IF NOT EXISTS affiliate_purchases (
    id SERIAL PRIMARY KEY,
    buyer_address VARCHAR(66) NOT NULL,
    referrer_address VARCHAR(66),
    amount_usd DECIMAL(10,2) NOT NULL,
    product_type VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_affiliate_purchases_buyer ON affiliate_purchases(buyer_address);
CREATE INDEX idx_affiliate_purchases_referrer ON affiliate_purchases(referrer_address);
