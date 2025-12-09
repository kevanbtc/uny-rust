# UNYKORN PROOF-OF-FUNDS CERTIFICATE
## D1N2 Cryptographic Reserve Instrument

---

### CERTIFICATE DETAILS

**Certificate ID:** `{CERTIFICATE_UUID}`  
**Series:** SSI-USD v1.0  
**Issue Date:** `{TIMESTAMP}`  
**Expiration:** `{EXPIRATION_TIMESTAMP}` (48 hours)

**Amount:** `${AMOUNT_USD}`  
**Cycle Number:** `{CYCLE_NUMBER}`

---

### CRYPTOGRAPHIC PROOFS

**IPFS CID:** `{IPFS_CID}`  
**IPFS Gateway:** `https://ipfs.io/ipfs/{IPFS_CID}`

**Merkle Root:** `{MERKLE_ROOT}`  
**BLS Aggregate Signature:** `{BLS_SIGNATURE}`

**Policy Hash:** `{POLICY_HASH}`  
**Engine Version:** `UNYKORN-CRYPTOECONOMIC-ENGINE-SPEC-v1.0`

---

### COLLATERAL BACKING

**Total Collateral Value:** `${COLLATERAL_USD}`  
**Collateral Mix:**
- Pool A (Gems & Jewelry): `${POOL_A_USD}` (Haircut: 60%)
- Pool B (Financial Instruments): `${POOL_B_USD}` (Haircut: 55%)
- Pool C (Business Equity): `${POOL_C_USD}` (Haircut: 45%)
- Pool D (On-Chain Assets): `${POOL_D_USD}` (Haircut: 80-95%)

**Effective Collateral:** `${EFFECTIVE_COLLATERAL_USD}`  
**Reserve Ratio:** `{RESERVE_RATIO}%`

**Status:** {GREEN/AMBER/RED}
- ✅ GREEN: Reserve ratio ≥ 125%
- ⚠️ AMBER: Reserve ratio 110-125%
- 🔴 RED: Reserve ratio < 110%

---

### VALIDATION PROOFS

**BLS Validator Quorum:** 5-of-5 signatures verified  
**Validators:**
1. Validator 1: `{VALIDATOR_1_PUBKEY}`
2. Validator 2: `{VALIDATOR_2_PUBKEY}`
3. Validator 3: `{VALIDATOR_3_PUBKEY}`
4. Validator 4: `{VALIDATOR_4_PUBKEY}`
5. Validator 5: `{VALIDATOR_5_PUBKEY}`

**Merkle Tree Verification:**
- Certificate fields hashed via SHA3-256
- Root matches on-chain anchor: `{ON_CHAIN_TX_HASH}`

---

### ON-CHAIN ANCHOR

**Blockchain:** Polygon (EVM-compatible)  
**Contract Address:** `{SSI_USD_CONTRACT_ADDRESS}`  
**Token Minted:** `{TOKEN_AMOUNT}` SSI-USD  
**Holder Address:** `{TREASURY_ADDRESS}`  
**Transaction Hash:** `{MINT_TX_HASH}`

**Etherscan Link:** `https://polygonscan.com/tx/{MINT_TX_HASH}`

---

### WORK & ENERGY METRICS

**Compute Work Units:** `{WORK_UNITS} WVU`  
**Energy Consumed:** `{ENERGY_KWH} kWh`  
**Carbon Baseline:** `{CO2_BASELINE_KG} kg CO₂`  
**Carbon Actual:** `{CO2_ACTUAL_KG} kg CO₂`  
**Carbon Avoided:** `{CARBON_AVOIDED_KG} kg CO₂` (`{CARBON_UNITS_TCO2E} tCO₂e`)

**USS Block Rewards:** `{USS_MINTED}` USS (2% of mint cycle)  
**USS-COMPUTE Minted:** `{USS_COMPUTE_MINTED}` tokens

---

### INDEPENDENT VERIFICATION

**How to verify this certificate independently:**

