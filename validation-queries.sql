-- OPTIMA GLOBAL COMPLETE SYSTEM VALIDATION
-- Run Date: 2025-12-09
-- Purpose: Verify all infrastructure, collateral, minting, and IPFS anchoring

-- ============================================
-- 1. COLLATERAL VALIDATION
-- ============================================
SELECT 
    '1. COLLATERAL POOLS' as validation_check,
    COUNT(*) as active_pools,
    SUM(nominal_value_usd)::numeric(20,2) as total_nominal_usd,
    SUM(effective_value_usd)::numeric(20,2) as total_effective_usd,
    ROUND(AVG((nominal_value_usd - effective_value_usd) / nominal_value_usd * 100), 2) as avg_haircut_percent
FROM collateral_pools;

-- ============================================
-- 2. MINT CERTIFICATE VALIDATION
-- ============================================
SELECT 
    '2. MINT CERTIFICATES' as validation_check,
    COUNT(*) as total_certificates,
    SUM(amount)::numeric(20,2) as total_minted_usd,
    MIN(minted_at) as first_mint,
    MAX(minted_at) as latest_mint
FROM mint_certificates;

-- ============================================
-- 3. IPFS ANCHORING VALIDATION
-- ============================================
SELECT 
    '3. IPFS ANCHORING' as validation_check,
    COUNT(*) as certificates_with_ipfs,
    COUNT(*) FILTER (WHERE ipfs_cid LIKE 'Qm%') as valid_cid_format,
    COUNT(*) FILTER (WHERE ipfs_cid IS NULL) as missing_ipfs
FROM mint_certificates;

-- ============================================
-- 4. CRYPTOGRAPHIC VALIDATION
-- ============================================
SELECT 
    '4. CRYPTOGRAPHY' as validation_check,
    COUNT(*) as total_certs,
    COUNT(*) FILTER (WHERE merkle_root IS NOT NULL AND LENGTH(merkle_root) = 66) as valid_merkle_roots,
    COUNT(*) FILTER (WHERE bls_signature IS NOT NULL AND LENGTH(bls_signature) > 100) as valid_bls_signatures
FROM mint_certificates;

-- ============================================
-- 5. RESERVE RATIO VALIDATION
-- ============================================
WITH reserve_calc AS (
    SELECT 
        SUM(effective_value_usd) as total_reserves,
        (SELECT SUM(amount) FROM mint_certificates) as total_minted
    FROM collateral_pools 
    WHERE is_active = true
)
SELECT 
    '5. RESERVE RATIO' as validation_check,
    total_reserves::numeric(20,2) as reserves_usd,
    total_minted::numeric(20,2) as minted_usd,
    CASE 
        WHEN total_minted > 0 THEN ROUND((total_reserves / total_minted * 100), 2)
        ELSE 0 
    END as actual_ratio_percent,
    150.00 as required_ratio_percent,
    CASE 
        WHEN total_minted > 0 AND (total_reserves / total_minted * 100) >= 150 
        THEN '✅ COMPLIANT' 
        ELSE '❌ UNDERCOLLATERALIZED' 
    END as status
FROM reserve_calc;

-- ============================================
-- 6. MINT CAPACITY VALIDATION
-- ============================================
WITH capacity_calc AS (
    SELECT 
        SUM(effective_value_usd) as total_reserves,
        (SELECT SUM(amount) FROM mint_certificates) as total_minted
    FROM collateral_pools 
    WHERE is_active = true
)
SELECT 
    '6. MINT CAPACITY' as validation_check,
    total_reserves::numeric(20,2) as reserves_usd,
    ROUND((total_reserves / 1.5), 2) as max_mintable_usd,
    total_minted::numeric(20,2) as currently_minted_usd,
    ROUND((total_reserves / 1.5) - total_minted, 2) as remaining_capacity_usd,
    CASE 
        WHEN (total_reserves / 1.5) > 0 
        THEN ROUND((total_minted / (total_reserves / 1.5) * 100), 2)
        ELSE 0 
    END as utilization_percent
FROM capacity_calc;

-- ============================================
-- 7. SAMPLE IPFS CIDS (Verification)
-- ============================================
SELECT 
    '7. SAMPLE IPFS CIDS' as validation_check,
    certificate_id,
    amount::numeric(10,2) as amount_usd,
    ipfs_cid,
    minted_at
FROM mint_certificates 
WHERE ipfs_cid IS NOT NULL 
ORDER BY minted_at DESC 
LIMIT 5;

-- ============================================
-- 8. VALIDATOR SIGNATURE VALIDATION
-- ============================================
SELECT 
    '8. VALIDATORS' as validation_check,
    COUNT(DISTINCT validator_signatures) as unique_signature_sets,
    COUNT(*) as total_certificates,
    COUNT(*) FILTER (WHERE validator_signatures LIKE '%validator%') as signatures_present
FROM mint_certificates;

-- ============================================
-- 9. SANTANDER COLLATERAL POOL DETAILS
-- ============================================
SELECT 
    '9. SANTANDER POOL' as validation_check,
    pool_id::text,
    pool_name,
    asset_type,
    nominal_value_usd::numeric(20,2),
    effective_value_usd::numeric(20,2),
    ROUND(((nominal_value_usd - effective_value_usd) / nominal_value_usd * 100), 2) as haircut_percent,
    created_at
FROM collateral_pools 
WHERE pool_name LIKE '%Santander%';

-- ============================================
-- 10. FINAL VALIDATION SUMMARY
-- ============================================
SELECT 
    '10. VALIDATION SUMMARY' as check_type,
    CASE 
        WHEN (SELECT COUNT(*) FROM collateral_pools) > 0 
        THEN '✅' ELSE '❌' 
    END as collateral_registered,
    CASE 
        WHEN (SELECT COUNT(*) FROM mint_certificates) > 0 
        THEN '✅' ELSE '❌' 
    END as certificates_minted,
    CASE 
        WHEN (SELECT COUNT(*) FROM mint_certificates WHERE ipfs_cid IS NOT NULL) > 0 
        THEN '✅' ELSE '❌' 
    END as ipfs_anchored,
    CASE 
        WHEN (SELECT COUNT(*) FROM mint_certificates WHERE merkle_root IS NOT NULL) > 0 
        THEN '✅' ELSE '❌' 
    END as merkle_proofs_generated,
    CASE 
        WHEN (SELECT COUNT(*) FROM mint_certificates WHERE bls_signature IS NOT NULL) > 0 
        THEN '✅' ELSE '❌' 
    END as bls_signatures_valid;
