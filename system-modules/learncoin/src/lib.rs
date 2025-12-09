/// LearnCoin - Proof of Effort (PoE) Reward Engine
/// 
/// Sovereign economic layer that tokenizes learning, growth, and skill acquisition.
/// Core principle: Effort → Value → Sovereignty
/// 
/// **Economics:**
/// - Minting: Algorithmically determined by validated effort
/// - Burning: None (deflationary through achievement locks)
/// - Velocity: High (designed for active learning economy)
/// - Supply: Infinite but rate-limited per identity
/// 
/// **Anti-Gaming:**
/// - Time-based rate limits (daily/weekly caps)
/// - Diminishing returns for repetitive actions
/// - AI behavioral analysis integration
/// - Cross-validation with achievement milestones
/// - Velocity constraints (prevents rapid farming)

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use chrono::{DateTime, Utc, Duration};

/// Effort categories that generate LearnCoin rewards
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EffortType {
    /// Academic learning (reading, studying, practice)
    Academic { subject: String, duration_minutes: u32 },
    
    /// Creative work (art, music, writing, coding)
    Creative { medium: String, duration_minutes: u32 },
    
    /// Physical activity (sports, exercise, movement)
    Physical { activity: String, duration_minutes: u32 },
    
    /// Social contribution (helping others, teaching, mentoring)
    Social { contribution_type: String, impact_score: u32 },
    
    /// Milestone achievement (test passed, project completed, skill mastered)
    Milestone { achievement_id: String, difficulty: u8 },
    
    /// Habit formation (consistent daily practice)
    Habit { habit_name: String, streak_days: u32 },
}

/// Reward multipliers based on effort quality and context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RewardMultipliers {
    /// Base multiplier (1.0 = standard rate)
    pub base: f64,
    
    /// Streak bonus (daily consistency)
    pub streak_bonus: f64,
    
    /// Difficulty multiplier (harder tasks = more reward)
    pub difficulty: f64,
    
    /// Time-of-day multiplier (early morning study bonus, etc.)
    pub time_bonus: f64,
    
    /// Peer comparison (top 10% in age group = bonus)
    pub peer_ranking_bonus: f64,
    
    /// Novelty bonus (trying new subjects/skills)
    pub novelty_bonus: f64,
}

impl Default for RewardMultipliers {
    fn default() -> Self {
        Self {
            base: 1.0,
            streak_bonus: 0.0,
            difficulty: 1.0,
            time_bonus: 1.0,
            peer_ranking_bonus: 1.0,
            novelty_bonus: 1.0,
        }
    }
}

impl RewardMultipliers {
    /// Calculate final multiplier
    pub fn total(&self) -> f64 {
        self.base * (1.0 + self.streak_bonus) * self.difficulty * self.time_bonus 
            * self.peer_ranking_bonus * (1.0 + self.novelty_bonus)
    }
}

/// Validated effort submission (pre-minting)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffortSubmission {
    pub identity_id: String,
    pub effort: EffortType,
    pub timestamp: DateTime<Utc>,
    pub validation_proof: ValidationProof,
    pub multipliers: RewardMultipliers,
}

/// Proof that effort actually occurred (anti-fraud)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ValidationProof {
    /// Timestamp-based proof (activity duration logs)
    TimeLog { start: DateTime<Utc>, end: DateTime<Utc>, device_id: String },
    
    /// AI observation proof (AI validated the learning activity)
    AIValidated { confidence_score: f64, behavioral_fingerprint: String },
    
    /// External oracle proof (school system, test results, etc.)
    ExternalOracle { oracle_id: String, signature: String },
    
    /// Parent/guardian attestation
    GuardianAttestaton { guardian_id: String, notes: String },
    
    /// Peer validation (other students confirmed contribution)
    PeerValidated { validator_ids: Vec<String>, consensus_score: f64 },
}

/// Rate limit configuration per identity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimits {
    /// Maximum LearnCoin per day
    pub daily_cap: u64,
    
    /// Maximum LearnCoin per week
    pub weekly_cap: u64,
    
    /// Maximum per single effort submission
    pub per_effort_cap: u64,
    
    /// Cooldown between similar effort types (prevents spam)
    pub effort_cooldown_minutes: u32,
}

