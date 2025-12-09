# Vault Persistence Implementation

## ✅ COMPLETED (2024-12-07)

### Database Schema
- **File**: `init/init-db.sql`
- **Table**: `vaults`
  - `identity_id` VARCHAR(255) PRIMARY KEY
  - `vault_data` JSONB NOT NULL (serialized Vault struct)
  - `updated_at` TIMESTAMPTZ DEFAULT NOW()
- **Index**: `idx_vaults_updated` on updated_at DESC
- **Status**: ✅ Created in Postgres container

### Vault Module Updates
- **File**: `system-modules/vault/src/lib.rs`
- **Dependencies Added**:
  - `sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "json"] }`
  - `tokio = { version = "1", features = ["full"] }`
  - `serde_json = "1.0"`
- **New Methods**:
  - `save_vault(&self, identity_id: &str, db_pool: &PgPool) -> Result<()>`
    - Serializes vault to JSON
    - INSERT or UPDATE vault_data
  - `load_vault(&mut self, identity_id: &str, db_pool: &PgPool) -> Result<Option<Vault>>`
    - Checks in-memory cache first
    - Loads from database if not cached
    - Deserializes JSON to Vault struct
  - `get_vault_with_db()` - Convenience method combining load + get
- **Status**: ✅ Compiled successfully

### Integration Module Updates
- **File**: `system-modules/integration/src/lib.rs`
- **Dependencies Added**:
  - `sqlx = { version = "0.8", features = ["runtime-tokio", "postgres", "json"] }`
  - `tokio = { version = "1", features = ["full"] }`
- **New Methods**:
  - `convert_to_bonds_persistent()` - Converts assets and saves to DB
  - `redeem_for_stable_persistent()` - Redeems and saves to DB
  - `submit_sector_event_persistent()` - Processes event and saves vault
- **Improved Error Messages**:
  - "Vault not found for identity: {}" (was just "Vault not found")
  - Better debugging for vault disappearance issue
- **Status**: ✅ Compiled successfully

## ⏳ TODO - Node Integration (Next 30 minutes)

### Node Database Connection
- **File**: `node/src/main.rs`
- **Current State**: No database pool, only in-memory EconomicEngine
- **Need**: Add PgPool to AppState
- **Steps**:
  1. Add `sqlx` dependency to `node/Cargo.toml`
  2. Connect to Postgres on startup: `PgPool::connect(database_url)`
  3. Add `db_pool: Arc<PgPool>` to AppState struct
  4. Update handlers to use persistent methods:
     - `submit_sector_event_handler()` → call `submit_sector_event_persistent()`
     - `convert_asset_handler()` → call `convert_to_bonds_persistent()`
     - `redeem_asset_handler()` → call `redeem_for_stable_persistent()`

### Docker Compose Update
- **File**: `docker-compose.yml`
- **Current**: Node has no DATABASE_URL env var
- **Need**: Add environment variable to node service:
  ```yaml
  environment:
    - DATABASE_URL=postgresql://unykorn:unykorn@unykorn-postgres:5432/unykorn_indexer
  ```

### Dockerfile.node Update
- **File**: `Dockerfile.node`
- **Current**: Builds without sqlx features
- **Need**: Ensure sqlx dependency builds correctly in Docker

## 🧪 TESTING PLAN

### Test 1: In-Memory Conversion (Current Behavior)
```bash
# Register identity
curl http://localhost:3030/identity/register -X POST -H "Content-Type: application/json" -d '{"identity_id":"memory_test.energy","sector":"Energy","controller_ids":[],"age_restricted":false}'

# Mint 500k tokens
curl http://localhost:3030/submit -X POST -H "Content-Type: application/json" -d '{"identity_id":"memory_test.energy","sector":"Energy","event_data":"{\"kwh_produced\":500.0,\"source_type\":\"solar\"}"}'

# First conversion (should work)
curl http://localhost:3030/vault/memory_test.energy/convert -X POST -H "Content-Type: application/json" -d '{"from_asset":"EnergyToken","amount":100000,"conversion_rate":10.0,"bond_sector":"Energy"}'

# Second conversion (should work)
curl http://localhost:3030/vault/memory_test.energy/convert -X POST -H "Content-Type: application/json" -d '{"from_asset":"EnergyToken","amount":100000,"conversion_rate":10.0,"bond_sector":"Energy"}'

# Third conversion (FAILS - vault disappears)
curl http://localhost:3030/vault/memory_test.energy/convert -X POST -H "Content-Type: application/json" -d '{"from_asset":"EnergyToken","amount":100000,"conversion_rate":10.0,"bond_sector":"Energy"}'
```
**Expected**: ❌ Third conversion fails "Vault not found"
**Current Status**: ✅ Reproduced (see conversation history)

