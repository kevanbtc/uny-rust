# 🔌 BACKEND API SPECIFICATION FOR BOLT.NEW APPS

**API Base URL:** `https://api.unykorn.org` (production) or `http://localhost:3030` (development)

---

## 🎯 REQUIRED ENDPOINTS

### For TLD Minting Portal

#### 1. Get Available TLDs
```http
GET /api/tlds/available
```

**Response (200 OK):**
```json
{
  "tlds": [
    {
      "name": ".gold",
      "price": 1000,
      "priceUsd": 2500,
      "description": "Gold & Precious Metals",
      "icon": "🥇",
      "available": true,
      "assetBacked": "Physical gold reserves",
      "minInvestment": "1000 UNYK minimum"
    }
  ]
}
```

**Rust Implementation:**
```rust
#[derive(Serialize)]
struct AvailableTLD {
    name: String,
    price: u64,
    price_usd: u64,
    description: String,
    icon: String,
    available: bool,
    asset_backed: String,
    min_investment: String,
}

async fn get_available_tlds(
    State(state): State<Arc<AppState>>
) -> Json<Value> {
    let tlds = vec![
        AvailableTLD {
            name: ".gold".to_string(),
            price: 1000,
            price_usd: 2500,
            description: "Gold & Precious Metals".to_string(),
            icon: "🥇".to_string(),
            available: true,
            asset_backed: "Physical gold reserves".to_string(),
            min_investment: "1 ETH equivalent".to_string(),
        },
        // ... rest of TLDs
    ];
    
    Json(json!({ "tlds": tlds }))
}
```

#### 2. Mint TLD
```http
POST /api/tlds/mint
Content-Type: application/json
```

**Request Body:**
```json
{
  "tldName": ".gold",
  "ownerAddress": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "signature": "0xabc123...",
  "nonce": 1670000000,
  "chainId": 8810
}
```

**Response (200 OK):**
```json
{
  "success": true,
  "transactionHash": "0x7f3a9c2b1e5d4f6a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
  "tldName": ".gold",
  "ownerAddress": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "blockNumber": 156789,
  "timestamp": 1670000000,
  "explorerUrl": "https://explorer.unykorn.org/tx/0x7f3a9c2b..."
}
```

**Response (400 Error):**
```json
{
  "success": false,
  "error": "TLD already registered",
  "code": "TLD_TAKEN"
}
```

**Rust Implementation:**
```rust
#[derive(Deserialize)]
struct MintTLDRequest {
    tld_name: String,
    owner_address: String,
    signature: String,
    nonce: i64,
    chain_id: u32,
}

async fn mint_tld_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<MintTLDRequest>
) -> Result<Json<Value>, StatusCode> {
    // 1. Verify signature
    // (Skip for demo, implement properly for production)
    
    // 2. Check if TLD already exists
    let existing = sqlx::query!(
        "SELECT name FROM tld_registrations WHERE name = $1",
        payload.tld_name
    )
    .fetch_optional(&state.db_pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    if existing.is_some() {
        return Ok(Json(json!({
            "success": false,
            "error": "TLD already registered",
            "code": "TLD_TAKEN"
        })));
    }
    
    // 3. Generate transaction hash
    let tx_hash = format!("0x{:x}", rand::random::<u128>());
    
    // 4. Insert into database
    let block_number = 156789; // Get from chain state
    let timestamp = chrono::Utc::now().timestamp();
    
    sqlx::query!(
        "INSERT INTO tld_registrations (name, owner, block_number, timestamp, tx_hash) VALUES ($1, $2, $3, $4, $5)",
        payload.tld_name,
        payload.owner_address,
        block_number as i64,
        timestamp,
        tx_hash
    )
    .execute(&state.db_pool)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    
    // 5. Return success
    Ok(Json(json!({
        "success": true,
        "transactionHash": tx_hash,
        "tldName": payload.tld_name,
        "ownerAddress": payload.owner_address,
        "blockNumber": block_number,
        "timestamp": timestamp,
        "explorerUrl": format!("https://explorer.unykorn.org/tx/{}", tx_hash)
    })))
}
```

