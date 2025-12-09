-- Mint Proof Storage Schema
-- Stores institutional-grade mint certificates with cryptographic proofs

-- Mint certificates table
CREATE TABLE IF NOT EXISTS mint_certificates (
    proof_id UUID PRIMARY KEY,
    instrument VARCHAR(50) NOT NULL,
    cycle BIGINT NOT NULL,
    block_height BIGINT NOT NULL,
    amount BIGINT NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL,
    collateral_ratio_bp BIGINT NOT NULL,
    certificate_hash VARCHAR(66) NOT NULL,
    ipfs_cid VARCHAR(100),
    merkle_root VARCHAR(66) NOT NULL,
    merkle_tree_size BIGINT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_mint_cycle ON mint_certificates(cycle);
CREATE INDEX idx_mint_timestamp ON mint_certificates(timestamp);
CREATE INDEX idx_mint_ipfs_cid ON mint_certificates(ipfs_cid);

-- Reserve snapshots table
CREATE TABLE IF NOT EXISTS reserve_snapshots (
    id UUID PRIMARY KEY,
    mint_proof_id UUID REFERENCES mint_certificates(proof_id),
    timestamp TIMESTAMPTZ NOT NULL,
    onchain_reserves_usd NUMERIC(20,2) NOT NULL,
    total_reserves_usd NUMERIC(20,2) NOT NULL,
    gold_price_usd_oz NUMERIC(10,2),
    tbill_yield_3m NUMERIC(5,2),
    tbill_yield_10y NUMERIC(5,2),
    sp500_index NUMERIC(10,2),
    real_estate_index NUMERIC(12,2),
    bank_deposit_rate NUMERIC(5,2)
);

-- RWA attestations table
CREATE TABLE IF NOT EXISTS rwa_attestations (
    id UUID PRIMARY KEY,
    reserve_snapshot_id UUID REFERENCES reserve_snapshots(id),
    asset_id VARCHAR(100) NOT NULL,
    asset_type VARCHAR(50) NOT NULL,
    value_usd NUMERIC(20,2) NOT NULL,
    attestation_method VARCHAR(100),
    external_reference VARCHAR(200),
    confidence_score NUMERIC(3,2)
);

-- Validator signatures table
CREATE TABLE IF NOT EXISTS validator_signatures (
    id UUID PRIMARY KEY,
    mint_proof_id UUID REFERENCES mint_certificates(proof_id),
    validator_id VARCHAR(100) NOT NULL,
    validator_public_key TEXT NOT NULL,
    signature TEXT NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_validator_sigs_mint ON validator_signatures(mint_proof_id);

-- Aggregated validator signatures table
CREATE TABLE IF NOT EXISTS aggregated_validator_signatures (
    mint_proof_id UUID PRIMARY KEY REFERENCES mint_certificates(proof_id),
    aggregated_signature TEXT NOT NULL,
    threshold_met BOOLEAN NOT NULL,
    required_threshold INT NOT NULL,
    signature_count INT NOT NULL
);

-- Oracle signatures table
CREATE TABLE IF NOT EXISTS oracle_signatures (
    id UUID PRIMARY KEY,
    mint_proof_id UUID REFERENCES mint_certificates(proof_id),
    oracle_id VARCHAR(100) NOT NULL,
    oracle_public_key TEXT NOT NULL,
    data_hash VARCHAR(66) NOT NULL,
    signature TEXT NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL
);

CREATE INDEX idx_oracle_sigs_mint ON oracle_signatures(mint_proof_id);

-- Oracle consensus table
CREATE TABLE IF NOT EXISTS oracle_consensus (
    mint_proof_id UUID PRIMARY KEY REFERENCES mint_certificates(proof_id),
    consensus_threshold INT NOT NULL,
    consensus_achieved BOOLEAN NOT NULL,
    oracle_count INT NOT NULL
);

-- Merkle proofs table
CREATE TABLE IF NOT EXISTS merkle_proofs (
    mint_proof_id UUID PRIMARY KEY REFERENCES mint_certificates(proof_id),
    leaf_hash VARCHAR(66) NOT NULL,
    proof_path JSONB NOT NULL,
    root_hash VARCHAR(66) NOT NULL,
    tree_size BIGINT NOT NULL
);

-- Mint history view (for explorer)
CREATE OR REPLACE VIEW v_mint_history AS
SELECT 
    mc.proof_id,
    mc.instrument,
    mc.cycle,
    mc.block_height,
    mc.amount,
    mc.timestamp,
    mc.collateral_ratio_bp,
    mc.ipfs_cid,
    mc.merkle_root,
    rs.total_reserves_usd,
    rs.onchain_reserves_usd,
    avs.threshold_met AS validator_consensus,
    avs.signature_count AS validator_sigs,
    oc.consensus_achieved AS oracle_consensus,
    oc.oracle_count AS oracle_sigs
FROM mint_certificates mc
LEFT JOIN reserve_snapshots rs ON rs.mint_proof_id = mc.proof_id
LEFT JOIN aggregated_validator_signatures avs ON avs.mint_proof_id = mc.proof_id
LEFT JOIN oracle_consensus oc ON oc.mint_proof_id = mc.proof_id
ORDER BY mc.cycle DESC;

-- Collateralization history view
CREATE OR REPLACE VIEW v_collateralization_history AS
SELECT 
    cycle,
    timestamp,
    amount,
    collateral_ratio_bp,
    (collateral_ratio_bp::numeric / 100.0) AS collateral_ratio_percent,
    total_reserves_usd,
    onchain_reserves_usd
FROM mint_certificates mc
LEFT JOIN reserve_snapshots rs ON rs.mint_proof_id = mc.proof_id
ORDER BY cycle;

-- IPFS anchored proofs view
CREATE OR REPLACE VIEW v_ipfs_proofs AS
SELECT 
    mc.proof_id,
    mc.cycle,
    mc.ipfs_cid,
    mc.certificate_hash,
    mc.merkle_root,
    mc.timestamp
FROM mint_certificates mc
WHERE mc.ipfs_cid IS NOT NULL
ORDER BY mc.timestamp DESC;
