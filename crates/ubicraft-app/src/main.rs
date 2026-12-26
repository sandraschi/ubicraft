//! `ubicraft-app` -- pure-Rust egui desktop workbench for the speculative
//! 15-year (2026-2041) p(utopia) transition to cheap robotics and UBI/UHI.

mod i18n;

use clap::Parser;
use craft_i18n::Lang;
use eframe::egui;
use ubicraft_core::{
    historical_parallels, objections, rollout_mechanisms, scifi_equilibria, simulate_transition,
    status, utopia_comparisons, FundingModel, RolloutRegion, SimulationConfig, TransferMode,
    HELP_MD,
};

#[derive(Parser, Debug)]
#[command(
    name = "ubicraft-app",
    version,
    about = "Speculative 15-year UBI/UHI p(utopia) workbench"
)]
struct Cli {
    /// Boot state, validate datasets and i18n, and exit 0 without opening a window.
    #[arg(long)]
    smoke_test: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    Welcome,
    Simulator,
    Utopias,
    Policies,
    Objections,
    Help,
}

struct UbiCraftApp {
    view: ActiveView,
    lang: Lang,
    dark_mode: bool,
    zoom_factor: f32,
    show_welcome_on_startup: bool,
    sim_config: SimulationConfig,
}

impl Default for UbiCraftApp {
    fn default() -> Self {
        Self {
            view: ActiveView::Welcome,
            lang: i18n::lang_for_code("en"),
            dark_mode: true,
            zoom_factor: 1.0,
            show_welcome_on_startup: true,
            sim_config: SimulationConfig::default(),
        }
    }
}

impl UbiCraftApp {
    fn t(&self, id: &str) -> String {
        i18n::tr(self.lang, id)
    }

    fn apply_theme_and_zoom(&mut self, ctx: &egui::Context) {
        let scroll_delta = ctx.input(|i| {
            if i.modifiers.ctrl {
                i.smooth_scroll_delta.y
            } else {
                0.0
            }
        });
        if scroll_delta.abs() > 0.01 {
            let factor = if scroll_delta > 0.0 { 1.05 } else { 0.95 };
            self.zoom_factor = (self.zoom_factor * factor).clamp(0.75, 2.0);
        }
        ctx.set_pixels_per_point(self.zoom_factor);

        if self.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }
    }

    fn render_welcome(&mut self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.app.title"));
        ui.label(self.t("ui.app.tagline"));
        ui.add_space(12.0);

        // 3 readiness pills from real checks
        let st = status();
        ui.horizontal_wrapped(|ui| {
            let pill_sim = format!("15y Simulator: {}y horizon", st.horizon_years);
            let pill_utopia = format!(
                "Utopias: {} pre-AI / {} sci-fi",
                st.pre_ai_utopias_count, st.scifi_equilibria_count
            );
            let pill_policy = format!(
                "Policies: {} / Parallels: {}",
                st.rollout_mechanisms_count, st.historical_parallels_count
            );
            ui.label(pill_sim);
            ui.separator();
            ui.label(pill_utopia);
            ui.separator();
            ui.label(pill_policy);
        });

        ui.add_space(12.0);

        // 3 one-click starter cards
        ui.horizontal_wrapped(|ui| {
            if ui.button(self.t("ui.welcome.card1")).clicked() {
                self.view = ActiveView::Simulator;
            }
            if ui.button(self.t("ui.welcome.card2")).clicked() {
                self.view = ActiveView::Utopias;
            }
            if ui.button(self.t("ui.welcome.card3")).clicked() {
                self.view = ActiveView::Policies;
            }
        });

        let lang = self.lang;
        ui.add_space(12.0);
        ui.checkbox(
            &mut self.show_welcome_on_startup,
            i18n::tr(lang, "ui.welcome.show_startup"),
        );
    }

    fn render_simulator(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        ui.heading(i18n::tr(lang, "ui.sim.heading"));
        ui.add_space(8.0);

        ui.add(
            egui::Slider::new(&mut self.sim_config.target_displacement_pct, 5.0..=95.0)
                .text(i18n::tr(lang, "ui.sim.displacement")),
        );
        ui.add(
            egui::Slider::new(&mut self.sim_config.annual_bot_cost_drop_pct, 0.0..=35.0)
                .text(i18n::tr(lang, "ui.sim.bot_cost_drop")),
        );
        let mut elasticity_pct = self.sim_config.physical_supply_elasticity * 100.0;
        if ui
            .add(
                egui::Slider::new(&mut elasticity_pct, 10.0..=100.0)
                    .text(i18n::tr(lang, "ui.sim.elasticity")),
            )
            .changed()
        {
            self.sim_config.physical_supply_elasticity = elasticity_pct / 100.0;
        }

        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.sim_config.transfer_mode,
                TransferMode::WageReplacement,
                i18n::tr(lang, "ui.sim.mode_replace"),
            );
            ui.selectable_value(
                &mut self.sim_config.transfer_mode,
                TransferMode::WageTopUp,
                i18n::tr(lang, "ui.sim.mode_topup"),
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(
                &mut self.sim_config.funding_model,
                FundingModel::RobotComputeTax,
                i18n::tr(lang, "ui.sim.funding_robot"),
            );
            ui.selectable_value(
                &mut self.sim_config.funding_model,
                FundingModel::BroadVat,
                i18n::tr(lang, "ui.sim.funding_vat"),
            );
            ui.selectable_value(
                &mut self.sim_config.funding_model,
                FundingModel::SovereignOrSoeDividend,
                i18n::tr(lang, "ui.sim.funding_soe"),
            );
            ui.selectable_value(
                &mut self.sim_config.funding_model,
                FundingModel::DeficitFinanced,
                i18n::tr(lang, "ui.sim.funding_deficit"),
            );
        });

        ui.separator();
        let report = simulate_transition(&self.sim_config);
        ui.label(&report.summary);
        ui.add_space(6.0);

        egui::ScrollArea::vertical().show(ui, |ui| {
            for row in &report.years {
                let line = format!(
                    "{} | disp {:>5.1}% | bot cost {:>5.1} | abundance {:>5.1} | infl {:>5.2}% | pp {:>5.1} | {}",
                    row.year,
                    row.displacement_pct,
                    row.bot_cost_index,
                    row.abundance_index,
                    row.inflation_pressure_pct,
                    row.purchasing_power_index,
                    row.regime
                );
                ui.monospace(line);
            }
        });
    }

    fn render_utopias(&self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.utopias.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.strong(self.t("ui.utopias.pre_ai"));
            for u in utopia_comparisons() {
                ui.group(|ui| {
                    ui.strong(format!("{} -- {} ({})", u.title, u.author, u.year));
                    ui.label(&u.labor_assumption);
                    ui.label(&u.why_weak_parallel);
                });
            }
            ui.add_space(10.0);
            ui.strong(self.t("ui.utopias.scifi"));
            for s in scifi_equilibria() {
                ui.group(|ui| {
                    ui.strong(format!("{} ({})", s.title, s.creator));
                    ui.label(&s.abundance_engine);
                    ui.label(&s.human_purpose_model);
                    ui.label(&s.p_utopia_lesson);
                });
            }
        });
    }

    fn render_policies(&self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.policies.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for m in rollout_mechanisms() {
                let tag = match m.region {
                    RolloutRegion::West => "[WEST]",
                    RolloutRegion::Prc => "[PRC]",
                    RolloutRegion::GlobalConcept => "[UHI]",
                };
                ui.group(|ui| {
                    ui.strong(format!("{tag} {}", m.name));
                    ui.label(&m.stealth_gradual_path);
                    ui.label(&m.strengths);
                    ui.label(&m.constraints);
                });
            }
        });
    }

    fn render_objections(&self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.objections.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for o in objections() {
                ui.group(|ui| {
                    ui.strong(&o.topic);
                    ui.label(&o.objection);
                    ui.label(&o.counter_argument);
                    ui.label(&o.remaining_nuance);
                });
            }
            ui.separator();
            for p in historical_parallels() {
                ui.group(|ui| {
                    ui.strong(format!("{} ({})", p.group, p.era));
                    ui.label(&p.what_they_did_instead_of_wages);
                    ui.label(&p.takeaway_and_caveat);
                });
            }
        });
    }

    fn render_help(&self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.help.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.label(HELP_MD);
        });
    }
}

