//! Core types for ZeroClaw-Native Autoresearch Skill
//!
//! Defines the fundamental data structures for autonomous research.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Research focus areas for strategy generation
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ResearchFocus {
    /// Price action strategies (market structure, order blocks, etc.)
    PriceAction { emphasis: Vec<PriceActionConcept> },
    /// Fundamental/macro strategies
    Fundamentals {
        data_sources: Vec<FundamentalSource>,
    },
    /// Cross-asset arbitrage and correlations
    CrossAsset { correlations: Vec<(String, String)> },
    /// Market regime specific strategies
    RegimeSpecific { regime: MarketRegime },
    /// Breakout and momentum strategies
    Breakout {
        confirmation_signals: Vec<ConfirmationSignal>,
    },
    /// Mean reversion strategies
    MeanReversion {
        entry_conditions: Vec<EntryCondition>,
    },
}

/// Price action concepts for professional trading
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PriceActionConcept {
    /// Market structure (higher highs/lows, trend analysis)
    MarketStructure,
    /// Order blocks (institutional order flow)
    OrderBlocks,
    /// Liquidity sweeps (stop hunting)
    LiquiditySweeps,
    /// Fair value gaps (imbalances)
    FairValueGaps,
    /// Supply and demand zones
    SupplyDemand,
    /// Support and resistance levels
    SupportResistance,
    /// Breaker blocks
    BreakerBlocks,
    /// Mitigation blocks
    MitigationBlocks,
}

/// Fundamental data sources
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum FundamentalSource {
    /// Macroeconomic events (Fed, ECB, etc.)
    MacroEvents,
    /// Earnings reports and guidance
    Earnings,
    /// Economic calendar
    EconomicCalendar,
    /// On-chain data (for crypto)
    OnChainData,
    /// Sentiment analysis
    Sentiment,
    /// Options flow
    OptionsFlow,
    /// Cross-asset flows
    CrossAssetFlows,
}

/// Market regimes for regime-specific strategies
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum MarketRegime {
    Trending,
    Ranging,
    HighVolatility,
    LowVolatility,
    Accumulation,
    Distribution,
    Breakout,
    Breakdown,
}

/// Confirmation signals for entries
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmationSignal {
    VolumeSpike,
    MomentumConfirmation,
    MultiTimeframeAlignment,
    OrderFlowImbalance,
    DeltaDivergence,
}

/// Entry conditions for mean reversion
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EntryCondition {
    OverextendedMove,
    RejectionAtLevel,
    Divergence,
    ExhaustionVolume,
}

/// Research program - customizable research instructions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchProgram {
    /// Unique identifier
    pub id: Uuid,
    /// Program name
    pub name: String,
    /// Research focus areas
    pub focus: Vec<ResearchFocus>,
    /// Asset classes to research
    pub assets: Vec<String>,
    /// Hard constraints (from RISK_CONSTITUTION)
    pub constraints: ResearchConstraints,
    /// Success criteria for experiments
    pub success_criteria: SuccessCriteria,
    /// Anti-patterns to avoid
    pub anti_patterns: Vec<AntiPattern>,
    /// LLM instructions/prompts
    pub llm_instructions: LlmInstructions,
    /// Created timestamp
    pub created_at: DateTime<Utc>,
    /// Updated timestamp
    pub updated_at: DateTime<Utc>,
}

