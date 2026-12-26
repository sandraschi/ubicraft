//! `ubicraft-app` -- pure-Rust egui desktop workbench for the speculative
//! 15-year (2026-2041) p(utopia) transition to cheap robotics and UBI/UHI.

mod charts;
mod chat_dock;
mod i18n;
mod settings_view;

use chat_dock::ChatDockState;
use clap::Parser;
use craft_i18n::Lang;
use eframe::egui;
use settings_view::{SettingsSection, SettingsState};
use ubicraft_core::{
    export_json_brief, export_markdown_brief, global_south_cases, historical_parallels,
    meaning_pillars, objections, rollout_mechanisms, scenario_presets, scifi_equilibria,
    simulate_transition, status, utopia_comparisons, FundingModel, RolloutRegion, SimulationConfig,
    TransferMode, ADVISOR_SKILL_MD, HELP_MD,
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
    GlobalSouth,
    Objections,
    Meaning,
    Settings,
    Help,
}

impl ActiveView {
    fn label(self) -> &'static str {
        match self {
            Self::Welcome => "Welcome",
            Self::Simulator => "15-Year Simulator",
            Self::Utopias => "Utopias and Sci-Fi",
            Self::Policies => "West vs. PRC",
            Self::GlobalSouth => "Global South (India & Nigeria)",
            Self::Objections => "Objections and Parallels",
            Self::Meaning => "Post-Work Meaning Lab",
            Self::Settings => "Settings",
            Self::Help => "Help",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HelpTab {
    Overview,
    BundledSkills,
    About,
}

struct UbiCraftApp {
    view: ActiveView,
    help_tab: HelpTab,
    lang: Lang,
    dark_mode: bool,
    zoom_factor: f32,
    show_welcome_on_startup: bool,
    sim_config: SimulationConfig,
    export_preview: Option<String>,
    chat: ChatDockState,
    settings: SettingsState,
}

impl Default for UbiCraftApp {
    fn default() -> Self {
        Self {
            view: ActiveView::Welcome,
            help_tab: HelpTab::Overview,
            lang: i18n::lang_for_code("en"),
            dark_mode: true,
            zoom_factor: 1.0,
            show_welcome_on_startup: true,
            sim_config: SimulationConfig::default(),
            export_preview: None,
            chat: ChatDockState::default(),
            settings: SettingsState::default(),
        }
    }
}

impl UbiCraftApp {
    fn t(&self, id: &str) -> String {
        i18n::tr(self.lang, id)
    }

    fn apply_theme_zoom_and_shortcuts(&mut self, ctx: &egui::Context) {
        let (scroll_delta, toggle_chat, open_settings) = ctx.input(|i| {
            let scroll = if i.modifiers.ctrl {
                i.smooth_scroll_delta.y
            } else {
                0.0
            };
            let chat = i.modifiers.ctrl && i.key_pressed(egui::Key::J);
            let settings = i.modifiers.ctrl && i.key_pressed(egui::Key::Comma);
            (scroll, chat, settings)
        });
        if scroll_delta.abs() > 0.01 {
            let factor = if scroll_delta > 0.0 { 1.05 } else { 0.95 };
            self.zoom_factor = (self.zoom_factor * factor).clamp(0.75, 2.0);
        }
        if toggle_chat {
            self.chat.open = !self.chat.open;
        }
        if open_settings {
            self.view = ActiveView::Settings;
        }
        ctx.set_pixels_per_point(self.zoom_factor);

        if self.dark_mode {
            ctx.set_visuals(egui::Visuals::dark());
        } else {
            ctx.set_visuals(egui::Visuals::light());
        }
    }

    fn render_welcome(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        ui.heading(i18n::tr(lang, "ui.app.title"));
        ui.label(i18n::tr(lang, "ui.app.tagline"));
        ui.add_space(12.0);

        let st = status();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("15y Simulator: {}y horizon", st.horizon_years));
            ui.separator();
            ui.label(format!(
                "Utopias: {} pre-AI / {} sci-fi",
                st.pre_ai_utopias_count, st.scifi_equilibria_count
            ));
            ui.separator();
            ui.label(format!(
                "Policies: {} / Parallels: {}",
                st.rollout_mechanisms_count, st.historical_parallels_count
            ));
        });

        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            if ui.button(i18n::tr(lang, "ui.welcome.card1")).clicked() {
                self.view = ActiveView::Simulator;
            }
            if ui.button(i18n::tr(lang, "ui.welcome.card2")).clicked() {
                self.view = ActiveView::Utopias;
            }
            if ui.button(i18n::tr(lang, "ui.welcome.card3")).clicked() {
                self.view = ActiveView::Policies;
            }
        });

        ui.add_space(12.0);
        ui.checkbox(
            &mut self.show_welcome_on_startup,
            i18n::tr(lang, "ui.welcome.show_startup"),
        );
    }

    fn render_simulator(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        ui.heading(i18n::tr(lang, "ui.sim.heading"));
        ui.add_space(6.0);

        // One-click scenario presets
        ui.horizontal_wrapped(|ui| {
            ui.strong(i18n::tr(lang, "ui.sim.presets"));
            for preset in scenario_presets() {
                if ui
                    .button(&preset.label)
                    .on_hover_text(&preset.thesis)
                    .clicked()
                {
                    self.sim_config = preset.config;
                    self.export_preview = None;
                }
            }
        });

        ui.add_space(6.0);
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

        charts::render_transition_chart(ui, &report, lang, self.dark_mode);
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            if ui.button(i18n::tr(lang, "ui.sim.export_md")).clicked() {
                self.export_preview = Some(export_markdown_brief(&report));
            }
            if ui.button(i18n::tr(lang, "ui.sim.export_json")).clicked() {
                self.export_preview = Some(
                    export_json_brief(&report).unwrap_or_else(|e| format!("Export error: {e}")),
                );
            }
            if self.export_preview.is_some()
                && ui.button(i18n::tr(lang, "ui.sim.hide_export")).clicked()
            {
                self.export_preview = None;
            }
        });

        if let Some(preview) = &self.export_preview {
            ui.group(|ui| {
                egui::ScrollArea::vertical()
                    .max_height(140.0)
                    .show(ui, |ui| {
                        ui.monospace(preview);
                    });
            });
        }

        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for row in &report.years {
                ui.monospace(format!(
                    "{} | disp {:>5.1}% | bot cost {:>5.1} | abundance {:>5.1} | infl {:>5.2}% | pp {:>5.1} | {}",
                    row.year,
                    row.displacement_pct,
                    row.bot_cost_index,
                    row.abundance_index,
                    row.inflation_pressure_pct,
                    row.purchasing_power_index,
                    row.regime
                ));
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

    fn render_global_south(&self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.gs.heading"));
        ui.label(self.t("ui.gs.subtitle"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for case in global_south_cases() {
                ui.group(|ui| {
                    ui.strong(&case.country);
                    ui.label(format!("Context: {}", case.poverty_context));
                    ui.label(format!("Sink risk: {}", case.sink_risk));
                    ui.label(format!(
                        "PRC hardware factor: {}",
                        case.prc_hardware_leapfrog
                    ));
                    ui.label(format!(
                        "Transfer & DPI rails: {}",
                        case.transfer_and_dpi_rails
                    ));
                    ui.label(format!("Uplift path: {}", case.uplift_path));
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

    fn render_meaning(&self, ui: &mut egui::Ui) {
        ui.heading(self.t("ui.meaning.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for pillar in meaning_pillars() {
                ui.group(|ui| {
                    ui.strong(&pillar.arena);
                    ui.label(&pillar.activities);
                    ui.label(&pillar.status_signal);
                    ui.label(&pillar.guard_against);
                });
            }
        });
    }

    fn render_help(&mut self, ui: &mut egui::Ui) {
        let lang = self.lang;
        ui.heading(i18n::tr(lang, "ui.help.heading"));
        ui.horizontal(|ui| {
            ui.selectable_value(
                &mut self.help_tab,
                HelpTab::Overview,
                i18n::tr(lang, "ui.help.tab_overview"),
            );
            ui.selectable_value(
                &mut self.help_tab,
                HelpTab::BundledSkills,
                i18n::tr(lang, "ui.help.tab_skills"),
            );
            ui.selectable_value(
                &mut self.help_tab,
                HelpTab::About,
                i18n::tr(lang, "ui.help.tab_about"),
            );
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| match self.help_tab {
            HelpTab::Overview => {
                ui.label(HELP_MD);
            }
            HelpTab::BundledSkills => {
                ui.monospace(ADVISOR_SKILL_MD);
            }
            HelpTab::About => {
                let st = status();
                ui.strong(format!("{} v{}", st.app, st.version));
                ui.label(&st.stance);
                ui.label("MIT OR Apache-2.0 -- Pure-Rust ArtCraft desktop workbench.");
            }
        });
    }
}

impl eframe::App for UbiCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.apply_theme_zoom_and_shortcuts(&ctx);

        let top_lang = self.lang;
        egui::Panel::top("top_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(i18n::tr(top_lang, "ui.app.title"));
                ui.separator();
                let theme_key = if self.dark_mode {
                    "ui.theme.light"
                } else {
                    "ui.theme.dark"
                };
                if ui.button(i18n::tr(top_lang, theme_key)).clicked() {
                    self.dark_mode = !self.dark_mode;
                }
                if ui.button(i18n::tr(top_lang, "ui.chat.toggle")).clicked() {
                    self.chat.open = !self.chat.open;
                }
                if ui.button(i18n::tr(top_lang, "ui.nav.settings")).clicked() {
                    self.view = ActiveView::Settings;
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
            .default_size(205.0)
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
                    ActiveView::GlobalSouth,
                    i18n::tr(nav_lang, "ui.nav.global_south"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Objections,
                    i18n::tr(nav_lang, "ui.nav.objections"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Meaning,
                    i18n::tr(nav_lang, "ui.nav.meaning"),
                );
                ui.separator();
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Settings,
                    i18n::tr(nav_lang, "ui.nav.settings"),
                );
                ui.selectable_value(
                    &mut self.view,
                    ActiveView::Help,
                    i18n::tr(nav_lang, "ui.nav.help"),
                );
            });

        if self.chat.open {
            let chat_lang = self.lang;
            let active_label = self.view.label();
            egui::Panel::right("chat_dock")
                .default_size(360.0)
                .min_size(280.0)
                .max_size(480.0)
                .resizable(true)
                .show(ui, |ui| {
                    self.chat
                        .render(ui, &self.sim_config, active_label, chat_lang);
                });
            if self.chat.open_settings_requested {
                self.chat.open_settings_requested = false;
                self.settings.section = SettingsSection::Llm;
                self.view = ActiveView::Settings;
            }
        }

        let mut reset_requested = false;
        egui::CentralPanel::default().show(ui, |ui| match self.view {
            ActiveView::Welcome => self.render_welcome(ui),
            ActiveView::Simulator => self.render_simulator(ui),
            ActiveView::Utopias => self.render_utopias(ui),
            ActiveView::Policies => self.render_policies(ui),
            ActiveView::GlobalSouth => self.render_global_south(ui),
            ActiveView::Objections => self.render_objections(ui),
            ActiveView::Meaning => self.render_meaning(ui),
            ActiveView::Settings => self.settings.render(
                ui,
                &mut self.chat.cfg,
                &mut self.dark_mode,
                &mut self.zoom_factor,
                &mut self.lang,
                &mut reset_requested,
            ),
            ActiveView::Help => self.render_help(ui),
        });

        if reset_requested {
            self.sim_config = SimulationConfig::default();
            self.export_preview = None;
            self.show_welcome_on_startup = true;
            self.chat.clear_messages();
        }
    }
}

fn run_smoke_test() -> Result<(), String> {
    let app = UbiCraftApp::default();
    let st = status();
    let sim = simulate_transition(&app.sim_config);
    let pillars = meaning_pillars();
    let presets = scenario_presets();
    if sim.years.is_empty()
        || st.pre_ai_utopias_count < 7
        || st.scifi_equilibria_count < 5
        || pillars.len() < 5
        || presets.len() < 4
    {
        return Err("smoke test failed: incomplete domain datasets".to_string());
    }
    let title = app.t("ui.app.title");
    if title.is_empty() {
        return Err("smoke test failed: i18n title empty".to_string());
    }
    println!(
        "ubicraft smoke-test OK: v{} | {} pre-AI utopias | {} sci-fi | {} meaning pillars | {} presets | {}",
        st.version,
        st.pre_ai_utopias_count,
        st.scifi_equilibria_count,
        pillars.len(),
        presets.len(),
        sim.summary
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
        viewport: egui::ViewportBuilder::default().with_inner_size([1320.0, 820.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ubicraft -- p(utopia) Workbench",
        options,
        Box::new(|_cc| Ok(Box::new(UbiCraftApp::default()))),
    )
}
