-- Phase 3: Backfill validator rewards for cycles 1-255
-- Total: $2,340,000
-- Per cycle: $2,340,000 / 255 = $9,176.47
-- Per validator per cycle: $9,176.47 / 5 = $1,835.29

WITH params AS (
    SELECT 2340000.0::numeric AS total_backfill_usd,
           255::int AS total_cycles,
           ARRAY['val1','val2','val3','val4','val5']::text[] AS validators
),
calc AS (
    SELECT total_backfill_usd / total_cycles AS per_cycle,
           array_length(validators, 1) AS v_count,
           validators
    FROM params
)
INSERT INTO validator_rewards (cycle_number, validator_id, reward_type, amount_usd, reward_amount_uss)
SELECT cycle_number, val_id, 'BACKFILL',
       ROUND((c.per_cycle / c.v_count)::numeric, 4) AS amount_usd,
       ROUND((c.per_cycle / c.v_count)::numeric, 4) AS reward_amount_uss
FROM generate_series(1, 255) AS cycle_number
CROSS JOIN calc c
CROSS JOIN LATERAL unnest(c.validators) AS val_id;

-- Verification query
SELECT 
    COUNT(*) as total_records,
    SUM(amount_usd) as total_backfilled_usd,
    COUNT(DISTINCT cycle_number) as cycles_covered,
    COUNT(DISTINCT validator_id) as validators_count
FROM validator_rewards
WHERE reward_type = 'BACKFILL';
