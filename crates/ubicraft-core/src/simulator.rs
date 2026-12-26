//! 15-year (2026-2041) UBI/UHI transition simulator under cheap, capable robotics.

use serde::{Deserialize, Serialize};

/// Whether UBI replaces displaced wages or stacks on top of existing wage demand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransferMode {
    /// Replaces displaced labor income; neutral to aggregate demand when non-deficit funded.
    WageReplacement,
    /// Paid on top of full employment wages; raises aggregate demand and inflation risk.
    WageTopUp,
}

/// Primary fiscal mechanism financing the universal dividend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FundingModel {
    /// Tax on automated robotic output and frontier compute rents.
    RobotComputeTax,
    /// Broad consumption / value-added tax.
    BroadVat,
    /// Sovereign wealth fund or state-owned enterprise (SOE) profit dividend.
    SovereignOrSoeDividend,
    /// Unfunded deficit spending.
    DeficitFinanced,
}

/// Parameters for a 15-year transition scenario (2026-2041).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationConfig {
    /// Start year (defaults to 2026).
    pub start_year: u32,
    /// Horizon in years (defaults to 15, clamped to 1..=30).
    pub horizon_years: u32,
    /// Target share of routine human labor displaced by bots + AI by end of horizon (0.0..=0.95).
    pub target_displacement_pct: f64,
    /// Annual cost drop of capable multi-size bots (0.0..=0.50).
    pub annual_bot_cost_drop_pct: f64,
    /// Physical supply elasticity for housing, grid energy, and healthcare (0.1..=1.0).
    pub physical_supply_elasticity: f64,
    /// Replacement vs. top-up mode.
    pub transfer_mode: TransferMode,
    /// Funding source.
    pub funding_model: FundingModel,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            start_year: 2026,
            horizon_years: 15,
            target_displacement_pct: 65.0,
            annual_bot_cost_drop_pct: 18.0,
            physical_supply_elasticity: 0.70,
            transfer_mode: TransferMode::WageReplacement,
            funding_model: FundingModel::RobotComputeTax,
        }
    }
}

/// Single-year projection row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YearProjection {
    pub year: u32,
    /// Cumulative bot & AI labor displacement (%).
    pub displacement_pct: f64,
    /// Relative cost index of capable robots (2026 = 100.0).
    pub bot_cost_index: f64,
    /// Real goods abundance index (2026 = 100.0; > 200 enters Musk UHI territory).
    pub abundance_index: f64,
    /// Estimated annual inflation pressure (%).
    pub inflation_pressure_pct: f64,
    /// Estimated household purchasing power index (2026 = 100.0).
    pub purchasing_power_index: f64,
    /// Regime label ("Pre-Transition", "Stealth UBI", "Full UBI", "UHI Abundance").
    pub regime: String,
}

/// Complete simulation output with summary diagnostics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationReport {
    pub config: SimulationConfig,
    pub years: Vec<YearProjection>,
    pub peak_inflation_pct: f64,
    pub final_abundance_index: f64,
    pub final_purchasing_power_index: f64,
    pub reaches_uhi: bool,
    pub summary: String,
}

