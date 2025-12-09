# Unykorn USS API Reference for Bolt

## Base URL
```
http://localhost:8545/api/v1
```

## 1. USS-721 NFT Endpoints

### Mint NFT
```http
POST /uss/nft/mint
Content-Type: application/json

{
  "collection_name": "UnykornArt",
  "collection_symbol": "UART",
  "to": "0xRecipientAddress",
  "metadata": {
    "name": "Artwork #1",
    "description": "First Unykorn NFT",
    "image_ipfs": "ipfs://QmXxx...",
    "attributes": [
      {"trait_type": "Rarity", "value": "Legendary"},
      {"trait_type": "Power", "value": "9000"}
    ]
  }
}

Response 200 OK:
{
  "success": true,
  "token_id": 1,
  "owner": "0xRecipientAddress",
  "metadata_ipfs": "ipfs://QmMetadata123...",
  "tx_hash": "0x3f7a9b2c...d8e5f4a1",
  "block_number": 12345
}
```

### Transfer NFT
```http
POST /uss/nft/transfer
Content-Type: application/json

{
  "collection": "UnykornArt",
  "token_id": 1,
  "from": "0xCurrentOwner",
  "to": "0xNewOwner"
}

Response 200 OK:
{
  "success": true,
  "tx_hash": "0x2e8c5f3a...b9d7a4c2",
  "block_number": 12346
}
```

### Get NFT Details
```http
GET /uss/nft/{collection}/{token_id}

Response 200 OK:
{
  "token_id": 1,
  "collection": "UnykornArt",
  "owner": "0xOwnerAddress",
  "metadata_ipfs": "ipfs://QmMetadata123...",
  "metadata": {
    "name": "Artwork #1",
    "description": "First Unykorn NFT",
    "image_ipfs": "ipfs://QmImage456...",
    "attributes": [...]
  },
  "minted_at": 1733788800
}
```

---

## 2. TGUSD Stablecoin Endpoints

### Mint Stablecoin
```http
POST /uss/stablecoin/mint
Content-Type: application/json

{
  "to": "0xRecipientAddress",
  "amount": "1000000",  // 1M TGUSD (18 decimals)
  "reserve_proof_ipfs": "ipfs://QmReserveProof..."
}

Response 200 OK:
{
  "success": true,
  "amount": "1000000",
  "new_supply": "5200000",
  "reserve_ratio": 2.0,  // 200% backed
  "tx_hash": "0x8c2d5f3a...b7e9a4c1",
  "block_number": 12347
}
```

### Transfer Stablecoin
```http
POST /uss/stablecoin/transfer
Content-Type: application/json

{
  "from": "0xSender",
  "to": "0xRecipient",
  "amount": "100000"
}

Response 200 OK:
{
  "success": true,
  "tx_hash": "0x5a9b3e7c...d2f8a6b4",
  "block_number": 12348
}
```

### Get Balance
```http
GET /uss/stablecoin/balance/{address}

Response 200 OK:
{
  "address": "0xAddress",
  "balance": "500000",
  "balance_usd": "500000.00"
}
```

### Get Reserve Status
```http
GET /uss/stablecoin/reserves

Response 200 OK:
{
  "total_supply": "5200000",
  "reserve_usd": "10000000",
  "reserve_ratio": 1.92,
  "latest_attestation": {
    "auditor": "Deloitte",
    "ipfs_proof": "ipfs://QmReserve789...",
    "timestamp": 1733788800
  }
}
```

---

## 3. USS-11 Multi-Sig Vault Endpoints

### Create Vault
```http
POST /uss/vault/create
Content-Type: application/json

{
  "vault_id": "VAULT-CORP-001",
  "owner": "0xOwner",
  "signers": [
    {"address": "0xSigner1", "weight": 1},
    {"address": "0xSigner2", "weight": 2},
    {"address": "0xSigner3", "weight": 3}
  ],
  "required_weight": 4
}

Response 200 OK:
{
  "success": true,
  "vault_id": "VAULT-CORP-001",
  "threshold": "4/6",
  "tx_hash": "0x9d4f2a7b...c6e3b8d1"
}
```

### Propose Transaction
```http
POST /uss/vault/propose
Content-Type: application/json

{
  "vault_id": "VAULT-CORP-001",
  "proposer": "0xSigner1",
  "to": "0xRecipient",
  "amount": "50000",
  "data": "0x"
}

Response 200 OK:
{
  "success": true,
  "tx_id": "TX-001",
  "current_weight": 0,
  "required_weight": 4
}
```

### Sign Transaction
```http
POST /uss/vault/sign
Content-Type: application/json

{
  "vault_id": "VAULT-CORP-001",
  "tx_id": "TX-001",
  "signer": "0xSigner3",
  "signature": "0x..."
}

Response 200 OK:
{
  "success": true,
  "current_weight": 3,
  "required_weight": 4,
  "ready_to_execute": false
}
```

---

## 4. USS-2 Identity Endpoints

### Create DID
```http
POST /uss/identity/did/create
Content-Type: application/json

{
  "address": "0xUserAddress"
}

Response 200 OK:
{
  "success": true,
  "did": "did:unykorn:8810:0xUserAddress",
  "tx_hash": "0x..."
}
```

