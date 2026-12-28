//! `ubicraft-app` -- pure-Rust egui desktop workbench for the speculative
//! 15-year (2026-2041) p(utopia) transition to cheap robotics and UBI/UHI.

mod charts;
mod chat_dock;
mod help_center;
mod i18n;
mod settings_view;

use chat_dock::ChatDockState;
use clap::Parser;
use craft_biz_ui::i18n::{locale_selector, LocaleState};
use craft_biz_ui::skins::{self, SkinId, SkinPalette, SkinState};
use craft_i18n::Lang;
use eframe::egui::{self, FontFamily, FontId, TextStyle};
use help_center::{HelpCenterTab, HelpModalsState, PaletteAction};
use settings_view::{SettingsSection, SettingsState};
use ubicraft_core::{
    export_json_brief, export_markdown_brief, global_south_cases, historical_parallels,
    meaning_pillars, objections, rollout_mechanisms, scenario_presets, scifi_equilibria,
    simulate_transition, status, utopia_comparisons, validate_help_md, FundingModel, RolloutRegion,
    SimulationConfig, TransferMode,
};

#[derive(Parser, Debug)]
#[command(
    name = "ubicraft-app",
    version,
    about = "Speculative 15-year UBI/UHI p(utopia) workbench"
)]
struct Cli {
    /// Boot state, validate datasets, HELP.md sections, and i18n, then exit 0.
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
        }
    }
}

struct UbiCraftApp {
    view: ActiveView,
    locale: LocaleState,
    lang: Lang,
    skin: SkinState,
    show_nav_rail: bool,
    zoom_factor: f32,
    show_welcome_on_startup: bool,
    sim_config: SimulationConfig,
    export_preview: Option<String>,
    chat: ChatDockState,
    settings: SettingsState,
    help: HelpModalsState,
}

impl Default for UbiCraftApp {
    fn default() -> Self {
        let locale = LocaleState::load("ubicraft");
        let lang = i18n::lang_for_code(locale.locale.code());
        i18n::set_active(locale.locale.code());
        Self {
            view: ActiveView::Welcome,
            locale,
            lang,
            skin: SkinState::load("ubicraft"),
            show_nav_rail: true,
            zoom_factor: 1.0,
            show_welcome_on_startup: true,
            sim_config: SimulationConfig::default(),
            export_preview: None,
            chat: ChatDockState::default(),
            settings: SettingsState::default(),
            help: HelpModalsState::default(),
        }
    }
}

impl UbiCraftApp {
    fn t(&self, id: &str) -> String {
        i18n::tr(self.lang, id)
    }

