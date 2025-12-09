# Unykorn L1 Multi-Sector API Reference

**Version**: 0.2.0 (Multi-Sector)  
**Date**: December 6, 2025  
**Base URL**: `http://localhost:3030`

## Overview

The Unykorn L1 blockchain provides a **universal multi-sector economic platform** supporting Education, Energy, Carbon, AI Agents, Real-World Assets, and more. This API allows registration of sector-specific identities, asset management, and cross-sector economic operations.

### Supported Sectors

- **Education**: Students, teachers, educational institutions (original sector)
- **Energy**: Solar farms, wind producers, grid operators, energy storage
- **Carbon**: Reforestation projects, renewable energy, carbon sequestration
- **Investor**: Institutional investors, sovereign wealth funds, DAOs
- **AIAgent**: Autonomous AI agents with task routing capabilities
- **RWACustodian**: Real-world asset custodians (gold, bonds, real estate)
- **Governance**: Protocol governance participants
- **Universal**: Generic identities without sector classification

### Asset Types

- **LearnCoin** (LRN): Education sector token
- **EnergyToken** (ENRG): Energy production/consumption token
- **CarbonCredit** (CC): Verified carbon offset credits
- **GoldToken** (GOLD): Gold-backed tokens
- **Bond(sector)**: Sector-specific bonds (e.g., Bond(Education), Bond(Energy))
- **Stable(name)**: Protocol stablecoins (e.g., Stable(USDC), Stable(USDT))
- **SectorToken(sector)**: Generic sector tokens
- **RWAToken(name)**: Real-world asset tokens

---

## Universal Multi-Sector Endpoints

### POST `/identity/register`

Register a new identity in any sector.

**Request Body:**
```json
{
  "identity_id": "solar_farm_1.energy",
  "sector": "Energy",
  "controller_ids": ["grid_operator_1"],
  "age_restricted": false
}
```

**Parameters:**
- `identity_id` (string, required): Unique identifier (recommend: `name.sector` format)
- `sector` (string, required): One of: "Education", "Energy", "Carbon", "Investor", "AIAgent", "RWACustodian", "Governance", "Universal"
- `controller_ids` (array, required): List of controller/guardian identity IDs (can be empty `[]`)
- `age_restricted` (boolean, required): If `true`, vault uses age-gated unlock schedule

**Response:**
```json
{
  "success": true,
  "message": "Identity solar_farm_1.energy registered successfully in Energy sector",
  "identity_id": "solar_farm_1.energy",
  "sector": "Energy"
}
```

**Examples:**

Education sector:
```bash
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "alice.edu",
    "sector": "Education",
    "controller_ids": [],
    "age_restricted": true
  }'
```

Energy sector:
```bash
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "solar_farm_1.energy",
    "sector": "Energy",
    "controller_ids": [],
    "age_restricted": false
  }'
```

Carbon sector:
```bash
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "amazon_reforest.carbon",
    "sector": "Carbon",
    "controller_ids": ["verra_registry"],
    "age_restricted": false
  }'
```

---

### GET `/identity/:identity_id/state`

Get the current state of any identity across all sectors.

**Response:**
```json
{
  "success": true,
  "identity_id": "solar_farm_1.energy",
  "sector": "Energy",
  "token_balance": 5000,
  "reputation_score": 1250,
  "vault_assets": {
    "EnergyToken": 10000,
    "Bond(Energy)": 2500,
    "Stable(USDC)": 1000
  },
  "ai_dna_version": 2,
  "ai_dna_hash": "abc123def456",
  "pending_dna_update": false
}
```

**Parameters:**
- `token_balance`: Identity's direct token balance (sector-specific token)
- `reputation_score`: Accumulated reputation/effort score
- `vault_assets`: HashMap of all asset types and balances in the identity's vault
- `ai_dna_version`: Current AI DNA version (for adaptive identity behavior)
- `ai_dna_hash`: Hash of current AI DNA parameters
- `pending_dna_update`: Whether an AI DNA update is awaiting controller approval