impl eframe::App for UbiCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.apply_theme_and_zoom(&ctx);

        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(self.t("ui.app.title"));
                ui.separator();
                let theme_key = if self.dark_mode {
                    "ui.theme.light"
                } else {
                    "ui.theme.dark"
                };
                if ui.button(self.t(theme_key)).clicked() {
                    self.dark_mode = !self.dark_mode;
                }
                if ui.button("EN").clicked() {
                    self.lang = i18n::lang_for_code("en");
                }
                if ui.button("DE").clicked() {
                    self.lang = i18n::lang_for_code("de");
                }
            });
        });

        let nav_lang = self.lang;
        egui::Panel::left("nav_rail")
            .default_size(200.0)
            .show(ui, |ui| {
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Welcome,
                    i18n::tr(nav_lang, "ui.nav.welcome"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Simulator,
                    i18n::tr(nav_lang, "ui.nav.simulator"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Utopias,
                    i18n::tr(nav_lang, "ui.nav.utopias"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Policies,
                    i18n::tr(nav_lang, "ui.nav.policies"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Objections,
                    i18n::tr(nav_lang, "ui.nav.objections"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Help,
                    i18n::tr(nav_lang, "ui.nav.help"),
                );
            });

        egui::CentralPanel::default().show(ui, |ui| match self.view {
            ActiveView::Welcome => self.render_welcome(ui),
            ActiveView::Simulator => self.render_simulator(ui),
            ActiveView::Utopias => self.render_utopias(ui),
            ActiveView::Policies => self.render_policies(ui),
            ActiveView::Objections => self.render_objections(ui),
            ActiveView::Help => self.render_help(ui),
        });
    }
}

fn run_smoke_test() -> Result<(), String> {
    let app = UbiCraftApp::default();
    let st = status();
    let sim = simulate_transition(&app.sim_config);
    if sim.years.is_empty() || st.pre_ai_utopias_count < 7 || st.scifi_equilibria_count < 5 {
        return Err("smoke test failed: incomplete domain datasets".to_string());
    }
    let title = app.t("ui.app.title");
    if title.is_empty() {
        return Err("smoke test failed: i18n title empty".to_string());
    }
    println!(
        "ubicraft smoke-test OK: v{} | {} pre-AI utopias | {} sci-fi | {}",
        st.version, st.pre_ai_utopias_count, st.scifi_equilibria_count, sim.summary
    );
    Ok(())
}

fn main() -> eframe::Result<()> {
    let cli = Cli::parse();
    if cli.smoke_test {
        if let Err(err) = run_smoke_test() {
            eprintln!("{err}");
            std::process::exit(1);
        }
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ubicraft -- p(utopia) Workbench",
        options,
        Box::new(|_cc| Ok(Box::new(UbiCraftApp::default()))),
    )
}