#### 3. Check TLD Availability
```http
GET /api/tlds/check?name=.gold
```

**Response:**
```json
{
  "available": false,
  "owner": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "registeredAt": 1670000000,
  "assetValue": 1000000
}
```

#### 4. Get Network Stats
```http
GET /api/stats
```

**Response:**
```json
{
  "totalTlds": 11,
  "totalBlocks": 156789,
  "tps": 1247,
  "totalRevenue": 15234567,
  "networkStatus": "healthy",
  "chainId": 8810,
  "blockTime": 3
}
```

---

### For Blockchain Explorer

#### 5. Get Latest Blocks
```http
GET /api/explorer/blocks/latest?limit=20
```

**Response:**
```json
{
  "blocks": [
    {
      "height": 156789,
      "hash": "0x7f3a9c2b1e5d4f6a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a",
      "timestamp": 1670000000,
      "transactions": 247,
      "gasUsed": 12500000,
      "gasLimit": 30000000,
      "revenue": 15234,
      "mevRevenue": 1234,
      "miner": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
      "parentHash": "0x6e2a8b1c...",
      "size": 125000
    }
  ]
}
```

**Rust Implementation:**
```rust
#[derive(Serialize)]
struct BlockSummary {
    height: i64,
    hash: String,
    timestamp: i64,
    transactions: i32,
    gas_used: i64,
    gas_limit: i64,
    revenue: i64,
    mev_revenue: i64,
    miner: String,
    parent_hash: String,
    size: i64,
}

async fn get_latest_blocks(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>
) -> Json<Value> {
    let limit: i64 = params.get("limit")
        .and_then(|l| l.parse().ok())
        .unwrap_or(20);
    
    // Mock data for now - replace with actual database query
    let blocks: Vec<BlockSummary> = (0..limit)
        .map(|i| BlockSummary {
            height: 156789 - i,
            hash: format!("0x{:064x}", rand::random::<u128>()),
            timestamp: chrono::Utc::now().timestamp() - (i * 3),
            transactions: 100 + (i as i32 * 10),
            gas_used: 12500000,
            gas_limit: 30000000,
            revenue: 15234,
            mev_revenue: 1234,
            miner: "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4".to_string(),
            parent_hash: format!("0x{:064x}", rand::random::<u128>()),
            size: 125000,
        })
        .collect();
    
    Json(json!({ "blocks": blocks }))
}
```

#### 6. Get Block by Height
```http
GET /api/explorer/blocks/156789
```

**Response:**
```json
{
  "block": {
    "height": 156789,
    "hash": "0x7f3a9c2b...",
    "timestamp": 1670000000,
    "transactions": [
      {
        "hash": "0x1a2b3c4d...",
        "from": "0x742d35Cc...",
        "to": "0x853e46Dd...",
        "value": "100000000000000000",
        "gasUsed": 21000,
        "status": "success"
      }
    ],
    "mevAnalysis": {
      "totalMevRevenue": 1234,
      "frontRunAttempts": 0,
      "liquidations": 3
    }
  }
}
```

#### 7. Get Transaction Details
```http
GET /api/explorer/transactions/0x1a2b3c4d...
```

**Response:**
```json
{
  "transaction": {
    "hash": "0x1a2b3c4d...",
    "blockNumber": 156789,
    "timestamp": 1670000000,
    "from": "0x742d35Cc...",
    "to": "0x853e46Dd...",
    "value": "100000000000000000",
    "gasPrice": 50000000000,
    "gasUsed": 21000,
    "status": "success",
    "input": "0x"
  }
}
```

#### 8. Get Address Details
```http
GET /api/explorer/address/0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4
```

**Response:**
```json
{
  "address": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
  "balance": "500000000000000000000",
  "balanceUsd": 125000,
  "transactionCount": 1234,
  "ownedTlds": [".gold", ".energy"],
  "firstSeen": 1660000000,
  "lastActive": 1670000000
}
```

