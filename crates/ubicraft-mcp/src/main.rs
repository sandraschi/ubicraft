//! JSON-RPC 2.0 stdio MCP server for `ubicraft`.
//!
//! Exposes domain tools (`ubicraft_simulate`, `ubicraft_utopias`, `ubicraft_policies`,
//! `ubicraft_objections`, `ubicraft_status`, `ubicraft_skill_read`) and bundled skill
//! resources (`skill://ubicraft-advisor/SKILL.md`).

use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use ubicraft_core::{
    global_south_cases, historical_parallels, meaning_pillars, objections, rollout_mechanisms,
    scenario_presets, scifi_equilibria, simulate_transition, status, utopia_comparisons,
    FundingModel, SimulationConfig, TransferMode, ADVISOR_SKILL_MD,
};

const SKILL_URI: &str = "skill://ubicraft-advisor/SKILL.md";

fn tools_list() -> Value {
    json!({
        "tools": [
            {
                "name": "ubicraft_simulate",
                "description": "Run a 15-year speculative UBI/UHI transition simulation (2026-2041) under cheap multi-size robotics.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "target_displacement_pct": { "type": "number" },
                        "annual_bot_cost_drop_pct": { "type": "number" },
                        "physical_supply_elasticity": { "type": "number" },
                        "transfer_mode": { "type": "string", "enum": ["wage_replacement", "wage_top_up"] },
                        "funding_model": { "type": "string", "enum": ["robot_compute_tax", "broad_vat", "sovereign_or_soe_dividend", "deficit_financed"] }
                    }
                }
            },
            {
                "name": "ubicraft_utopias",
                "description": "Compare classical pre-AI utopias (none foresaw AI/robots) with sci-fi post-work equilibria.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_policies",
                "description": "Compare Western democratic vs. PRC state-directed UBI/UHI rollout mechanisms and Musk UHI.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_objections",
                "description": "Inspect inflation and psychological objections paired with historical leisure-class parallels.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_meaning",
                "description": "List post-work human purpose and civic design pillars (what we do once paid work fades).",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_presets",
                "description": "List curated 15-year UBI/UHI transition scenario presets.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_global_south",
                "description": "Analyze Global South uplift-vs-sink dynamics (India and Nigeria) including PRC solar, batteries, electronics, and DPI/mobile-money rails.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_status",
                "description": "Return ubicraft version, optimistic p(utopia) stance, and dataset counts.",
                "inputSchema": { "type": "object", "properties": {} }
            },
            {
                "name": "ubicraft_skill_read",
                "description": "List or read bundled ubicraft advisor skills.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "name": { "type": "string" }
                    }
                }
            }
        ]
    })
}

