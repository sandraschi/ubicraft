//! LLM provider configuration, live local discovery (Ollama + LM Studio),
//! BYOK cloud support (Gemini, OpenAI-Compat, Anthropic), and curl-based chat
//! compliant with `CRAFT_SKILLS_AND_CHAT_STANDARD.md` section 3.9.

use crate::simulator::{simulate_transition, SimulationConfig};
use crate::ADVISOR_SKILL_MD;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Supported LLM provider families.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LlmProvider {
    Ollama,
    LmStudio,
    Gemini,
    OpenAiCompat,
    Anthropic,
}

impl LlmProvider {
    pub const ALL: [Self; 5] = [
        Self::Ollama,
        Self::LmStudio,
        Self::Gemini,
        Self::OpenAiCompat,
        Self::Anthropic,
    ];

    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama (Local)",
            Self::LmStudio => "LM Studio (Local)",
            Self::Gemini => "Google Gemini (Cloud)",
            Self::OpenAiCompat => "OpenAI-Compat",
            Self::Anthropic => "Anthropic (Cloud)",
        }
    }

    #[must_use]
    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::Ollama => "http://127.0.0.1:11434",
            Self::LmStudio => "http://127.0.0.1:1234",
            Self::Gemini => "https://generativelanguage.googleapis.com",
            Self::OpenAiCompat => "https://api.openai.com",
            Self::Anthropic => "https://api.anthropic.com",
        }
    }

    #[must_use]
    pub fn default_model_hint(self) -> &'static str {
        match self {
            Self::Ollama | Self::LmStudio => "",
            Self::Gemini => "gemini-2.5-flash",
            Self::OpenAiCompat => "gpt-4o-mini",
            Self::Anthropic => "claude-sonnet-4-20250514",
        }
    }

    #[must_use]
    pub fn is_local(self, base_url: &str) -> bool {
        match self {
            Self::Ollama | Self::LmStudio => true,
            Self::OpenAiCompat => base_url.contains("localhost") || base_url.contains("127.0.0.1"),
            Self::Gemini | Self::Anthropic => false,
        }
    }
}

/// Persisted LLM configuration. `model` starts empty (never hardcoded `"llama3"`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmConfig {
    pub provider: LlmProvider,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub user_extra_prompt: String,
    pub tools_enabled: bool,
    pub save_transcripts: bool,
}

impl Default for LlmConfig {
    fn default() -> Self {
        Self {
            provider: LlmProvider::Ollama,
            base_url: LlmProvider::Ollama.default_base_url().to_string(),
            model: String::new(),
            api_key: String::new(),
            user_extra_prompt: String::new(),
            tools_enabled: true,
            save_transcripts: true,
        }
    }
}

/// A single chat turn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
}

/// A model discovered on a local Ollama or LM Studio runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveredModel {
    pub provider: LlmProvider,
    pub name: String,
    pub size_gb: Option<f64>,
    pub param_size: Option<String>,
    pub loaded_in_vram: bool,
    pub is_embedding: bool,
}

/// Environment variable API key presence (never exposes key values).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvKeyStatus {
    pub env_var: String,
    pub is_set: bool,
}

/// Output of a live local runtime discovery scan.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalDiscoveryReport {
    pub ollama_online: bool,
    pub lmstudio_online: bool,
    pub models: Vec<DiscoveredModel>,
    pub env_keys: Vec<EnvKeyStatus>,
}

/// Preprompt bundle with approximate token count.
#[derive(Debug, Clone)]
pub struct PrepromptBundle {
    pub text: String,
    pub estimated_tokens: usize,
}

/// Returns `%LOCALAPPDATA%\ubicraft` (or fallback temp directory).
#[must_use]
pub fn app_data_dir() -> PathBuf {
    if let Ok(base) = std::env::var("LOCALAPPDATA") {
        let p = PathBuf::from(base).join("ubicraft");
        let _ = fs::create_dir_all(&p);
        return p;
    }
    let p = std::env::temp_dir().join("ubicraft");
    let _ = fs::create_dir_all(&p);
    p
}