impl Default for ResearchProgram {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "Default Professional Research".to_string(),
            focus: vec![
                ResearchFocus::PriceAction {
                    emphasis: vec![
                        PriceActionConcept::MarketStructure,
                        PriceActionConcept::OrderBlocks,
                        PriceActionConcept::LiquiditySweeps,
                    ],
                },
                ResearchFocus::Fundamentals {
                    data_sources: vec![
                        FundamentalSource::MacroEvents,
                        FundamentalSource::OnChainData,
                        FundamentalSource::Sentiment,
                    ],
                },
            ],
            assets: vec!["BTC-USD".to_string(), "ETH-USD".to_string()],
            constraints: ResearchConstraints::default(),
            success_criteria: SuccessCriteria::default(),
            anti_patterns: vec![],
            llm_instructions: LlmInstructions::default(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

impl ResearchProgram {
    /// Create a new research program with professional defaults
    pub fn professional() -> Self {
        Self {
            id: Uuid::new_v4(),
            name: "Professional Price Action + Macro".to_string(),
            focus: vec![
                ResearchFocus::PriceAction {
                    emphasis: vec![
                        PriceActionConcept::MarketStructure,
                        PriceActionConcept::OrderBlocks,
                        PriceActionConcept::LiquiditySweeps,
                        PriceActionConcept::FairValueGaps,
                        PriceActionConcept::SupplyDemand,
                    ],
                },
                ResearchFocus::Fundamentals {
                    data_sources: vec![
                        FundamentalSource::MacroEvents,
                        FundamentalSource::OnChainData,
                        FundamentalSource::Sentiment,
                        FundamentalSource::CrossAssetFlows,
                    ],
                },
                ResearchFocus::CrossAsset {
                    correlations: vec![
                        ("BTC-USD".to_string(), "ETH-USD".to_string()),
                        ("BTC-USD".to_string(), "SPY".to_string()),
                    ],
                },
            ],
            assets: vec![
                "BTC-USD".to_string(),
                "ETH-USD".to_string(),
                "SOL-USD".to_string(),
            ],
            constraints: ResearchConstraints::professional(),
            success_criteria: SuccessCriteria::professional(),
            anti_patterns: vec![],
            llm_instructions: LlmInstructions::professional(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

/// Research constraints (hard limits)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchConstraints {
    /// Maximum position size (% of portfolio)
    pub max_position_size: f64,
    /// Maximum total exposure (% of portfolio)
    pub max_total_exposure: f64,
    /// Maximum daily loss (% of portfolio)
    pub max_daily_loss: f64,
    /// Maximum leverage
    pub max_leverage: f64,
    /// Minimum trades for statistical significance
    pub min_trades_for_significance: u32,
    /// Maximum experiments per day
    pub max_experiments_per_day: u32,
}

impl Default for ResearchConstraints {
    fn default() -> Self {
        Self {
            max_position_size: 0.10,  // 10%
            max_total_exposure: 0.50, // 50%
            max_daily_loss: 0.05,     // 5%
            max_leverage: 10.0,       // 10x
            min_trades_for_significance: 100,
            max_experiments_per_day: 100,
        }
    }
}

impl ResearchConstraints {
    /// Professional trader constraints (more conservative)
    pub fn professional() -> Self {
        Self {
            max_position_size: 0.08,  // 8%
            max_total_exposure: 0.40, // 40%
            max_daily_loss: 0.03,     // 3%
            max_leverage: 5.0,        // 5x
            min_trades_for_significance: 150,
            max_experiments_per_day: 150,
        }
    }
}

/// Success criteria for experiments
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessCriteria {
    /// Minimum Sharpe ratio to promote
    pub min_sharpe: f64,
    /// Maximum drawdown allowed
    pub max_drawdown: f64,
    /// Minimum number of trades
    pub min_trades: u32,
    /// Minimum win rate
    pub min_win_rate: f64,
    /// Minimum profit factor
    pub min_profit_factor: f64,
    /// Minimum expectancy
    pub min_expectancy: f64,
}

impl Default for SuccessCriteria {
    fn default() -> Self {
        Self {
            min_sharpe: 1.5,
            max_drawdown: 0.20,
            min_trades: 100,
            min_win_rate: 0.45,
            min_profit_factor: 1.3,
            min_expectancy: 0.0,
        }
    }
}

impl SuccessCriteria {
    /// Professional criteria (higher bar)
    pub fn professional() -> Self {
        Self {
            min_sharpe: 1.8,
            max_drawdown: 0.15,
            min_trades: 150,
            min_win_rate: 0.50,
            min_profit_factor: 1.5,
            min_expectancy: 0.02,
        }
    }
}

/// Anti-patterns to avoid (learned from failures)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AntiPattern {
    /// Pattern identifier
    pub id: Uuid,
    /// Human-readable description
    pub description: String,
    /// Pattern fingerprint (hash)
    pub fingerprint: String,
    /// Why it fails
    pub failure_reason: String,
    /// Failure rate (0-1)
    pub failure_rate: f64,
    /// Times observed
    pub occurrence_count: u32,
}

/// LLM instructions for strategy generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmInstructions {
    /// System prompt for strategy generation
    pub system_prompt: String,
    /// Prompt for hypothesis generation
    pub hypothesis_prompt: String,
    /// Prompt for mutation suggestions
    pub mutation_prompt: String,
    /// Constraints to emphasize
    pub constraints: Vec<String>,
    /// Examples of good strategies
    pub good_examples: Vec<String>,
    /// Examples of bad strategies
    pub bad_examples: Vec<String>,
}

impl Default for LlmInstructions {
    fn default() -> Self {
        Self {
            system_prompt: "You are an elite quantitative researcher specializing in professional-grade trading strategies. Focus on price action, market structure, and macro fundamentals. Avoid amateur indicators.".to_string(),
            hypothesis_prompt: "Generate a testable trading hypothesis for {asset} based on {focus}. Consider current market regime and recent price action.".to_string(),
            mutation_prompt: "Suggest strategic mutations to improve this DNA. Focus on: 1) Entry precision, 2) Risk management, 3) Market regime adaptation.".to_string(),
            constraints: vec![
                "No amateur indicators (RSI, MACD as primary signals)".to_string(),
                "Focus on price action and order flow".to_string(),
                "Respect risk management constraints".to_string(),
            ],
            good_examples: vec![],
            bad_examples: vec![],
        }
    }
}

impl LlmInstructions {
    /// Professional instructions
    pub fn professional() -> Self {
        Self {
            system_prompt: "You are an elite quantitative trader with 20+ years experience. You trade like institutions: using market structure, order flow, and macro context. You never use retail indicators as primary signals. You respect risk above all else.".to_string(),
            hypothesis_prompt: "Analyze {asset} current market structure and macro context. Generate a professional-grade trading hypothesis that an institutional desk would test. Consider: 1) Key levels and liquidity, 2) Order flow imbalances, 3) Macro catalysts, 4) Cross-asset correlations.".to_string(),
            mutation_prompt: "Review this strategy DNA like a portfolio manager. Suggest surgical improvements: 1) Tighten entry criteria, 2) Optimize position sizing, 3) Add confluence requirements, 4) Improve regime detection. Avoid random changes.".to_string(),
            constraints: vec![
                "NO primary signals from RSI, MACD, Stochastic, or similar oscillators".to_string(),
                "MUST use price action: market structure, order blocks, liquidity".to_string(),
                "MUST consider macro context for entries".to_string(),
                "Position sizing must respect max 8% per trade".to_string(),
                "Stop losses must be based on technical levels, not arbitrary %".to_string(),
            ],
            good_examples: vec![
                "Long BTC after sweep of previous low + reclaim + bullish order block".to_string(),
                "Short ETH at supply zone + funding rate spike + BTC weakness".to_string(),
            ],
            bad_examples: vec![
                "Buy when RSI < 30".to_string(),
                "MACD crossover entry".to_string(),
                "Fixed 2% stop loss on all trades".to_string(),
            ],
        }
    }
}

/// Research thread for a specific asset
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchThread {
    pub id: Uuid,
    pub tenant_id: String,
    pub asset: String,
    pub program_id: Uuid,
    pub status: ThreadStatus,
    pub started_at: DateTime<Utc>,
    pub paused_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub experiments_count: u32,
    pub successful_count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ThreadStatus {
    Active,
    Paused,
    Completed,
    Error,
}

/// Experiment tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Experiment {
    pub id: Uuid,
    pub tenant_id: String,
    pub thread_id: Uuid,
    pub experiment_number: u32,
    pub hypothesis: Hypothesis,
    pub strategy_dna: serde_json::Value, // evolution_engine::AgentDNA serialized
    pub tier: String,                    // evolution_engine::AgentTier serialized
    pub status: ExperimentStatus,
    pub result: Option<ExperimentResult>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
    pub knowledge_gained: Option<KnowledgeDelta>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ExperimentStatus {
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Trading hypothesis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Hypothesis {
    pub id: Uuid,
    pub description: String,
    pub asset: String,
    pub focus: ResearchFocus,
    pub entry_logic: String,
    pub exit_logic: String,
    pub risk_management: String,
    pub expected_edge: String,
    pub market_regime: Option<MarketRegime>,
}

/// Experiment result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentResult {
    pub success: bool,
    pub sharpe_ratio: f64,
    pub max_drawdown: f64,
    pub total_return: f64,
    pub win_rate: f64,
    pub profit_factor: f64,
    pub expectancy: f64,
    pub trade_count: u32,
    pub avg_trade_duration: f64,
    pub details: HashMap<String, serde_json::Value>,
}

/// Knowledge gained from experiment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeDelta {
    pub patterns_identified: Vec<String>,
    pub anti_patterns_identified: Vec<String>,
    pub insights: Vec<String>,
    pub confidence: f64,
}

/// Daily research summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailySummary {
    pub date: chrono::NaiveDate,
    pub thread_id: Uuid,
    pub experiments_run: u32,
    pub successful_backtests: u32,
    pub promoted_to_demo: u32,
    pub promoted_to_live: u32,
    pub key_learnings: Vec<String>,
    pub top_performers: Vec<TopPerformer>,
    pub summary_text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopPerformer {
    pub experiment_id: Uuid,
    pub strategy_summary: String,
    pub sharpe_ratio: f64,
    pub total_return: f64,
    pub tier: String,
}

/// Strategy pattern (successful or anti-pattern)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyPattern {
    pub id: Uuid,
    pub pattern_type: PatternType,
    pub fingerprint: String,
    pub dna_features: DnaFeatures,
    pub asset: Option<String>,
    pub success_count: u32,
    pub failure_count: u32,
    pub avg_sharpe: f64,
    pub first_seen: DateTime<Utc>,
    pub last_seen: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PatternType {
    Success,
    AntiPattern,
}

/// Extracted DNA features for pattern matching
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DnaFeatures {
    pub has_price_action: bool,
    pub has_fundamentals: bool,
    pub momentum_bias: f64,
    pub contrarian_tendency: f64,
    pub patience_factor: f64,
    pub max_position_size: f64,
    pub stop_loss_type: String,
    pub take_profit_type: String,
    pub entry_threshold: f64,
    pub preferred_hold_time: u32,
}

/// Configuration for autoresearch skill
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoresearchConfig {
    /// Enable autonomous research capability
    #[serde(default)]
    pub enabled: bool,

    /// Research program configuration
    #[serde(default)]
    pub program: ResearchProgram,

    /// Heartbeat interval for proactive notifications (seconds)
    #[serde(default = "default_heartbeat_interval")]
    pub heartbeat_interval_secs: u64,

    /// Maximum concurrent research threads
    #[serde(default = "default_max_threads")]
    pub max_concurrent_threads: usize,

    /// Channels to send notifications to
    #[serde(default)]
    pub notification_channels: Vec<String>,

    /// Provider fallback chain for LLM calls
    #[serde(default = "default_provider_chain")]
    pub provider_fallback_chain: Vec<String>,
}

fn default_heartbeat_interval() -> u64 {
    3600 // 1 hour
}

fn default_max_threads() -> usize {
    5
}

fn default_provider_chain() -> Vec<String> {
    vec![
        "anthropic".to_string(),
        "openai".to_string(),
        "gemini".to_string(),
        "openrouter".to_string(),
    ]
}

impl Default for AutoresearchConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            program: ResearchProgram::professional(),
            heartbeat_interval_secs: default_heartbeat_interval(),
            max_concurrent_threads: default_max_threads(),
            notification_channels: vec![],
            provider_fallback_chain: default_provider_chain(),
        }
    }
}

