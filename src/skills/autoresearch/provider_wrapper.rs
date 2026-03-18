//! Multi-provider LLM wrapper with automatic fallback
//!
//! Implements ZeroClaw's Provider trait with intelligent fallback chain
//! for maximum reliability in research operations.

use async_trait::async_trait;
use std::sync::Arc;
use tracing::{error, info, warn};

/// Multi-provider wrapper that tries providers in order until one succeeds
pub struct FallbackProvider {
    providers: Vec<(String, Arc<dyn crate::providers::Provider>)>,
    current_index: std::sync::atomic::AtomicUsize,
}

impl FallbackProvider {
    /// Create a new fallback provider from a list of provider names
    pub fn new(
        provider_names: Vec<String>,
        config: &crate::config::Config,
    ) -> anyhow::Result<Self> {
        info!(
            "Initializing FallbackProvider with {} providers",
            provider_names.len()
        );

        let mut providers = Vec::new();

        for name in provider_names {
            match Self::create_provider(&name, config) {
                Ok(provider) => {
                    info!("Successfully initialized provider: {}", name);
                    providers.push((name, provider));
                }
                Err(e) => {
                    warn!("Failed to initialize provider {}: {}", name, e);
                    // Continue with other providers
                }
            }
        }

        if providers.is_empty() {
            return Err(anyhow::anyhow!(
                "No LLM providers could be initialized. Please check your configuration."
            ));
        }

        info!(
            "FallbackProvider initialized with {} working providers",
            providers.len()
        );

        Ok(Self {
            providers,
            current_index: std::sync::atomic::AtomicUsize::new(0),
        })
    }

    /// Create a single provider by name
    fn create_provider(
        name: &str,
        config: &crate::config::Config,
    ) -> anyhow::Result<Arc<dyn crate::providers::Provider>> {
        use crate::providers::create_provider;

        let provider = create_provider(name, config)?;
        Ok(Arc::from(provider))
    }

    /// Execute an operation with automatic fallback through the provider chain
    async fn execute_with_fallback<F, Fut, T>(&self, operation: F) -> anyhow::Result<T>
    where
        F: Fn(&dyn crate::providers::Provider) -> Fut,
        Fut: std::future::Future<Output = anyhow::Result<T>>,
    {
        let start_idx = self
            .current_index
            .load(std::sync::atomic::Ordering::Relaxed);

        for i in 0..self.providers.len() {
            let idx = (start_idx + i) % self.providers.len();
            let (name, provider) = &self.providers[idx];

            match operation(provider.as_ref()).await {
                Ok(result) => {
                    // Update current index to prefer this working provider
                    self.current_index
                        .store(idx, std::sync::atomic::Ordering::Relaxed);
                    return Ok(result);
                }
                Err(e) => {
                    warn!(
                        "Provider {} failed (attempt {}/{}): {}",
                        name,
                        i + 1,
                        self.providers.len(),
                        e
                    );

                    if i < self.providers.len() - 1 {
                        info!("Trying next provider in fallback chain...");
                    }
                }
            }
        }

        error!(
            "All {} providers in fallback chain failed",
            self.providers.len()
        );
        Err(anyhow::anyhow!(
            "All LLM providers exhausted. Last provider failed."
        ))
    }

    /// Generate a trading hypothesis using the provider chain
    pub async fn generate_hypothesis(
        &self,
        asset: &str,
        focus: &super::types::ResearchFocus,
        context: &str,
    ) -> anyhow::Result<super::types::Hypothesis> {
        let focus_str = format!("{:?}", focus);

        let prompt = format!(
            "Generate a professional trading hypothesis for {} with focus: {}\n\n\
            Context:\n{}\n\n\
            Provide:\n\
            1. Clear hypothesis description\n\
            2. Entry logic (price action based)\n\
            3. Exit logic\n\
            4. Risk management approach\n\
            5. Expected edge/market inefficiency\n\n\
            Format as JSON with fields: description, entry_logic, exit_logic, risk_management, expected_edge",
            asset, focus_str, context
        );

        let response = self
            .execute_with_fallback(|provider| {
                Box::pin(async move {
                    provider
                        .chat_with_system(Some(context), &prompt, "claude-sonnet-4-6", 0.7)
                        .await
                })
            })
            .await?;

        Self::parse_hypothesis_response(&response, asset, focus.clone())
    }

