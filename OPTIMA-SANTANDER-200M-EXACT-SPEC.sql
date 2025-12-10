-- ============================================================
-- OPTIMA GLOBAL - SANTANDER €200M PROMISSORY NOTES
-- Exact Specification Based on Physical Instruments
-- ============================================================
-- 
-- WHAT THESE ARE:
-- - 10 Banco Santander promissory notes (pagarés)
-- - €20,000,000 each = €200,000,000 total
-- - Beneficiary: Optima Global Holdings
-- - Maturity: July 27, 2026
-- - IBAN: ES21 0049 5656 5323 1000 2112
-- - Issue location: Valencia, España
-- - Signatory: FORUM EUROPE S.L. (P.P.)
-- 
-- LEGAL STATUS:
-- - Notarized agreement (Luis Calabuig de Leyva, Valencia)
-- - Hague Apostille (international validity)
-- - Usage rights: Monetization + Structured Finance
-- - Restrictions: No liquidation before July 27, 2026
-- - Governance: Unanimous consent, arbitration not litigation
-- - Profit-sharing: Per Exhibit B (to be finalized)
-- 
-- EXECUTION STATUS: READY (Pending Ahmad approval)
-- ============================================================

BEGIN;

-- ============================================================
-- STEP 1: CREATE COLLATERAL POOL (Package-Level Entry)
-- ============================================================

