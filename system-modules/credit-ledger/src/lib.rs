use anyhow::{anyhow, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::HashMap;
use tracing::{info, warn};

/// HandshakeCredits ledger entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditBalance {
    pub owner: String,
    pub total_credits: u128,       // Total credits owned
    pub consumed_credits: u128,    // Credits consumed via services
    pub available_credits: u128,   // Total - consumed
    pub purchase_date: i64,        // Unix timestamp of purchase
    pub conversion_eligible_at: i64, // Unix timestamp (purchase + 18 months)
    pub converted_to_hsk: bool,    // Has user converted to HSK token?
    pub last_updated: i64,
}

/// Credit transaction types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CreditTxType {
    Purchase,       // User bought credits
    Consumption,    // Credits consumed by service
    Refund,         // Credits refunded
    Conversion,     // Credits converted to HSK token
    AdminMint,      // Admin minted credits
}

/// Credit transaction log
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditTransaction {
    pub tx_id: u64,
    pub owner: String,
    pub tx_type: CreditTxType,
    pub amount_credits: u128,
    pub service: Option<String>,  // Which service consumed (notary, ip, pof, etc)
    pub reference_id: Option<String>, // External ID (Stripe, USDC tx, etc)
    pub metadata_json: String,
    pub timestamp: i64,
}

/// Credit pricing tiers (for dynamic pricing)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditTier {
    pub tier_name: String,
    pub min_purchase_usd: u64,     // Minimum $5,000
    pub max_purchase_usd: u64,     // Maximum $100,000
    pub credits_per_cent: u64,     // 1 credit = $0.01
    pub bonus_percent: u64,        // Bonus credits (e.g., 5% bonus for $50K+)
}

/// Credit consumption rates for services
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceRate {
    pub service_name: String,
    pub base_cost_credits: u128,
    pub variable_cost_per_unit: u128, // e.g., per MB, per signer, etc.
}

/// HandshakeCredits Ledger Engine
pub struct CreditLedger {
    next_tx_id: u64,
    balances: HashMap<String, CreditBalance>,
    transactions: Vec<CreditTransaction>,
}

impl CreditLedger {
    pub fn new() -> Self {
        Self {
            next_tx_id: 1,
            balances: HashMap::new(),
            transactions: Vec::new(),
        }
    }

    /// Purchase credits (called by Stripe/USDC payment processor)
    pub fn purchase_credits(
        &mut self,
        owner: &str,
        amount_usd: u64,
        payment_reference: &str,
        metadata: &str,
    ) -> Result<(u128, i64)> {
        // Validate purchase amount
        if amount_usd < 5000 {
            return Err(anyhow!("Minimum purchase is $5,000"));
        }
        if amount_usd > 100000 {
            return Err(anyhow!("Maximum purchase is $100,000"));
        }

        // Calculate credits (1 credit = $0.01, so $5K = 500K credits)
        let base_credits = (amount_usd as u128) * 100;

        // Bonus tiers
        let bonus_credits = match amount_usd {
            50000..=100000 => base_credits / 10,  // 10% bonus for $50K+
            25000..=49999 => base_credits / 20,   // 5% bonus for $25K+
            _ => 0,
        };

        let total_credits = base_credits + bonus_credits;
        let now = Utc::now().timestamp();
        let conversion_eligible_at = now + (548 * 24 * 60 * 60); // 18 months (548 days)

        // Create or update balance
        let balance = self.balances.entry(owner.to_string()).or_insert(CreditBalance {
            owner: owner.to_string(),
            total_credits: 0,
            consumed_credits: 0,
            available_credits: 0,
            purchase_date: now,
            conversion_eligible_at,
            converted_to_hsk: false,
            last_updated: now,
        });

        balance.total_credits += total_credits;
        balance.available_credits += total_credits;
        balance.last_updated = now;

        // Log transaction
        let tx = CreditTransaction {
            tx_id: self.next_tx_id,
            owner: owner.to_string(),
            tx_type: CreditTxType::Purchase,
            amount_credits: total_credits,
            service: None,
            reference_id: Some(payment_reference.to_string()),
            metadata_json: metadata.to_string(),
            timestamp: now,
        };
        self.transactions.push(tx);
        self.next_tx_id += 1;

        info!(
            "✅ {} purchased {} credits (${} USD) - eligible for conversion at {}",
            owner, total_credits, amount_usd, conversion_eligible_at
        );

        Ok((total_credits, conversion_eligible_at))
    }