fn call_tool(name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "ubicraft_simulate" => {
            let mut cfg = SimulationConfig::default();
            if let Some(v) = args.get("target_displacement_pct").and_then(Value::as_f64) {
                cfg.target_displacement_pct = v;
            }
            if let Some(v) = args.get("annual_bot_cost_drop_pct").and_then(Value::as_f64) {
                cfg.annual_bot_cost_drop_pct = v;
            }
            if let Some(v) = args
                .get("physical_supply_elasticity")
                .and_then(Value::as_f64)
            {
                cfg.physical_supply_elasticity = v;
            }
            if let Some(mode) = args.get("transfer_mode").and_then(Value::as_str) {
                cfg.transfer_mode = match mode {
                    "wage_top_up" => TransferMode::WageTopUp,
                    _ => TransferMode::WageReplacement,
                };
            }
            if let Some(funding) = args.get("funding_model").and_then(Value::as_str) {
                cfg.funding_model = match funding {
                    "broad_vat" => FundingModel::BroadVat,
                    "sovereign_or_soe_dividend" => FundingModel::SovereignOrSoeDividend,
                    "deficit_financed" => FundingModel::DeficitFinanced,
                    _ => FundingModel::RobotComputeTax,
                };
            }
            let report = simulate_transition(&cfg);
            serde_json::to_value(report).map_err(|e| e.to_string())
        }
        "ubicraft_utopias" => Ok(json!({
            "pre_ai_utopias": utopia_comparisons(),
            "scifi_equilibria": scifi_equilibria()
        })),
        "ubicraft_policies" => Ok(json!({
            "rollout_mechanisms": rollout_mechanisms()
        })),
        "ubicraft_objections" => Ok(json!({
            "objections": objections(),
            "historical_parallels": historical_parallels()
        })),
        "ubicraft_meaning" => Ok(json!({
            "meaning_pillars": meaning_pillars()
        })),
        "ubicraft_presets" => Ok(json!({
            "presets": scenario_presets()
        })),
        "ubicraft_global_south" => Ok(json!({
            "global_south_cases": global_south_cases()
        })),
        "ubicraft_status" => serde_json::to_value(status()).map_err(|e| e.to_string()),
        "ubicraft_skill_read" => {
            let requested = args.get("name").and_then(Value::as_str);
            match requested {
                None | Some("") => Ok(json!({
                    "skills": [{
                        "name": "ubicraft-advisor",
                        "uri": SKILL_URI
                    }]
                })),
                Some("ubicraft-advisor") => Ok(json!({
                    "name": "ubicraft-advisor",
                    "uri": SKILL_URI,
                    "content": ADVISOR_SKILL_MD
                })),
                Some(other) => Err(format!("unknown skill: {other}")),
            }
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

fn handle_request(req: &Value) -> Value {
    let id = req.get("id").cloned().unwrap_or(Value::Null);
    let method = req.get("method").and_then(Value::as_str).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    match method {
        "initialize" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {},
                    "resources": { "listChanged": false }
                },
                "serverInfo": {
                    "name": "ubicraft-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        }),
        "tools/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": tools_list()
        }),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(name, &args) {
                Ok(payload) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "content": [{
                            "type": "text",
                            "text": payload.to_string()
                        }]
                    }
                }),
                Err(msg) => json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32602, "message": msg }
                }),
            }
        }
        "resources/list" => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "resources": [{
                    "uri": SKILL_URI,
                    "name": "ubicraft-advisor",
                    "description": "Speculative 15-year UBI/UHI transition advisor modeling robot abundance, inflation mechanics, West vs. PRC rollouts, and post-work utopias.",
                    "mimeType": "text/markdown"
                }]
            }
        }),
        "resources/read" => {
            let uri = params.get("uri").and_then(Value::as_str).unwrap_or("");
            if uri == SKILL_URI {
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": {
                        "contents": [{
                            "uri": SKILL_URI,
                            "mimeType": "text/markdown",
                            "text": ADVISOR_SKILL_MD
                        }]
                    }
                })
            } else {
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32002, "message": format!("resource not found: {uri}") }
                })
            }
        }
        _ => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": { "code": -32601, "message": format!("method not found: {method}") }
        }),
    }
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(e) => {
                let err = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("parse error: {e}") }
                });
                let _ = writeln!(out, "{err}");
                let _ = out.flush();
                continue;
            }
        };
        if req.get("id").is_none() {
            // Notification, no response required.
            continue;
        }
        let resp = handle_request(&req);
        let _ = writeln!(out, "{resp}");
        let _ = out.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_advertises_tools_and_resources() {
        let resp = handle_request(&json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"}));
        assert!(resp["result"]["capabilities"]["tools"].is_object());
        assert!(resp["result"]["capabilities"]["resources"].is_object());
    }

    #[test]
    fn resources_read_returns_skill_and_unknown_returns_32002() {
        let ok = handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "resources/read",
            "params": { "uri": SKILL_URI }
        }));
        assert_eq!(ok["result"]["contents"][0]["text"], ADVISOR_SKILL_MD);

        let missing = handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "resources/read",
            "params": { "uri": "skill://missing/SKILL.md" }
        }));
        assert_eq!(missing["error"]["code"], -32002);
    }

    #[test]
    fn skill_tool_references_all_exist_in_tools_list() {
        let list = tools_list();
        let names: Vec<&str> = list["tools"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["name"].as_str())
            .collect();
        for token in ADVISOR_SKILL_MD.split('`') {
            if token.starts_with("ubicraft_") {
                assert!(
                    names.contains(&token),
                    "skill references unknown tool: {token}"
                );
            }
        }
    }

    #[test]
    fn tools_call_returns_meaning_and_presets() {
        let m = handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": { "name": "ubicraft_meaning", "arguments": {} }
        }));
        assert!(m["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|s| s.contains("Mastery, Craft")));

        let p = handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 5,
            "method": "tools/call",
            "params": { "name": "ubicraft_presets", "arguments": {} }
        }));
        assert!(p["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|s| s.contains("musk_uhi")));
    }

    #[test]
    fn tools_call_simulate_respects_topup_argument() {
        let resp = handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 6,
            "method": "tools/call",
            "params": {
                "name": "ubicraft_simulate",
                "arguments": {
                    "transfer_mode": "wage_top_up",
                    "funding_model": "deficit_financed"
                }
            }
        }));
        assert!(resp["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|s| s.contains("deficit_financed")));
    }

    #[test]
    fn tools_call_global_south_returns_india_and_nigeria() {
        let resp = handle_request(&json!({
            "jsonrpc": "2.0",
            "id": 7,
            "method": "tools/call",
            "params": { "name": "ubicraft_global_south", "arguments": {} }
        }));
        let body = resp["result"]["content"][0]["text"].as_str().unwrap_or("");
        assert!(body.contains("India"));
        assert!(body.contains("Nigeria"));
        assert!(body.contains("PRC solar"));
    }
}