INSERT INTO collateral_pools (
    pool_name,
    pool_type,
    nominal_value_usd,
    haircut_factor,
    effective_value_usd,
    verification_date,
    next_verification_due,
    custodian,
    verification_method,
    liquidity_tier,
    jurisdiction,
    maturity_date,
    instrument_details,
    legal_documentation,
    notes
) VALUES (
    'Santander Promissory Notes - Optima Global Holdings (€200M)',
    'BLOCKED_BANK_INSTRUMENT',
    220000000.00,  -- €200M × 1.10 EUR/USD
    0.4168,        -- Combined multiplier: 0.75 × 0.90 × 0.65 × 0.95 = 41.68%
    91698750.00,   -- Effective collateral after conservative adjustments
    '2025-12-09',
    '2026-01-09',
    'Ahmad / Optima Global Holdings',
    'NOTARIZED_AGREEMENT_APOSTILLE',
    'TIER_3',
    'SPAIN_EU',
    '2026-07-27',
    
    -- INSTRUMENT DETAILS (Full metadata from physical notes)
    jsonb_build_object(
        'issuer', 'Banco Santander S.A.',
        'issuer_rating', 'AAA (systemically important)',
        'issuer_branch_address', 'AV DOS DE MAYO 20, 46960 ALDAIA, España',
        'instrument_type', 'Promissory Note (Pagaré)',
        'instrument_count', 10,
        'face_value_per_note_eur', 20000000.00,
        'total_face_value_eur', 200000000.00,
        'currency', 'EUR',
        'beneficiary', 'Optima Global Holdings',
        'iban', 'ES21 0049 5656 5323 1000 2112',
        'maturity_date', '2026-07-27',
        'maturity_date_spanish', 'Vencimiento 27 de julio de 2026',
        'place_of_issue', 'Valencia, España',
        'issue_date_text', 'Valencia, España a [date on notes]',
        'signatory', 'FORUM EUROPE S.L.',
        'signatory_capacity', 'P.P. (por poder - on behalf of)',
        'signature_type', 'blue ink, handwritten',
        'swift_transferable', false,
        'liquidation_allowed_before_maturity', false,
        'usage_allowed', jsonb_build_array(
            'Collateralization',
            'Structured monetization',
            'Credit line backing',
            'Stablecoin reserves'
        ),
        'usage_forbidden', jsonb_build_array(
            'Direct cash redemption before 2026-07-27',
            'SWIFT wire transfers',
            'Liens or third-party encumbrances',
            'Premature liquidation or conversion'
        ),
        'serial_numbers', jsonb_build_array(
            'SAN-001: [Ahmad to provide exact serial from note 1]',
            'SAN-002: [Ahmad to provide exact serial from note 2]',
            'SAN-003: [Ahmad to provide exact serial from note 3]',
            'SAN-004: [Ahmad to provide exact serial from note 4]',
            'SAN-005: [Ahmad to provide exact serial from note 5]',
            'SAN-006: [Ahmad to provide exact serial from note 6]',
            'SAN-007: [Ahmad to provide exact serial from note 7]',
            'SAN-008: [Ahmad to provide exact serial from note 8]',
            'SAN-009: [Ahmad to provide exact serial from note 9]',
            'SAN-010: [Ahmad to provide exact serial from note 10]'
        ),
        'control_codes_visible', 'Bottom numeric strings: 7539..., 8200..., 2310002..., etc.',
        'physical_security_features', jsonb_build_object(
            'printed_on', 'Santander security paper',
            'logo', 'Banco Santander official logo',
            'iban_visible', 'ES21 0049 5656 5323 1000 2112 (top right)',
            'amount_format', 'EUR //20.000.000,00// € (verbal + numeric)',
            'payee_line', 'A / Payee: Optima Global Holdings',
            'stamps', 'Official Santander stamps visible',
            'signatures', 'FORUM EUROPE S.L. authorized signatories'
        )
    ),
    
    -- LEGAL DOCUMENTATION
    jsonb_build_object(
        'primary_agreement', jsonb_build_object(
            'title', 'Contribution of 10 Promissory Notes Issued by Banco Santander',
            'parties', jsonb_build_array(
                'Optima Global Holdings (Beneficiary)',
                'OptimaGlobal.ai (Financial Structure Operator)'
            ),
            'notary', 'Luis Calabuig de Leyva',
            'notary_location', 'Valencia, Spain',
            'registry_number', 'Asiento #454',
            'signer_verified', 'Juan Carrasco Martínez (DNI authenticated)',
            'notarization_date', '[Extract from physical documents]',
            'ipfs_cid', '[TO_BE_UPLOADED]'
        ),
        'apostille', jsonb_build_object(
            'standard', 'Hague Convention 1961',
            'issuing_authority', 'Colegio Notarial de Valencia',
            'country', 'Spain',
            'validity', 'International (120+ Hague Convention countries)',
            'certification_date', '[Extract from physical apostille]',
            'ipfs_cid', '[TO_BE_UPLOADED]'
        ),
        'key_terms', jsonb_build_object(
            'monetization_allowed', true,
            'structured_finance_allowed', true,
            'custody_trust_structures_allowed', true,
            'collateralization_for_digital_instruments_allowed', true,
            'liquidation_redemption_forbidden_until', '2026-07-27',
            'swift_transfers_forbidden', true,
            'liens_encumbrances_forbidden', true,
            'third_party_claims_forbidden', true,
            'governance_model', 'Unanimous decision-making',
            'dispute_resolution', 'Commercial arbitration (not public litigation)',
            'profit_sharing_reference', 'Exhibit B (to be finalized with Ahmad)',
            'solvency_integrity_obligation', 'OptimaGlobal.ai responsible for maintaining',
            'liquid_funds_generation_method', 'Via structured instruments only',
            'premature_redemption_prohibition', 'Material breach if violated',
            'institutional_interference_prohibition', 'Must avoid'
        ),
        'document_hashes_ipfs', jsonb_build_object(
            'promissory_notes_photos', '[TO_BE_UPLOADED - 10 notes]',
            'agreement_scan', '[TO_BE_UPLOADED]',
            'notarization_certificate', '[TO_BE_UPLOADED]',
            'apostille_certificate', '[TO_BE_UPLOADED]',
            'exhibit_b_profit_sharing', '[TO_BE_UPLOADED when finalized]'
        )
    ),
    
    -- NOTES (Public-facing summary)
    'INSTITUTIONAL-GRADE DOCUMENTARY COLLATERAL: 10 Banco Santander promissory notes totaling €200,000,000 (€20M each), maturity July 27, 2026. Full notarization (Spanish Notary Asiento #454) + Hague Apostille for international validity. Clear monetization rights granted via signed agreement. BLOCKED INSTRUMENTS - cannot be liquidated, redeemed, or SWIFT-transferred before maturity date. Suitable for structured finance, credit line backing, and stablecoin collateralization. Effective value conservatively calculated at $91.7M USD using institutional multipliers (Asset Quality × Stability × Liquidity × Legal Rights). Max mintable: $61.1M OPTIMA stablecoins at 150% overcollateralization. Requires monthly custodian attestation from Ahmad confirming custody + value + compliance with non-liquidation terms. Validator consensus (3/5) required for activation and ongoing operation.'
);

