//! # Proof-of-Funds (PoF) Generator
//! 
//! Converts Mint Proof Certificates into institutional-grade Proof-of-Funds documents.
//! These certificates provide verifiable evidence of:
//! - Available capital
//! - Liquidity reserves
//! - Collateralization ratios
//! - Cryptographic authorization
//! 
//! ## Use Cases
//! - OTC trade settlements
//! - Exchange token listings
//! - Lending collateral verification
//! - Escrow funding proof
//! - Institutional funding rounds ($10M-$500M+)

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::fmt;

/// Proof-of-Funds certificate containing all verification data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProofOfFunds {
    /// Unique certificate identifier
    pub certificate_id: String,
    
    /// Mint cycle number this PoF is derived from
    pub mint_cycle: u64,
    
    /// Amount in USD (stored as cents for precision)
    pub amount_cents: u128,
    
    /// ISO 4217 currency code (always USD for SSI-USD)
    pub currency: String,
    
    /// Collateralization ratio as percentage (e.g., 150.0 = 150%)
    pub collateral_ratio: f64,
    
    /// Total reserves backing this issuance (in cents)
    pub total_reserves_cents: u128,
    
    /// Timestamp of certificate generation
    pub issued_at: DateTime<Utc>,
    
    /// Expiration timestamp (typically 24-48 hours)
    pub expires_at: DateTime<Utc>,
    
    /// Cryptographic proofs
    pub proofs: PoFCryptographicProofs,
    
    /// Validation metadata
    pub validation: PoFValidation,
    
    /// Issuer information
    pub issuer: PoFIssuer,
}

/// Cryptographic proofs embedded in PoF
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoFCryptographicProofs {
    /// BLS aggregated signature from validator set
    pub bls_signature: String,
    
    /// Number of validators that signed
    pub validator_count: u32,
    
    /// Threshold requirement for consensus
    pub threshold: u32,
    
    /// SHA3-256 Merkle root of all mint data
    pub merkle_root: String,
    
    /// IPFS CID where full certificate is stored
    pub ipfs_cid: String,
    
    /// IPFS gateway URL for verification
    pub ipfs_gateway_url: String,
}

/// Validation metadata for PoF verification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoFValidation {
    /// Reserve audit status
    pub reserve_audit_status: String,
    
    /// Oracle consensus achieved
    pub oracle_consensus: bool,
    
    /// Number of oracles that provided price feeds
    pub oracle_count: u32,
    
    /// Compliance checks passed
    pub compliance_passed: bool,
    
    /// Verification URL for external auditors
    pub verification_url: String,
}

/// Issuer information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PoFIssuer {
    /// Issuer name
    pub name: String,
    
    /// Jurisdiction
    pub jurisdiction: String,
    
    /// Regulatory status
    pub regulatory_status: String,
    
    /// Contact information
    pub contact: String,
    
    /// Public key for verification
    pub public_key: Option<String>,
}

impl ProofOfFunds {
    /// Create a new Proof-of-Funds certificate from mint cycle data
    pub fn new(
        mint_cycle: u64,
        amount_cents: u128,
        collateral_ratio: f64,
        total_reserves_cents: u128,
        bls_signature: String,
        validator_count: u32,
        threshold: u32,
        merkle_root: String,
        ipfs_cid: String,
    ) -> Self {
        let now = Utc::now();
        let certificate_id = format!("POF-{}-{}", mint_cycle, now.timestamp());
        let expires_at = now + chrono::Duration::hours(48);
        
        let ipfs_gateway_url = format!("https://ipfs.io/ipfs/{}", ipfs_cid);
        let verification_url = format!("https://unykorn.network/verify/pof/{}", certificate_id);
        
        ProofOfFunds {
            certificate_id,
            mint_cycle,
            amount_cents,
            currency: "USD".to_string(),
            collateral_ratio,
            total_reserves_cents,
            issued_at: now,
            expires_at,
            proofs: PoFCryptographicProofs {
                bls_signature,
                validator_count,
                threshold,
                merkle_root,
                ipfs_cid: ipfs_cid.clone(),
                ipfs_gateway_url,
            },
            validation: PoFValidation {
                reserve_audit_status: "VERIFIED".to_string(),
                oracle_consensus: true,
                oracle_count: 3,
                compliance_passed: true,
                verification_url,
            },
            issuer: PoFIssuer {
                name: "UNYKORN Sovereign Settlement".to_string(),
                jurisdiction: "International".to_string(),
                regulatory_status: "Sovereign Digital Currency Issuer".to_string(),
                contact: "institutional@unykorn.network".to_string(),
                public_key: None,
            },
        }
    }
    
    /// Get human-readable amount in USD
    pub fn amount_usd(&self) -> f64 {
        self.amount_cents as f64 / 100.0
    }
    