    /// Generate strategy DNA using the provider chain
    pub async fn generate_strategy_dna(
        &self,
        hypothesis: &super::types::Hypothesis,
        hints: &super::knowledge::MutationHints,
        context: &str,
    ) -> anyhow::Result<evolution_engine::AgentDNA> {
        use evolution_engine::dna::{StopLossGene, TakeProfitGene};

        let hints_str = if hints.suggested_adjustments.is_empty() {
            "No specific hints.".to_string()
        } else {
            format!("Hints: {:?}", hints.suggested_adjustments)
        };

        let prompt = format!(
            "{context}\n\n\
            Hypothesis: {desc}\n\
            Entry: {entry}\n\
            Exit: {exit}\n\
            Risk: {risk}\n\n\
            {hints}\n\n\
            Generate a strategy DNA configuration. Return JSON with:\n\
            - momentum_bias (0.0-1.0): trend following vs mean reversion\n\
            - patience_factor (0.0-1.0): how selective\n\
            - contrarian_tendency (0.0-1.0): fade crowds vs follow\n\
            - max_position_size (0.02-0.15): % of portfolio\n\
            - entry_threshold (0.5-0.95): signal strength required\n\
            - stop_loss_type: \"atr_based\", \"fixed\", \"chandelier\", or \"time_based\"\n\
            - take_profit_type: \"risk_multiple\", \"fixed\", \"trailing\", or \"scale_out\"",
            context = context,
            desc = hypothesis.description,
            entry = hypothesis.entry_logic,
            exit = hypothesis.exit_logic,
            risk = hypothesis.risk_management,
            hints = hints_str
        );

        let response = self
            .execute_with_fallback(|provider| {
                Box::pin(async move {
                    provider
                        .chat_with_system(Some(context), &prompt, "claude-sonnet-4-6", 0.7)
                        .await
                })
            })
            .await?;

        Self::parse_dna_response(&response)
    }

    /// Parse hypothesis from LLM response
    fn parse_hypothesis_response(
        response: &str,
        asset: &str,
        focus: super::types::ResearchFocus,
    ) -> anyhow::Result<super::types::Hypothesis> {
        use uuid::Uuid;

        // Extract JSON from response (handle markdown code blocks)
        let json_str = Self::extract_json(response)?;
        let data: serde_json::Value = serde_json::from_str(json_str)?;

        Ok(super::types::Hypothesis {
            id: Uuid::new_v4(),
            description: data["description"]
                .as_str()
                .unwrap_or("Auto-generated hypothesis")
                .to_string(),
            asset: asset.to_string(),
            focus,
            entry_logic: data["entry_logic"]
                .as_str()
                .unwrap_or("Price action setup")
                .to_string(),
            exit_logic: data["exit_logic"]
                .as_str()
                .unwrap_or("Technical target")
                .to_string(),
            risk_management: data["risk_management"]
                .as_str()
                .unwrap_or("Stop at invalidation")
                .to_string(),
            expected_edge: data["expected_edge"]
                .as_str()
                .unwrap_or("Market inefficiency")
                .to_string(),
            market_regime: None,
        })
    }

    /// Parse DNA from LLM response
    fn parse_dna_response(response: &str) -> anyhow::Result<evolution_engine::AgentDNA> {
        use evolution_engine::dna::{StopLossGene, TakeProfitGene};

        let json_str = Self::extract_json(response)?;
        let data: serde_json::Value = serde_json::from_str(json_str)?;

        let mut dna = evolution_engine::AgentDNA::default_strategy();

        // Apply LLM suggestions
        if let Some(val) = data["momentum_bias"].as_f64() {
            dna.behavioral.momentum_bias = val.clamp(0.0, 1.0);
        }
        if let Some(val) = data["patience_factor"].as_f64() {
            dna.behavioral.patience_factor = val.clamp(0.0, 1.0);
        }
        if let Some(val) = data["contrarian_tendency"].as_f64() {
            dna.behavioral.contrarian_tendency = val.clamp(0.0, 1.0);
        }
        if let Some(val) = data["max_position_size"].as_f64() {
            dna.risk.max_position_size = val.clamp(0.02, 0.15);
        }
        if let Some(val) = data["entry_threshold"].as_f64() {
            dna.technical.entry_threshold = val.clamp(0.5, 0.95);
        }

        // Parse stop loss type
        if let Some(sl_type) = data["stop_loss_type"].as_str() {
            dna.risk.stop_loss = match sl_type {
                "atr_based" => StopLossGene::AtrBased {
                    multiplier: 2.0,
                    period: 14,
                },
                "chandelier" => StopLossGene::Chandelier {
                    multiplier: 3.0,
                    period: 22,
                },
                "time_based" => StopLossGene::TimeBased { periods: 24 },
                _ => StopLossGene::Fixed { pct: 0.05 },
            };
        }

        // Parse take profit type
        if let Some(tp_type) = data["take_profit_type"].as_str() {
            dna.risk.take_profit = match tp_type {
                "risk_multiple" => TakeProfitGene::RiskMultiple { multiplier: 2.0 },
                "trailing" => TakeProfitGene::Trailing {
                    activation_pct: 0.02,
                    distance_pct: 0.015,
                },
                "scale_out" => TakeProfitGene::ScaleOut {
                    levels: vec![1.0, 2.0, 3.0],
                },
                _ => TakeProfitGene::Fixed { pct: 0.10 },
            };
        }

        // Disable amateur indicators
        dna.technical.indicator_weights = vec![0.0; 6];

        Ok(dna)
    }