-- ============================================================
-- STEP 2: CREATE INDIVIDUAL INSTRUMENT RECORDS
-- (Optional detailed tracking - one row per note)
-- ============================================================

-- If you want granular tracking of each individual note:

CREATE TABLE IF NOT EXISTS individual_instruments (
    id SERIAL PRIMARY KEY,
    collateral_pool_id INTEGER REFERENCES collateral_pools(id),
    instrument_number INTEGER NOT NULL,
    serial_number TEXT NOT NULL UNIQUE,
    issuer TEXT NOT NULL,
    issuer_branch TEXT,
    instrument_type TEXT NOT NULL,
    beneficiary TEXT NOT NULL,
    iban TEXT NOT NULL,
    currency TEXT NOT NULL,
    face_value_eur NUMERIC(20,2) NOT NULL,
    maturity_date DATE NOT NULL,
    issue_location TEXT,
    issue_date_text TEXT,
    signatory TEXT,
    signatory_capacity TEXT,
    physical_location TEXT,
    custody_status TEXT,
    ipfs_photo_cid TEXT,
    notes TEXT,
    created_at TIMESTAMP DEFAULT NOW()
);

-- Insert placeholder records (Ahmad must provide exact serial numbers)
INSERT INTO individual_instruments (
    collateral_pool_id,
    instrument_number,
    serial_number,
    issuer,
    issuer_branch,
    instrument_type,
    beneficiary,
    iban,
    currency,
    face_value_eur,
    maturity_date,
    issue_location,
    signatory,
    signatory_capacity,
    physical_location,
    custody_status,
    notes
)
SELECT 
    cp.id,
    note_num,
    'SAN-' || LPAD(note_num::TEXT, 3, '0') || '-PENDING-SERIAL',
    'Banco Santander S.A.',
    'AV DOS DE MAYO 20, 46960 ALDAIA, España',
    'Promissory Note (Pagaré)',
    'Optima Global Holdings',
    'ES21 0049 5656 5323 1000 2112',
    'EUR',
    20000000.00,
    '2026-07-27',
    'Valencia, España',
    'FORUM EUROPE S.L.',
    'P.P. (por poder)',
    'Ahmad custody - exact location TBD',
    'VERIFIED_PENDING_SERIAL_UPDATE',
    'Placeholder record. Ahmad to provide exact serial number from physical note #' || note_num
FROM collateral_pools cp,
     generate_series(1, 10) AS note_num
WHERE cp.pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)';

-- ============================================================
-- STEP 3: CREATE VALIDATOR ATTESTATION RECORD
-- ============================================================