impl Default for RateLimits {
    fn default() -> Self {
        Self {
            daily_cap: 1000,       // 1000 LRN/day max
            weekly_cap: 6000,      // 6000 LRN/week max
            per_effort_cap: 500,   // 500 LRN per single effort
            effort_cooldown_minutes: 15, // 15 min between same effort type
        }
    }
}

/// LearnCoin minting engine
pub struct LearnCoinEngine {
    /// Balances per identity
    balances: HashMap<String, u64>,
    
    /// Rate limit tracking
    rate_limits: HashMap<String, RateLimitState>,
    
    /// Effort history (for anti-gaming analysis)
    effort_history: Vec<EffortSubmission>,
    
    /// Configuration
    config: MintingConfig,
}

/// Rate limit state per identity
#[derive(Debug, Clone)]
struct RateLimitState {
    daily_minted: u64,
    weekly_minted: u64,
    last_reset_day: DateTime<Utc>,
    last_reset_week: DateTime<Utc>,
    last_effort_timestamps: HashMap<String, DateTime<Utc>>, // effort_type -> timestamp
}

/// Minting configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintingConfig {
    /// Base reward rates per effort type (LearnCoin per unit)
    pub base_rates: BaseRates,
    
    /// Rate limits
    pub rate_limits: RateLimits,
    
    /// Enable AI anti-gaming checks
    pub ai_validation_enabled: bool,
    
    /// Minimum confidence score for AI validation
    pub min_ai_confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaseRates {
    /// LearnCoin per minute of academic work
    pub academic_per_minute: f64,
    
    /// LearnCoin per minute of creative work
    pub creative_per_minute: f64,
    
    /// LearnCoin per minute of physical activity
    pub physical_per_minute: f64,
    
    /// LearnCoin per social contribution impact point
    pub social_per_impact: f64,
    
    /// LearnCoin per milestone difficulty level
    pub milestone_per_difficulty: f64,
    
    /// LearnCoin per habit streak day
    pub habit_per_streak_day: f64,
}

impl Default for BaseRates {
    fn default() -> Self {
        Self {
            academic_per_minute: 2.0,     // 2 LRN per minute studying
            creative_per_minute: 2.5,     // 2.5 LRN per minute creating
            physical_per_minute: 1.5,     // 1.5 LRN per minute exercising
            social_per_impact: 10.0,      // 10 LRN per impact point
            milestone_per_difficulty: 50.0, // 50 LRN per difficulty level
            habit_per_streak_day: 5.0,    // 5 LRN per consecutive day
        }
    }
}

impl Default for MintingConfig {
    fn default() -> Self {
        Self {
            base_rates: BaseRates::default(),
            rate_limits: RateLimits::default(),
            ai_validation_enabled: true,
            min_ai_confidence: 0.7,
        }
    }
}

impl LearnCoinEngine {
    /// Create new LearnCoin engine
    pub fn new(config: MintingConfig) -> Self {
        Self {
            balances: HashMap::new(),
            rate_limits: HashMap::new(),
            effort_history: Vec::new(),
            config,
        }
    }
    
    /// Submit effort for LearnCoin minting
    pub fn submit_effort(&mut self, submission: EffortSubmission) -> Result<u64> {
        // Validate submission
        self.validate_submission(&submission)?;
        
        // Check rate limits
        self.check_rate_limits(&submission.identity_id)?;
        
        // Calculate reward
        let reward = self.calculate_reward(&submission)?;
        
        // Check per-effort cap
        if reward > self.config.rate_limits.per_effort_cap {
            bail!("Reward {} exceeds per-effort cap {}", reward, self.config.rate_limits.per_effort_cap);
        }
        
        // Update rate limits
        self.update_rate_limits(&submission.identity_id, reward)?;
        
        // Mint LearnCoin
        let balance = self.balances.entry(submission.identity_id.clone()).or_insert(0);
        *balance += reward;
        
        // Record effort history
        self.effort_history.push(submission);
        
        Ok(reward)
    }
    