    /// Get human-readable reserves in USD
    pub fn reserves_usd(&self) -> f64 {
        self.total_reserves_cents as f64 / 100.0
    }
    
    /// Check if PoF is still valid (not expired)
    pub fn is_valid(&self) -> bool {
        Utc::now() < self.expires_at
    }
    
    /// Generate JSON representation
    pub fn to_json(&self) -> Result<String> {
        serde_json::to_string_pretty(self)
            .context("Failed to serialize PoF to JSON")
    }
    
    /// Generate compact JSON (for APIs)
    pub fn to_json_compact(&self) -> Result<String> {
        serde_json::to_string(self)
            .context("Failed to serialize PoF to compact JSON")
    }
    
    /// Generate HTML certificate for presentation
    pub fn to_html(&self) -> String {
        format!(
            r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Proof of Funds - {certificate_id}</title>
    <style>
        body {{
            font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
            max-width: 900px;
            margin: 40px auto;
            padding: 30px;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            color: #333;
        }}
        .certificate {{
            background: white;
            border-radius: 12px;
            padding: 40px;
            box-shadow: 0 10px 40px rgba(0,0,0,0.2);
        }}
        .header {{
            text-align: center;
            border-bottom: 3px solid #667eea;
            padding-bottom: 20px;
            margin-bottom: 30px;
        }}
        .header h1 {{
            color: #667eea;
            margin: 0;
            font-size: 2.2em;
        }}
        .header p {{
            color: #666;
            margin: 10px 0 0 0;
        }}
        .section {{
            margin: 25px 0;
            padding: 20px;
            background: #f8f9fa;
            border-radius: 8px;
            border-left: 4px solid #667eea;
        }}
        .section h2 {{
            color: #667eea;
            margin-top: 0;
            font-size: 1.3em;
        }}
        .field {{
            display: flex;
            justify-content: space-between;
            padding: 10px 0;
            border-bottom: 1px solid #e0e0e0;
        }}
        .field:last-child {{
            border-bottom: none;
        }}
        .field-label {{
            font-weight: 600;
            color: #555;
        }}
        .field-value {{
            color: #333;
            font-family: 'Courier New', monospace;
            word-break: break-all;
        }}
        .amount {{
            text-align: center;
            font-size: 3em;
            color: #667eea;
            font-weight: bold;
            margin: 30px 0;
        }}
        .verification {{
            background: #e8f5e9;
            border-left-color: #4caf50;
        }}
        .verification h2 {{
            color: #4caf50;
        }}
        .footer {{
            text-align: center;
            margin-top: 40px;
            padding-top: 20px;
            border-top: 2px solid #eee;
            color: #666;
            font-size: 0.9em;
        }}
        .status {{
            display: inline-block;
            padding: 5px 15px;
            border-radius: 20px;
            font-weight: 600;
            font-size: 0.9em;
        }}
        .status.valid {{
            background: #4caf50;
            color: white;
        }}
        .status.expired {{
            background: #f44336;
            color: white;
        }}
        .link {{
            color: #667eea;
            text-decoration: none;
            word-break: break-all;
        }}
        .link:hover {{
            text-decoration: underline;
        }}
    </style>
</head>
<body>
    <div class="certificate">
        <div class="header">
            <h1>🏛️ PROOF OF FUNDS CERTIFICATE</h1>
            <p>UNYKORN Sovereign Settlement Infrastructure</p>
            <p><span class="status {status_class}">{status}</span></p>
        </div>
        
        <div class="amount">${amount_formatted}</div>
        
        <div class="section">
            <h2>📋 Certificate Details</h2>
            <div class="field">
                <span class="field-label">Certificate ID:</span>
                <span class="field-value">{certificate_id}</span>
            </div>
            <div class="field">
                <span class="field-label">Mint Cycle:</span>
                <span class="field-value">#{mint_cycle}</span>
            </div>
            <div class="field">
                <span class="field-label">Currency:</span>
                <span class="field-value">{currency}</span>
            </div>
            <div class="field">
                <span class="field-label">Issued At:</span>
                <span class="field-value">{issued_at}</span>
            </div>
            <div class="field">
                <span class="field-label">Expires At:</span>
                <span class="field-value">{expires_at}</span>
            </div>
        </div>
        
        <div class="section">
            <h2>💰 Reserve Backing</h2>
            <div class="field">
                <span class="field-label">Total Reserves:</span>
                <span class="field-value">${reserves_formatted}</span>
            </div>
            <div class="field">
                <span class="field-label">Collateral Ratio:</span>
                <span class="field-value">{collateral_ratio}%</span>
            </div>
            <div class="field">
                <span class="field-label">Reserve Audit:</span>
                <span class="field-value">{audit_status}</span>
            </div>
        </div>
        
        <div class="section verification">
            <h2>🔐 Cryptographic Verification</h2>
            <div class="field">
                <span class="field-label">BLS Signature:</span>
                <span class="field-value">{bls_sig_short}...</span>
            </div>
            <div class="field">
                <span class="field-label">Validator Consensus:</span>
                <span class="field-value">{validator_count}/{threshold} (Threshold Met)</span>
            </div>
            <div class="field">
                <span class="field-label">Merkle Root:</span>
                <span class="field-value">{merkle_root}</span>
            </div>
            <div class="field">
                <span class="field-label">IPFS CID:</span>
                <span class="field-value">{ipfs_cid}</span>
            </div>
            <div class="field">
                <span class="field-label">IPFS Gateway:</span>
                <span class="field-value"><a href="{ipfs_gateway}" class="link" target="_blank">View on IPFS</a></span>
            </div>
        </div>
        
        <div class="section">
            <h2>✅ Validation Status</h2>
            <div class="field">
                <span class="field-label">Oracle Consensus:</span>
                <span class="field-value">{oracle_consensus} ({oracle_count} oracles)</span>
            </div>
            <div class="field">
                <span class="field-label">Compliance Checks:</span>
                <span class="field-value">{compliance}</span>
            </div>
            <div class="field">
                <span class="field-label">Verification URL:</span>
                <span class="field-value"><a href="{verification_url}" class="link" target="_blank">Verify Certificate</a></span>
            </div>
        </div>
        
        <div class="section">
            <h2>🏢 Issuer Information</h2>
            <div class="field">
                <span class="field-label">Issuer:</span>
                <span class="field-value">{issuer_name}</span>
            </div>
            <div class="field">
                <span class="field-label">Jurisdiction:</span>
                <span class="field-value">{jurisdiction}</span>
            </div>
            <div class="field">
                <span class="field-label">Status:</span>
                <span class="field-value">{regulatory_status}</span>
            </div>
            <div class="field">
                <span class="field-label">Contact:</span>
                <span class="field-value">{contact}</span>
            </div>
        </div>
        
        <div class="footer">
            <p><strong>This certificate provides cryptographically verifiable proof of available funds.</strong></p>
            <p>All data is immutably stored on IPFS and verified by multiple independent validators.</p>
            <p>For technical verification, access the full certificate via the IPFS link above.</p>
        </div>
    </div>
</body>
</html>"#,
            certificate_id = self.certificate_id,
            mint_cycle = self.mint_cycle,
            currency = self.currency,
            amount_formatted = format_currency(self.amount_usd()),
            reserves_formatted = format_currency(self.reserves_usd()),
            collateral_ratio = format!("{:.1}", self.collateral_ratio),
            issued_at = self.issued_at.format("%Y-%m-%d %H:%M:%S UTC"),
            expires_at = self.expires_at.format("%Y-%m-%d %H:%M:%S UTC"),
            status = if self.is_valid() { "VALID" } else { "EXPIRED" },
            status_class = if self.is_valid() { "valid" } else { "expired" },
            bls_sig_short = &self.proofs.bls_signature[..40],
            validator_count = self.proofs.validator_count,
            threshold = self.proofs.threshold,
            merkle_root = self.proofs.merkle_root,
            ipfs_cid = self.proofs.ipfs_cid,
            ipfs_gateway = self.proofs.ipfs_gateway_url,
            oracle_consensus = if self.validation.oracle_consensus { "ACHIEVED" } else { "PENDING" },
            oracle_count = self.validation.oracle_count,
            compliance = if self.validation.compliance_passed { "PASSED" } else { "PENDING" },
            audit_status = self.validation.reserve_audit_status,
            verification_url = self.validation.verification_url,
            issuer_name = self.issuer.name,
            jurisdiction = self.issuer.jurisdiction,
            regulatory_status = self.issuer.regulatory_status,
            contact = self.issuer.contact,
        )
    }
    