    fn apply_theme_typography_zoom_and_shortcuts(&mut self, ctx: &egui::Context) {
        let mut quit_requested = false;
        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            if ctrl && i.smooth_scroll_delta.y.abs() > 0.01 {
                let factor = if i.smooth_scroll_delta.y > 0.0 {
                    1.06
                } else {
                    0.94
                };
                self.zoom_factor = (self.zoom_factor * factor).clamp(0.80, 2.25);
            }
            if (ctrl && i.modifiers.shift && i.key_pressed(egui::Key::P))
                || (ctrl && i.key_pressed(egui::Key::K))
            {
                self.help.palette_open = !self.help.palette_open;
            }
            if i.key_pressed(egui::Key::F1) || (ctrl && i.key_pressed(egui::Key::Slash)) {
                self.help.shortcuts_open = !self.help.shortcuts_open;
            }
            if ctrl && i.key_pressed(egui::Key::J) {
                self.chat.open = !self.chat.open;
            }
            if ctrl && i.key_pressed(egui::Key::Comma) {
                self.view = ActiveView::Settings;
            }
            if ctrl && i.key_pressed(egui::Key::B) {
                self.show_nav_rail = !self.show_nav_rail;
            }
            if ctrl && i.key_pressed(egui::Key::N) {
                self.sim_config = SimulationConfig::default();
                self.export_preview = None;
                self.view = ActiveView::Simulator;
            }
            if ctrl && i.key_pressed(egui::Key::E) {
                let report = simulate_transition(&self.sim_config);
                self.export_preview = Some(export_markdown_brief(&report));
                self.view = ActiveView::Simulator;
            }
            if ctrl && i.key_pressed(egui::Key::Equals) {
                self.zoom_factor = (self.zoom_factor * 1.1).clamp(0.80, 2.25);
            }
            if ctrl && i.key_pressed(egui::Key::Minus) {
                self.zoom_factor = (self.zoom_factor / 1.1).clamp(0.80, 2.25);
            }
            if ctrl && i.key_pressed(egui::Key::Num0) {
                self.zoom_factor = 1.0;
            }
            if ctrl && i.key_pressed(egui::Key::Q) {
                quit_requested = true;
            }
        });

        if quit_requested {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }

        // Preserve OS native HiDPI scaling by using set_zoom_factor (NEVER set_pixels_per_point).
        ctx.set_zoom_factor(self.zoom_factor);

        // Apply full 11-palette craft-biz-ui cockpit skin
        self.skin.apply_to_ctx(ctx);

        ctx.all_styles_mut(|style| {
            style.text_styles.insert(
                TextStyle::Heading,
                FontId::new(22.0, FontFamily::Proportional),
            );
            style
                .text_styles
                .insert(TextStyle::Body, FontId::new(16.0, FontFamily::Proportional));
            style.text_styles.insert(
                TextStyle::Button,
                FontId::new(15.0, FontFamily::Proportional),
            );
            style.text_styles.insert(
                TextStyle::Monospace,
                FontId::new(14.0, FontFamily::Monospace),
            );
            style.text_styles.insert(
                TextStyle::Small,
                FontId::new(13.0, FontFamily::Proportional),
            );
            style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        });
    }

    fn apply_palette_action(&mut self, action: PaletteAction) {
        match action {
            PaletteAction::OpenView("welcome") => self.view = ActiveView::Welcome,
            PaletteAction::OpenView("simulator") => self.view = ActiveView::Simulator,
            PaletteAction::OpenView("utopias") => self.view = ActiveView::Utopias,
            PaletteAction::OpenView("policies") => self.view = ActiveView::Policies,
            PaletteAction::OpenView("global_south") => self.view = ActiveView::GlobalSouth,
            PaletteAction::OpenView("objections") => self.view = ActiveView::Objections,
            PaletteAction::OpenView("meaning") => self.view = ActiveView::Meaning,
            PaletteAction::OpenView("settings") => self.view = ActiveView::Settings,
            PaletteAction::OpenView(_) => {}
            PaletteAction::ApplyPreset(id) => {
                if let Some(p) = scenario_presets().into_iter().find(|p| p.id == id) {
                    self.sim_config = p.config;
                    self.export_preview = None;
                    self.view = ActiveView::Simulator;
                }
            }
            PaletteAction::ToggleChat => self.chat.open = !self.chat.open,
            PaletteAction::ToggleTheme => {
                if !self.skin.palette().is_light {
                    self.skin.skin = SkinId::DaylightStudio;
                } else {
                    self.skin.skin = self.skin.last_dark;
                }
                self.skin.save();
            }
            PaletteAction::ToggleNavRail => self.show_nav_rail = !self.show_nav_rail,
            PaletteAction::ZoomIn => self.zoom_factor = (self.zoom_factor * 1.1).clamp(0.80, 2.25),
            PaletteAction::ZoomOut => self.zoom_factor = (self.zoom_factor / 1.1).clamp(0.80, 2.25),
            PaletteAction::ZoomReset => self.zoom_factor = 1.0,
            PaletteAction::ExportMarkdown => {
                let report = simulate_transition(&self.sim_config);
                self.export_preview = Some(export_markdown_brief(&report));
                self.view = ActiveView::Simulator;
            }
            PaletteAction::ExportJson => {
                let report = simulate_transition(&self.sim_config);
                self.export_preview = Some(
                    export_json_brief(&report)
                        .unwrap_or_else(|e| i18n::t("Export error: {err}").replace("{err}", &e)),
                );
                self.view = ActiveView::Simulator;
            }
            PaletteAction::OpenHelp(tab) => self.help.open_help_on(tab),
            PaletteAction::OpenShortcuts => self.help.shortcuts_open = true,
            PaletteAction::OpenAbout => self.help.about_open = true,
        }
    }

    fn render_menu_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let lang = self.lang;
        egui::MenuBar::new().ui(ui, |ui| {
            // File
            ui.menu_button(i18n::tr(lang, "menu.file"), |ui| {
                if ui.button(i18n::tr(lang, "menu.file.new")).clicked() {
                    self.sim_config = SimulationConfig::default();
                    self.export_preview = None;
                    self.view = ActiveView::Simulator;
                    ui.close();
                }
                ui.separator();
                if ui.button(i18n::tr(lang, "menu.file.export_md")).clicked() {
                    let report = simulate_transition(&self.sim_config);
                    self.export_preview = Some(export_markdown_brief(&report));
                    self.view = ActiveView::Simulator;
                    ui.close();
                }
                if ui.button(i18n::tr(lang, "menu.file.export_json")).clicked() {
                    let report = simulate_transition(&self.sim_config);
                    self.export_preview =
                        Some(export_json_brief(&report).unwrap_or_else(|e| {
                            i18n::t("Export error: {err}").replace("{err}", &e)
                        }));
                    self.view = ActiveView::Simulator;
                    ui.close();
                }
                ui.separator();
                if ui.button(i18n::tr(lang, "menu.file.quit")).clicked() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    ui.close();
                }
            });

            // Edit
            ui.menu_button(i18n::tr(lang, "menu.edit"), |ui| {
                if ui.button(i18n::tr(lang, "menu.edit.llm")).clicked() {
                    self.settings.section = SettingsSection::Llm;
                    self.view = ActiveView::Settings;
                    ui.close();
                }
                if ui.button(i18n::tr(lang, "menu.edit.prefs")).clicked() {
                    self.settings.section = SettingsSection::Appearance;
                    self.view = ActiveView::Settings;
                    ui.close();
                }
            });

            // View
            ui.menu_button(i18n::tr(lang, "menu.view"), |ui| {
                if ui.button(i18n::tr(lang, "menu.view.zoom_in")).clicked() {
                    self.zoom_factor = (self.zoom_factor * 1.1).clamp(0.80, 2.25);
                    ui.close();
                }
                if ui.button(i18n::tr(lang, "menu.view.zoom_out")).clicked() {
                    self.zoom_factor = (self.zoom_factor / 1.1).clamp(0.80, 2.25);
                    ui.close();
                }
                if ui.button(i18n::tr(lang, "menu.view.zoom_reset")).clicked() {
                    self.zoom_factor = 1.0;
                    ui.close();
                }
                ui.separator();
                if ui
                    .checkbox(
                        &mut self.show_nav_rail,
                        i18n::tr(lang, "menu.view.nav_rail"),
                    )
                    .clicked()
                {
                    ui.close();
                }
                ui.menu_button(i18n::tr(lang, "menu.view.theme"), |ui| {
                    if ui.button(i18n::tr(lang, "ui.theme.dark")).clicked() {
                        self.skin.skin = self.skin.last_dark;
                        self.skin.save();
                        ui.close();
                    }
                    if ui.button(i18n::tr(lang, "ui.theme.light")).clicked() {
                        self.skin.skin = SkinId::DaylightStudio;
                        self.skin.save();
                        ui.close();
                    }
                });
            });

            // Domain middle menu: Scenarios
            ui.menu_button(i18n::tr(lang, "menu.scenarios"), |ui| {
                for preset in scenario_presets() {
                    if ui
                        .button(i18n::t(&preset.label))
                        .on_hover_text(i18n::t(&preset.thesis))
                        .clicked()
                    {
                        self.sim_config = preset.config;
                        self.export_preview = None;
                        self.view = ActiveView::Simulator;
                        ui.close();
                    }
                }
            });

            // Window
            ui.menu_button(i18n::tr(lang, "menu.window"), |ui| {
                if ui.button(i18n::tr(lang, "menu.window.reset")).clicked() {
                    self.show_nav_rail = true;
                    self.chat.open = true;
                    self.zoom_factor = 1.0;
                    ui.close();
                }
                if ui
                    .checkbox(&mut self.chat.open, i18n::tr(lang, "ui.chat.toggle"))
                    .clicked()
                {
                    ui.close();
                }
                ui.separator();
                for (view, key) in [
                    (ActiveView::Welcome, "ui.nav.welcome"),
                    (ActiveView::Simulator, "ui.nav.simulator"),
                    (ActiveView::Utopias, "ui.nav.utopias"),
                    (ActiveView::Policies, "ui.nav.policies"),
                    (ActiveView::GlobalSouth, "ui.nav.global_south"),
                    (ActiveView::Objections, "ui.nav.objections"),
                    (ActiveView::Meaning, "ui.nav.meaning"),
                    (ActiveView::Settings, "ui.nav.settings"),
                ] {
                    if ui.button(i18n::tr(lang, key)).clicked() {
                        self.view = view;
                        ui.close();
                    }
                }
            });

            // Help (Full 11-item Craft Help Suite)
            ui.menu_button(i18n::tr(lang, "menu.help"), |ui| {
                if ui.button(i18n::tr(lang, "menu.help.palette")).clicked() {
                    self.help.palette_open = true;
                    ui.close();
                }
                if ui.button(i18n::tr(lang, "menu.help.shortcuts")).clicked() {
                    self.help.shortcuts_open = true;
                    ui.close();
                }
                ui.separator();
                for (key, tab) in [
                    ("menu.help.getting_started", HelpCenterTab::GetStarted),
                    ("menu.help.usage", HelpCenterTab::Usage),
                    ("menu.help.tips", HelpCenterTab::Tips),
                    ("menu.help.pitfalls", HelpCenterTab::Pitfalls),
                    ("menu.help.planned", HelpCenterTab::Planned),
                    ("menu.help.skills", HelpCenterTab::BundledSkills),
                    ("menu.help.docs", HelpCenterTab::ProjectDocs),
                ] {
                    if ui.button(i18n::tr(lang, key)).clicked() {
                        self.help.open_help_on(tab);
                        ui.close();
                    }
                }
                ui.separator();
                if ui.button(i18n::tr(lang, "menu.help.licenses")).clicked() {
                    self.help.licenses_open = true;
                    ui.close();
                }
                if ui.button(i18n::tr(lang, "menu.help.about")).clicked() {
                    self.help.about_open = true;
                    ui.close();
                }
            });

            // Right-aligned status + 11-palette skin toolbar + 7-locale selector
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if locale_selector(ui, "ubicraft_top_lang", &mut self.locale.locale) {
                    self.locale.save();
                    self.lang = i18n::lang_for_code(self.locale.locale.code());
                    i18n::set_active(self.locale.locale.code());
                }
                skins::skin_toolbar_controls(ui, &mut self.skin);
                ui.small(format!(
                    "{} | {:.0}%",
                    i18n::tr(lang, "ui.badge.safe_rust"),
                    self.zoom_factor * 100.0
                ));
            });
        });
    }

    fn render_welcome(&mut self, ui: &mut egui::Ui, palette: &SkinPalette) {
        let lang = self.lang;
        skins::skin_card(ui, palette, |ui| {
            ui.heading(i18n::tr(lang, "ui.app.title"));
            ui.label(i18n::tr(lang, "ui.app.tagline"));
            ui.add_space(10.0);

            let st = status();
            ui.horizontal_wrapped(|ui| {
                skins::status_led(ui, palette.accent_ok);
                ui.label(
                    i18n::t("15y Simulator: {years}y horizon")
                        .replace("{years}", &st.horizon_years.to_string()),
                );
                ui.separator();
                skins::status_led(ui, palette.accent_a);
                ui.label(
                    i18n::t("Utopias: {pre_ai} pre-AI / {scifi} sci-fi")
                        .replace("{pre_ai}", &st.pre_ai_utopias_count.to_string())
                        .replace("{scifi}", &st.scifi_equilibria_count.to_string()),
                );
                ui.separator();
                skins::status_led(ui, palette.accent_b);
                ui.label(
                    i18n::t("Policies: {policies} / Global South: {gs} / Parallels: {parallels}")
                        .replace("{policies}", &st.rollout_mechanisms_count.to_string())
                        .replace("{gs}", &st.global_south_cases_count.to_string())
                        .replace("{parallels}", &st.historical_parallels_count.to_string()),
                );
            });
        });

        ui.add_space(12.0);
        skins::skin_card(ui, palette, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(i18n::tr(lang, "ui.welcome.card1")).clicked() {
                    self.view = ActiveView::Simulator;
                }
                if ui.button(i18n::tr(lang, "ui.welcome.card2")).clicked() {
                    self.view = ActiveView::Utopias;
                }
                if ui.button(i18n::tr(lang, "ui.welcome.card3")).clicked() {
                    self.view = ActiveView::GlobalSouth;
                }
            });

            ui.add_space(10.0);
            ui.checkbox(
                &mut self.show_welcome_on_startup,
                i18n::tr(lang, "ui.welcome.show_startup"),
            );
        });
    }

    fn render_simulator(&mut self, ui: &mut egui::Ui, palette: &SkinPalette) {
        let lang = self.lang;
        ui.heading(i18n::tr(lang, "ui.sim.heading"));
        ui.add_space(6.0);

        skins::skin_card(ui, palette, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.strong(i18n::tr(lang, "ui.sim.presets"));
                for preset in scenario_presets() {
                    if ui
                        .button(i18n::t(&preset.label))
                        .on_hover_text(i18n::t(&preset.thesis))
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
        });

        ui.add_space(6.0);
        let report = simulate_transition(&self.sim_config);
        let final_row = report.years.last();
        let horizon = report.config.horizon_years.clamp(1, 30);
        let regime_verdict = if report.reaches_uhi {
            i18n::t("enters Musk UHI abundance regime")
        } else {
            i18n::t("stabilizes in UBI transition regime")
        };
        let localized_summary = i18n::t(
            "Over {horizon} years ({start}-{end}), cheap bots reach cost index {cost} and {disp}% displacement; peak inflation {infl}%, final purchasing power {pp} ({regime_verdict}).",
        )
        .replace("{horizon}", &horizon.to_string())
        .replace("{start}", &report.config.start_year.to_string())
        .replace("{end}", &(report.config.start_year + horizon).to_string())
        .replace(
            "{cost}",
            &format!("{:.1}", final_row.map_or(100.0, |r| r.bot_cost_index)),
        )
        .replace(
            "{disp}",
            &format!("{:.1}", final_row.map_or(0.0, |r| r.displacement_pct)),
        )
        .replace("{infl}", &format!("{:.2}", report.peak_inflation_pct))
        .replace(
            "{pp}",
            &format!("{:.1}", report.final_purchasing_power_index),
        )
        .replace("{regime_verdict}", &regime_verdict);

        skins::skin_card(ui, palette, |ui| {
            ui.horizontal_wrapped(|ui| {
                skins::status_led(
                    ui,
                    if report.reaches_uhi {
                        palette.accent_ok
                    } else if report.peak_inflation_pct > 4.0 {
                        palette.accent_warn
                    } else {
                        palette.accent_a
                    },
                );
                ui.label(&localized_summary);
            });
            ui.add_space(6.0);

            charts::render_transition_chart(ui, &report, lang, palette);
            ui.add_space(6.0);

            ui.horizontal(|ui| {
                if ui.button(i18n::tr(lang, "ui.sim.export_md")).clicked() {
                    self.export_preview = Some(export_markdown_brief(&report));
                }
                if ui.button(i18n::tr(lang, "ui.sim.export_json")).clicked() {
                    self.export_preview =
                        Some(export_json_brief(&report).unwrap_or_else(|e| {
                            i18n::t("Export error: {err}").replace("{err}", &e)
                        }));
                }
                if self.export_preview.is_some()
                    && ui.button(i18n::tr(lang, "ui.sim.hide_export")).clicked()
                {
                    self.export_preview = None;
                }
            });
        });

        if let Some(preview) = &self.export_preview {
            ui.add_space(6.0);
            skins::skin_card(ui, palette, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(140.0)
                    .show(ui, |ui| {
                        ui.monospace(preview);
                    });
            });
        }

        ui.add_space(6.0);
        let col_disp = i18n::t("disp");
        let col_bot_cost = i18n::t("bot cost");
        let col_abundance = i18n::t("abundance");
        let col_infl = i18n::t("infl");
        let col_pp = i18n::t("pp");
        skins::skin_card(ui, palette, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for row in &report.years {
                    ui.monospace(format!(
                        "{} | {} {:>5.1}% | {} {:>5.1} | {} {:>5.1} | {} {:>5.2}% | {} {:>5.1} | {}",
                        row.year,
                        col_disp,
                        row.displacement_pct,
                        col_bot_cost,
                        row.bot_cost_index,
                        col_abundance,
                        row.abundance_index,
                        col_infl,
                        row.inflation_pressure_pct,
                        col_pp,
                        row.purchasing_power_index,
                        i18n::t(&row.regime)
                    ));
                }
            });
        });
    }

    fn render_utopias(&self, ui: &mut egui::Ui, palette: &SkinPalette) {
        ui.heading(self.t("ui.utopias.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.strong(self.t("ui.utopias.pre_ai"));
            for u in utopia_comparisons() {
                skins::skin_card(ui, palette, |ui| {
                    ui.strong(format!(
                        "{} -- {} ({})",
                        i18n::t(&u.title),
                        i18n::t(&u.author),
                        i18n::t(&u.year)
                    ));
                    ui.label(i18n::t(&u.labor_assumption));
                    ui.label(i18n::t(&u.why_weak_parallel));
                });
            }
            ui.add_space(10.0);
            ui.strong(self.t("ui.utopias.scifi"));
            for s in scifi_equilibria() {
                skins::skin_card(ui, palette, |ui| {
                    ui.strong(format!("{} ({})", i18n::t(&s.title), i18n::t(&s.creator)));
                    ui.label(i18n::t(&s.abundance_engine));
                    ui.label(i18n::t(&s.human_purpose_model));
                    ui.colored_label(palette.accent_warn, i18n::t(&s.risk_or_failure_mode));
                    ui.label(i18n::t(&s.p_utopia_lesson));
                });
            }
        });
    }

    fn render_policies(&self, ui: &mut egui::Ui, palette: &SkinPalette) {
        ui.heading(self.t("ui.policies.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for m in rollout_mechanisms() {
                let (tag_key, led_col) = match m.region {
                    RolloutRegion::West => ("[WEST]", palette.accent_a),
                    RolloutRegion::Prc => ("[PRC]", palette.accent_b),
                    RolloutRegion::GlobalConcept => ("[UHI]", palette.accent_ok),
                };
                skins::skin_card(ui, palette, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        skins::status_led(ui, led_col);
                        ui.strong(format!("{} {}", i18n::t(tag_key), i18n::t(&m.name)));
                    });
                    ui.label(i18n::t(&m.stealth_gradual_path));
                    ui.label(i18n::t(&m.strengths));
                    ui.colored_label(palette.text_secondary, i18n::t(&m.constraints));
                });
            }
        });
    }

    fn render_global_south(&self, ui: &mut egui::Ui, palette: &SkinPalette) {
        ui.heading(self.t("ui.gs.heading"));
        ui.label(self.t("ui.gs.subtitle"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for case in global_south_cases() {
                skins::skin_card(ui, palette, |ui| {
                    ui.strong(i18n::t(&case.country));
                    ui.label(
                        i18n::t("Context: {val}").replace("{val}", &i18n::t(&case.poverty_context)),
                    );
                    ui.colored_label(
                        palette.accent_warn,
                        i18n::t("Sink risk: {val}").replace("{val}", &i18n::t(&case.sink_risk)),
                    );
                    ui.label(
                        i18n::t("PRC hardware factor: {val}")
                            .replace("{val}", &i18n::t(&case.prc_hardware_leapfrog)),
                    );
                    ui.label(
                        i18n::t("Transfer & DPI rails: {val}")
                            .replace("{val}", &i18n::t(&case.transfer_and_dpi_rails)),
                    );
                    ui.colored_label(
                        palette.accent_ok,
                        i18n::t("Uplift path: {val}").replace("{val}", &i18n::t(&case.uplift_path)),
                    );
                });
            }
        });
    }

    fn render_objections(&self, ui: &mut egui::Ui, palette: &SkinPalette) {
        ui.heading(self.t("ui.objections.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for o in objections() {
                skins::skin_card(ui, palette, |ui| {
                    ui.strong(i18n::t(&o.topic));
                    ui.colored_label(palette.accent_warn, i18n::t(&o.objection));
                    ui.label(i18n::t(&o.counter_argument));
                    ui.colored_label(palette.text_secondary, i18n::t(&o.remaining_nuance));
                });
            }
            ui.separator();
            for p in historical_parallels() {
                skins::skin_card(ui, palette, |ui| {
                    ui.strong(format!("{} ({})", i18n::t(&p.group), i18n::t(&p.era)));
                    ui.label(i18n::t(&p.what_they_did_instead_of_wages));
                    ui.colored_label(palette.text_secondary, i18n::t(&p.takeaway_and_caveat));
                });
            }
        });
    }

    fn render_meaning(&self, ui: &mut egui::Ui, palette: &SkinPalette) {
        ui.heading(self.t("ui.meaning.heading"));
        ui.add_space(8.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for pillar in meaning_pillars() {
                skins::skin_card(ui, palette, |ui| {
                    ui.strong(i18n::t(&pillar.arena));
                    ui.label(i18n::t(&pillar.activities));
                    ui.colored_label(palette.accent_ok, i18n::t(&pillar.status_signal));
                    ui.colored_label(palette.accent_warn, i18n::t(&pillar.guard_against));
                });
            }
        });
    }
}