    /// Consume credits (called by notary, IP registrar, PoF engine, etc.)
    pub fn consume_credits(
        &mut self,
        owner: &str,
        amount: u128,
        service: &str,
        reference_id: &str,
        metadata: &str,
    ) -> Result<u128> {
        let balance = self
            .balances
            .get_mut(owner)
            .ok_or_else(|| anyhow!("No credit balance found for {}", owner))?;

        if balance.available_credits < amount {
            return Err(anyhow!(
                "Insufficient credits: available={}, required={}",
                balance.available_credits,
                amount
            ));
        }

        balance.consumed_credits += amount;
        balance.available_credits -= amount;
        balance.last_updated = Utc::now().timestamp();

        // Log transaction
        let tx = CreditTransaction {
            tx_id: self.next_tx_id,
            owner: owner.to_string(),
            tx_type: CreditTxType::Consumption,
            amount_credits: amount,
            service: Some(service.to_string()),
            reference_id: Some(reference_id.to_string()),
            metadata_json: metadata.to_string(),
            timestamp: Utc::now().timestamp(),
        };
        self.transactions.push(tx);
        self.next_tx_id += 1;

        info!(
            "💸 {} consumed {} credits for {} (ref: {})",
            owner, amount, service, reference_id
        );

        Ok(balance.available_credits)
    }

    /// Check if credits are eligible for HSK conversion (18+ months)
    pub fn check_conversion_eligibility(&self, owner: &str) -> Result<bool> {
        let balance = self
            .balances
            .get(owner)
            .ok_or_else(|| anyhow!("No balance found"))?;

        if balance.converted_to_hsk {
            return Ok(false); // Already converted
        }

        let now = Utc::now().timestamp();
        Ok(now >= balance.conversion_eligible_at && balance.available_credits > 0)
    }

    /// Convert credits to HSK token (user-initiated after 18 months)
    pub fn convert_to_hsk(
        &mut self,
        owner: &str,
        hsk_price_usd: f64, // Oracle price of HSK token
    ) -> Result<(u128, u128)> {
        let balance = self
            .balances
            .get_mut(owner)
            .ok_or_else(|| anyhow!("No balance found"))?;

        if balance.converted_to_hsk {
            return Err(anyhow!("Credits already converted"));
        }

        let now = Utc::now().timestamp();
        if now < balance.conversion_eligible_at {
            let days_remaining = (balance.conversion_eligible_at - now) / 86400;
            return Err(anyhow!(
                "Credits not eligible for conversion yet ({} days remaining)",
                days_remaining
            ));
        }

        if balance.available_credits == 0 {
            return Err(anyhow!("No available credits to convert"));
        }

        // Calculate HSK tokens
        // 1 credit = $0.01, so total USD value = available_credits / 100
        let total_value_usd = (balance.available_credits as f64) / 100.0;
        let hsk_tokens = ((total_value_usd / hsk_price_usd) * 1e18) as u128; // Convert to wei

        balance.converted_to_hsk = true;
        balance.last_updated = now;

        // Log transaction
        let tx = CreditTransaction {
            tx_id: self.next_tx_id,
            owner: owner.to_string(),
            tx_type: CreditTxType::Conversion,
            amount_credits: balance.available_credits,
            service: Some("HSK_CONVERSION".to_string()),
            reference_id: None,
            metadata_json: format!(
                r#"{{"hsk_tokens": {}, "hsk_price_usd": {}, "credits_converted": {}}}"#,
                hsk_tokens, hsk_price_usd, balance.available_credits
            ),
            timestamp: now,
        };
        self.transactions.push(tx);
        self.next_tx_id += 1;

        info!(
            "🎯 {} converted {} credits to {} HSK tokens (${}/HSK)",
            owner, balance.available_credits, hsk_tokens, hsk_price_usd
        );

        Ok((balance.available_credits, hsk_tokens))
    }

