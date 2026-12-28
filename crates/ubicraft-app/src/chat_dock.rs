//! Right-docked advisor chat sidebar (`Ctrl+J`) compliant with
//! `CRAFT_SKILLS_AND_CHAT_STANDARD.md` sections 3.1-3.9.

use crate::i18n;
use craft_biz_ui::skins::{self, SkinPalette};
use craft_i18n::Lang;
use eframe::egui::{self, Layout, ScrollArea, TextEdit, TextWrapMode};
use std::sync::mpsc::{self, Receiver};
use ubicraft_core::llm::{
    append_chat_transcript, build_preprompt, call_llm_turn, load_llm_config, ChatMessage, LlmConfig,
};
use ubicraft_core::SimulationConfig;

const DEFAULT_WELCOME_KEY: &str = "p(utopia) advisor ready. Ask about wage-replacement vs. top-up inflation, West vs. PRC rollouts, Musk UHI, or why pre-AI utopias missed cheap robotics.";

pub struct ChatDockState {
    pub open: bool,
    pub cfg: LlmConfig,
    pub input: String,
    pub messages: Vec<ChatMessage>,
    pub last_error: Option<String>,
    pub show_prompt_modal: bool,
    pub open_settings_requested: bool,
    pub last_preprompt: String,
    pub last_tokens: usize,
    pub busy: bool,
    rx: Option<Receiver<Result<String, String>>>,
}

impl Default for ChatDockState {
    fn default() -> Self {
        Self {
            open: true,
            cfg: load_llm_config(),
            input: String::new(),
            messages: vec![ChatMessage {
                role: "assistant".to_string(),
                content: DEFAULT_WELCOME_KEY.to_string(),
            }],
            last_error: None,
            show_prompt_modal: false,
            open_settings_requested: false,
            last_preprompt: String::new(),
            last_tokens: 0,
            busy: false,
            rx: None,
        }
    }
}

impl ChatDockState {
    pub fn poll(&mut self) {
        let Some(rx) = self.rx.as_ref() else {
            return;
        };
        if let Ok(result) = rx.try_recv() {
            self.busy = false;
            self.rx = None;
            match result {
                Ok(reply) => {
                    self.last_error = None;
                    if self.cfg.save_transcripts {
                        append_chat_transcript("assistant", &reply);
                    }
                    self.messages.push(ChatMessage {
                        role: "assistant".to_string(),
                        content: reply,
                    });
                }
                Err(err) => {
                    self.last_error = Some(err);
                }
            }
        }
    }

    pub fn clear_messages(&mut self) {
        self.messages.clear();
        self.last_error = None;
    }

    fn send_current(&mut self, sim_cfg: &SimulationConfig, active_view: &str) {
        let trimmed = self.input.trim().to_string();
        if trimmed.is_empty() || self.busy {
            return;
        }
        if self.cfg.model.trim().is_empty() {
            self.last_error = Some(i18n::t(
                "No model configured. Click Settings to select a local or cloud model.",
            ));
            return;
        }
        self.input.clear();
        self.last_error = None;
        if self.cfg.save_transcripts {
            append_chat_transcript("user", &trimmed);
        }
        self.messages.push(ChatMessage {
            role: "user".to_string(),
            content: trimmed,
        });
        self.spawn_turn(sim_cfg, active_view);
    }

    fn spawn_turn(&mut self, sim_cfg: &SimulationConfig, active_view: &str) {
        let bundle = build_preprompt(sim_cfg, active_view, &self.cfg);
        self.last_preprompt = bundle.text.clone();
        self.last_tokens = bundle.estimated_tokens;
        let cfg = self.cfg.clone();
        let history = self.messages.clone();
        let (tx, rx) = mpsc::channel();
        self.rx = Some(rx);
        self.busy = true;
        std::thread::spawn(move || {
            let res = call_llm_turn(&cfg, &bundle.text, &history);
            let _ = tx.send(res);
        });
    }