**Example:**
```bash
curl http://localhost:3030/identity/solar_farm_1.energy/state
```

---

### POST `/vault/:identity_id/convert`

Convert any asset type to sector-specific bonds.

**Request Body:**
```json
{
  "from_asset": "EnergyToken",
  "amount": 1000,
  "conversion_rate": 0.95,
  "bond_sector": "Energy"
}
```

**Parameters:**
- `from_asset` (string, required): Source asset type to convert
- `amount` (number, required): Amount to convert
- `conversion_rate` (number, required): Conversion rate (e.g., 0.95 = 95% conversion, 5% protocol fee)
- `bond_sector` (string, required): Target bond sector (creates `Bond(sector)`)

**Response:**
```json
{
  "success": true,
  "bonds_received": 950,
  "from_asset": "EnergyToken",
  "bond_asset": "Bond(Energy)",
  "new_from_balance": 9000,
  "new_bond_balance": 950
}
```

**Example:**
```bash
curl -X POST http://localhost:3030/vault/solar_farm_1.energy/convert \
  -H "Content-Type: application/json" \
  -d '{
    "from_asset": "EnergyToken",
    "amount": 1000,
    "conversion_rate": 0.95,
    "bond_sector": "Energy"
  }'
```

---

### POST `/vault/:identity_id/redeem`

Redeem any asset type for protocol stablecoins.

**Request Body:**
```json
{
  "from_asset": "CarbonCredit",
  "amount": 100,
  "redemption_rate": 0.98,
  "stable_name": "USDC"
}
```

**Parameters:**
- `from_asset` (string, required): Source asset type to redeem
- `amount` (number, required): Amount to redeem
- `redemption_rate` (number, required): Redemption rate (e.g., 0.98 = 98% redemption, 2% protocol fee)
- `stable_name` (string, required): Target stablecoin name (creates `Stable(name)`)

**Response:**
```json
{
  "success": true,
  "stable_received": 98,
  "from_asset": "CarbonCredit",
  "stable_asset": "Stable(USDC)",
  "new_from_balance": 400,
  "new_stable_balance": 98,
  "message": null
}
```

**Daily Redemption Limits:**
Age-restricted vaults have daily redemption limits based on age:
- Age 13-14: 10% of balance per day
- Age 15-16: 25% of balance per day
- Age 17: 50% of balance per day
- Age 18+: 100% of balance per day (unrestricted)

Non-age-restricted vaults (Energy, Carbon, etc.) have no limits.

**Example:**
```bash
curl -X POST http://localhost:3030/vault/amazon_reforest.carbon/redeem \
  -H "Content-Type: application/json" \
  -d '{
    "from_asset": "CarbonCredit",
    "amount": 100,
    "redemption_rate": 0.98,
    "stable_name": "USDC"
  }'
```

---

## Legacy Education-Specific Endpoints (Deprecated)

These endpoints are maintained for backward compatibility but will be removed in a future version. Use the universal endpoints above instead.

### POST `/identity/register-student` (Deprecated)

**Use instead:** `POST /identity/register` with `sector: "Education"`

Register a student identity (Education sector only).

**Request Body:**
```json
{
  "student_id": "alice.edu",
  "guardian_ids": ["parent_1"],
  "age": 15,
  "grade_level": 10
}
```

---

### POST `/learncoin/submit-effort` (Deprecated)

Submit educational effort to mint LearnCoin (Education sector only).

**Request Body:**
```json
{
  "identity_id": "alice.edu",
  "effort": {
    "effort_type": "Quiz",
    "subject": "Mathematics",
    "difficulty": "Medium"
  },
  "timestamp": "2025-12-06T10:00:00Z",
  "validation_proof": {
    "proof_type": "TeacherSignature",
    "proof_data": "teacher_sig_xyz"
  },
  "multipliers": {
    "difficulty_multiplier": 1.5,
    "quality_multiplier": 1.2,
    "consistency_multiplier": 1.1
  }
}
```