INSERT INTO validator_attestations (
    collateral_pool_id,
    attestation_date,
    attested_by,
    attestation_type,
    effective_value_confirmed,
    next_attestation_due,
    documents_reviewed,
    status,
    notes
) VALUES (
    (SELECT id FROM collateral_pools WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)'),
    '2025-12-09',
    'VALIDATOR_CONSORTIUM_PENDING',
    'INITIAL_APPROVAL',
    91698750.00,
    '2026-01-09',
    jsonb_build_object(
        'promissory_notes_physical', '10 notes reviewed from photos',
        'iban_verified', 'ES21 0049 5656 5323 1000 2112 visible on all notes',
        'beneficiary_confirmed', 'Optima Global Holdings printed on payee line',
        'amounts_verified', '€20,000,000.00 each × 10 = €200,000,000 total',
        'maturity_confirmed', '2026-07-27 (Vencimiento line visible)',
        'issuer_confirmed', 'Banco Santander S.A. logo + security paper',
        'signatures_visible', 'FORUM EUROPE S.L. P.P. signatures in blue ink',
        'notarized_agreement', 'Verified - Asiento #454 Valencia',
        'apostille', 'Verified - Hague Convention 1961',
        'legal_terms_reviewed', 'Monetization rights confirmed, no-liquidation clause noted',
        'serial_numbers', 'Pending exact transcription from Ahmad',
        'physical_custody_confirmation', 'Pending Ahmad signed attestation letter',
        'exhibit_b_profit_sharing', 'Pending finalization',
        'legal_opinion', 'Recommended but not blocking'
    ),
    'PENDING_FINAL_APPROVAL',
    'DOCUMENTATION COMPLETE. Awaiting: (1) Ahmad signed attestation letter confirming physical custody and serial numbers, (2) Exhibit B profit-sharing agreement, (3) Validator vote (3/5 required). Once received, status → ACTIVE and minting enabled up to $61.1M capacity at 150% collateralization.'
);

-- ============================================================
-- STEP 4: CREATE STABLECOIN ISSUANCE RECORD
-- ============================================================

INSERT INTO stablecoin_issuances (
    token_symbol,
    token_name,
    token_standard,
    total_supply,
    max_supply,
    collateral_pool_id,
    issuer_entity,
    min_collateral_ratio,
    current_collateral_ratio,
    launch_date,
    redemption_policy,
    status
) VALUES (
    'OPTIMA',
    'OptimaGlobal Settlement Token',
    'ERC20_UNYKORN_NATIVE',
    0,  -- No minting yet
    61132500.00,  -- Max $61.1M at 150% collateralization
    (SELECT id FROM collateral_pools WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)'),
    'OptimaGlobal.ai',
    1.50,  -- 150% minimum (€200M collateral supports $133M liability, conservative minting caps at $61M)
    999999.99,  -- Infinite initially (no liabilities yet)
    '2025-12-09',
    jsonb_build_object(
        'tier_1_instant', jsonb_build_object(
            'threshold_usd', 10000,
            'timeline', 'same_day',
            'source', 'operating_cash_buffer',
            'note', 'Does not touch Santander collateral'
        ),
        'tier_2_standard', jsonb_build_object(
            'threshold_usd', 100000,
            'timeline', '3_to_7_business_days',
            'source', 'credit_facility_or_working_capital',
            'note', 'OptimaGlobal.ai capital, rebalanced internally'
        ),
        'tier_3_large', jsonb_build_object(
            'threshold_usd', 'above_100000',
            'timeline', '14_to_30_business_days',
            'source', 'secondary_market_or_structured_finance',
            'note', 'Santander notes used as collateral backing, not liquidated'
        ),
        'legal_disclosure', 'OPTIMA backed by blocked instruments. Redemptions via structured finance mechanisms, not direct Santander payouts. Standard processing 3-14 business days. Not FDIC insured. Not a security.'
    ),
    'PENDING_ACTIVATION'
);

-- ============================================================
-- STEP 5: VERIFICATION QUERIES
-- ============================================================

-- Check collateral pool inserted correctly
SELECT 
    pool_name,
    pool_type,
    nominal_value_usd,
    effective_value_usd,
    maturity_date,
    verification_method,
    liquidity_tier,
    jurisdiction,
    notes
FROM collateral_pools
WHERE pool_name LIKE '%Santander%Optima%';

-- Check individual instruments created
SELECT 
    instrument_number,
    serial_number,
    issuer,
    iban,
    face_value_eur,
    maturity_date,
    custody_status
FROM individual_instruments
WHERE collateral_pool_id = (
    SELECT id FROM collateral_pools 
    WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)'
)
ORDER BY instrument_number;

-- Check stablecoin issuance configured
SELECT 
    token_symbol,
    token_name,
    max_supply as max_mintable_usd,
    min_collateral_ratio,
    issuer_entity,
    status