/// Run a deterministic 15-year speculative transition simulation.
#[must_use]
pub fn simulate_transition(raw: &SimulationConfig) -> SimulationReport {
    let horizon = raw.horizon_years.clamp(1, 30);
    let target_disp = raw.target_displacement_pct.clamp(0.0, 95.0);
    let cost_drop = (raw.annual_bot_cost_drop_pct / 100.0).clamp(0.0, 0.50);
    let elasticity = raw.physical_supply_elasticity.clamp(0.10, 1.0);

    let mut years = Vec::with_capacity(horizon as usize + 1);
    let mut peak_inflation = 0.0_f64;

    for step in 0..=horizon {
        let year = raw.start_year + step;
        let t = f64::from(step) / f64::from(horizon);
        // S-curve adoption for cheap multi-size bots (slow start, rapid mid-decade inflection).
        let s_curve = 1.0 / (1.0 + (-8.0 * (t - 0.5)).exp());
        let s0 = 1.0 / (1.0 + 4.0_f64.exp());
        let s1 = 1.0 / (1.0 + (-4.0_f64).exp());
        let normalized = ((s_curve - s0) / (s1 - s0)).clamp(0.0, 1.0);
        let displacement_pct = target_disp * normalized;

        let bot_cost_index = 100.0 * (1.0 - cost_drop).powi(step as i32);
        // Deflationary productivity gain from ubiquitous cheap bots.
        let productivity_multiplier =
            1.0 + (displacement_pct / 100.0) * (100.0 / bot_cost_index.max(5.0)).ln().max(0.0);
        let abundance_index = 100.0 * productivity_multiplier;

        // Inflation modeling:
        // - WageReplacement with non-deficit funding adds ~0 demand-pull inflation;
        //   residual inflation comes only from physical supply bottlenecks (low elasticity).
        // - WageTopUp adds direct demand-pull pressure.
        // - DeficitFinanced adds monetary expansion pressure.
        let mode_demand_pressure = match raw.transfer_mode {
            TransferMode::WageReplacement => 0.2,
            TransferMode::WageTopUp => 4.5 * (0.4 + 0.6 * normalized),
        };
        let funding_pressure = match raw.funding_model {
            FundingModel::RobotComputeTax => 0.0,
            FundingModel::SovereignOrSoeDividend => 0.1,
            FundingModel::BroadVat => 0.6,
            FundingModel::DeficitFinanced => 3.2 * (0.3 + 0.7 * normalized),
        };
        let bottleneck_pressure = (1.0 - elasticity) * 3.5 * normalized;
        let bot_deflation_offset = (displacement_pct / 100.0) * 1.8;

        let inflation_pressure_pct =
            (mode_demand_pressure + funding_pressure + bottleneck_pressure - bot_deflation_offset)
                .clamp(-2.5, 18.0);

        if inflation_pressure_pct > peak_inflation {
            peak_inflation = inflation_pressure_pct;
        }

        let inflation_drag = (1.0 + (inflation_pressure_pct.max(0.0) / 100.0)).powf(0.5);
        let purchasing_power_index = (abundance_index / inflation_drag).max(50.0);

        let regime = if abundance_index >= 200.0 {
            "UHI Abundance"
        } else if displacement_pct >= 35.0 {
            "Full UBI"
        } else if displacement_pct >= 10.0 {
            "Stealth UBI"
        } else {
            "Pre-Transition"
        }
        .to_string();

        years.push(YearProjection {
            year,
            displacement_pct: (displacement_pct * 10.0).round() / 10.0,
            bot_cost_index: (bot_cost_index * 10.0).round() / 10.0,
            abundance_index: (abundance_index * 10.0).round() / 10.0,
            inflation_pressure_pct: (inflation_pressure_pct * 100.0).round() / 100.0,
            purchasing_power_index: (purchasing_power_index * 10.0).round() / 10.0,
            regime,
        });
    }

    let final_row = years.last();
    let final_abundance_index = final_row.map_or(100.0, |r| r.abundance_index);
    let final_purchasing_power_index = final_row.map_or(100.0, |r| r.purchasing_power_index);
    let reaches_uhi = final_abundance_index >= 200.0;

    let summary = format!(
        "Over {} years ({}-{}), cheap bots reach cost index {:.1} and {:.1}% displacement; peak inflation {:.2}%, final purchasing power {:.1} ({}).",
        horizon,
        raw.start_year,
        raw.start_year + horizon,
        final_row.map_or(100.0, |r| r.bot_cost_index),
        final_row.map_or(0.0, |r| r.displacement_pct),
        peak_inflation,
        final_purchasing_power_index,
        if reaches_uhi {
            "enters Musk UHI abundance regime"
        } else {
            "stabilizes in UBI transition regime"
        }
    );

    SimulationReport {
        config: raw.clone(),
        years,
        peak_inflation_pct: (peak_inflation * 100.0).round() / 100.0,
        final_abundance_index,
        final_purchasing_power_index,
        reaches_uhi,
        summary,
    }
}

/// Named scenario preset for one-click exploration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioPreset {
    pub id: String,
    pub label: String,
    pub thesis: String,
    pub config: SimulationConfig,
}

