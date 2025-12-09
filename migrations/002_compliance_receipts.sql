-- Compliance Receipt Table for Audit Trail
-- Generated: 2025-12-07

CREATE TABLE IF NOT EXISTS compliance_receipts (
    receipt_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tx_hash TEXT NOT NULL,
    identity_id TEXT NOT NULL,
    jurisdiction TEXT NOT NULL,
    event_type TEXT NOT NULL,
    economic_nature TEXT NOT NULL,
    instrument_type TEXT NOT NULL,
    risk_score DOUBLE PRECISION NOT NULL,
    decision TEXT NOT NULL,
    tax_logic TEXT,
    model_version TEXT NOT NULL,
    metadata JSONB,
    timestamp TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes for fast querying
CREATE INDEX IF NOT EXISTS idx_receipts_identity ON compliance_receipts(identity_id);
CREATE INDEX IF NOT EXISTS idx_receipts_timestamp ON compliance_receipts(timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_receipts_jurisdiction ON compliance_receipts(jurisdiction);
CREATE INDEX IF NOT EXISTS idx_receipts_event_type ON compliance_receipts(event_type);
CREATE INDEX IF NOT EXISTS idx_receipts_risk_score ON compliance_receipts(risk_score) WHERE risk_score > 0.4;

-- Comments for documentation
COMMENT ON TABLE compliance_receipts IS 'Auditable compliance receipts for all Energy L1 transactions';
COMMENT ON COLUMN compliance_receipts.economic_nature IS 'SEC/ESMA classification: RewardForProduction, REC, Bond, etc.';
COMMENT ON COLUMN compliance_receipts.instrument_type IS 'Regulatory instrument type: UtilityToken, Security, REC, Bond';
COMMENT ON COLUMN compliance_receipts.risk_score IS 'AI-calculated risk score (0.0 - 1.0)';
COMMENT ON COLUMN compliance_receipts.decision IS 'Compliance decision: Approved, Flagged, Rejected';