**Response:**
```json
{
  "success": true,
  "lrn_minted": 180,
  "effort_points": 100,
  "new_identity_balance": 180,
  "new_vault_balance": 180,
  "ai_dna_update_pending": false
}
```

---

### POST `/vault/:student_id/convert-to-bond` (Deprecated)

**Use instead:** `POST /vault/:identity_id/convert` with `from_asset: "LearnCoin"`

Convert LearnCoin to Education bonds.

---

### POST `/vault/:student_id/redeem-stable` (Deprecated)

**Use instead:** `POST /vault/:identity_id/redeem` with `from_asset: "LearnCoin"`

Redeem LearnCoin for USDC stablecoin.

---

### GET `/identity/:student_id/student-state` (Deprecated)

**Use instead:** `GET /identity/:identity_id/state`

Get student identity state.

---

## General Blockchain Endpoints

### GET `/status`

Get blockchain status.

**Response:**
```json
{
  "height": 42,
  "protocol_revenue": 1500,
  "total_fees": 3000,
  "mempool_size": 5,
  "mempool_total_value": 2500,
  "ai_priority_enabled": true
}
```

---

### POST `/submit`

Submit a generic blockchain transaction.

**Request Body:**
```json
{
  "tx_hash": "unique_tx_hash_123",
  "from": "alice.edu",
  "to": "bob.edu",
  "amount": 100,
  "fee": 1,
  "metadata": {}
}
```

---

### GET `/dashboard`

HTML dashboard showing blockchain metrics (auto-refreshes every 2 seconds).

---

### GET `/metrics`

Prometheus-format metrics for monitoring.

**Metrics include:**
- `blocks_produced_total`: Total blocks produced
- `block_height`: Current block height
- `transactions_submitted_total`: Total transactions submitted
- `student_count`: Total identities registered (TODO: rename to `identity_count`)
- `effort_submissions_total`: Total effort submissions (Education sector)
- `lrn_minted_total`: Total LearnCoin minted
- `bond_conversions_total`: Total bond conversions
- `stable_redemptions_total`: Total stable redemptions

---

## Error Handling

All endpoints return consistent error responses:

```json
{
  "success": false,
  "message": "Error description here",
  "identity_id": "requested_id"
}
```

**Common Error Codes:**
- **400 Bad Request**: Invalid request format or parameters
- **404 Not Found**: Identity or resource not found
- **500 Internal Server Error**: Server-side error

---

## Best Practices

### Identity ID Naming Convention

Use a hierarchical naming scheme for clarity:
- Education: `{name}.edu` (e.g., `alice.edu`, `mit.edu`)
- Energy: `{name}.energy` (e.g., `solar_farm_1.energy`)
- Carbon: `{name}.carbon` (e.g., `amazon_reforest.carbon`)
- AI Agents: `{name}.ai` (e.g., `trader_bot_1.ai`)
- RWA: `{name}.rwa` (e.g., `gold_custody_1.rwa`)

### Asset Type Strings

When using endpoints that accept asset types as strings, use exact names:
- Simple assets: `"LearnCoin"`, `"EnergyToken"`, `"CarbonCredit"`, `"GoldToken"`
- Bonds: `"Bond(Education)"`, `"Bond(Energy)"`, `"Bond(Carbon)"`
- Stables: `"Stable(USDC)"`, `"Stable(USDT)"`, `"Stable(DAI)"`
- Sector tokens: `"SectorToken(Education)"`, `"SectorToken(Energy)"`
- RWA tokens: `"RWAToken(Gold)"`, `"RWAToken(RealEstate)"`

### Conversion Rates

- **Bonds**: Typically 0.90-0.95 (90-95% conversion, 5-10% protocol fee)
- **Stablecoins**: Typically 0.95-0.98 (95-98% redemption, 2-5% protocol fee)
- Protocol fees fund network operations and security