/// Curated 15-year (2026-2041) scenario presets.
#[must_use]
pub fn scenario_presets() -> Vec<ScenarioPreset> {
    vec![
        ScenarioPreset {
            id: "stealth_nit_west".to_string(),
            label: "Stealth NIT (West)".to_string(),
            thesis: "Gradual Western phase-in via Negative Income Tax and robot/compute taxes replacing displaced wages.".to_string(),
            config: SimulationConfig::default(),
        },
        ScenarioPreset {
            id: "musk_uhi".to_string(),
            label: "Musk UHI Abundance".to_string(),
            thesis: "Rapid cost collapse of cheap multi-size bots pushes real abundance past 200 (Universal High Income).".to_string(),
            config: SimulationConfig {
                target_displacement_pct: 85.0,
                annual_bot_cost_drop_pct: 25.0,
                physical_supply_elasticity: 0.85,
                transfer_mode: TransferMode::WageReplacement,
                funding_model: FundingModel::RobotComputeTax,
                ..SimulationConfig::default()
            },
        },
        ScenarioPreset {
            id: "prc_ecny_soe".to_string(),
            label: "PRC SOE + e-CNY".to_string(),
            thesis: "State-owned enterprise automation dividends paired with programmable e-CNY consumption vouchers.".to_string(),
            config: SimulationConfig {
                target_displacement_pct: 75.0,
                annual_bot_cost_drop_pct: 20.0,
                physical_supply_elasticity: 0.80,
                transfer_mode: TransferMode::WageReplacement,
                funding_model: FundingModel::SovereignOrSoeDividend,
                ..SimulationConfig::default()
            },
        },
        ScenarioPreset {
            id: "deficit_topup_trap".to_string(),
            label: "Deficit Top-Up Trap".to_string(),
            thesis: "Cautionary baseline: stacking deficit-funded cash on top of wages into inelastic housing and energy.".to_string(),
            config: SimulationConfig {
                target_displacement_pct: 45.0,
                annual_bot_cost_drop_pct: 12.0,
                physical_supply_elasticity: 0.40,
                transfer_mode: TransferMode::WageTopUp,
                funding_model: FundingModel::DeficitFinanced,
                ..SimulationConfig::default()
            },
        },
        ScenarioPreset {
            id: "global_south_leapfrog".to_string(),
            label: "Global South Leapfrog (India/Nigeria)".to_string(),
            thesis: "Cheap PRC solar, LFP batteries, micro-bots, and DPI/mobile-money dividends lift rural and urban-informal poor despite low starting p(hope).".to_string(),
            config: SimulationConfig {
                target_displacement_pct: 60.0,
                annual_bot_cost_drop_pct: 24.0,
                physical_supply_elasticity: 0.72,
                transfer_mode: TransferMode::WageReplacement,
                funding_model: FundingModel::SovereignOrSoeDividend,
                ..SimulationConfig::default()
            },
        },
        ScenarioPreset {
            id: "global_south_sink".to_string(),
            label: "Global South Left Behind (Sink Risk)".to_string(),
            thesis: "Premature deindustrialization and BPO erosion without local solar/bot access or transfer rails: high bottlenecks and weak uplift.".to_string(),
            config: SimulationConfig {
                target_displacement_pct: 35.0,
                annual_bot_cost_drop_pct: 6.0,
                physical_supply_elasticity: 0.25,
                transfer_mode: TransferMode::WageTopUp,
                funding_model: FundingModel::DeficitFinanced,
                ..SimulationConfig::default()
            },
        },
    ]
}