/// Research status for messaging
#[derive(Debug, Clone)]
pub struct ResearchStatus {
    pub asset: Option<String>,
    pub thread: ResearchThread,
    pub progress: ResearchProgress,
    pub best_patterns: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ResearchProgress {
    pub total_experiments: u32,
    pub completed_experiments: u32,
    pub failed_experiments: u32,
    pub successful_backtests: u32,
    pub promoted_to_demo: u32,
    pub promoted_to_live: u32,
    pub success_rate: f64,
    pub avg_sharpe: f64,
    pub best_sharpe: f64,
}

impl ResearchStatus {
    /// Format as text for messaging
    pub fn to_message(&self) -> String {
        let mut msg = if let Some(ref asset) = self.asset {
            format!("📊 Research Status: {}\n\n", asset)
        } else {
            "📊 Overall Research Status\n\n".to_string()
        };

        msg.push_str(&format!("Status: {:?}\n", self.thread.status));
        msg.push_str(&format!(
            "Started: {}\n",
            self.thread.started_at.format("%Y-%m-%d")
        ));
        msg.push_str(&format!(
            "Experiments: {}\n",
            self.progress.total_experiments
        ));
        msg.push_str(&format!(
            "Success Rate: {:.0}%\n",
            self.progress.success_rate * 100.0
        ));
        msg.push_str(&format!("Avg Sharpe: {:.2}\n", self.progress.avg_sharpe));
        msg.push_str(&format!("Best Sharpe: {:.2}\n", self.progress.best_sharpe));
        msg.push_str(&format!(
            "Promoted to Demo: {}\n",
            self.progress.promoted_to_demo
        ));
        msg.push_str(&format!(
            "Promoted to Live: {} 🎯\n",
            self.progress.promoted_to_live
        ));

        if !self.best_patterns.is_empty() {
            msg.push_str("\n🏆 Best Patterns:\n");
            for pattern in &self.best_patterns {
                msg.push_str(&format!("• {}\n", pattern));
            }
        }

        msg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_research_program_default() {
        let program = ResearchProgram::default();
        assert!(!program.assets.is_empty());
        assert!(!program.focus.is_empty());
    }

    #[test]
    fn test_research_program_professional() {
        let program = ResearchProgram::professional();
        assert_eq!(program.constraints.max_position_size, 0.08);
        assert!(program.constraints.max_leverage <= 5.0);
    }

    #[test]
    fn test_success_criteria_professional() {
        let criteria = SuccessCriteria::professional();
        assert!(criteria.min_sharpe >= 1.8);
        assert!(criteria.max_drawdown <= 0.15);
    }

    #[test]
    fn test_autoresearch_config_default() {
        let config = AutoresearchConfig::default();
        assert!(!config.enabled);
        assert_eq!(config.heartbeat_interval_secs, 3600);
        assert_eq!(config.max_concurrent_threads, 5);
    }

    #[test]
    fn test_research_status_to_message() {
        let status = ResearchStatus {
            asset: Some("BTC-USD".to_string()),
            thread: ResearchThread {
                id: Uuid::new_v4(),
                tenant_id: "test".to_string(),
                asset: "BTC-USD".to_string(),
                program_id: Uuid::new_v4(),
                status: ThreadStatus::Active,
                started_at: Utc::now(),
                paused_at: None,
                completed_at: None,
                experiments_count: 100,
                successful_count: 25,
            },
            progress: ResearchProgress {
                total_experiments: 100,
                success_rate: 0.25,
                avg_sharpe: 1.6,
                best_sharpe: 2.1,
                promoted_to_demo: 5,
                promoted_to_live: 2,
                ..Default::default()
            },
            best_patterns: vec!["Order blocks + sweeps".to_string()],
        };

        let msg = status.to_message();
        assert!(msg.contains("BTC-USD"));
        assert!(msg.contains("25%"));
        assert!(msg.contains("1.60"));
    }
}