### Age-Restricted Vaults

For Education sector or other age-sensitive applications:
- Set `age_restricted: true` during registration
- Daily redemption limits protect minors
- Controllers (guardians/parents) can approve large transactions

---

## Migration Guide

### Upgrading from Education-Only API

If you're using the legacy Education-specific endpoints, migrate to the universal API:

**Old:**
```javascript
// Register student
POST /identity/register
Body: { student_id, guardian_ids, age, grade_level }

// Get state
GET /identity/:student_id
```

**New:**
```javascript
// Register identity (any sector)
POST /identity/register
Body: { identity_id, sector: "Education", controller_ids, age_restricted }

// Get state (any sector)
GET /identity/:identity_id/state
```

**Backward Compatibility:**
- Old endpoints will continue to work for at least 6 months
- Responses from old endpoints are compatible with new state format
- Identities created with old endpoints work with new endpoints

---

## Examples

### Complete Energy Sector Workflow

```bash
# 1. Register solar farm
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "solar_farm_1.energy",
    "sector": "Energy",
    "controller_ids": [],
    "age_restricted": false
  }'

# 2. (Simulate energy production - mint EnergyToken via sector module)
# This would be done by the Energy sector module, not shown here

# 3. Convert EnergyToken to Energy bonds
curl -X POST http://localhost:3030/vault/solar_farm_1.energy/convert \
  -H "Content-Type: application/json" \
  -d '{
    "from_asset": "EnergyToken",
    "amount": 1000,
    "conversion_rate": 0.95,
    "bond_sector": "Energy"
  }'

# 4. Redeem some bonds for stablecoins
curl -X POST http://localhost:3030/vault/solar_farm_1.energy/redeem \
  -H "Content-Type: application/json" \
  -d '{
    "from_asset": "Bond(Energy)",
    "amount": 500,
    "redemption_rate": 0.98,
    "stable_name": "USDC"
  }'

# 5. Check final state
curl http://localhost:3030/identity/solar_farm_1.energy/state
```

### Complete Carbon Sector Workflow

```bash
# 1. Register reforestation project
curl -X POST http://localhost:3030/identity/register \
  -H "Content-Type: application/json" \
  -d '{
    "identity_id": "amazon_reforest.carbon",
    "sector": "Carbon",
    "controller_ids": ["verra_registry"],
    "age_restricted": false
  }'

# 2. (Verify carbon sequestration - mint CarbonCredit via Carbon module)

# 3. Convert CarbonCredit to stablecoins
curl -X POST http://localhost:3030/vault/amazon_reforest.carbon/redeem \
  -H "Content-Type: application/json" \
  -d '{
    "from_asset": "CarbonCredit",
    "amount": 100,
    "redemption_rate": 0.98,
    "stable_name": "USDC"
  }'

# 4. Check state
curl http://localhost:3030/identity/amazon_reforest.carbon/state
```

---

## Future Endpoints (Planned)

### Sector-Specific Event Submission

```
POST /sector/:sector/submit-event
```

Generic endpoint for submitting sector-specific events:
- Education: Effort submission
- Energy: Meter readings, production attestations
- Carbon: MRV (Monitoring, Reporting, Verification) data
- AI Agents: Task completion, quality scores

### Cross-Sector Asset Transfers

```
POST /vault/:from_id/transfer
```

Transfer assets between identities across sectors.

### AI DNA Management

```
POST /identity/:id/ai-dna/update
POST /identity/:id/ai-dna/approve
GET /identity/:id/ai-dna/pending
```

Manage adaptive AI DNA updates with multi-signature approval.

---

## Support

For issues, feature requests, or questions:
- **GitHub**: [Unykorn L1 Repository](https://github.com/yourusername/uny-L1)
- **Documentation**: This file and `COMPLETE-SYSTEM-INVENTORY.md`
- **Node Logs**: Check terminal output for detailed error messages

**Chain ID**: 8810  
**Network**: Local development (localhost:3030)