1. **Check IPFS immutability:**
   - Open: `https://ipfs.io/ipfs/{IPFS_CID}`
   - Verify JSON content matches this certificate

2. **Check on-chain token:**
   - Open: `https://polygonscan.com/tx/{MINT_TX_HASH}`
   - Verify token mint amount matches certificate amount
   - Verify mint timestamp matches certificate timestamp

3. **Check BLS signatures:**
   - Download certificate JSON from IPFS
   - Verify BLS aggregate signature against 5 validator public keys
   - Signature verification tool: `{VERIFICATION_TOOL_URL}`

4. **Check Merkle proof:**
   - Recompute SHA3-256 hash of certificate fields
   - Verify root matches `{MERKLE_ROOT}`

5. **Check collateral registry:**
   - Query: `https://api.unykorn.com/collateral-registry/{CYCLE_NUMBER}`
   - Verify collateral pool allocations match certificate

---

### COMPLIANCE & DISCLAIMERS

**Legal Entity:** Unykorn Global Finance LLC (Georgia, USA)  
**Partner Entity:** Optima Global Financial (Houston, TX)

**Regulatory Status:**
- This is NOT a regulated security or bank deposit
- This is NOT FDIC insured
- This is an internal reserve representation for:
  - Bridge facility backing
  - Credit enhancement
  - Private OTC transactions
  - Structured credit instruments

**Use Cases:**
- ✅ Proof-of-funds for private deals
- ✅ Collateral for bridge loans
- ✅ Backing for structured notes
- ✅ Internal credit accounting
- ❌ NOT for consumer deposits
- ❌ NOT for public securities offerings (unless registered)

**Jurisdiction:** U.S. federal and state law (Georgia primary)

---

### RISK AGENT STATUS

**AI Risk Governor Mode:** `{MINTING_MODE}`
- Normal: Full issuance capacity
- Conservative: Reduced issuance (50%)
- Lockdown: No new issuance

**Stability Index:** `{STABILITY_INDEX}/100`  
**Proof Density:** `{PROOF_DENSITY_BYTES_PER_USD}` bytes per USD

---

### ISSUER CERTIFICATION

This certificate is issued by the Unykorn D1N2 cryptographic issuance engine under the authority of:

**Unykorn Global Finance LLC**  
Kevan Burns, Principal  
[Contact details]

**Digital Signature (PGP):**
```
{PGP_SIGNATURE_BLOCK}
```

**Countersigned by (Collateral Provider):**

**Optima Global Financial**  
Ahmad, CEO  
Houston, TX  
[Contact details]

```
{OPTIMA_PGP_SIGNATURE_BLOCK}
```

---

### AUDIT TRAIL

**Database Record:** `postgresql://unykorn-db/mint_cycles/{CYCLE_NUMBER}`  
**IPFS Pinset:** `{IPFS_PINSET_ID}`  
**Backup Locations:**
- IPFS cluster: 3 replicas
- PostgreSQL: Primary + standby
- Archive: S3-compatible cold storage

**Previous Certificate:** Cycle `{CYCLE_NUMBER - 1}` (CID: `{PREV_CID}`)  
**Next Certificate:** Cycle `{CYCLE_NUMBER + 1}` (CID: `{NEXT_CID}` or "Pending")

---

### CONTACT & SUPPORT

**Technical Verification:** support@unykorn.com  
**Business Inquiries:** partnerships@unykorn.com  
**API Access:** https://api.unykorn.com/v1/pof

**Documentation:**
- Cryptoeconomic Engine Spec: `UNYKORN-CRYPTOECONOMIC-ENGINE-SPEC-v1.0.md`
- Collateral Policy: `COLLATERAL-POLICY-v1.0.json`
- Term Sheet: `OPTIMA-UNYKORN-TERM-SHEET.md`

---

**Certificate Generated:** `{GENERATION_TIMESTAMP}`  
**Version:** D1N2-v1.0  
**Format:** Markdown (convertible to PDF via Pandoc)

---

*This certificate is cryptographically verifiable and independently auditable. All proofs are publicly accessible via IPFS and blockchain explorers.*
