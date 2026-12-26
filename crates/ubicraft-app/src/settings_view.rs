//! Dedicated full-window 2-pane Settings workspace (`Ctrl+,`) compliant with
//! `PRD.md` section 4.5 and `CRAFT_SKILLS_AND_CHAT_STANDARD.md` section 3.9.

use crate::i18n;
use craft_i18n::Lang;
use eframe::egui::{self, Color32, ScrollArea, TextEdit};
use std::sync::mpsc::{self, Receiver};
use ubicraft_core::llm::{
    auto_select_chat_model, discover_local_runtimes, save_llm_config, test_connection, LlmConfig,
    LlmProvider, LocalDiscoveryReport,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    Appearance,
    Llm,
    AgenticCoop,
    DataReset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinPreset {
    PUtopiaDawn,
    SolarpunkSlate,
    ArchivePaper,
    MidnightOrbit,
}

impl SkinPreset {
    pub const ALL: [Self; 4] = [
        Self::PUtopiaDawn,
        Self::SolarpunkSlate,
        Self::ArchivePaper,
        Self::MidnightOrbit,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::PUtopiaDawn => "p(utopia) Dawn",
            Self::SolarpunkSlate => "Solarpunk Slate",
            Self::ArchivePaper => "Archive Paper (Light)",
            Self::MidnightOrbit => "Midnight Orbit (Dark)",
        }
    }

    #[must_use]
    pub fn is_dark(self) -> bool {
        !matches!(self, Self::ArchivePaper)
    }
}

pub struct SettingsState {
    pub section: SettingsSection,
    pub skin: SkinPreset,
    pub discovery: Option<LocalDiscoveryReport>,
    pub discovering: bool,
    pub testing: bool,
    pub status_banner: Option<String>,
    disc_rx: Option<Receiver<LocalDiscoveryReport>>,
    test_rx: Option<Receiver<Result<u128, String>>>,
}

impl Default for SettingsState {
    fn default() -> Self {
        let mut s = Self {
            section: SettingsSection::Appearance,
            skin: SkinPreset::PUtopiaDawn,
            discovery: None,
            discovering: false,
            testing: false,
            status_banner: None,
            disc_rx: None,
            test_rx: None,
        };
        s.trigger_discovery();
        s
    }
}

