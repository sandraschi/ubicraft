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

/// Embedded PRD markdown compiled into the binary for Project Files & Docs.
pub const PRD_MD: &str = include_str!("../../../PRD.md");

/// Embedded README markdown compiled into the binary for Project Files & Docs.
pub const README_MD: &str = include_str!("../../../README.md");

/// Embedded commands catalog markdown compiled into the binary for Project Files & Docs.
pub const COMMANDS_MD: &str = include_str!("../../../docs/commands.md");

/// The 7 mandatory `## ` headings required by `CRAFT_MENU_BAR_STANDARD.md` section B.1.
pub const REQUIRED_HELP_HEADINGS: [&str; 7] = [
    "Get Started",
    "Functions",
    "Usage (GUI, CLI & MCP)",
    "Tips & Tricks",
    "Common Pitfalls & Safety",
    "Planned Extensions",
    "Other Crafts",
];

/// A parsed `## ` section from `HELP.md`.
#[derive(Debug, Clone)]
pub struct HelpSection {
    pub title: String,
    pub body: String,
}

/// Parse `HELP.md` into `## ` sections in document order.
#[must_use]
pub fn parse_help_sections(md: &str) -> Vec<HelpSection> {
    let mut sections: Vec<HelpSection> = Vec::new();
    let mut current_title: Option<String> = None;
    let mut current_body = String::new();

    for line in md.lines() {
        if let Some(heading) = line.strip_prefix("## ") {
            if let Some(title) = current_title.take() {
                sections.push(HelpSection {
                    title,
                    body: current_body.trim().to_string(),
                });
                current_body.clear();
            }
            current_title = Some(heading.trim().to_string());
        } else if current_title.is_some() {
            current_body.push_str(line);
            current_body.push('\n');
        }
    }
    if let Some(title) = current_title {
        sections.push(HelpSection {
            title,
            body: current_body.trim().to_string(),
        });
    }
    sections
}

/// Verify that `HELP.md` contains all 7 mandatory Craft Help headings with non-empty bodies.
pub fn validate_help_md() -> Result<(), Vec<String>> {
    let parsed = parse_help_sections(HELP_MD);
    let mut missing = Vec::new();
    for req in REQUIRED_HELP_HEADINGS {
        let ok = parsed
            .iter()
            .any(|s| s.title == req && s.body.trim().len() >= 40);
        if !ok {
            missing.push(req.to_string());
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing)
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_md_contains_all_seven_mandatory_craft_headings() {
        assert_eq!(validate_help_md(), Ok(()));
    }
}
