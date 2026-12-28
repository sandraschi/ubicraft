//! Craft-standard Help Center (7 HELP.md tabs + Bundled Skills + Project Files & Docs),
//! Command Palette (`Ctrl+Shift+P` / `Ctrl+K`), Keyboard Shortcuts (`F1` / `Ctrl+/`),
//! Licenses & Notices, and About dialogs per `CRAFT_MENU_BAR_STANDARD.md` section 2.3.

use crate::i18n;
use craft_biz_ui::skins::{self, SkinPalette};
use craft_i18n::Lang;
use eframe::egui::{self, RichText, ScrollArea, Vec2};
use ubicraft_core::{
    parse_help_sections, status, ADVISOR_SKILL_MD, COMMANDS_MD, HELP_MD, PRD_MD, README_MD,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpCenterTab {
    GetStarted,
    Functions,
    Usage,
    Tips,
    Pitfalls,
    Planned,
    OtherCrafts,
    BundledSkills,
    ProjectDocs,
}

impl HelpCenterTab {
    pub const ALL: [Self; 9] = [
        Self::GetStarted,
        Self::Functions,
        Self::Usage,
        Self::Tips,
        Self::Pitfalls,
        Self::Planned,
        Self::OtherCrafts,
        Self::BundledSkills,
        Self::ProjectDocs,
    ];

    #[must_use]
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::GetStarted => "ui.help.tab_get_started",
            Self::Functions => "ui.help.tab_functions",
            Self::Usage => "ui.help.tab_usage",
            Self::Tips => "ui.help.tab_tips",
            Self::Pitfalls => "ui.help.tab_pitfalls",
            Self::Planned => "ui.help.tab_planned",
            Self::OtherCrafts => "ui.help.tab_other_crafts",
            Self::BundledSkills => "ui.help.tab_skills",
            Self::ProjectDocs => "ui.help.tab_docs",
        }
    }

    #[must_use]
    pub fn help_heading(self) -> Option<&'static str> {
        match self {
            Self::GetStarted => Some("Get Started"),
            Self::Functions => Some("Functions"),
            Self::Usage => Some("Usage (GUI, CLI & MCP)"),
            Self::Tips => Some("Tips & Tricks"),
            Self::Pitfalls => Some("Common Pitfalls & Safety"),
            Self::Planned => Some("Planned Extensions"),
            Self::OtherCrafts => Some("Other Crafts"),
            Self::BundledSkills | Self::ProjectDocs => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmbeddedDoc {
    Help,
    Prd,
    Readme,
    Commands,
}

/// Actions dispatched from the Command Palette back to `UbiCraftApp`.
#[derive(Debug, Clone)]
pub enum PaletteAction {
    OpenView(&'static str),
    ApplyPreset(String),
    ToggleChat,
    ToggleTheme,
    ToggleNavRail,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ExportMarkdown,
    ExportJson,
    OpenHelp(HelpCenterTab),
    OpenShortcuts,
    OpenAbout,
}

pub struct HelpModalsState {
    pub help_open: bool,
    pub help_tab: HelpCenterTab,
    pub selected_doc: EmbeddedDoc,
    pub palette_open: bool,
    pub palette_query: String,
    pub shortcuts_open: bool,
    pub shortcuts_filter: String,
    pub licenses_open: bool,
    pub about_open: bool,
}

impl Default for HelpModalsState {
    fn default() -> Self {
        Self {
            help_open: false,
            help_tab: HelpCenterTab::GetStarted,
            selected_doc: EmbeddedDoc::Prd,
            palette_open: false,
            palette_query: String::new(),
            shortcuts_open: false,
            shortcuts_filter: String::new(),
            licenses_open: false,
            about_open: false,
        }
    }
}

impl HelpModalsState {
    pub fn open_help_on(&mut self, tab: HelpCenterTab) {
        self.help_tab = tab;
        self.help_open = true;
    }

    /// Render any open Help modals and return a Command Palette action if triggered.
    pub fn render_modals(
        &mut self,
        ctx: &egui::Context,
        lang: Lang,
        palette: &SkinPalette,
        preset_ids_and_labels: &[(String, String)],
    ) -> Option<PaletteAction> {
        let mut action = None;

        if self.help_open {
            self.render_help_center(ctx, lang, palette);
        }
        if self.palette_open {
            action = self.render_command_palette(ctx, lang, preset_ids_and_labels);
        }
        if self.shortcuts_open {
            self.render_shortcuts_modal(ctx, lang);
        }
        if self.licenses_open {
            self.render_licenses_modal(ctx, lang);
        }
        if self.about_open {
            self.render_about_modal(ctx, lang);
        }

        action
    }

    fn render_help_center(&mut self, ctx: &egui::Context, lang: Lang, palette: &SkinPalette) {
        let mut open = self.help_open;
        egui::Window::new(i18n::tr(lang, "ui.help.center_title"))
            .open(&mut open)
            .resizable(true)
            .collapsible(false)
            .default_size(Vec2::new(880.0, 620.0))
            .min_size(Vec2::new(760.0, 520.0))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    // Fixed 200px left tab list (CRAFT_MENU_BAR_STANDARD B.2 rule 4)
                    ui.vertical(|ui| {
                        ui.set_width(200.0);
                        for tab in HelpCenterTab::ALL {
                            ui.selectable_value(
                                &mut self.help_tab,
                                tab,
                                i18n::tr(lang, tab.i18n_key()),
                            );
                        }
                    });

                    ui.separator();

                    // Right reading pane
                    ui.vertical(|ui| {
                        let content = self.active_help_content();
                        ui.horizontal(|ui| {
                            ui.heading(i18n::tr(lang, self.help_tab.i18n_key()));
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(i18n::tr(lang, "ui.help.copy")).clicked() {
                                        ui.ctx().copy_text(content.clone());
                                    }
                                },
                            );
                        });

                        if self.help_tab == HelpCenterTab::ProjectDocs {
                            ui.horizontal(|ui| {
                                ui.selectable_value(
                                    &mut self.selected_doc,
                                    EmbeddedDoc::Prd,
                                    "PRD.md",
                                );
                                ui.selectable_value(
                                    &mut self.selected_doc,
                                    EmbeddedDoc::Readme,
                                    "README.md",
                                );
                                ui.selectable_value(
                                    &mut self.selected_doc,
                                    EmbeddedDoc::Help,
                                    "HELP.md",
                                );
                                ui.selectable_value(
                                    &mut self.selected_doc,
                                    EmbeddedDoc::Commands,
                                    "docs/commands.md",
                                );
                            });
                        }

                        ui.separator();
                        ScrollArea::vertical().show(ui, |ui| {
                            ui.set_max_width(680.0);
                            render_readable_markdown(ui, &content, palette);
                        });
                    });
                });
            });
        self.help_open = open;
    }

    fn active_help_content(&self) -> String {
        if let Some(heading) = self.help_tab.help_heading() {
            let sections = parse_help_sections(HELP_MD);
            return sections
                .into_iter()
                .find(|s| s.title == heading)
                .map_or_else(
                    || {
                        i18n::t("This app's HELP.md has no {heading} section yet.")
                            .replace("{heading}", heading)
                    },
                    |s| s.body,
                );
        }
        match self.help_tab {
            HelpCenterTab::BundledSkills => ADVISOR_SKILL_MD.to_string(),
            HelpCenterTab::ProjectDocs => match self.selected_doc {
                EmbeddedDoc::Help => HELP_MD.to_string(),
                EmbeddedDoc::Prd => PRD_MD.to_string(),
                EmbeddedDoc::Readme => README_MD.to_string(),
                EmbeddedDoc::Commands => COMMANDS_MD.to_string(),
            },
            _ => String::new(),
        }
    }

    fn render_command_palette(
        &mut self,
        ctx: &egui::Context,
        lang: Lang,
        preset_ids_and_labels: &[(String, String)],
    ) -> Option<PaletteAction> {
        let mut open = self.palette_open;
        let mut chosen: Option<PaletteAction> = None;

        let mut items: Vec<(String, PaletteAction)> = vec![
            (i18n::t("View: Welcome"), PaletteAction::OpenView("welcome")),
            (
                i18n::t("View: 15-Year Simulator"),
                PaletteAction::OpenView("simulator"),
            ),
            (
                i18n::t("View: Utopias and Sci-Fi"),
                PaletteAction::OpenView("utopias"),
            ),
            (
                i18n::t("View: West vs. PRC Rollouts"),
                PaletteAction::OpenView("policies"),
            ),
            (
                i18n::t("View: Global South (India & Nigeria)"),
                PaletteAction::OpenView("global_south"),
            ),
            (
                i18n::t("View: Objections and Parallels"),
                PaletteAction::OpenView("objections"),
            ),
            (
                i18n::t("View: Post-Work Meaning Lab"),
                PaletteAction::OpenView("meaning"),
            ),
            (
                i18n::t("Edit: Settings & LLM Discovery (Ctrl+,)"),
                PaletteAction::OpenView("settings"),
            ),
            (
                i18n::t("Window: Toggle Advisor Chat (Ctrl+J)"),
                PaletteAction::ToggleChat,
            ),
            (
                i18n::t("View: Toggle Navigation Rail (Ctrl+B)"),
                PaletteAction::ToggleNavRail,
            ),
            (
                i18n::t("View: Toggle Dark / Light Theme"),
                PaletteAction::ToggleTheme,
            ),
            (i18n::t("View: Zoom In (Ctrl+=)"), PaletteAction::ZoomIn),
            (i18n::t("View: Zoom Out (Ctrl+-)"), PaletteAction::ZoomOut),
            (
                i18n::t("View: Reset Zoom 100% (Ctrl+0)"),
                PaletteAction::ZoomReset,
            ),
            (
                i18n::t("File: Export Markdown Policy Brief (Ctrl+E)"),
                PaletteAction::ExportMarkdown,
            ),
            (
                i18n::t("File: Export JSON Policy Brief"),
                PaletteAction::ExportJson,
            ),
            (
                i18n::t("Help: Getting Started"),
                PaletteAction::OpenHelp(HelpCenterTab::GetStarted),
            ),
            (
                i18n::t("Help: Bundled Skills"),
                PaletteAction::OpenHelp(HelpCenterTab::BundledSkills),
            ),
            (
                i18n::t("Help: Keyboard Shortcuts (F1)"),
                PaletteAction::OpenShortcuts,
            ),
            (i18n::t("Help: About ubicraft"), PaletteAction::OpenAbout),
        ];
        for (id, label) in preset_ids_and_labels {
            let localized_label = i18n::t(label);
            items.push((
                i18n::t("Scenario Preset: {label}").replace("{label}", &localized_label),
                PaletteAction::ApplyPreset(id.clone()),
            ));
        }

        let query = self.palette_query.to_lowercase();
        let filtered: Vec<(String, PaletteAction)> = items
            .into_iter()
            .filter(|(label, _)| query.is_empty() || label.to_lowercase().contains(&query))
            .collect();

        egui::Window::new(i18n::tr(lang, "ui.help.palette_title"))
            .open(&mut open)
            .resizable(true)
            .collapsible(false)
            .default_size(Vec2::new(560.0, 420.0))
            .show(ctx, |ui| {
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut self.palette_query)
                        .desired_width(f32::INFINITY)
                        .hint_text(i18n::tr(lang, "ui.help.palette_hint")),
                );
                if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some((_, act)) = filtered.first() {
                        chosen = Some(act.clone());
                    }
                }
                ui.separator();
                ScrollArea::vertical().show(ui, |ui| {
                    for (label, act) in &filtered {
                        if ui.button(label).clicked() {
                            chosen = Some(act.clone());
                        }
                    }
                });
            });

        if chosen.is_some() {
            open = false;
            self.palette_query.clear();
        }
        self.palette_open = open;
        chosen
    }

    fn render_shortcuts_modal(&mut self, ctx: &egui::Context, lang: Lang) {
        let mut open = self.shortcuts_open;
        let shortcuts: &[(&str, &str, &str)] = &[
            ("General", "Ctrl+Shift+P / Ctrl+K", "Open Command Palette"),
            ("General", "F1 / Ctrl+/", "Open Keyboard Shortcuts"),
            ("General", "Ctrl+,", "Open Settings & LLM Discovery"),
            ("General", "Ctrl+Q", "Quit ubicraft"),
            ("Window", "Ctrl+J", "Toggle Advisor Chat Sidebar"),
            ("Window", "Ctrl+B", "Show / Hide Left Navigation Rail"),
            ("View", "Ctrl+Mouse Wheel", "Zoom In / Out"),
            ("View", "Ctrl+= / Ctrl+-", "Zoom In / Zoom Out"),
            ("View", "Ctrl+0", "Reset Zoom (100%)"),
            ("File", "Ctrl+N", "Reset Scenario to Defaults"),
            ("File", "Ctrl+E", "Export Markdown Policy Brief"),
        ];

        egui::Window::new(i18n::tr(lang, "ui.help.shortcuts_title"))
            .open(&mut open)
            .resizable(true)
            .collapsible(false)
            .default_size(Vec2::new(580.0, 440.0))
            .min_size(Vec2::new(560.0, 440.0))
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.shortcuts_filter)
                        .desired_width(f32::INFINITY)
                        .hint_text(i18n::tr(lang, "ui.help.filter_hint")),
                );
                ui.separator();
                let q = self.shortcuts_filter.to_lowercase();
                ScrollArea::vertical().show(ui, |ui| {
                    for (group, keys, desc) in shortcuts {
                        let group_t = i18n::t(group);
                        let desc_t = i18n::t(desc);
                        if !q.is_empty()
                            && !group_t.to_lowercase().contains(&q)
                            && !keys.to_lowercase().contains(&q)
                            && !desc_t.to_lowercase().contains(&q)
                        {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            ui.strong(format!("[{group_t}]"));
                            ui.monospace(*keys);
                            ui.label(desc_t);
                        });
                    }
                });
            });
        self.shortcuts_open = open;
    }

    fn render_licenses_modal(&mut self, ctx: &egui::Context, lang: Lang) {
        let mut open = self.licenses_open;
        egui::Window::new(i18n::tr(lang, "ui.help.licenses_title"))
            .open(&mut open)
            .resizable(true)
            .collapsible(false)
            .default_size(Vec2::new(600.0, 420.0))
            .show(ctx, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    ui.strong(i18n::t("ubicraft -- MIT OR Apache-2.0"));
                    ui.label(i18n::t(
                        "Safety guarantee: #![forbid(unsafe_code)] and clippy denies unwrap_used, expect_used, panic, todo, unimplemented, and unreachable across all workspace crates.",
                    ));
                    ui.separator();
                    ui.strong(i18n::t("Key Open-Source Dependencies"));
                    ui.monospace("- egui / eframe (MIT OR Apache-2.0)");
                    ui.monospace("- craft-i18n (storytold/craft-libs, MIT OR Apache-2.0)");
                    ui.monospace("- serde / serde_json (MIT OR Apache-2.0)");
                    ui.monospace("- clap (MIT OR Apache-2.0)");
                });
            });
        self.licenses_open = open;
    }

    fn render_about_modal(&mut self, ctx: &egui::Context, lang: Lang) {
        let mut open = self.about_open;
        let st = status();
        egui::Window::new(i18n::tr(lang, "ui.help.about_title"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_size(Vec2::new(480.0, 280.0))
            .show(ctx, |ui| {
                ui.heading(format!("{} v{}", st.app, st.version));
                ui.label(i18n::t(&st.stance));
                ui.add_space(6.0);
                ui.label(i18n::t(
                    "100% Safe Rust (0 unsafe) -- Pure-Rust ArtCraft desktop workbench for the 2026-2041 transition to cheap multi-size robotics and UBI/UHI.",
                ));
                ui.add_space(6.0);
                ui.monospace("https://github.com/sandraschi/ubicraft");
            });
        self.about_open = open;
    }
}

/// Render Markdown headings, bullets, code fences, and prose cleanly at 16px body size.
fn render_readable_markdown(ui: &mut egui::Ui, md: &str, palette: &SkinPalette) {
    let mut in_code = false;
    let mut code_buf = String::new();

    for line in md.lines() {
        if line.trim_start().starts_with("```") {
            if in_code {
                skins::skin_card(ui, palette, |ui| {
                    ui.monospace(code_buf.trim_end());
                });
                code_buf.clear();
                in_code = false;
            } else {
                in_code = true;
            }
            continue;
        }
        if in_code {
            code_buf.push_str(line);
            code_buf.push('\n');
            continue;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            ui.add_space(6.0);
        } else if let Some(h3) = trimmed.strip_prefix("### ") {
            ui.add_space(8.0);
            ui.label(RichText::new(i18n::t(h3)).strong().size(18.0));
        } else if let Some(h2) = trimmed.strip_prefix("## ") {
            ui.add_space(10.0);
            ui.label(RichText::new(i18n::t(h2)).strong().size(20.0));
        } else if let Some(h1) = trimmed.strip_prefix("# ") {
            ui.heading(i18n::t(h1));
        } else if trimmed.starts_with('|') {
            ui.monospace(trimmed);
        } else if let Some(rest) = trimmed.strip_prefix("- ") {
            let clean = rest.replace("**", "");
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(palette.accent_a, "*");
                ui.label(i18n::t(&clean));
            });
        } else {
            let clean = trimmed.replace("**", "");
            ui.label(i18n::t(&clean));
        }
    }
}