/// Export a simulation report as a clean ASCII Markdown policy brief.
#[must_use]
pub fn export_markdown_brief(report: &SimulationReport) -> String {
    let mut out = String::new();
    out.push_str("# ubicraft Policy Brief (Speculative 15-Year p(utopia) Model)\n\n");
    out.push_str(&format!("**Summary:** {}\n\n", report.summary));
    out.push_str(&format!(
        "- **Transfer mode:** `{:?}`\n- **Funding model:** `{:?}`\n- **Peak inflation pressure:** {:.2}%\n- **Final abundance index:** {:.1}\n- **Final purchasing power index:** {:.1}\n- **Reaches UHI (>= 200):** {}\n\n",
        report.config.transfer_mode,
        report.config.funding_model,
        report.peak_inflation_pct,
        report.final_abundance_index,
        report.final_purchasing_power_index,
        if report.reaches_uhi { "yes" } else { "no" }
    ));
    out.push_str("| Year | Displacement (%) | Bot Cost | Abundance | Inflation (%) | Purchasing Power | Regime |\n");
    out.push_str("|---|---:|---:|---:|---:|---:|---|\n");
    for row in &report.years {
        out.push_str(&format!(
            "| {} | {:.1} | {:.1} | {:.1} | {:.2} | {:.1} | {} |\n",
            row.year,
            row.displacement_pct,
            row.bot_cost_index,
            row.abundance_index,
            row.inflation_pressure_pct,
            row.purchasing_power_index,
            row.regime
        ));
    }
    out
}

/// Export a simulation report as pretty-printed JSON.
pub fn export_json_brief(report: &SimulationReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wage_replacement_has_lower_inflation_than_topup() {
        let replace = simulate_transition(&SimulationConfig {
            transfer_mode: TransferMode::WageReplacement,
            funding_model: FundingModel::RobotComputeTax,
            ..SimulationConfig::default()
        });
        let topup = simulate_transition(&SimulationConfig {
            transfer_mode: TransferMode::WageTopUp,
            funding_model: FundingModel::RobotComputeTax,
            ..SimulationConfig::default()
        });
        assert!(replace.peak_inflation_pct < topup.peak_inflation_pct);
    }

    #[test]
    fn deficit_financing_raises_inflation_over_robot_tax() {
        let tax = simulate_transition(&SimulationConfig {
            funding_model: FundingModel::RobotComputeTax,
            ..SimulationConfig::default()
        });
        let deficit = simulate_transition(&SimulationConfig {
            funding_model: FundingModel::DeficitFinanced,
            ..SimulationConfig::default()
        });
        assert!(deficit.peak_inflation_pct > tax.peak_inflation_pct);
    }

    #[test]
    fn high_bot_cost_drop_reaches_uhi_abundance() {
        let report = simulate_transition(&SimulationConfig {
            target_displacement_pct: 80.0,
            annual_bot_cost_drop_pct: 22.0,
            physical_supply_elasticity: 0.85,
            transfer_mode: TransferMode::WageReplacement,
            funding_model: FundingModel::RobotComputeTax,
            ..SimulationConfig::default()
        });
        assert!(report.reaches_uhi);
        assert!(report.final_abundance_index >= 200.0);
        assert_eq!(report.years.len(), 16);
    }

    #[test]
    fn clamps_hostile_out_of_range_inputs() {
        let report = simulate_transition(&SimulationConfig {
            start_year: 2026,
            horizon_years: 999,
            target_displacement_pct: 500.0,
            annual_bot_cost_drop_pct: -50.0,
            physical_supply_elasticity: 0.0,
            transfer_mode: TransferMode::WageReplacement,
            funding_model: FundingModel::SovereignOrSoeDividend,
        });
        assert_eq!(report.years.len(), 31);
        assert!(report.final_purchasing_power_index >= 50.0);
    }

    #[test]
    fn presets_and_brief_exports_are_valid() {
        let presets = scenario_presets();
        assert_eq!(presets.len(), 6);
        let uhi = presets
            .iter()
            .find(|p| p.id == "musk_uhi")
            .map(|p| simulate_transition(&p.config));
        assert!(uhi.as_ref().is_some_and(|r| r.reaches_uhi));
        if let Some(report) = uhi {
            let md = export_markdown_brief(&report);
            assert!(md.contains("# ubicraft Policy Brief"));
            assert!(md.contains("| 2041 |"));
            let json_res = export_json_brief(&report);
            assert!(json_res.is_ok());
        }
        let leapfrog = presets
            .iter()
            .find(|p| p.id == "global_south_leapfrog")
            .map(|p| simulate_transition(&p.config));
        let sink = presets
            .iter()
            .find(|p| p.id == "global_south_sink")
            .map(|p| simulate_transition(&p.config));
        assert!(leapfrog
            .zip(sink)
            .is_some_and(|(l, s)| l.final_purchasing_power_index > s.final_purchasing_power_index));
    }
}