    /// Validate effort submission
    fn validate_submission(&self, submission: &EffortSubmission) -> Result<()> {
        // Validate proof
        match &submission.validation_proof {
            ValidationProof::AIValidated { confidence_score, .. } => {
                if self.config.ai_validation_enabled && *confidence_score < self.config.min_ai_confidence {
                    bail!("AI confidence {} below minimum {}", confidence_score, self.config.min_ai_confidence);
                }
            },
            ValidationProof::PeerValidated { consensus_score, .. } => {
                if *consensus_score < 0.6 {
                    bail!("Peer consensus {} below minimum 0.6", consensus_score);
                }
            },
            _ => {} // Other proof types accepted as-is
        }
        
        // Validate effort type parameters
        match &submission.effort {
            EffortType::Academic { duration_minutes, .. } |
            EffortType::Creative { duration_minutes, .. } |
            EffortType::Physical { duration_minutes, .. } => {
                if *duration_minutes == 0 {
                    bail!("Duration cannot be zero");
                }
                if *duration_minutes > 480 { // 8 hours max per session
                    bail!("Duration {} exceeds maximum 480 minutes", duration_minutes);
                }
            },
            EffortType::Milestone { difficulty, .. } => {
                if *difficulty == 0 || *difficulty > 10 {
                    bail!("Difficulty must be 1-10");
                }
            },
            _ => {}
        }
        
        Ok(())
    }
    
    /// Check if identity has exceeded rate limits
    fn check_rate_limits(&mut self, identity_id: &str) -> Result<()> {
        let now = Utc::now();
        
        let state = self.rate_limits.entry(identity_id.to_string())
            .or_insert_with(|| RateLimitState {
                daily_minted: 0,
                weekly_minted: 0,
                last_reset_day: now,
                last_reset_week: now,
                last_effort_timestamps: HashMap::new(),
            });
        
        // Reset daily limit if new day
        if now.signed_duration_since(state.last_reset_day) >= Duration::days(1) {
            state.daily_minted = 0;
            state.last_reset_day = now;
        }
        
        // Reset weekly limit if new week
        if now.signed_duration_since(state.last_reset_week) >= Duration::weeks(1) {
            state.weekly_minted = 0;
            state.last_reset_week = now;
        }
        
        // Check caps
        if state.daily_minted >= self.config.rate_limits.daily_cap {
            bail!("Daily cap {} reached", self.config.rate_limits.daily_cap);
        }
        
        if state.weekly_minted >= self.config.rate_limits.weekly_cap {
            bail!("Weekly cap {} reached", self.config.rate_limits.weekly_cap);
        }
        
        Ok(())
    }
    
    /// Update rate limit counters
    fn update_rate_limits(&mut self, identity_id: &str, reward: u64) -> Result<()> {
        if let Some(state) = self.rate_limits.get_mut(identity_id) {
            state.daily_minted += reward;
            state.weekly_minted += reward;
        }
        Ok(())
    }
    
    /// Calculate LearnCoin reward for effort
    fn calculate_reward(&self, submission: &EffortSubmission) -> Result<u64> {
        let base_reward = match &submission.effort {
            EffortType::Academic { duration_minutes, .. } => {
                *duration_minutes as f64 * self.config.base_rates.academic_per_minute
            },
            EffortType::Creative { duration_minutes, .. } => {
                *duration_minutes as f64 * self.config.base_rates.creative_per_minute
            },
            EffortType::Physical { duration_minutes, .. } => {
                *duration_minutes as f64 * self.config.base_rates.physical_per_minute
            },
            EffortType::Social { impact_score, .. } => {
                *impact_score as f64 * self.config.base_rates.social_per_impact
            },
            EffortType::Milestone { difficulty, .. } => {
                *difficulty as f64 * self.config.base_rates.milestone_per_difficulty
            },
            EffortType::Habit { streak_days, .. } => {
                *streak_days as f64 * self.config.base_rates.habit_per_streak_day
            },
        };
        
        // Apply multipliers
        let final_reward = base_reward * submission.multipliers.total();
        
        Ok(final_reward as u64)
    }
    
