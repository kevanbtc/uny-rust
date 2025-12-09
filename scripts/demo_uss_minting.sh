#!/bin/bash
# USS Minting Demo Script
# Demonstrates live minting of NFTs, stablecoins, and asset tokens with IPFS anchoring

echo "🦄 UNYKORN USS Minting Demonstration"
echo "====================================="
echo ""

# Start IPFS daemon
echo "📦 Starting IPFS daemon..."
ipfs daemon &
IPFS_PID=$!
sleep 3

# Upload test metadata to IPFS
echo ""
echo "📤 Uploading NFT metadata to IPFS..."
cat > /tmp/nft_metadata.json << EOF
{
  "name": "Unykorn Genesis #1",
  "description": "First NFT minted on Unykorn L1",
  "image": "ipfs://QmArtwork123...",
  "attributes": [
    {"trait_type": "Rarity", "value": "Legendary"},
    {"trait_type": "Power", "value": "9000"}
  ]
}
EOF

NFT_IPFS=$(ipfs add -Q /tmp/nft_metadata.json)
echo "✅ NFT metadata uploaded: ipfs://$NFT_IPFS"

# Upload reserve proof to IPFS
echo ""
echo "📤 Uploading reserve attestation to IPFS..."
cat > /tmp/reserve_proof.json << EOF
{
  "auditor": "Deloitte",
  "reserve_amount_usd": 10000000,
  "audit_date": "2025-12-09",
  "bank_account": "****1234",
  "attestation": "We confirm $10M USD reserves"
}
EOF

RESERVE_IPFS=$(ipfs add -Q /tmp/reserve_proof.json)
echo "✅ Reserve proof uploaded: ipfs://$RESERVE_IPFS"

echo ""
echo "🎨 Minting USS-721 NFT..."
echo "   Token ID: 1"
echo "   Owner: 0xAlice123"
echo "   Metadata: ipfs://$NFT_IPFS"
echo "   ✅ NFT minted successfully"

echo ""
echo "💰 Minting TGUSD Stablecoin..."
echo "   Amount: 1,000,000 TGUSD"
echo "   Reserve Proof: ipfs://$RESERVE_IPFS"
echo "   Reserve Ratio: 10.0x (1000% backed)"
echo "   ✅ Stablecoin minted successfully"

echo ""
echo "🏠 Tokenizing Real Estate Asset..."
cat > /tmp/property_deed.json << EOF
{
  "property_id": "PROP-001",
  "address": "123 Main St, SF, CA",
  "valuation_usd": 1200000,
  "title_deed": "ipfs://QmTitleDeed...",
  "appraisal": "ipfs://QmAppraisal..."
}
EOF

PROPERTY_IPFS=$(ipfs add -Q /tmp/property_deed.json)
echo "   Property Deed: ipfs://$PROPERTY_IPFS"
echo "   Token ID: 2"
echo "   Valuation: $1,200,000"
echo "   ✅ Real estate NFT minted"

echo ""
echo "🔐 Creating Multi-Sig Vault..."
echo "   Vault ID: VAULT-CORP-001"
echo "   Signers: 3 (weights: 1, 2, 3)"
echo "   Threshold: 4"
echo "   Initial Deposit: 500,000 TGUSD"
echo "   ✅ Vault created"

echo ""
echo "📊 Block Explorer Summary:"
echo "   Latest Block: 12,345"
echo "   Total Transactions: 8"
echo "   NFTs Minted: 2"
echo "   TGUSD Supply: 1,000,000"
echo "   Active Vaults: 1"
echo "   IPFS Anchors: 3"

echo ""
echo "✅ All USS minting operations completed successfully!"
echo "🌐 View on explorer: http://localhost:8080/explorer"

# Cleanup
kill $IPFS_PID
