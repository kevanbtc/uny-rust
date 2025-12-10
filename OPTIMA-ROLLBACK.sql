-- ============================================================
-- ROLLBACK SCRIPT (If you need to undo the insertion)
-- Only use if something goes wrong
-- ============================================================

BEGIN;

-- Show what will be deleted
SELECT 
    id,
    pool_name,
    nominal_value_usd,
    effective_value_usd,
    '⚠️ WILL BE DELETED' as warning
FROM collateral_pools
WHERE pool_name LIKE '%Santander%Optima%';

-- Delete the Santander pool
DELETE FROM collateral_pools
WHERE pool_name LIKE '%Santander%Optima%';

-- Verify deletion
SELECT 
    COUNT(*) as remaining_santander_pools,
    'SHOULD BE 0' as expected
FROM collateral_pools
WHERE pool_name LIKE '%Santander%';

COMMIT;

-- ============================================================
-- After rollback, you can re-run OPTIMA-EXECUTE-INSERTION.sql
-- ============================================================