    /// Extract JSON from markdown or raw text
    fn extract_json(text: &str) -> anyhow::Result<&str> {
        // Try to find JSON block
        if let Some(start) = text.find('{') {
            if let Some(end) = text.rfind('}') {
                if end > start {
                    return Ok(&text[start..=end]);
                }
            }
        }

        // Return whole text if no JSON found
        Ok(text)
    }

    /// Get the number of available providers
    pub fn provider_count(&self) -> usize {
        self.providers.len()
    }

    /// Get the names of available providers
    pub fn provider_names(&self) -> Vec<String> {
        self.providers
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }
}

#[async_trait]
impl crate::providers::Provider for FallbackProvider {
    fn capabilities(&self) -> crate::providers::ProviderCapabilities {
        // Return capabilities of the first (primary) provider
        self.providers
            .first()
            .map(|(_, p)| p.capabilities())
            .unwrap_or_default()
    }

    async fn chat_with_system(
        &self,
        system_prompt: Option<&str>,
        message: &str,
        model: &str,
        temperature: f64,
    ) -> anyhow::Result<String> {
        self.execute_with_fallback(|provider| {
            Box::pin(async move {
                provider
                    .chat_with_system(system_prompt, message, model, temperature)
                    .await
            })
        })
        .await
    }

    async fn chat_with_history(
        &self,
        messages: &[crate::providers::ChatMessage],
        model: &str,
        temperature: f64,
    ) -> anyhow::Result<String> {
        self.execute_with_fallback(|provider| {
            Box::pin(async move {
                provider
                    .chat_with_history(messages, model, temperature)
                    .await
            })
        })
        .await
    }

    async fn chat(
        &self,
        request: crate::providers::ChatRequest<'_>,
        model: &str,
        temperature: f64,
    ) -> anyhow::Result<crate::providers::ChatResponse> {
        self.execute_with_fallback(|provider| {
            Box::pin(async move { provider.chat(request, model, temperature).await })
        })
        .await
    }

    async fn warmup(&self) -> anyhow::Result<()> {
        // Warm up all providers
        for (name, provider) in &self.providers {
            if let Err(e) = provider.warmup().await {
                warn!("Failed to warm up provider {}: {}", name, e);
            }
        }
        Ok(())
    }

    fn supports_native_tools(&self) -> bool {
        self.providers
            .first()
            .map(|(_, p)| p.supports_native_tools())
            .unwrap_or(false)
    }

    fn supports_vision(&self) -> bool {
        self.providers
            .first()
            .map(|(_, p)| p.supports_vision())
            .unwrap_or(false)
    }

    fn supports_streaming(&self) -> bool {
        self.providers
            .first()
            .map(|(_, p)| p.supports_streaming())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_json() {
        let text = r#"Some text {"key": "value"} more text"#;
        let json = FallbackProvider::extract_json(text).unwrap();
        assert_eq!(json, r#"{"key": "value"}"#);

        // Test with markdown code block
        let markdown = r#"```json
{"test": true}
```"#;
        let json = FallbackProvider::extract_json(markdown).unwrap();
        assert!(json.contains("test"));
    }

    #[test]
    fn test_parse_hypothesis_response() {
        let response = r#"{
            "description": "Test hypothesis",
            "entry_logic": "Buy on breakout",
            "exit_logic": "Sell at resistance",
            "risk_management": "Stop below support",
            "expected_edge": "Momentum continuation"
        }"#;

        let hypothesis = FallbackProvider::parse_hypothesis_response(
            response,
            "BTC-USD",
            super::super::types::ResearchFocus::PriceAction {
                emphasis: vec![super::super::types::PriceActionConcept::MarketStructure],
            },
        )
        .unwrap();

        assert_eq!(hypothesis.asset, "BTC-USD");
        assert_eq!(hypothesis.description, "Test hypothesis");
    }
}
