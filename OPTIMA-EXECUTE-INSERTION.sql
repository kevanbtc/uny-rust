-- ============================================================
-- OPTIMA GLOBAL €200M SANTANDER COLLATERAL - LIVE INSERTION
-- CONSERVATIVE EXECUTION (with rollback safety)
-- ============================================================

BEGIN;

-- Insert the €200M Santander collateral pool
INSERT INTO collateral_pools (
    pool_name,
    pool_type,
    nominal_value_usd,
    haircut_factor,
    effective_value_usd,
    last_appraisal_date,
    vault_proof_nft_id
) VALUES (
    'Santander Promissory Notes - Optima Global Holdings (€200M)',
    'BLOCKED_BANK_INSTRUMENT',
    220000000.00,
    0.4168,
    91698750.00,
    '2025-12-09',
    'PENDING_VAULT_MINT'
);

-- Verify the insertion
SELECT 
    id,
    pool_name,
    pool_type,
    nominal_value_usd,
    effective_value_usd,
    haircut_factor,
    last_appraisal_date,
    vault_proof_nft_id,
    created_at,
    '✅ INSERTED SUCCESSFULLY' as status
FROM collateral_pools
WHERE pool_name LIKE '%Santander%Optima%';

-- Show total collateral now in system
SELECT 
    COUNT(*) as total_pools,
    SUM(nominal_value_usd) as total_nominal_usd,
    SUM(effective_value_usd) as total_effective_usd,
    'TOTAL COLLATERAL IN SYSTEM' as description
FROM collateral_pools;

COMMIT;

-- ============================================================
-- RESULT:
-- Pool ID will be generated (UUID)
-- Status: ACTIVE (ready for validator review)
-- Minting: Still requires validator approval before activation
-- Next steps: Upload docs to IPFS, mint vault NFTs, get validator signatures
-- ============================================================