    /// Get balance for owner
    pub fn get_balance(&self, owner: &str) -> Option<&CreditBalance> {
        self.balances.get(owner)
    }

    /// List transactions for owner
    pub fn get_transactions(&self, owner: &str) -> Vec<&CreditTransaction> {
        self.transactions
            .iter()
            .filter(|tx| tx.owner == owner)
            .collect()
    }

    /// Admin mint (for testing, bonuses, partnerships)
    pub fn admin_mint(&mut self, owner: &str, amount: u128, reason: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        let conversion_eligible_at = now + (548 * 24 * 60 * 60);

        let balance = self.balances.entry(owner.to_string()).or_insert(CreditBalance {
            owner: owner.to_string(),
            total_credits: 0,
            consumed_credits: 0,
            available_credits: 0,
            purchase_date: now,
            conversion_eligible_at,
            converted_to_hsk: false,
            last_updated: now,
        });

        balance.total_credits += amount;
        balance.available_credits += amount;
        balance.last_updated = now;

        let tx = CreditTransaction {
            tx_id: self.next_tx_id,
            owner: owner.to_string(),
            tx_type: CreditTxType::AdminMint,
            amount_credits: amount,
            service: Some("ADMIN".to_string()),
            reference_id: None,
            metadata_json: format!(r#"{{"reason": "{}"}}"#, reason),
            timestamp: now,
        };
        self.transactions.push(tx);
        self.next_tx_id += 1;

        warn!("⚠️ ADMIN MINT: {} credits to {} (reason: {})", amount, owner, reason);

        Ok(())
    }

    // === DATABASE PERSISTENCE ===

    pub async fn save_balance(&self, pool: &PgPool, balance: &CreditBalance) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO credit_balances 
            (owner, total_credits, consumed_credits, available_credits, purchase_date, conversion_eligible_at, converted_to_hsk, last_updated)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            ON CONFLICT (owner) DO UPDATE SET
                total_credits = $2,
                consumed_credits = $3,
                available_credits = $4,
                conversion_eligible_at = $6,
                converted_to_hsk = $7,
                last_updated = $8
            "#
        )
        .bind(&balance.owner)
        .bind(balance.total_credits.to_string())
        .bind(balance.consumed_credits.to_string())
        .bind(balance.available_credits.to_string())
        .bind(balance.purchase_date)
        .bind(balance.conversion_eligible_at)
        .bind(balance.converted_to_hsk)
        .bind(balance.last_updated)
        .execute(pool)
        .await?;