### Issue Credential
```http
POST /uss/identity/credential/issue
Content-Type: application/json

{
  "issuer_did": "did:unykorn:8810:0xIssuer",
  "subject_did": "did:unykorn:8810:0xSubject",
  "credential_type": "KYCCredential",
  "claims": {
    "jurisdiction": "US",
    "kyc_level": "2",
    "verified_at": "2025-12-09"
  }
}

Response 200 OK:
{
  "success": true,
  "credential_id": "CRED-001",
  "ipfs_metadata": "ipfs://QmCredential...",
  "tx_hash": "0x..."
}
```

---

## 5. USS-30 Compliance Endpoints

### Verify Entity
```http
POST /uss/compliance/verify
Content-Type: application/json

{
  "address": "0xEntity",
  "provider": "Chainalysis",
  "jurisdiction": "US",
  "risk_score": 15
}

Response 200 OK:
{
  "success": true,
  "verified": true,
  "tx_hash": "0x..."
}
```

### Check Compliance (ZK)
```http
POST /uss/compliance/check-zkp
Content-Type: application/json

{
  "address": "0xEntity",
  "zk_proof": {
    "jurisdiction_proof": "0x...",
    "sanction_check_proof": "0x...",
    "age_proof": "0x..."
  }
}

Response 200 OK:
{
  "success": true,
  "compliant": true,
  "verified_without_revealing_identity": true
}
```

---

## 6. Block Explorer Endpoints

### Get Latest Block
```http
GET /blocks/latest

Response 200 OK:
{
  "block_number": 12345,
  "hash": "0x9a3f2b7e...c4d8f1a6",
  "validator": "Node-1",
  "timestamp": 1733788800,
  "tx_count": 12,
  "parent_hash": "0x..."
}
```

### Get Block by Number
```http
GET /blocks/{block_number}

Response 200 OK:
{
  "block_number": 12345,
  "hash": "0x9a3f2b7e...c4d8f1a6",
  "transactions": [
    {
      "hash": "0x3f7a9b2c...",
      "type": "USS721_MINT",
      "from": "0x...",
      "to": "0x...",
      "status": "success"
    }
  ]
}
```

### Get Transaction
```http
GET /transactions/{tx_hash}

Response 200 OK:
{
  "hash": "0x3f7a9b2c...d8e5f4a1",
  "block_number": 12345,
  "type": "USS721_MINT",
  "from": "0xMinter",
  "to": "0xRecipient",
  "status": "success",
  "gas_used": 21000,
  "timestamp": 1733788800
}
```

---

## 7. Network Stats Endpoints

### Get Chain Stats
```http
GET /stats

Response 200 OK:
{
  "chain_id": 8810,
  "block_height": 12345,
  "total_transactions": 8234,
  "tps": 312,
  "nft_count": 1456,
  "tgusd_supply": "5200000",
  "active_vaults": 87,
  "active_validators": 3
}
```

### Get Validator Stats
```http
GET /validators

Response 200 OK:
{
  "validators": [
    {
      "address": "Node-1",
      "stake": "500000",
      "blocks_produced": 4115,
      "active": true
    },
    {
      "address": "Node-2",
      "stake": "300000",
      "blocks_produced": 4112,
      "active": true
    },
    {
      "address": "Node-3",
      "stake": "200000",
      "blocks_produced": 4118,
      "active": true
    }
  ]
}
```

---

## WebSocket Endpoints (Real-time)

### Subscribe to Blocks
```javascript
const ws = new WebSocket('ws://localhost:8545/ws');

ws.send(JSON.stringify({
  method: 'subscribe',
  params: ['newBlocks']
}));

// Receive:
{
  "event": "newBlock",
  "data": {
    "block_number": 12346,
    "hash": "0x...",
    "timestamp": 1733788803
  }
}
```

### Subscribe to Transactions
```javascript
ws.send(JSON.stringify({
  method: 'subscribe',
  params: ['newTransactions', {type: 'USS721_MINT'}]
}));

// Receive:
{
  "event": "newTransaction",
  "data": {
    "hash": "0x...",
    "type": "USS721_MINT",
    "token_id": 1458
  }
}
```

---

## Error Responses

All endpoints return errors in this format:

```json
{
  "success": false,
  "error": {
    "code": "INSUFFICIENT_BALANCE",
    "message": "Insufficient balance for transfer",
    "details": {
      "required": "100000",
      "available": "50000"
    }
  }
}
```

Common error codes:
- `INSUFFICIENT_BALANCE`
- `INVALID_SIGNATURE`
- `THRESHOLD_NOT_MET`
- `TOKEN_NOT_FOUND`
- `UNAUTHORIZED`
- `RESERVE_RATIO_TOO_LOW`

---

## Rate Limits

- Public endpoints: 100 requests/minute
- Authenticated: 1000 requests/minute
- WebSocket: 10 subscriptions per connection

---

## Authentication (Optional)

For write operations, include API key:

```http
Authorization: Bearer YOUR_API_KEY
```

Generate API key:
```http
POST /auth/apikey
Content-Type: application/json

{
  "address": "0xYourAddress",
  "signature": "0x..."
}
```

---

**This API documentation is ready for Bolt to generate a complete working site with:**
- NFT minting interface
- Stablecoin dashboard
- Multi-sig vault manager
- Block explorer
- Real-time transaction feed
- Compliance verification portal