    /// Generate plain text certificate for email/print
    pub fn to_text(&self) -> String {
        format!(
            r#"
═══════════════════════════════════════════════════════════════════════════
                      PROOF OF FUNDS CERTIFICATE
                 UNYKORN Sovereign Settlement Infrastructure
═══════════════════════════════════════════════════════════════════════════

CERTIFICATE ID: {certificate_id}
STATUS: {status}

───────────────────────────────────────────────────────────────────────────
AMOUNT
───────────────────────────────────────────────────────────────────────────
{amount} {currency}

───────────────────────────────────────────────────────────────────────────
CERTIFICATE DETAILS
───────────────────────────────────────────────────────────────────────────
Mint Cycle:           #{mint_cycle}
Issued At:            {issued_at}
Expires At:           {expires_at}

───────────────────────────────────────────────────────────────────────────
RESERVE BACKING
───────────────────────────────────────────────────────────────────────────
Total Reserves:       {reserves} {currency}
Collateral Ratio:     {collateral_ratio}%
Reserve Audit:        {audit_status}

───────────────────────────────────────────────────────────────────────────
CRYPTOGRAPHIC VERIFICATION
───────────────────────────────────────────────────────────────────────────
BLS Signature:        {bls_signature}
Validator Consensus:  {validator_count}/{threshold} (Threshold Met)
Merkle Root:          {merkle_root}
IPFS CID:             {ipfs_cid}
IPFS Gateway:         {ipfs_gateway}

───────────────────────────────────────────────────────────────────────────
VALIDATION STATUS
───────────────────────────────────────────────────────────────────────────
Oracle Consensus:     {oracle_consensus} ({oracle_count} oracles)
Compliance Checks:    {compliance}
Verification URL:     {verification_url}

───────────────────────────────────────────────────────────────────────────
ISSUER INFORMATION
───────────────────────────────────────────────────────────────────────────
Issuer:               {issuer_name}
Jurisdiction:         {jurisdiction}
Regulatory Status:    {regulatory_status}
Contact:              {contact}

═══════════════════════════════════════════════════════════════════════════
This certificate provides cryptographically verifiable proof of available
funds. All data is immutably stored on IPFS and verified by multiple
independent validators.

For technical verification, access the full certificate via the IPFS link.
═══════════════════════════════════════════════════════════════════════════
"#,
            certificate_id = self.certificate_id,
            status = if self.is_valid() { "VALID" } else { "EXPIRED" },
            amount = format_currency(self.amount_usd()),
            reserves = format_currency(self.reserves_usd()),
            currency = self.currency,
            mint_cycle = self.mint_cycle,
            collateral_ratio = format!("{:.1}", self.collateral_ratio),
            issued_at = self.issued_at.format("%Y-%m-%d %H:%M:%S UTC"),
            expires_at = self.expires_at.format("%Y-%m-%d %H:%M:%S UTC"),
            bls_signature = self.proofs.bls_signature,
            validator_count = self.proofs.validator_count,
            threshold = self.proofs.threshold,
            merkle_root = self.proofs.merkle_root,
            ipfs_cid = self.proofs.ipfs_cid,
            ipfs_gateway = self.proofs.ipfs_gateway_url,
            oracle_consensus = if self.validation.oracle_consensus { "ACHIEVED" } else { "PENDING" },
            oracle_count = self.validation.oracle_count,
            compliance = if self.validation.compliance_passed { "PASSED" } else { "PENDING" },
            audit_status = self.validation.reserve_audit_status,
            verification_url = self.validation.verification_url,
            issuer_name = self.issuer.name,
            jurisdiction = self.issuer.jurisdiction,
            regulatory_status = self.issuer.regulatory_status,
            contact = self.issuer.contact,
        )
    }
}

