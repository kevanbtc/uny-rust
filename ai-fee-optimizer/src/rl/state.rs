use serde::{Deserialize, Serialize};
use std::fmt;

/// Discrete state representation for Q-Learning
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct State {
    pub mempool_pressure: PressureLevel,
    pub revenue_trend: TrendDirection,
    pub ai_latency: LatencyLevel,
    pub risk_distribution: RiskProfile,
    pub time_bucket: u8, // 0-23 (hour of day)
}

impl State {
    /// Create state from current metrics
    pub fn from_metrics(
        mempool_size: f64,
        revenue_rate: f64,
        prev_revenue_rate: f64,
        ai_latency_p99: f64,
        risk_low: f64,
        risk_medium: f64,
        risk_high: f64,
        hour: u8,
    ) -> Self {
        Self {
            mempool_pressure: PressureLevel::from_size(mempool_size),
            revenue_trend: TrendDirection::from_rates(revenue_rate, prev_revenue_rate),
            ai_latency: LatencyLevel::from_seconds(ai_latency_p99),
            risk_distribution: RiskProfile::from_counts(risk_low, risk_medium, risk_high),
            time_bucket: hour % 24,
        }
    }

    /// Create state from MetricSnapshot with defaults for missing data
    pub fn from_snapshot(snapshot: &crate::db::MetricSnapshot) -> Self {
        use chrono::Timelike;
        let datetime = chrono::DateTime::from_timestamp(snapshot.timestamp, 0)
            .unwrap_or_else(|| chrono::Utc::now());
        let hour = datetime.hour() as u8;
        
        Self::from_metrics(
            snapshot.mempool_size,
            snapshot.revenue_rate,
            snapshot.revenue_rate, // Use current as prev (no history available)
            snapshot.ai_latency_p99,
            100.0, // Default risk distribution
            50.0,
            20.0,
            hour,
        )
    }

    /// Get total number of possible states
    pub fn state_space_size() -> usize {
        3 * 3 * 3 * 4 * 24 // pressure * trend * latency * risk * time
    }
}

impl fmt::Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "State(mempool={:?}, trend={:?}, latency={:?}, risk={:?}, hour={})",
            self.mempool_pressure, self.revenue_trend, self.ai_latency, self.risk_distribution, self.time_bucket
        )
    }
}

/// Mempool pressure levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PressureLevel {
    Low,    // < 10 txs
    Medium, // 10-50 txs
    High,   // > 50 txs
}

impl PressureLevel {
    pub fn from_size(size: f64) -> Self {
        if size < 10.0 {
            Self::Low
        } else if size < 50.0 {
            Self::Medium
        } else {
            Self::High
        }
    }
}

/// Revenue trend direction
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TrendDirection {
    Rising,  // Current > Previous * 1.1
    Stable,  // Within 10% of previous
    Falling, // Current < Previous * 0.9
}

impl TrendDirection {
    pub fn from_rates(current: f64, previous: f64) -> Self {
        if previous == 0.0 {
            return Self::Stable;
        }

        let ratio = current / previous;
        if ratio > 1.1 {
            Self::Rising
        } else if ratio < 0.9 {
            Self::Falling
        } else {
            Self::Stable
        }
    }
}

/// AI evaluation latency levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LatencyLevel {
    Fast,   // < 0.3s
    Normal, // 0.3-1.0s
    Slow,   // > 1.0s
}

impl LatencyLevel {
    pub fn from_seconds(seconds: f64) -> Self {
        if seconds < 0.3 {
            Self::Fast
        } else if seconds < 1.0 {
            Self::Normal
        } else {
            Self::Slow
        }
    }
}

/// Risk distribution profiles
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RiskProfile {
    LowHeavy,     // > 60% low risk
    Balanced,     // No category > 50%
    MediumHeavy,  // > 60% medium risk
    HighHeavy,    // > 40% high risk (lower threshold)
}

impl RiskProfile {
    pub fn from_counts(low: f64, medium: f64, high: f64) -> Self {
        let total = low + medium + high;
        if total == 0.0 {
            return Self::Balanced;
        }

        let low_pct = low / total;
        let medium_pct = medium / total;
        let high_pct = high / total;

        if high_pct > 0.4 {
            Self::HighHeavy
        } else if medium_pct > 0.6 {
            Self::MediumHeavy
        } else if low_pct > 0.6 {
            Self::LowHeavy
        } else {
            Self::Balanced
        }
    }
}

/// Discrete actions the agent can take
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Action {
    /// Increase base fee multiplier by this amount
    IncreaseFees(f64),
    
    /// Decrease base fee multiplier by this amount
    DecreaseFees(f64),
    
    /// Enable surge pricing
    EnableSurge,
    
    /// Disable surge pricing
    DisableSurge,
    
    /// Tighten risk policy (higher premiums)
    TightenRiskPolicy,
    
    /// Relax risk policy (lower premiums)
    RelaxRiskPolicy,
    
    /// Do nothing
    NoChange,
}

