# OPTIMA × UNYKORN – CRYPTOECONOMIC CREDIT FACILITY TERM SHEET
## Draft v1.0 – For Discussion Only

**Parties**

- **Borrower / Operator:**  
  Unykorn Global Finance (Kevan Burns), operator of the Unykorn sovereign infrastructure and D1N2 monetary engine.

- **Collateral Provider / Strategic Partner:**  
  Optima Global Financial (Houston), represented by Ahmad, provider of physical and financial collateral (gems, instruments, business equity).

- **Lender / Investor:**  
  To be determined (family office, private credit fund, structured note buyer).

---

## 1. Facility Overview

**Type:**  
Asset-backed revolving **credit facility / bridge line**, anchored on:

1. **Optima physical & financial collateral** (Collateral Pools A/B/C).  
2. **D1N2 Certificate Engine** (cryptographically verifiable issuance log).  
3. **Unykorn SSI-USD monetary framework** (overcollateralized settlement token).

**Purpose of Proceeds:**  

- Stand up the Unykorn D1N2 infrastructure at production scale:
  - Validator operations, infrastructure, and compute.
  - PoF & D1N2 certificate issuance, collateral integration.
  - SSI-USD stablecoin launch and early liquidity.
- Monetize Optima collateral via:
  - Proof-of-funds products.
  - Structured note / Sukuk issuance.
  - RWA-backed stablecoin issuance.

---

## 2. Facility Size & Tenor

- **Initial Facility Size:**  
  USD **$500,000 – $2,000,000** (negotiable band, target Christmas 2025).

- **Tenor:**  
  24–36 months, with:
  - 6–12 month interest-only period, then
  - Amortization tied to realized cashflows from:
    - PoF sales,
    - SSI-USD fees,
    - Structured products.

- **Currency:**  
  USD (cash) and/or USD stablecoins (USDC / USDT / SSI-USD once live).

---

## 3. Collateral Structure

Collateral is organized into **Pools**, as per the D1N2 Spec:

### **Pool A – Gems & Jewelry (Ahmad / Optima)**
- GIA-certified stones, high-value pieces.
- Independent appraisals, IPFS-anchored documentation.
- Haircut `H_A` (e.g. 0.50–0.65).

### **Pool B – Financial Instruments**
- Cheques, PoF instruments, promissory notes, structured paper.
- Bank verification and/or legal opinions.
- Haircut `H_B` (e.g. 0.40–0.70).

### **Pool C – Business Equity & Projects**
- Equity interests and project valuations (e.g., operating businesses, real estate projects).
- Third-party valuations (e.g., Marcus & Millichap style appraisals).
- Haircut `H_C` (e.g. 0.30–0.60).

### **Pool D – On-chain Assets**
- BTC, ETH, TGUSD, FTHS and other tokenized assets parked under Unykorn vaults.
- Haircut `H_D` (e.g. 0.70–0.90 depending on asset).

### **Pool E – Carbon & Energy Credits**
- Tokenized or verifiable carbon instruments.
- Haircut `H_E` depending on registry and liquidity.

**Effective Collateral Value:**

As per spec:

> `C_total = Σ_k (V_k * H_k)`  

where `V_k` is nominal USD value of pool k and `H_k` its haircut.

Lender holds a **first-priority security interest** on:

- The relevant Optima collateral pools, and
- The cashflows from the D1N2 / SSI-USD engine (as defined below).

---

## 4. D1N2 & SSI-USD Economics (Link to Facility)

### **D1N2 Engine:**

- Live minting engine produces $100,000 cycles with:
  - 5-of-5 BLS validator signatures,
  - SHA3-256 Merkle roots,
  - IPFS-anchored certificates,
  - Full SQL history.

### **SSI-USD Issuance Constraints:**

- **Target Reserve Ratio:** `R_target = 120%`  
- **Minimum Reserve Ratio:** `R_min = 105%`  

At all times:

> `R_actual = C_total / SSI_total_supply ≥ 105%`

### **Covenants:**

- **Hard covenant:**  
  Unykorn must maintain `R_actual ≥ 110%`.  
  If `R_actual` approaches 105%, **automatic lockdown**:
  - No further SSI-USD issuance.
  - Lender informed via event / report.

- **Reporting covenant:**  
  Monthly delivery of:
  - D1N2 certificate log summary.
  - Collateral pool values and haircuts.
  - Current SSI-USD supply and reserve ratio.
  - Stability Index, Proof Density metrics.

---

## 5. Cashflows & Lender Compensation

### **5.1 Base Interest**

- **Base Coupon:**  
  10–16% per annum (band to be finalized) on drawn capital.
- **Payment Frequency:**  
  Monthly or quarterly, in USD or stablecoins.

### **5.2 Performance Participation (Optional Upside Leg)**