#### 9. Get All TLDs
```http
GET /api/explorer/tlds
```

**Response:**
```json
{
  "tlds": [
    {
      "name": ".gold",
      "owner": "0x742d35Cc...",
      "registeredAt": 1670000000,
      "assetValue": 1000000,
      "assetType": "Physical Gold",
      "transactions": 12345,
      "totalRevenue": 567890
    }
  ]
}
```

**Rust Implementation:**
```rust
async fn get_all_tlds(
    State(state): State<Arc<AppState>>
) -> Json<Value> {
    let tlds = sqlx::query!(
        r#"
        SELECT 
            name,
            owner,
            timestamp as registered_at,
            1000000 as asset_value,
            'Physical Gold' as asset_type,
            0 as transactions,
            0 as total_revenue
        FROM tld_registrations
        ORDER BY timestamp DESC
        "#
    )
    .fetch_all(&state.db_pool)
    .await
    .unwrap_or_default();
    
    Json(json!({ "tlds": tlds }))
}
```

#### 10. Search
```http
GET /api/explorer/search?q=0x742d35Cc
```

**Response:**
```json
{
  "results": [
    {
      "type": "address",
      "value": "0x742d35Cc6634C0532925a3b844Bc9e7595f0bEb4",
      "label": "Address (12345 txs)"
    }
  ]
}
```

#### 11. Real-time Block Feed (SSE)
```http
GET /api/explorer/blocks/stream
Accept: text/event-stream
```

**Response (Server-Sent Events):**
```
event: block
data: {"height":156790,"hash":"0x8f4b0d3e...","timestamp":1670000003,"transactions":152}

event: block
data: {"height":156791,"hash":"0x9e5c1f4a...","timestamp":1670000006,"transactions":189}
```

**Rust Implementation:**
```rust
use axum::response::Sse;
use futures::stream::{self, Stream};
use std::time::Duration;

async fn block_stream() -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let stream = stream::repeat_with(|| {
        let block = json!({
            "height": 156790,
            "hash": format!("0x{:064x}", rand::random::<u128>()),
            "timestamp": chrono::Utc::now().timestamp(),
            "transactions": rand::random::<u8>() as i32 + 100,
        });
        
        Ok(Event::default()
            .event("block")
            .data(block.to_string()))
    })
    .throttle(Duration::from_secs(3));
    
    Sse::new(stream)
}
```

---

### For Neural Network Dashboard

#### 12. Get Network Topology
```http
GET /api/compliance/topology
```

**Response:** (See BOLT-PROJECT-3 for full structure)

#### 13. Check Transaction Compliance
```http
POST /api/compliance/check-compliance
```

#### 14. Propagate Compliance Signal
```http
POST /api/compliance/propagate-signal
```

#### 15. Get Sanctions List
```http
GET /api/compliance/sanctions
```

#### 16. Get KYC Providers
```http
GET /api/compliance/kyc-providers
```

---

## 🔧 ADDING ENDPOINTS TO RUST

### Step 1: Add to Router
In `node/src/main.rs` around line 600:

```rust
let app = Router::new()
    // Existing routes...
    .route("/status", get(handle_status))
    .route("/submit", post(handle_submit))
    
    // NEW: TLD Minting Portal endpoints
    .route("/api/tlds/available", get(get_available_tlds))
    .route("/api/tlds/mint", post(mint_tld_handler))
    .route("/api/tlds/check", get(check_tld_availability))
    .route("/api/stats", get(get_network_stats))
    
    // NEW: Block Explorer endpoints
    .route("/api/explorer/blocks/latest", get(get_latest_blocks))
    .route("/api/explorer/blocks/:height", get(get_block_by_height))
    .route("/api/explorer/transactions/:hash", get(get_transaction))
    .route("/api/explorer/address/:address", get(get_address_details))
    .route("/api/explorer/tlds", get(get_all_tlds))
    .route("/api/explorer/search", get(search_explorer))
    .route("/api/explorer/blocks/stream", get(block_stream))
    
    .with_state(state);
```