/// Load saved `LlmConfig` from disk, falling back to `LlmConfig::default()`.
#[must_use]
pub fn load_llm_config() -> LlmConfig {
    let path = app_data_dir().join("llm.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

/// Save `LlmConfig` to `%LOCALAPPDATA%\ubicraft\llm.json`.
pub fn save_llm_config(cfg: &LlmConfig) -> Result<(), String> {
    let path = app_data_dir().join("llm.json");
    let json_text = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, json_text).map_err(|e| e.to_string())
}

/// Append a chat message line to `%LOCALAPPDATA%\ubicraft\chat\transcript.jsonl` (no keys).
pub fn append_chat_transcript(role: &str, content: &str) {
    let dir = app_data_dir().join("chat");
    if fs::create_dir_all(&dir).is_err() {
        return;
    }
    let path = dir.join("transcript.jsonl");
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let entry = json!({ "ts": ts, "role": role, "content": content });
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{entry}");
    }
}

/// Heuristic check for embedding-only models excluded from chat auto-pick.
#[must_use]
pub fn is_embedding_model(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("embed")
        || lower.contains("bge-")
        || lower.contains("e5-")
        || lower.contains("minilm")
}

/// Resolve an API key from explicit config first, then matching environment variables.
#[must_use]
pub fn resolve_api_key(cfg: &LlmConfig) -> Option<String> {
    if !cfg.api_key.trim().is_empty() {
        return Some(cfg.api_key.trim().to_string());
    }
    let vars: &[&str] = match cfg.provider {
        LlmProvider::Gemini => &["GEMINI_API_KEY", "GOOGLE_API_KEY"],
        LlmProvider::Anthropic => &["ANTHROPIC_API_KEY"],
        LlmProvider::OpenAiCompat => {
            if cfg.base_url.contains("openrouter") {
                &["OPENROUTER_API_KEY", "OPENAI_API_KEY"]
            } else if cfg.base_url.contains("groq") {
                &["GROQ_API_KEY", "OPENAI_API_KEY"]
            } else {
                &["OPENAI_API_KEY"]
            }
        }
        LlmProvider::Ollama | LlmProvider::LmStudio => &[],
    };
    for var in vars {
        if let Ok(val) = std::env::var(var) {
            if !val.trim().is_empty() {
                return Some(val);
            }
        }
    }
    None
}

/// Probe environment API key presence without reading raw values.
#[must_use]
pub fn probe_env_keys() -> Vec<EnvKeyStatus> {
    [
        "GEMINI_API_KEY",
        "GOOGLE_API_KEY",
        "OPENAI_API_KEY",
        "ANTHROPIC_API_KEY",
        "OPENROUTER_API_KEY",
        "GROQ_API_KEY",
    ]
    .iter()
    .map(|var| EnvKeyStatus {
        env_var: (*var).to_string(),
        is_set: std::env::var(var).is_ok_and(|v| !v.trim().is_empty()),
    })
    .collect()
}