impl eframe::App for UbiCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        i18n::set_active(self.locale.locale.code());
        self.apply_theme_typography_zoom_and_shortcuts(&ctx);

        egui::Panel::top("menu_bar").show(ui, |ui| {
            self.render_menu_bar(ui, &ctx);
        });

        let skin_palette = self.skin.palette();

        if self.show_nav_rail {
            let nav_lang = self.lang;
            egui::Panel::left("nav_rail")
                .default_size(220.0)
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
                    if ui.button(i18n::tr(nav_lang, "ui.nav.help")).clicked() {
                        self.help.open_help_on(HelpCenterTab::GetStarted);
                    }
                });
        }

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
                        .render(ui, &self.sim_config, active_label, chat_lang, &skin_palette);
                });
            if self.chat.open_settings_requested {
                self.chat.open_settings_requested = false;
                self.settings.section = SettingsSection::Llm;
                self.view = ActiveView::Settings;
            }
        }

        let mut reset_requested = false;
        let backdrop_style = self.skin.backdrop;
        let backdrop_intensity = self.skin.backdrop_intensity;
        let backdrop_time = if self.skin.animate_backdrop && backdrop_style.animated() {
            ctx.request_repaint();
            ctx.input(|i| i.time as f32)
        } else {
            skins::FROZEN_BACKDROP_TIME
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                skins::paint_backdrop(
                    ui,
                    &skin_palette,
                    backdrop_style,
                    backdrop_time,
                    0.35,
                    backdrop_intensity,
                );
                egui::Frame::NONE
                    .inner_margin(12.0)
                    .show(ui, |ui| match self.view {
                        ActiveView::Welcome => self.render_welcome(ui, &skin_palette),
                        ActiveView::Simulator => self.render_simulator(ui, &skin_palette),
                        ActiveView::Utopias => self.render_utopias(ui, &skin_palette),
                        ActiveView::Policies => self.render_policies(ui, &skin_palette),
                        ActiveView::GlobalSouth => self.render_global_south(ui, &skin_palette),
                        ActiveView::Objections => self.render_objections(ui, &skin_palette),
                        ActiveView::Meaning => self.render_meaning(ui, &skin_palette),
                        ActiveView::Settings => self.settings.render(
                            ui,
                            &mut self.chat.cfg,
                            &mut self.skin,
                            &mut self.zoom_factor,
                            &mut self.locale,
                            &mut self.lang,
                            &mut reset_requested,
                        ),
                    });
            });

        if reset_requested {
            self.sim_config = SimulationConfig::default();
            self.export_preview = None;
            self.show_welcome_on_startup = true;
            self.chat.clear_messages();
        }

        let presets_meta: Vec<(String, String)> = scenario_presets()
            .into_iter()
            .map(|p| (p.id, p.label))
            .collect();
        if let Some(action) = self
            .help
            .render_modals(&ctx, self.lang, &skin_palette, &presets_meta)
        {
            self.apply_palette_action(action);
        }
    }
}