    pub fn render(
        &mut self,
        ui: &mut egui::Ui,
        sim_cfg: &SimulationConfig,
        active_view: &str,
        lang: Lang,
        palette: &SkinPalette,
    ) {
        self.poll();

        // Mandatory wrap guardrail (CRAFT_SKILLS_AND_CHAT_STANDARD section 3.7)
        ui.style_mut().wrap_mode = Some(TextWrapMode::Wrap);

        ui.horizontal_wrapped(|ui| {
            let led_col = if self.busy {
                palette.accent_a
            } else if self.last_error.is_some() || self.cfg.model.trim().is_empty() {
                palette.accent_warn
            } else {
                palette.accent_ok
            };
            skins::status_led(ui, led_col);
            ui.strong(i18n::tr(lang, "ui.chat.title"));
            let pill = if self.cfg.model.trim().is_empty() {
                i18n::t("{provider}: (unset)").replace("{provider}", self.cfg.provider.label())
            } else {
                format!("{}: {}", self.cfg.provider.label(), self.cfg.model)
            };
            if ui.button(pill).clicked() {
                self.open_settings_requested = true;
            }
        });

        if !self.cfg.provider.is_local(&self.cfg.base_url) {
            let notice = i18n::t("Cloud privacy notice: chat sends app data to {provider}.")
                .replace("{provider}", self.cfg.provider.label());
            ui.colored_label(palette.accent_warn, notice);
        }

        ui.horizontal_wrapped(|ui| {
            let tokens =
                i18n::t("~{tokens} tok / 16k").replace("{tokens}", &self.last_tokens.to_string());
            ui.small(tokens);
            if ui
                .small_button(i18n::tr(lang, "ui.chat.view_prompt"))
                .clicked()
            {
                let bundle = build_preprompt(sim_cfg, active_view, &self.cfg);
                self.last_preprompt = bundle.text;
                self.last_tokens = bundle.estimated_tokens;
                self.show_prompt_modal = !self.show_prompt_modal;
            }
            if ui.small_button(i18n::tr(lang, "ui.chat.clear")).clicked() {
                self.clear_messages();
            }
        });

        if self.show_prompt_modal {
            skins::skin_card(ui, palette, |ui| {
                ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                    ui.monospace(&self.last_preprompt);
                });
            });
        }

        ui.separator();

        if let Some(err) = self.last_error.clone() {
            skins::skin_card(ui, palette, |ui| {
                ui.colored_label(palette.accent_warn, err);
                ui.horizontal(|ui| {
                    if ui.small_button(i18n::tr(lang, "ui.chat.retry")).clicked() && !self.busy {
                        self.spawn_turn(sim_cfg, active_view);
                    }
                    if ui.small_button(i18n::tr(lang, "ui.nav.settings")).clicked() {
                        self.open_settings_requested = true;
                    }
                });
            });
        }

        let input_area_h = 46.0;
        let scroll_h = (ui.available_height() - input_area_h).max(120.0);
        ScrollArea::vertical()
            .max_height(scroll_h)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for msg in &self.messages {
                    skins::skin_card(ui, palette, |ui| {
                        let role_tag = if msg.role == "user" {
                            i18n::tr(lang, "ui.chat.you")
                        } else {
                            i18n::tr(lang, "ui.chat.advisor")
                        };
                        ui.strong(role_tag);
                        if msg.content == DEFAULT_WELCOME_KEY {
                            ui.label(i18n::t(DEFAULT_WELCOME_KEY));
                        } else {
                            ui.label(&msg.content);
                        }
                    });
                }
                if self.busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(i18n::tr(lang, "ui.chat.thinking"));
                    });
                }
            });

        ui.separator();

        // Right-to-left input bar prevents frame-by-frame sidebar auto-growth
        ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
            let send_clicked = ui
                .add_enabled(
                    !self.busy,
                    egui::Button::new(i18n::tr(lang, "ui.chat.send")),
                )
                .clicked();
            let resp = ui.add(
                TextEdit::singleline(&mut self.input)
                    .desired_width(f32::INFINITY)
                    .hint_text(i18n::tr(lang, "ui.chat.placeholder")),
            );
            let enter_pressed = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if send_clicked || enter_pressed {
                self.send_current(sim_cfg, active_view);
            }
        });
    }
}