Lender may elect upside in one or more of:

1. **Revenue Share:**  
   - X% of net SSI-USD protocol fees (mint, transfer, redemption) during facility life.

2. **USS Allocation:**  
   - Y% of USS distributed to DAO / treasury wallet during facility life.
   - Vesting/lockup terms to be negotiated.

3. **Equity / Token Warrants:**  
   - Option to purchase equity or governance tokens in a future Unykorn raise at a discount.

Exact X, Y to be negotiated depending on coupon level.

---

## 6. Risk Controls & Governance

### **On-chain / Systemic:**

- AI Risk Agent enforcing:
  - Minting modes (Normal / Conservative / Lockdown).
  - Automatic reduction or halt of issuance when reserve ratios or Stability Index breach thresholds.

- Collateral Registry with:
  - IPFS-anchored appraisals and legal docs.
  - Per-pool and per-asset haircuts.
  - Versioned history of changes.

### **Off-chain / Legal:**

- Formal security agreements over Optima collateral.  
- Pledges or assignments of:
  - Related insurance,
  - Escrow rights,
  - Banked instruments where applicable.

- Right for lender to:
  - Audit appraisals,
  - Inspect records,
  - Appoint a security agent / trustee.

---

## 7. Use of Proceeds & Build Milestones

### **Use of Proceeds (Illustrative):**

- 30–40%: Infrastructure (validators, servers, storage, bandwidth).  
- 20–30%: Legal, compliance, structuring work.  
- 20–30%: Liquidity provisioning for SSI-USD markets and early PoF products.  
- Remainder: Working capital, business development, contingency.

### **Milestone Targets (Illustrative):**

**Month 1–3:**
- D1N2 engine audited & operational with real collateral wired.
- SSI-USD contract deployed & live in limited circulation.
- First PoF products (certificates, structured attestations) sold.

**Month 3–9:**
- $X million in cumulative PoF / SSI-USD volume.
- At least one structured instrument / Sukuk pilot.
- Compute market (USS-COMPUTE) online with external customers.

**Month 9–24+:**
- Expansion of collateral pools.
- Secondary markets for SSI-USD and related instruments.
- Optional refinancing / takeout with larger facility.

---

## 8. Events of Default (Illustrative)

- Failure to pay interest or principal beyond agreed cure period.  
- Material misrepresentation of collateral.  
- Reserve ratio sustained below `R_min` without corrective measures.  
- Unauthorized disposition or encumbrance of pledged collateral.  
- Insolvency or bankruptcy events of core operating entity.

Upon default, lender may:

- Enforce on pledged collateral (per legal docs).  
- Step into cashflow rights on protocol fees and D1N2 revenue.  
- Trigger agreed unwind of facility.

---

## 9. Documentation

Definitive documentation to include:

- Credit Agreement  
- Security Agreement(s) over Optima collateral  
- Intercreditor / agency documents (if any)  
- Collateral Registry Protocol Summary (D1N2 Spec)  
- SSI-USD Smart Contract Summary & Audit Reports  
- Jurisdiction-specific legal opinions

---

## 10. Partnership Structure (Optima + Unykorn)

As outlined in strategic partner memo:

### **Recommended Structure: 50/50 Partnership**
- Optima provides collateral access (Pools A/B/C)
- Unykorn provides technology infrastructure (D1N2 engine, SSI-USD)
- Joint venture: "Optima-UNYKORN Capital Partners"
- Revenue split negotiable based on actual capital contribution

### **Alternative Structures Available:**
- Asset-weighted split (e.g., 70/30 based on collateral vs tech value)
- Equity-for-collateral (Optima receives 20-40% UNYKORN equity)
- Service fee model (1-3% fee for asset use, minimal partnership)

---

## 11. Timeline & Next Steps

### **Immediate Actions (Week 1):**
- Optima provides asset inventory (gems, instruments, equity)
- Unykorn completes D1N2 Phase 1 implementation (database schema)
- Both parties review and negotiate partnership structure

### **Near-term (Weeks 2-3):**
- Finalize collateral documentation (appraisals, legal opinions)
- Complete PoF certificate generation system
- Identify target lenders (3-5 institutions)

### **Target Closing:**
- **December 25, 2025** (before Christmas)
- Funded by December 27, 2025

---

## 12. Non-Binding

This term sheet is for **discussion purposes only**, non-binding, and subject to:

- Full due diligence on collateral and infrastructure.  
- Legal, tax, and regulatory review.  
- Final approval by lender's investment committee.
- Execution of definitive documentation.

---

**Contact:**

**Unykorn:**  
Kevan Burns  
[Contact details]

**Optima:**  
Ahmad, CEO  
Optima Global Financial  
Houston, TX  
[Contact details]

---

**Date:** December 9, 2025  
**Version:** 1.0 - Draft for Discussion