fn run_smoke_test() -> Result<(), String> {
    let app = UbiCraftApp::default();
    let st = status();
    let sim = simulate_transition(&app.sim_config);
    let pillars = meaning_pillars();
    let presets = scenario_presets();
    if let Err(missing) = validate_help_md() {
        return Err(format!(
            "smoke test failed: HELP.md missing mandatory sections: {}",
            missing.join(", ")
        ));
    }
    if sim.years.is_empty()
        || st.pre_ai_utopias_count < 7
        || st.scifi_equilibria_count < 5
        || pillars.len() < 5
        || presets.len() < 6
    {
        return Err("smoke test failed: incomplete domain datasets".to_string());
    }
    let title = app.t("ui.app.title");
    if title.is_empty() {
        return Err("smoke test failed: i18n title empty".to_string());
    }
    println!(
        "ubicraft smoke-test OK: v{} | 7 HELP.md sections | {} pre-AI utopias | {} sci-fi | {} meaning pillars | {} presets | {}",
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
        viewport: egui::ViewportBuilder::default().with_inner_size([1360.0, 860.0]),
        ..Default::default()
    };
    eframe::run_native(
        "ubicraft -- p(utopia) Workbench",
        options,
        Box::new(|cc| {
            craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
            Ok(Box::new(UbiCraftApp::default()))
        }),
    )
}
