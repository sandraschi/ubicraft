//! Core speculative domain models for `ubicraft`.
//!
//! Models the 15-year (2026-2041) transition to cheap, capable robots of all sizes,
//! UBI/UHI macroeconomic dynamics, West vs. PRC introduction mechanisms, objections
//! paired with historical leisure-class parallels, and pre-AI vs. sci-fi utopias.

pub mod knowledge;
pub mod llm;
pub mod simulator;

pub use knowledge::{
    global_south_cases, historical_parallels, meaning_pillars, objections, rollout_mechanisms,
    scifi_equilibria, utopia_comparisons, GlobalSouthCase, HistoricalParallel, MeaningPillar,
    ObjectionEntry, RolloutMechanism, RolloutRegion, SciFiEquilibrium, UtopiaComparison,
};
pub use simulator::{
    export_json_brief, export_markdown_brief, scenario_presets, simulate_transition, FundingModel,
    ScenarioPreset, SimulationConfig, SimulationReport, TransferMode, YearProjection,
};

/// Bundled advisor skill markdown compiled into the binary.
pub const ADVISOR_SKILL_MD: &str = include_str!("../../../skills/ubicraft-advisor/SKILL.md");

/// Embedded in-app help markdown compiled into the binary.
pub const HELP_MD: &str = include_str!("../../../HELP.md");

/// Summary status payload shared across CLI, MCP, and GUI.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppStatus {
    pub app: String,
    pub version: String,
    pub stance: String,
    pub horizon_years: u32,
    pub pre_ai_utopias_count: usize,
    pub scifi_equilibria_count: usize,
    pub rollout_mechanisms_count: usize,
    pub objections_count: usize,
    pub historical_parallels_count: usize,
    pub global_south_cases_count: usize,
}

/// Build the live status summary.
#[must_use]
pub fn status() -> AppStatus {
    AppStatus {
        app: "ubicraft".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        stance: "speculative, intrinsically optimistic: p(utopia)".to_string(),
        horizon_years: 15,
        pre_ai_utopias_count: utopia_comparisons().len(),
        scifi_equilibria_count: scifi_equilibria().len(),
        rollout_mechanisms_count: rollout_mechanisms().len(),
        objections_count: objections().len(),
        historical_parallels_count: historical_parallels().len(),
        global_south_cases_count: global_south_cases().len(),
    }
}
