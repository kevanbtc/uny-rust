-- ============================================================
-- OPTIMA GLOBAL €200M COLLATERAL - TEST QUERY (SAFE)
-- This shows what WILL be inserted without actually inserting
-- RUN THIS FIRST to verify data looks correct
-- ============================================================

-- Test 1: Show what the collateral pool record will look like
SELECT 
    'SANTANDER_200M_2026_A' as pool_name,
    'BLOCKED_BANK_INSTRUMENT' as pool_type,
    220000000.00 as nominal_value_usd,
    0.4168 as haircut_factor,
    91698750.00 as effective_value_usd,
    '2025-12-09'::date as last_appraisal_date,
    NULL as vault_proof_nft_id,
    'READY TO INSERT' as status;

-- Test 2: Check if pool already exists (should return 0 rows)
SELECT 
    pool_name,
    nominal_value_usd,
    effective_value_usd,
    'ALREADY EXISTS - DO NOT INSERT AGAIN' as warning
FROM collateral_pools
WHERE pool_name LIKE '%Santander%' OR pool_name LIKE '%SANTANDER%';

-- Test 3: Calculate impact on total collateral
SELECT 
    COALESCE(SUM(effective_value_usd), 0) as current_total_collateral_usd,
    91698750.00 as new_collateral_to_add,
    COALESCE(SUM(effective_value_usd), 0) + 91698750.00 as total_after_insertion
FROM collateral_pools;

-- Test 4: Verify connection and permissions
SELECT 
    current_database() as database_name,
    current_user as username,
    version() as postgres_version,
    'CONNECTION OK' as status;

-- ============================================================
-- IF ALL 4 TESTS LOOK GOOD, PROCEED TO REAL INSERTION
-- ============================================================