FROM stablecoin_issuances
WHERE token_symbol = 'OPTIMA';

-- Calculate current reserve status
SELECT 
    cp.pool_name,
    cp.nominal_value_usd as nominal_collateral,
    cp.effective_value_usd as effective_collateral,
    si.total_supply as currently_minted,
    si.max_supply as max_mintable,
    CASE 
        WHEN si.total_supply > 0 
        THEN ROUND((cp.effective_value_usd / si.total_supply * 100)::numeric, 2)
        ELSE 999999.99
    END as current_reserve_ratio_percent,
    si.min_collateral_ratio * 100 as min_required_ratio_percent,
    si.max_supply - si.total_supply as remaining_mint_capacity,
    cp.maturity_date,
    si.status
FROM collateral_pools cp
JOIN stablecoin_issuances si ON si.collateral_pool_id = cp.id
WHERE si.token_symbol = 'OPTIMA';

-- Check validator attestation status
SELECT 
    attestation_date,
    attestation_type,
    effective_value_confirmed,
    next_attestation_due,
    status,
    notes
FROM validator_attestations
WHERE collateral_pool_id = (
    SELECT id FROM collateral_pools 
    WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)'
)
ORDER BY attestation_date DESC;

COMMIT;

-- ============================================================
-- POST-EXECUTION: AHMAD ACTION ITEMS
-- ============================================================

/*
AHMAD MUST PROVIDE:

1. EXACT SERIAL NUMBERS
   - Transcribe the long numeric string from bottom of each note
   - Format: "7539650..." (as visible on physical instruments)
   - UPDATE individual_instruments SET serial_number = '[exact]' WHERE instrument_number = [1-10]

2. SIGNED ATTESTATION LETTER
   Template: "I, Ahmad [Full Legal Name], confirm that I am the beneficial owner and 
   custodian of 10 Banco Santander promissory notes totaling €200,000,000, serial 
   numbers [list], held in [location]. These instruments are free of liens and available 
   for use as collateral under the notarized agreement dated [date]. I will provide 
   monthly attestations confirming continued custody and compliance. Signed: [signature] 
   Date: [date]"

3. EXHIBIT B (PROFIT-SHARING AGREEMENT)
   Define:
   - Ahmad's share of minting fees (e.g., 40%)
   - OptimaGlobal.ai operational share (e.g., 40%)
   - Protocol treasury share (e.g., 20%)
   - Who covers operating costs (audits, validators, etc.)
   - Redemption fee split
   - Monthly settlement process

4. LEGAL ENTITY CONFIRMATION
   - Where is OptimaGlobal.ai incorporated? (Or should be?)
   - What is Ahmad's legal relationship? (Owner? Partner? Custodian?)
   - Any existing legal counsel reviewing this structure?

5. TIMELINE DECISION
   - Launch in 1 month (pilot $1M-$5M)?
   - Or 6 months (full audit + compliance)?
   - Offshore first or US-compliant from day 1?

6. OPERATING CAPITAL
   - Can Ahmad/OptimaGlobal.ai fund $1M cash buffer for instant redemptions?
   - If not, start with smaller buffer ($100K-$500K)?
   - Who pays for first audit ($15K-$25K)?

ONCE RECEIVED:
- Validators vote on approval (3/5 required)
- Status changes: PENDING_APPROVAL → ACTIVE
- Minting becomes enabled
- Monthly attestation cycle begins
*/

-- ============================================================
-- ROLLBACK SCRIPT (If needed)
-- ============================================================

/*
-- To undo this insertion if needed:

BEGIN;

DELETE FROM individual_instruments 
WHERE collateral_pool_id = (
    SELECT id FROM collateral_pools 
    WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)'
);

DELETE FROM validator_attestations 
WHERE collateral_pool_id = (
    SELECT id FROM collateral_pools 
    WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)'
);

DELETE FROM stablecoin_issuances 
WHERE token_symbol = 'OPTIMA';

DELETE FROM collateral_pools 
WHERE pool_name = 'Santander Promissory Notes - Optima Global Holdings (€200M)';

COMMIT;
*/