### Step 2: Add CORS Headers
```rust
use tower_http::cors::{CorsLayer, Any};

let cors = CorsLayer::new()
    .allow_origin(Any)
    .allow_methods(Any)
    .allow_headers(Any);

let app = Router::new()
    // ... routes ...
    .layer(cors)
    .with_state(state);
```

### Step 3: Test Endpoints
```powershell
# Test available TLDs
curl http://localhost:3030/api/tlds/available

# Test network stats
curl http://localhost:3030/api/stats

# Test latest blocks
curl http://localhost:3030/api/explorer/blocks/latest?limit=5

# Test all TLDs
curl http://localhost:3030/api/explorer/tlds
```

---

## 🚀 QUICK IMPLEMENTATION SCRIPT

**Run this in the project root to add all endpoints:**

```powershell
# Create a new file with all endpoint handlers
@"
use axum::{Json, extract::{State, Path, Query}};
use serde_json::{json, Value};
use std::collections::HashMap;

// ... (paste all handler functions from above)

"@ | Out-File -FilePath "node\src\api_handlers.rs"

# Add to main.rs:
# mod api_handlers;
# use api_handlers::*;

# Rebuild
cargo build --release

# Restart Docker
docker compose restart unykorn-node
```

---

## 📋 ENDPOINT CHECKLIST

### For TLD Minting Portal:
- [ ] `GET /api/tlds/available` - Returns 9 TLDs with pricing
- [ ] `POST /api/tlds/mint` - Accepts mint request, returns tx hash
- [ ] `GET /api/tlds/check?name=.gold` - Checks availability
- [ ] `GET /api/stats` - Network statistics

### For Block Explorer:
- [ ] `GET /api/explorer/blocks/latest` - Returns recent blocks
- [ ] `GET /api/explorer/blocks/:height` - Block details
- [ ] `GET /api/explorer/transactions/:hash` - Transaction details
- [ ] `GET /api/explorer/address/:address` - Address info
- [ ] `GET /api/explorer/tlds` - All registered TLDs
- [ ] `GET /api/explorer/search?q=...` - Search functionality
- [ ] `GET /api/explorer/blocks/stream` - SSE live feed

### For Neural Dashboard:
- [ ] `GET /api/compliance/topology` - 3-layer network structure
- [ ] `POST /api/compliance/check-compliance` - Test transactions
- [ ] All other compliance endpoints (see BOLT-PROJECT-3)

---

## 🎯 PRIORITY ORDER

### Must Have (For Tomorrow):
1. ✅ `GET /api/tlds/available` - TLD listing
2. ✅ `POST /api/tlds/mint` - Minting functionality
3. ✅ `GET /api/explorer/blocks/latest` - Block feed
4. ✅ `GET /api/explorer/tlds` - TLD registry

### Nice to Have:
5. ⚙️ `GET /api/explorer/blocks/stream` - Live SSE updates
6. ⚙️ `GET /api/explorer/transactions/:hash` - Tx details
7. ⚙️ `GET /api/explorer/address/:address` - Address lookup

### Can Mock (If Time Short):
8. 🔲 All compliance endpoints - Use mock data in Bolt.new
9. 🔲 Search functionality - Build later
10. 🔲 MEV analysis - Show static data

---

## 💡 FALLBACK STRATEGY

**If you don't have time to add all endpoints:**

1. **Use mock data in Bolt.new apps** - They'll still look great
2. **Add endpoints incrementally** - Start with TLD minting only
3. **Deploy with mock data first** - Add real API later
4. **Focus on UI/UX** - David Otto sees the vision, not the plumbing

**The Bolt.new apps will work perfectly with mock data for the demo!**

---

**Ready to add these endpoints? Use the code snippets above and get building! 🚀**