fn curl_get_json(url: &str, timeout_secs: u32) -> Option<Value> {
    let out = Command::new("curl")
        .args([
            "-sS",
            "--connect-timeout",
            "2",
            "--max-time",
            &timeout_secs.to_string(),
            url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

/// Discover locally installed Ollama and LM Studio models plus env key status.
#[must_use]
pub fn discover_local_runtimes() -> LocalDiscoveryReport {
    let mut report = LocalDiscoveryReport {
        env_keys: probe_env_keys(),
        ..LocalDiscoveryReport::default()
    };

    let ollama_base = std::env::var("OLLAMA_HOST")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| LlmProvider::Ollama.default_base_url().to_string());
    let ollama_base = ollama_base.trim_end_matches('/');

    let mut loaded_vram: Vec<String> = Vec::new();
    if let Some(ps) = curl_get_json(&format!("{ollama_base}/api/ps"), 3) {
        if let Some(arr) = ps.get("models").and_then(Value::as_array) {
            for m in arr {
                if let Some(name) = m.get("name").and_then(Value::as_str) {
                    loaded_vram.push(name.to_string());
                }
            }
        }
    }

    if let Some(tags) = curl_get_json(&format!("{ollama_base}/api/tags"), 3) {
        report.ollama_online = true;
        if let Some(arr) = tags.get("models").and_then(Value::as_array) {
            for m in arr {
                if let Some(name) = m.get("name").and_then(Value::as_str) {
                    let size_gb = m
                        .get("size")
                        .and_then(Value::as_f64)
                        .map(|b| (b / 1_073_741_824.0 * 10.0).round() / 10.0);
                    let param_size = m
                        .get("details")
                        .and_then(|d| d.get("parameter_size"))
                        .and_then(Value::as_str)
                        .map(str::to_string);
                    report.models.push(DiscoveredModel {
                        provider: LlmProvider::Ollama,
                        name: name.to_string(),
                        size_gb,
                        param_size,
                        loaded_in_vram: loaded_vram.iter().any(|v| v == name),
                        is_embedding: is_embedding_model(name),
                    });
                }
            }
        }
    }

    let lm_base = std::env::var("LM_STUDIO_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| LlmProvider::LmStudio.default_base_url().to_string());
    let lm_base = lm_base.trim_end_matches('/');

    if let Some(models) = curl_get_json(&format!("{lm_base}/v1/models"), 2) {
        report.lmstudio_online = true;
        if let Some(arr) = models.get("data").and_then(Value::as_array) {
            for m in arr {
                if let Some(id) = m.get("id").and_then(Value::as_str) {
                    report.models.push(DiscoveredModel {
                        provider: LlmProvider::LmStudio,
                        name: id.to_string(),
                        size_gb: None,
                        param_size: None,
                        loaded_in_vram: true,
                        is_embedding: is_embedding_model(id),
                    });
                }
            }
        }
    }

    report
}

/// Pick the first non-embedding discovered model (preferring VRAM-loaded models).
#[must_use]
pub fn auto_select_chat_model(report: &LocalDiscoveryReport) -> Option<(LlmProvider, String)> {
    report
        .models
        .iter()
        .find(|m| !m.is_embedding && m.loaded_in_vram)
        .or_else(|| report.models.iter().find(|m| !m.is_embedding))
        .map(|m| (m.provider, m.name.clone()))
}

/// Assemble the preprompt from header, bundled advisor skill, live simulator state, and user extra.
#[must_use]
pub fn build_preprompt(
    sim_cfg: &SimulationConfig,
    active_view: &str,
    llm_cfg: &LlmConfig,
) -> PrepromptBundle {
    let sim = simulate_transition(sim_cfg);
    let mut text = String::new();
    text.push_str("You are the ubicraft advisor (v0.1.0). Answer concisely in ASCII-clean prose from the skill and live simulation state below. Never invent numbers.\n\n");
    text.push_str("=== BUNDLED SKILL ===\n");
    text.push_str(ADVISOR_SKILL_MD);
    text.push_str("\n=== LIVE SIMULATOR STATE ===\n");
    text.push_str(&format!(
        "Active view: {}\nSummary: {}\nPeak inflation: {:.2}%\nFinal abundance: {:.1}\nReaches UHI: {}\n",
        active_view, sim.summary, sim.peak_inflation_pct, sim.final_abundance_index, sim.reaches_uhi
    ));
    if !llm_cfg.user_extra_prompt.trim().is_empty() {
        text.push_str("\n=== USER EXTRA INSTRUCTIONS ===\n");
        text.push_str(llm_cfg.user_extra_prompt.trim());
        text.push('\n');
    }
    let estimated_tokens = text.len() / 4;
    PrepromptBundle {
        text,
        estimated_tokens,
    }
}

struct TempFileGuard(PathBuf);
impl Drop for TempFileGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn write_temp_file(prefix: &str, contents: &str) -> Result<TempFileGuard, String> {
    let dir = app_data_dir().join("tmp");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let path = dir.join(format!("{prefix}_{nanos}.tmp"));
    fs::write(&path, contents).map_err(|e| e.to_string())?;
    Ok(TempFileGuard(path))
}

/// Send a chat completion request via `curl` with temp files. Never fabricates fallback replies.
pub fn call_llm_turn(
    cfg: &LlmConfig,
    preprompt: &str,
    history: &[ChatMessage],
) -> Result<String, String> {
    if cfg.model.trim().is_empty() {
        return Err("No model selected. Open Settings to pick a local or cloud model.".to_string());
    }
    let base = cfg.base_url.trim_end_matches('/');
    let (url, body, header_lines) = match cfg.provider {
        LlmProvider::Ollama => {
            let mut msgs = vec![json!({"role": "system", "content": preprompt})];
            for m in history {
                msgs.push(json!({"role": m.role, "content": m.content}));
            }
            let body = json!({
                "model": cfg.model,
                "messages": msgs,
                "stream": false,
                "think": false,
                "options": { "num_ctx": 16384 }
            });
            (
                format!("{base}/api/chat"),
                body.to_string(),
                vec!["Content-Type: application/json".to_string()],
            )
        }
        LlmProvider::LmStudio | LlmProvider::OpenAiCompat => {
            let mut msgs = vec![json!({"role": "system", "content": preprompt})];
            for m in history {
                msgs.push(json!({"role": m.role, "content": m.content}));
            }
            let body = json!({
                "model": cfg.model,
                "messages": msgs,
                "stream": false
            });
            let mut headers = vec!["Content-Type: application/json".to_string()];
            if let Some(key) = resolve_api_key(cfg) {
                headers.push(format!("Authorization: Bearer {key}"));
            }
            (
                format!("{base}/v1/chat/completions"),
                body.to_string(),
                headers,
            )
        }
        LlmProvider::Gemini => {
            let key = resolve_api_key(cfg).ok_or_else(|| {
                "Missing GEMINI_API_KEY / GOOGLE_API_KEY (or BYOK key in Settings).".to_string()
            })?;
            let contents: Vec<Value> = history
                .iter()
                .map(|m| {
                    let role = if m.role == "assistant" {
                        "model"
                    } else {
                        "user"
                    };
                    json!({ "role": role, "parts": [{ "text": m.content }] })
                })
                .collect();
            let body = json!({
                "systemInstruction": { "parts": [{ "text": preprompt }] },
                "contents": contents
            });
            (
                format!("{base}/v1beta/models/{}:generateContent", cfg.model),
                body.to_string(),
                vec![
                    "Content-Type: application/json".to_string(),
                    format!("x-goog-api-key: {key}"),
                ],
            )
        }
        LlmProvider::Anthropic => {
            let key = resolve_api_key(cfg).ok_or_else(|| {
                "Missing ANTHROPIC_API_KEY (or BYOK key in Settings).".to_string()
            })?;
            let msgs: Vec<Value> = history
                .iter()
                .map(|m| json!({"role": m.role, "content": m.content}))
                .collect();
            let body = json!({
                "model": cfg.model,
                "max_tokens": 1024,
                "system": preprompt,
                "messages": msgs
            });
            (
                format!("{base}/v1/messages"),
                body.to_string(),
                vec![
                    "Content-Type: application/json".to_string(),
                    format!("x-api-key: {key}"),
                    "anthropic-version: 2023-06-01".to_string(),
                ],
            )
        }
    };

    let body_file = write_temp_file("body", &body)?;
    let hdr_file = write_temp_file("hdr", &header_lines.join("\n"))?;

    let output = Command::new("curl")
        .args([
            "-sS",
            "--connect-timeout",
            "5",
            "--max-time",
            "120",
            "-X",
            "POST",
            "-H",
            &format!("@{}", hdr_file.0.display()),
            "--data-binary",
            &format!("@{}", body_file.0.display()),
            &url,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| format!("Failed to execute curl: {e}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("HTTP request failed: {}", stderr.trim()));
    }

    let parsed: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| format!("Invalid JSON response from provider: {e}"))?;

    if let Some(err_obj) = parsed.get("error") {
        return Err(format!("Provider error: {err_obj}"));
    }

    let reply = match cfg.provider {
        LlmProvider::Ollama => parsed["message"]["content"].as_str(),
        LlmProvider::LmStudio | LlmProvider::OpenAiCompat => {
            parsed["choices"][0]["message"]["content"].as_str()
        }
        LlmProvider::Gemini => parsed["candidates"][0]["content"]["parts"][0]["text"].as_str(),
        LlmProvider::Anthropic => parsed["content"][0]["text"].as_str(),
    };

    match reply.map(str::trim).filter(|s| !s.is_empty()) {
        Some(text) => Ok(text.to_string()),
        None => Err("Provider returned an empty response.".to_string()),
    }
}

/// Run a minimal completion to verify connectivity and return latency in milliseconds.
pub fn test_connection(cfg: &LlmConfig) -> Result<u128, String> {
    let start = Instant::now();
    let ping = vec![ChatMessage {
        role: "user".to_string(),
        content: "Reply with OK.".to_string(),
    }];
    let _ = call_llm_turn(cfg, "Respond with OK.", &ping)?;
    Ok(start.elapsed().as_millis())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_never_hardcodes_model() {
        let cfg = LlmConfig::default();
        assert!(cfg.model.is_empty());
        assert_eq!(cfg.provider, LlmProvider::Ollama);
    }

    #[test]
    fn auto_select_skips_embedding_models_and_prefers_vram() {
        let report = LocalDiscoveryReport {
            ollama_online: true,
            lmstudio_online: false,
            models: vec![
                DiscoveredModel {
                    provider: LlmProvider::Ollama,
                    name: "nomic-embed-text:latest".to_string(),
                    size_gb: Some(0.3),
                    param_size: None,
                    loaded_in_vram: true,
                    is_embedding: true,
                },
                DiscoveredModel {
                    provider: LlmProvider::Ollama,
                    name: "qwen2.5:14b".to_string(),
                    size_gb: Some(9.0),
                    param_size: Some("14B".to_string()),
                    loaded_in_vram: false,
                    is_embedding: false,
                },
                DiscoveredModel {
                    provider: LlmProvider::Ollama,
                    name: "gemma3:12b".to_string(),
                    size_gb: Some(8.1),
                    param_size: Some("12B".to_string()),
                    loaded_in_vram: true,
                    is_embedding: false,
                },
            ],
            env_keys: vec![],
        };
        let picked = auto_select_chat_model(&report);
        assert_eq!(
            picked,
            Some((LlmProvider::Ollama, "gemma3:12b".to_string()))
        );
    }

    #[test]
    fn call_llm_turn_rejects_empty_model_without_fabricating_reply() {
        let cfg = LlmConfig::default();
        let res = call_llm_turn(&cfg, "sys", &[]);
        assert!(res.is_err());
    }

    #[test]
    fn preprompt_includes_skill_and_live_summary() {
        let bundle = build_preprompt(
            &SimulationConfig::default(),
            "Simulator",
            &LlmConfig::default(),
        );
        assert!(bundle.text.contains("ubicraft-advisor"));
        assert!(bundle.text.contains("LIVE SIMULATOR STATE"));
        assert!(bundle.estimated_tokens > 50);
    }
}