impl Action {
    /// Get all possible actions
    pub fn all_actions() -> Vec<Action> {
        vec![
            Action::IncreaseFees(0.1),
            Action::IncreaseFees(0.2),
            Action::DecreaseFees(0.1),
            Action::DecreaseFees(0.2),
            Action::EnableSurge,
            Action::DisableSurge,
            Action::TightenRiskPolicy,
            Action::RelaxRiskPolicy,
            Action::NoChange,
        ]
    }

    /// Get a random action for exploration
    pub fn random() -> Action {
        use rand::Rng;
        let actions = Self::all_actions();
        let idx = rand::thread_rng().gen_range(0..actions.len());
        actions[idx].clone()
    }
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::IncreaseFees(amt) => write!(f, "IncreaseFees(+{:.2})", amt),
            Action::DecreaseFees(amt) => write!(f, "DecreaseFees(-{:.2})", amt),
            Action::EnableSurge => write!(f, "EnableSurge"),
            Action::DisableSurge => write!(f, "DisableSurge"),
            Action::TightenRiskPolicy => write!(f, "TightenRiskPolicy"),
            Action::RelaxRiskPolicy => write!(f, "RelaxRiskPolicy"),
            Action::NoChange => write!(f, "NoChange"),
        }
    }
}

/// Experience tuple for replay buffer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experience {
    pub state: State,
    pub action: Action,
    pub reward: f64,
    pub next_state: State,
    pub done: bool,
}

/// Current policy configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    pub base_fee_multiplier: f64,
    pub surge_pricing_enabled: bool,
    pub surge_threshold: usize,
    pub surge_multiplier: f64,
    pub risk_premiums: RiskPremiums,
    pub min_fee_threshold: u64,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            base_fee_multiplier: 1.5,
            surge_pricing_enabled: false,
            surge_threshold: 50,
            surge_multiplier: 1.3,
            risk_premiums: RiskPremiums::default(),
            min_fee_threshold: 1,
        }
    }
}

impl PolicyConfig {
    /// Apply an action to this config, returning a new config
    pub fn apply_action(&self, action: Action) -> Self {
        let mut new_config = self.clone();

        match action {
            Action::IncreaseFees(amt) => {
                new_config.base_fee_multiplier = (self.base_fee_multiplier + amt).clamp(0.5, 5.0);
            }
            Action::DecreaseFees(amt) => {
                new_config.base_fee_multiplier = (self.base_fee_multiplier - amt).clamp(0.5, 5.0);
            }
            Action::EnableSurge => {
                new_config.surge_pricing_enabled = true;
            }
            Action::DisableSurge => {
                new_config.surge_pricing_enabled = false;
            }
            Action::TightenRiskPolicy => {
                new_config.risk_premiums.low *= 1.1;
                new_config.risk_premiums.medium *= 1.2;
                new_config.risk_premiums.high *= 1.3;
            }
            Action::RelaxRiskPolicy => {
                new_config.risk_premiums.low *= 0.9;
                new_config.risk_premiums.medium *= 0.85;
                new_config.risk_premiums.high *= 0.8;
            }
            Action::NoChange => {}
        }

        new_config
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskPremiums {
    pub low: f64,
    pub medium: f64,
    pub high: f64,
}

impl Default for RiskPremiums {
    fn default() -> Self {
        Self {
            low: 1.0,
            medium: 1.5,
            high: 2.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_from_metrics() {
        let state = State::from_metrics(5.0, 10.0, 9.0, 0.2, 100.0, 50.0, 20.0, 14);
        
        assert_eq!(state.mempool_pressure, PressureLevel::Low);
        assert_eq!(state.revenue_trend, TrendDirection::Rising);
        assert_eq!(state.ai_latency, LatencyLevel::Fast);
        // Fixed: With low=100, medium=50, high=20, total=170
        // low_pct = 100/170 = 0.588 (< 0.6), so Balanced not LowHeavy
        assert_eq!(state.risk_distribution, RiskProfile::Balanced);
        assert_eq!(state.time_bucket, 14);
    }

    #[test]
    fn test_policy_apply_action() {
        let config = PolicyConfig::default();
        
        let new_config = config.apply_action(Action::IncreaseFees(0.3));
        assert_eq!(new_config.base_fee_multiplier, 1.8);
        
        let new_config = config.apply_action(Action::EnableSurge);
        assert!(new_config.surge_pricing_enabled);
    }

    #[test]
    fn test_state_space_size() {
        let size = State::state_space_size();
        // Fixed: 3 (pressure) * 3 (trend) * 3 (latency) * 4 (risk) * 24 (hour) = 2592
        assert_eq!(size, 2592);
    }
}