        Ok(())
    }

    pub async fn load_balance(pool: &PgPool, owner: &str) -> Result<Option<CreditBalance>> {
        let row: Option<(String, String, String, String, i64, i64, bool, i64)> = sqlx::query_as(
            r#"
            SELECT owner, total_credits, consumed_credits, available_credits, 
                   purchase_date, conversion_eligible_at, converted_to_hsk, last_updated
            FROM credit_balances
            WHERE owner = $1
            "#,
        )
        .bind(owner)
        .fetch_optional(pool)
        .await?;

        if let Some((owner, total, consumed, available, purchase_date, eligible_at, converted, updated)) = row {
            Ok(Some(CreditBalance {
                owner,
                total_credits: total.parse()?,
                consumed_credits: consumed.parse()?,
                available_credits: available.parse()?,
                purchase_date,
                conversion_eligible_at: eligible_at,
                converted_to_hsk: converted,
                last_updated: updated,
            }))
        } else {
            Ok(None)
        }
    }

    pub async fn save_transaction(&self, pool: &PgPool, tx: &CreditTransaction) -> Result<()> {
        let tx_type_str = match tx.tx_type {
            CreditTxType::Purchase => "Purchase",
            CreditTxType::Consumption => "Consumption",
            CreditTxType::Refund => "Refund",
            CreditTxType::Conversion => "Conversion",
            CreditTxType::AdminMint => "AdminMint",
        };

        sqlx::query(
            r#"
            INSERT INTO credit_transactions 
            (tx_id, owner, tx_type, amount_credits, service, reference_id, metadata_json, timestamp)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
            "#
        )
        .bind(tx.tx_id as i64)
        .bind(&tx.owner)
        .bind(tx_type_str)
        .bind(tx.amount_credits.to_string())
        .bind(&tx.service)
        .bind(&tx.reference_id)
        .bind(&tx.metadata_json)
        .bind(tx.timestamp)
        .execute(pool)
        .await?;

        Ok(())
    }
}

impl Default for CreditLedger {
    fn default() -> Self {
        Self::new()
    }
}

// === CREDIT PRICING & SERVICE RATES ===

/// Get standard credit tiers
pub fn get_credit_tiers() -> Vec<CreditTier> {
    vec![
        CreditTier {
            tier_name: "Startup".to_string(),
            min_purchase_usd: 5000,
            max_purchase_usd: 9999,
            credits_per_cent: 1,
            bonus_percent: 0,
        },
        CreditTier {
            tier_name: "Growth".to_string(),
            min_purchase_usd: 10000,
            max_purchase_usd: 24999,
            credits_per_cent: 1,
            bonus_percent: 0,
        },
        CreditTier {
            tier_name: "Scale".to_string(),
            min_purchase_usd: 25000,
            max_purchase_usd: 49999,
            credits_per_cent: 1,
            bonus_percent: 5,
        },
        CreditTier {
            tier_name: "Enterprise".to_string(),
            min_purchase_usd: 50000,
            max_purchase_usd: 100000,
            credits_per_cent: 1,
            bonus_percent: 10,
        },
    ]
}

/// Get service credit rates
pub fn get_service_rates() -> HashMap<String, ServiceRate> {
    let mut rates = HashMap::new();

    rates.insert(
        "notary_basic".to_string(),
        ServiceRate {
            service_name: "Notary Certificate (Basic)".to_string(),
            base_cost_credits: 900, // $9
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "notary_enterprise".to_string(),
        ServiceRate {
            service_name: "Notary Certificate (Enterprise)".to_string(),
            base_cost_credits: 9900, // $99
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "ip_basic".to_string(),
        ServiceRate {
            service_name: "IP Registration (Basic)".to_string(),
            base_cost_credits: 999, // $9.99
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "ip_standard".to_string(),
        ServiceRate {
            service_name: "IP Registration (Standard)".to_string(),
            base_cost_credits: 4900, // $49
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "ip_premium".to_string(),
        ServiceRate {
            service_name: "IP Registration (Premium)".to_string(),
            base_cost_credits: 19900, // $199
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "pof_basic".to_string(),
        ServiceRate {
            service_name: "Proof-of-Funds Certificate".to_string(),
            base_cost_credits: 4900, // $49
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "pof_enterprise".to_string(),
        ServiceRate {
            service_name: "Proof-of-Funds (Enterprise)".to_string(),
            base_cost_credits: 29900, // $299
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "liquidity_window".to_string(),
        ServiceRate {
            service_name: "Liquidity Window (Flash Vault)".to_string(),
            base_cost_credits: 49900, // $499
            variable_cost_per_unit: 0,
        },
    );

    rates.insert(
        "settlement_vault".to_string(),
        ServiceRate {
            service_name: "Settlement Vault (Monthly)".to_string(),
            base_cost_credits: 49900, // $499/month
            variable_cost_per_unit: 0,
        },
    );

    rates
}