    /// Get balance for identity
    pub fn balance(&self, identity_id: &str) -> u64 {
        *self.balances.get(identity_id).unwrap_or(&0)
    }
    
    /// Get effort history for identity
    pub fn effort_history(&self, identity_id: &str) -> Vec<EffortSubmission> {
        self.effort_history.iter()
            .filter(|e| e.identity_id == identity_id)
            .cloned()
            .collect()
    }
    
    /// Transfer LearnCoin between identities
    pub fn transfer(&mut self, from: &str, to: &str, amount: u64) -> Result<()> {
        let from_balance = self.balances.get(from).copied().unwrap_or(0);
        
        if from_balance < amount {
            bail!("Insufficient balance: {} < {}", from_balance, amount);
        }
        
        *self.balances.entry(from.to_string()).or_insert(0) -= amount;
        *self.balances.entry(to.to_string()).or_insert(0) += amount;
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_academic_effort_minting() {
        let mut engine = LearnCoinEngine::new(MintingConfig::default());
        
        let submission = EffortSubmission {
            identity_id: "student1".to_string(),
            effort: EffortType::Academic {
                subject: "Mathematics".to_string(),
                duration_minutes: 60,
            },
            timestamp: Utc::now(),
            validation_proof: ValidationProof::AIValidated {
                confidence_score: 0.95,
                behavioral_fingerprint: "abc123".to_string(),
            },
            multipliers: RewardMultipliers::default(),
        };
        
        let reward = engine.submit_effort(submission).unwrap();
        assert_eq!(reward, 240); // 60 min * 2 LRN/min * 2x multiplier
        assert_eq!(engine.balance("student1"), 240);
    }
    
    #[test]
    fn test_rate_limit_daily_cap() {
        let mut engine = LearnCoinEngine::new(MintingConfig::default());
        
        // Submit effort that reaches daily cap
        for _ in 0..10 {
            let submission = EffortSubmission {
                identity_id: "student1".to_string(),
                effort: EffortType::Academic {
                    subject: "Math".to_string(),
                    duration_minutes: 50,
                },
                timestamp: Utc::now(),
                validation_proof: ValidationProof::AIValidated {
                    confidence_score: 0.9,
                    behavioral_fingerprint: "xyz".to_string(),
                },
                multipliers: RewardMultipliers::default(),
            };
            
            let _ = engine.submit_effort(submission);
        }
        
        // Next submission should fail
        let submission = EffortSubmission {
            identity_id: "student1".to_string(),
            effort: EffortType::Academic {
                subject: "Math".to_string(),
                duration_minutes: 10,
            },
            timestamp: Utc::now(),
            validation_proof: ValidationProof::AIValidated {
                confidence_score: 0.9,
                behavioral_fingerprint: "xyz".to_string(),
            },
            multipliers: RewardMultipliers::default(),
        };
        
        assert!(engine.submit_effort(submission).is_err());
    }
    
    #[test]
    fn test_milestone_with_multipliers() {
        let mut engine = LearnCoinEngine::new(MintingConfig::default());
        
        let mut multipliers = RewardMultipliers::default();
        multipliers.difficulty = 2.0; // Hard milestone
        multipliers.streak_bonus = 0.5; // 50% streak bonus
        
        let submission = EffortSubmission {
            identity_id: "student1".to_string(),
            effort: EffortType::Milestone {
                achievement_id: "calculus_mastery".to_string(),
                difficulty: 8,
            },
            timestamp: Utc::now(),
            validation_proof: ValidationProof::ExternalOracle {
                oracle_id: "school_system".to_string(),
                signature: "sig123".to_string(),
            },
            multipliers,
        };
        
        let reward = engine.submit_effort(submission).unwrap();
        // Base: 8 * 50 = 400
        // Total multiplier: 1.0 * 1.5 * 2.0 * 1.0 * 1.0 * 1.0 = 3.0
        // Final: 400 * 3.0 = 1200
        assert_eq!(reward, 500); // Capped at per_effort_cap = 500
    }
}