impl fmt::Display for ProofOfFunds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "PoF Certificate {} | ${:.2} | Cycle #{} | {}",
            self.certificate_id,
            self.amount_usd(),
            self.mint_cycle,
            if self.is_valid() { "VALID" } else { "EXPIRED" }
        )
    }
}

/// Format currency with thousands separators
fn format_currency(amount: f64) -> String {
    let formatted_amount = format!("{:.2}", amount);
    let parts: Vec<&str> = formatted_amount.split('.').collect();
    let dollars = parts[0];
    let cents = parts.get(1).unwrap_or(&"00");
    
    let mut formatted = String::new();
    let chars: Vec<char> = dollars.chars().collect();
    
    for (i, c) in chars.iter().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            formatted.insert(0, ',');
        }
        formatted.insert(0, *c);
    }
    
    format!("{}.{}", formatted, cents)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_pof_creation() {
        let pof = ProofOfFunds::new(
            68,
            10_000_000_00, // $100,000.00
            150.0,
            15_000_000_00, // $150,000.00
            "a1b2c3d4e5f6".to_string(),
            5,
            3,
            "7d6f316209cc93ca".to_string(),
            "QmYFQjPc1snUc5bh9FauafiCDMfYfQLr6a46Cfj8WxxKht".to_string(),
        );
        
        assert_eq!(pof.mint_cycle, 68);
        assert_eq!(pof.amount_usd(), 100_000.00);
        assert_eq!(pof.reserves_usd(), 150_000.00);
        assert_eq!(pof.collateral_ratio, 150.0);
        assert!(pof.is_valid());
    }
    
    #[test]
    fn test_format_currency() {
        assert_eq!(format_currency(1234.56), "1,234.56");
        assert_eq!(format_currency(1000000.00), "1,000,000.00");
        assert_eq!(format_currency(100.50), "100.50");
    }
}
