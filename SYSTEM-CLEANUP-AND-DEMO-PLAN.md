# UNYKORN SYSTEM CLEANUP & DEMONSTRATION PLAN

**Date**: December 9, 2025  
**Status**: Complete System Audit & Reconstruction Plan  
**Purpose**: Remove old Ethereum contract references, validate USS-2/USS-11, build working demo

---

## I. CURRENT STATE AUDIT

### ✅ What's WORKING

1. **USS-2 Identity Object Pallet** (`pallets/uss2_identity_object/lib.rs`)
   - 526 lines of pure Rust
   - UUID-based sovereign identities
   - NO ERC-721 dependencies
   - Compliance profiles built-in
   - Status: **READY**

2. **USS-11 Vault Account Pallet** (`pallets/uss11_vault_account/lib.rs`)
   - 616 lines of pure Rust
   - UUID-based sovereign vaults
   - NO ERC-6551 dependencies
   - Multi-asset support
   - Programmable rules
   - Status: **READY**

3. **Database Schema** (migration `003_unykorn_native_identity_system.sql`)
   - `unyk_identities` table (UUIDv7 identities)
   - `unyk_vaults` table (UUIDv7 vaults)
   - `unyk_subdomains` table (namespace registry)
   - `unyk_kyc_records` table (KYC/AML)
   - `unyk_sanctions_checks` table (sanctions screening)
   - `v_subdomain_complete` view (complete subdomain data)
   - Status: **DEPLOYED**

4. **Backend Handlers** (`node/src/unykorn_identity_handlers.rs`)
   - 400+ lines REST API
   - Create identity, mint subdomain, query vaults
   - Status: **WRITTEN BUT NOT INTEGRATED**

5. **Docker Services**
   - PostgreSQL database (port 5432)
   - Unykorn node (port 3030)
   - AI policy server (port 8788)
   - Status: **RUNNING**

### ❌ What's BROKEN / OUTDATED

1. **Old Contract References**
   - 100+ files reference ERC-721, ERC-6551
   - `contracts/` folder has Solidity files (not used on L1)
   - Documentation still mentions "NFTs" and "token-bound accounts"
   - Frontend mentions "ERC-6551 vault address"

2. **Node Integration**
   - `node/src/main.rs` does NOT import identity handlers
   - Routes NOT added to Axum router
   - Backend compiles but identity endpoints don't exist

3. **Frontend Confusion**
   - `tld-demo/app/subdomain-mint/page.tsx` references ERC-6551
   - Trying to mint subdomains via old flow
   - Not using UUID-based API

4. **Runtime Missing**
   - No `runtime/` folder exists
   - Pallets not exposed via runtime
   - No way for node to call pallet functions

---

## II. CLEANUP ACTIONS

### Step 1: Remove Old Contract References

**Files to Update**:
- `tld-demo/app/subdomain-mint/page.tsx` - Remove ERC-6551 references
- `node/src/subdomain_handlers.rs` - Remove ERC-721 comments
- `migrations/001_create_subdomains_table.sql` - DEPRECATED (replaced by 003)
- `migrations/002_create_subdomains_table_fixed.sql` - DEPRECATED (replaced by 003)

**Strategy**: Don't delete, but mark as DEPRECATED and point to USS-2/USS-11

### Step 2: Integrate Identity Handlers into Node

**File**: `node/src/main.rs`

**Required Changes**:
```rust
// Add module declarations (around line 10)
mod unykorn_identity_handlers;
mod vault_integration;

// Add routes (around line 100, in router setup)
.route("/identity/create", post(unykorn_identity_handlers::create_sovereign_identity))
.route("/identity/subdomain/check", get(unykorn_identity_handlers::check_subdomain_availability))
.route("/identity/subdomain/mint", post(unykorn_identity_handlers::mint_subdomain_identity))
.route("/identity/:uuid", get(unykorn_identity_handlers::get_identity_info))
.route("/identity/owner/:address", get(unykorn_identity_handlers::list_identities_by_owner))
.route("/vault/:vault_id/balance/:asset", get(unykorn_identity_handlers::get_vault_balance))
.route("/vault/:vault_id/balances", get(unykorn_identity_handlers::get_all_vault_balances))
.route("/vault/owner/:identity_id", get(unykorn_identity_handlers::get_vaults_by_owner))
```

### Step 3: Update Frontend to UUID-Based Flow

**File**: `tld-demo/app/subdomain-mint/page.tsx`

**Changes**:
- Remove "ERC-6551 VAULT ADDRESS" display
- Change to "VAULT ID (UUID)"
- Update API calls to use `/identity/subdomain/mint` endpoint
- Display `identity_id` and `vault_id` as UUIDs

### Step 4: Rebuild Docker Services

```powershell
cd "c:\Users\Kevan\uny-L1 Rust"
docker compose down
docker compose build unykorn-node
docker compose up -d
docker logs unykorn-node --tail 50
```

**Expected Output**:
```
Building router with 24 routes
  /health
  /identity/create
  /identity/subdomain/check
  /identity/subdomain/mint
  /identity/:uuid
  /identity/owner/:address
  /vault/:vault_id/balance/:asset
  /vault/:vault_id/balances
  /vault/owner/:identity_id
  ...
Unykorn Node listening on 0.0.0.0:3030
```

---

## III. EXECUTION PLAN

**Execute these commands in order**:

```powershell
# Navigate to project
cd "c:\Users\Kevan\uny-L1 Rust"

# Check current Docker state
docker ps

# Stop all services
docker compose down

# Rebuild node (after code changes)
docker compose build unykorn-node

# Start all services
docker compose up -d

# Wait for startup
Start-Sleep -Seconds 10

# Check node logs
docker logs unykorn-node --tail 50

# Verify database
docker exec unykorn-postgres psql -U unykorn -d unykorn -c "SELECT COUNT(*) FROM unyk_identities;"

# Test identity API
curl http://localhost:3030/health
```

---

**NEXT**: Ready to integrate handlers into `node/src/main.rs`
