# Unykorn Frontend SDK

TypeScript/JavaScript SDK for building frontend applications on Unykorn L1.

## Installation

```bash
npm install @unykorn/frontend-sdk
```

## Quick Start

```typescript
import UnykornClient from '@unykorn/frontend-sdk';

// Initialize client
const client = new UnykornClient({
  tldBaseURL: 'http://localhost:3000',
  citizenBaseURL: 'http://localhost:8889',
});

// List all TLDs
const tlds = await client.tld.listTLDs();
console.log('Available TLDs:', tlds);

// Mint an asset on .gold TLD
const mintResult = await client.tld.mintAsset('.gold', {
  asset_type: 'gold-bar',
  owner: '0x1234...',
  metadata: {
    weight: 1000,
    purity: 99.99,
    mint_date: '2024-01-01',
    serial_number: 'GB-2024-001',
  },
  signature: '0xabc...',
});

console.log('Minted asset:', mintResult.asset_id);
```

## TLD Operations

### List TLDs

```typescript
const tlds = await client.tld.listTLDs();
// Returns: TLDInfo[]
```

### Get TLD Configuration

```typescript
const config = await client.tld.getTLDConfig('.gold');
// Returns: TLDConfig with asset types, pricing, compliance rules, etc.
```

### Mint Asset

```typescript
const result = await client.tld.mintAsset('.land', {
  asset_type: 'residential-property',
  owner: '0x1234...',
  metadata: {
    address: '123 Main St, Dubai, UAE',
    sqft: 2500,
    bedrooms: 3,
    bathrooms: 2,
    year_built: 2020,
    appraisal_value: 1500000,
  },
  signature: '0xsigned...',
});
```

### Search Assets

```typescript
const assets = await client.tld.searchAssets('.rwa', {
  asset_type: 'bond',
  owner: '0x1234...',
  status: 'active',
  limit: 10,
  offset: 0,
});
```

### Transfer Asset

```typescript
await client.tld.transferAsset('.vault', {
  asset_id: 'OGLD-001',
  from: '0x1234...',
  to: '0x5678...',
  signature: '0xsigned...',
});
```

### Verify Asset

```typescript
const verification = await client.tld.verifyAsset('.gold', 'GB-2024-001');
console.log('Verified:', verification.verified);
console.log('IPFS Hash:', verification.ipfs_hash);
```

### Get TLD Statistics

```typescript
const stats = await client.tld.getTLDStats('.energy');
console.log('Total Assets:', stats.total_assets);
console.log('Unique Owners:', stats.unique_owners);
console.log('Total Value:', stats.total_value);
```

## Citizen Onboarding

### Start Onboarding

```typescript
const result = await client.citizen.startOnboarding({
  wallet_address: '0x1234...',
  jurisdiction: 'Dubai',
  email: 'user@example.com',
});

console.log('Citizen ID:', result.citizen_id);
console.log('Required Agreements:', result.agreements_required);
```

### Upload Document

```typescript
await client.citizen.uploadDocument(citizenId, {
  document_type: 'passport',
  ipfs_hash: 'QmHash...',
});
```

### Sign Agreement

```typescript
await client.citizen.signAgreement(citizenId, {
  agreement_id: 'terms-of-service',
  signature: '0xsigned...',
});
```

### Record Voice Signature

```typescript
// Capture audio from microphone
const audioBlob = await captureAudio();
const audioBase64 = await blobToBase64(audioBlob);

const result = await client.citizen.recordVoiceSignature(citizenId, {
  phrase: 'I hereby confirm my identity',
  audio_base64: audioBase64,
});

console.log('Voiceprint Hash:', result.voiceprint_hash);
console.log('Audio IPFS:', result.audio_ipfs_hash);
```

### Complete Onboarding

```typescript
await client.citizen.completeOnboarding(citizenId);
```

### Get Citizen Dashboard

```typescript
const dashboard = await client.citizen.getDashboard(citizenId);
console.log('Onboarding Status:', dashboard.onboarding_status);
console.log('Token Balances:', dashboard.balances);
console.log('Assets:', dashboard.assets);
console.log('Monthly Revenue:', dashboard.monthly_revenue);
```

### Messaging

```typescript
// Get messages
const messages = await client.citizen.getMessages(citizenId);

// Send message
await client.citizen.sendMessage(citizenId, {
  to_citizen: 'other-citizen-id',
  subject: 'Asset Transfer',
  body: 'Please review the transfer proposal...',
});
```

## Event Listeners

Both clients emit events that you can listen to:

```typescript
// TLD events
client.tld.on('asset:minted', ({ tld, assetId }) => {
  console.log(`Asset ${assetId} minted on ${tld}`);
});

client.tld.on('asset:transferred', ({ tld, assetId, from, to }) => {
  console.log(`Asset ${assetId} transferred from ${from} to ${to}`);
});

// Citizen events
client.citizen.on('onboarding:started', ({ citizenId }) => {
  console.log(`Onboarding started for ${citizenId}`);
});

client.citizen.on('document:uploaded', ({ citizenId, documentType }) => {
  console.log(`Document ${documentType} uploaded`);
});

client.citizen.on('onboarding:completed', ({ citizenId }) => {
  console.log(`Onboarding completed for ${citizenId}`);
});
```

## Error Handling

```typescript
try {
  const asset = await client.tld.getAsset('.gold', 'GB-2024-001');
  console.log('Asset:', asset);
} catch (error) {
  if (error.response) {
    // Server responded with error
    console.error('Status:', error.response.status);
    console.error('Data:', error.response.data);
  } else if (error.request) {
    // No response received
    console.error('No response from server');
  } else {
    // Other errors
    console.error('Error:', error.message);
  }
}
```

## All 28 TLDs

The SDK supports all 28 sovereign TLDs:

**Financial:** `.rwa`, `.vault`, `.bond`, `.equity`, `.fund`, `.treasury`, `.sukuk`

**Commodity:** `.gold`, `.oil`, `.energy`, `.carbon`, `.copper`, `.water`, `.agri`

**Real Estate:** `.land`, `.lease`, `.real`

**Technology:** `.compute`, `.ip`, `.power`

**Operational:** `.mining`, `.claim`

**Identity:** `.agent`, `.private`, `.gov`

**Network:** `.mainnet`, `.3`, `.u`

## License

Apache-2.0