### Test 2: Persistent Conversion (With DB - After Node Update)
```bash
# Same steps as Test 1, but with persistent methods
# Expected: ✅ All three conversions succeed
# Vault survives because saved to Postgres after each operation
```

### Test 3: Node Restart Persistence
```bash
# Register identity and mint tokens
curl http://localhost:3030/identity/register ...
curl http://localhost:3030/submit ...

# First conversion
curl http://localhost:3030/vault/persist_test.energy/convert ...

# Restart node (loses in-memory state)
docker compose restart unykorn-node

# Wait for node to start
sleep 10

# Second conversion (should still work if persistence added)
curl http://localhost:3030/vault/persist_test.energy/convert ...

# Query state (should show both conversions)
curl http://localhost:3030/identity/persist_test.energy/state
```
**Expected After Fix**: ✅ Vault loads from DB on second conversion

### Test 4: Multiple Identities with Persistence
```bash
# Create 10 identities
for i in {1..10}; do
  curl http://localhost:3030/identity/register -X POST -d "{\"identity_id\":\"vault_$i.energy\",..."
  curl http://localhost:3030/submit -X POST -d "{\"identity_id\":\"vault_$i.energy\",..."
  curl http://localhost:3030/vault/vault_$i.energy/convert ...
done

# Restart node
docker compose restart unykorn-node

# Query all vaults (should load from DB)
for i in {1..10}; do
  curl http://localhost:3030/identity/vault_$i.energy/state
done
```
**Expected After Fix**: ✅ All 10 vaults persist across restart

## 📊 EVIDENCE OF SUCCESS

### Before Persistence (Current State)
```
Test: economy_test.energy
  1st conversion: ✅ 500,000 → 400,000 tokens, 10,000 bonds
  2nd conversion: ✅ 400,000 → 300,000 tokens, 20,000 bonds
  3rd conversion: ❌ "Vault not found" (vault disappeared)

Problem: Vaults stored in HashMap only, no database persistence
```

### After Persistence (Expected)
```
Test: persist_test.energy
  1st conversion: ✅ 500,000 → 400,000 tokens, 10,000 bonds (saved to DB)
  2nd conversion: ✅ 400,000 → 300,000 tokens, 20,000 bonds (saved to DB)
  3rd conversion: ✅ 300,000 → 200,000 tokens, 30,000 bonds (saved to DB)
  
Node restart: docker compose restart unykorn-node
  
  4th conversion: ✅ 200,000 → 100,000 tokens, 40,000 bonds (loaded from DB)
  
Success: Vault persists across conversions and node restarts
```

## 🔧 IMPLEMENTATION CHECKLIST

- [x] Create vaults table in Postgres
- [x] Add sqlx dependencies to vault module
- [x] Implement VaultRegistry::save_vault()
- [x] Implement VaultRegistry::load_vault()
- [x] Add sqlx dependencies to integration module
- [x] Implement convert_to_bonds_persistent()
- [x] Implement redeem_for_stable_persistent()
- [x] Implement submit_sector_event_persistent()
- [x] Compile vault module successfully
- [x] Compile integration module successfully
- [ ] Add sqlx dependency to node/Cargo.toml
- [ ] Add PgPool to node AppState
- [ ] Connect to database on node startup
- [ ] Update submit_sector_event_handler to use persistent method
- [ ] Update convert_asset_handler to use persistent method
- [ ] Update redeem_asset_handler to use persistent method
- [ ] Rebuild Docker node image
- [ ] Test persistence with curl
- [ ] Test node restart with vault reload
- [ ] Verify multi-asset persistence works

## 🎯 SUCCESS CRITERIA

✅ **Vault persistence fully working when**:
1. ✅ Vaults survive multiple conversions without disappearing
2. ✅ Vaults reload from database after node restart
3. ✅ Multi-asset balances persist (EnergyToken, Bonds, Stablecoins)
4. ✅ Third conversion succeeds (currently fails)
5. ✅ Database shows vault_data JSONB updates after each operation

## ⏱️ ESTIMATED TIME TO PRODUCTION

- Node integration: +30 minutes
- Docker rebuild: +5 minutes  
- Testing: +30 minutes
- Full validation: +45 minutes

**TOTAL**: ~2 hours to production-ready persistent vaults