impl SettingsState {
    pub fn trigger_discovery(&mut self) {
        if self.discovering {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.disc_rx = Some(rx);
        self.discovering = true;
        std::thread::spawn(move || {
            let report = discover_local_runtimes();
            let _ = tx.send(report);
        });
    }

    pub fn poll(&mut self, llm_cfg: &mut LlmConfig) {
        if let Some(rx) = self.disc_rx.as_ref() {
            if let Ok(report) = rx.try_recv() {
                self.discovering = false;
                self.disc_rx = None;
                if llm_cfg.model.trim().is_empty() {
                    if let Some((prov, model)) = auto_select_chat_model(&report) {
                        llm_cfg.provider = prov;
                        llm_cfg.base_url = prov.default_base_url().to_string();
                        llm_cfg.model = model;
                    }
                }
                self.discovery = Some(report);
            }
        }
        if let Some(rx) = self.test_rx.as_ref() {
            if let Ok(res) = rx.try_recv() {
                self.testing = false;
                self.test_rx = None;
                self.status_banner = Some(match res {
                    Ok(ms) => format!("Connection OK ({ms} ms)."),
                    Err(e) => format!("Connection failed: {e}"),
                });
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        llm_cfg: &mut LlmConfig,
        dark_mode: &mut bool,
        zoom_factor: &mut f32,
        lang: &mut Lang,
        reset_requested: &mut bool,
    ) {
        self.poll(llm_cfg);
        let cur_lang = *lang;

        ui.heading(i18n::tr(cur_lang, "ui.settings.heading"));
        ui.separator();

        ui.columns(2, |cols| {
            // Left section rail (narrower visual focus)
            cols[0].group(|ui| {
                ui.selectable_value(
                    &mut self.section,
                    SettingsSection::Appearance,
                    i18n::tr(cur_lang, "ui.settings.appearance"),
                );
                ui.selectable_value(
                    &mut self.section,
                    SettingsSection::Llm,
                    i18n::tr(cur_lang, "ui.settings.llm"),
                );
                ui.selectable_value(
                    &mut self.section,
                    SettingsSection::AgenticCoop,
                    i18n::tr(cur_lang, "ui.settings.mcp"),
                );
                ui.selectable_value(
                    &mut self.section,
                    SettingsSection::DataReset,
                    i18n::tr(cur_lang, "ui.settings.reset"),
                );
            });

            // Right detail pane
            ScrollArea::vertical().show(&mut cols[1], |ui| match self.section {
                SettingsSection::Appearance => {
                    ui.strong(i18n::tr(cur_lang, "ui.settings.appearance"));
                    ui.add_space(6.0);
                    for preset in SkinPreset::ALL {
                        if ui
                            .selectable_value(&mut self.skin, preset, preset.label())
                            .clicked()
                        {
                            *dark_mode = preset.is_dark();
                        }
                    }
                    ui.add_space(8.0);
                    ui.add(
                        egui::Slider::new(zoom_factor, 0.75..=2.0)
                            .text(i18n::tr(cur_lang, "ui.settings.zoom")),
                    );
                    ui.horizontal(|ui| {
                        let en_lang = i18n::lang_for_code("en");
                        let de_lang = i18n::lang_for_code("de");
                        if ui.button(i18n::tr(en_lang, "language.name")).clicked() {
                            *lang = en_lang;
                        }
                        if ui.button(i18n::tr(de_lang, "language.name")).clicked() {
                            *lang = de_lang;
                        }
                    });
                }
                SettingsSection::Llm => {
                    self.render_llm_section(ui, llm_cfg, cur_lang);
                }
                SettingsSection::AgenticCoop => {
                    ui.strong(i18n::tr(cur_lang, "ui.settings.mcp"));
                    ui.add_space(6.0);
                    ui.label("Run ubicraft tools and the bundled ubicraft-advisor skill directly inside Antigravity, Claude, or Cursor without any separate LLM API key.");
                    ui.add_space(6.0);
                    ui.monospace("ubicraft-mcp              # JSON-RPC 2.0 stdio server");
                    ui.monospace(".\\start.ps1 -Mcp          # Launch MCP stdio server");
                    ui.monospace(".\\start.ps1 -Smoke        # Headless smoke test");
                    ui.monospace("just gates                # Craft quality gates");
                }
                SettingsSection::DataReset => {
                    ui.strong(i18n::tr(cur_lang, "ui.settings.reset"));
                    ui.add_space(6.0);
                    ui.label("Restore default 15-year simulation sliders, clear chat history, and re-enable the Welcome screen.");
                    if ui
                        .button(i18n::tr(cur_lang, "ui.settings.clear_demo"))
                        .clicked()
                    {
                        *reset_requested = true;
                        self.status_banner = Some("Demo state reset to defaults.".to_string());
                    }
                }
            });
        });
    }

    fn render_llm_section(&mut self, ui: &mut egui::Ui, cfg: &mut LlmConfig, lang: Lang) {
        ui.horizontal(|ui| {
            ui.strong(i18n::tr(lang, "ui.settings.discovery"));
            if ui
                .add_enabled(
                    !self.discovering,
                    egui::Button::new(i18n::tr(lang, "ui.settings.scan")),
                )
                .clicked()
            {
                self.trigger_discovery();
            }
            if self.discovering {
                ui.spinner();
            }
        });

        if let Some(rep) = &self.discovery {
            let status_line = format!(
                "Ollama: {} | LM Studio: {} | Discovered models: {}",
                if rep.ollama_online {
                    "ONLINE"
                } else {
                    "offline"
                },
                if rep.lmstudio_online {
                    "ONLINE"
                } else {
                    "offline"
                },
                rep.models.len()
            );
            ui.small(status_line);

            for m in &rep.models {
                let mut badge = m.name.clone();
                if let Some(p) = &m.param_size {
                    badge.push_str(&format!(" [{p}]"));
                }
                if let Some(gb) = m.size_gb {
                    badge.push_str(&format!(" [{gb:.1} GB]"));
                }
                if m.loaded_in_vram {
                    badge.push_str(" [VRAM]");
                }
                if m.is_embedding {
                    badge.push_str(" [embed]");
                }
                if ui
                    .add_enabled(!m.is_embedding, egui::Button::new(badge))
                    .clicked()
                {
                    cfg.provider = m.provider;
                    cfg.base_url = m.provider.default_base_url().to_string();
                    cfg.model = m.name.clone();
                }
            }

            ui.horizontal_wrapped(|ui| {
                for ek in &rep.env_keys {
                    let col = if ek.is_set {
                        Color32::from_rgb(70, 195, 115)
                    } else {
                        Color32::GRAY
                    };
                    let txt = format!("{}:{}", ek.env_var, if ek.is_set { "SET" } else { "unset" });
                    ui.colored_label(col, txt);
                }
            });
        }

        ui.separator();

        ui.horizontal_wrapped(|ui| {
            for prov in LlmProvider::ALL {
                if ui
                    .selectable_value(&mut cfg.provider, prov, prov.label())
                    .clicked()
                {
                    cfg.base_url = prov.default_base_url().to_string();
                    let hint = prov.default_model_hint();
                    if !hint.is_empty() {
                        cfg.model = hint.to_string();
                    }
                }
            }
        });

        ui.horizontal(|ui| {
            ui.label(i18n::tr(lang, "ui.settings.base_url"));
            ui.text_edit_singleline(&mut cfg.base_url);
        });
        ui.horizontal(|ui| {
            ui.label(i18n::tr(lang, "ui.settings.model"));
            ui.text_edit_singleline(&mut cfg.model);
        });
        ui.horizontal(|ui| {
            ui.label(i18n::tr(lang, "ui.settings.api_key"));
            ui.add(TextEdit::singleline(&mut cfg.api_key).password(true));
        });
        ui.checkbox(&mut cfg.tools_enabled, i18n::tr(lang, "ui.settings.tools"));
        ui.checkbox(
            &mut cfg.save_transcripts,
            i18n::tr(lang, "ui.settings.transcripts"),
        );

        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    !self.testing,
                    egui::Button::new(i18n::tr(lang, "ui.settings.test_conn")),
                )
                .clicked()
            {
                let cloned = cfg.clone();
                let (tx, rx) = mpsc::channel();
                self.test_rx = Some(rx);
                self.testing = true;
                std::thread::spawn(move || {
                    let _ = tx.send(test_connection(&cloned));
                });
            }
            if ui.button(i18n::tr(lang, "ui.settings.save")).clicked() {
                self.status_banner = Some(match save_llm_config(cfg) {
                    Ok(()) => "LLM settings saved.".to_string(),
                    Err(e) => format!("Save failed: {e}"),
                });
            }
            if self.testing {
                ui.spinner();
            }
        });

        if let Some(msg) = &self.status_banner {
            ui.label(msg);
        }
    }
}
