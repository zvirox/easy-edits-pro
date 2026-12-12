// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Starship Control stdio adapter (`easy-edits-pro --mcp`, task 17.36).
//!
//! Starship speaks its `PluginTool` dialect (`starship/hello` +
//! `parameters`/`riskTier` tool entries); the editor's own MCP stack is
//! standard rmcp. This loop translates between the two over the SAME
//! `EditorMcp` dispatcher the desktop bridge and `saturn-mcp` binary use:
//! bridge backend first (the running GUI editor session, via its Unix
//! socket), falling back to a lazy headless engine when the GUI is not
//! running — tool results are always the engine's real answers, never
//! synthesized. The fabricated socket-bridge tool handlers in
//! `starship_bridge.rs` are intentionally not used here.

use rmcp::model::{CallToolRequestParams, CallToolResult};
use saturn_core::EditorEngine;
use saturn_core::catalogue::Tier;
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

use crate::server::EditorMcp;

fn ok(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn err(id: Value, code: i64, message: String) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// Catalog tiers → Starship risk tier: Read-only → 1 (safe), Edit → 2
/// (mutating), Destructive/Filesystem → 3 when present, else 2.
fn risk_tier_for(name: &str) -> u8 {
    let Some(spec) = crate::server::server_tools::tool_spec(name) else {
        return 2;
    };
    if spec.tiers.contains(&Tier::Destructive) {
        3
    } else if spec.tiers.contains(&Tier::Edit) {
        2
    } else if spec.tiers.contains(&Tier::Filesystem) {
        2
    } else {
        1
    }
}

fn tool_to_starship(tool: &rmcp::model::Tool) -> Value {
    json!({
        "name": tool.name.as_ref(),
        "description": tool.description.as_ref().map(|d| d.as_ref().to_string()),
        "parameters": Value::Object((*tool.input_schema).clone()),
        "riskTier": risk_tier_for(tool.name.as_ref()),
    })
}

async fn hello_result(server: &EditorMcp) -> Value {
    let tools: Vec<Value> = server
        .active_tools()
        .await
        .iter()
        .map(tool_to_starship)
        .collect();
    json!({
        "appId": "eep",
        "name": "Easy Edits Pro",
        "version": env!("CARGO_PKG_VERSION"),
        "tools": tools,
    })
}

fn content_texts(result: &CallToolResult) -> Vec<String> {
    result
        .content
        .iter()
        .filter_map(|content| {
            serde_json::to_value(content).ok().and_then(|value| {
                value
                    .get("text")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
        })
        .collect()
}

fn call_result_to_value(result: &CallToolResult) -> Result<Value, String> {
    if result.is_error.unwrap_or(false) {
        let text = content_texts(result).join("\n");
        return Err(if text.is_empty() {
            "tool call failed".to_string()
        } else {
            text
        });
    }
    if let Some(structured) = &result.structured_content {
        return Ok(structured.clone());
    }
    // Unstructured results: surface text contents verbatim.
    Ok(json!({ "text": content_texts(result).join("\n") }))
}

fn looks_like_connect_failure(message: &str) -> bool {
    let lower = message.to_ascii_lowercase();
    lower.contains("connect")
        || lower.contains("socket")
        || lower.contains("no such file")
        || lower.contains("connection refused")
}

/// Runs the Starship stdio loop until stdin closes.
pub async fn run_stdio() {
    let bridge_server = EditorMcp::bridge();
    let mut headless_server: Option<EditorMcp> = None;

    eprintln!("[EEP-MCP] Headless stdio loop initialized. Ready for JSON-RPC 2.0 messages.");
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut stdout = tokio::io::stdout();
    while let Ok(Some(line)) = lines.next_line().await {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let request: Value = match serde_json::from_str(trimmed) {
            Ok(value) => value,
            Err(parse_err) => {
                let resp = err(Value::Null, -32700, format!("Parse error: {parse_err}"));
                if stdout
                    .write_all(format!("{resp}\n").as_bytes())
                    .await
                    .is_err()
                {
                    break;
                }
                continue;
            }
        };
        let Some(id) = request.get("id").cloned() else {
            continue; // notification: no response
        };
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");
        let response = match method {
            "initialize" => ok(
                id,
                json!({
                    "capabilities": { "tools": { "listChanged": false } },
                    "protocolVersion": "2024-11-05",
                    "serverInfo": {
                        "name": "Easy Edits Pro",
                        "version": env!("CARGO_PKG_VERSION"),
                    },
                }),
            ),
            "starship/hello" => ok(id, hello_result(&bridge_server).await),
            "tools/list" => {
                let tools: Vec<Value> = bridge_server
                    .active_tools()
                    .await
                    .iter()
                    .map(tool_to_starship)
                    .collect();
                ok(id, json!({ "tools": tools }))
            }
            "ping" => ok(id, json!({})),
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or(Value::Null);
                let name = params
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string();
                let arguments: Map<String, Value> = params
                    .get("arguments")
                    .and_then(Value::as_object)
                    .cloned()
                    .unwrap_or_default();
                let call_params =
                    CallToolRequestParams::new(name.clone()).with_arguments(arguments);
                match bridge_server.call(call_params.clone()).await {
                    Ok(result) => match call_result_to_value(&result) {
                        Ok(value) => ok(id, value),
                        Err(message) if looks_like_connect_failure(&message) => {
                            match headless_call(&mut headless_server, call_params).await {
                                Ok(value) => ok(id, value),
                                Err(fallback_err) => err(id, -32001, fallback_err),
                            }
                        }
                        Err(message) => err(id, -32001, message),
                    },
                    Err(error) if looks_like_connect_failure(&error.message.to_string()) => {
                        match headless_call(&mut headless_server, call_params).await {
                            Ok(value) => ok(id, value),
                            Err(fallback_err) => err(id, -32001, fallback_err),
                        }
                    }
                    Err(error) => err(id, -32001, error.message.to_string()),
                }
            }
            other => err(id, -32601, format!("Method not found: {other}")),
        };
        if stdout
            .write_all(format!("{response}\n").as_bytes())
            .await
            .is_err()
            || stdout.flush().await.is_err()
        {
            break;
        }
    }
    eprintln!("[EEP-MCP] stdin closed; exiting");
}

/// One call against a lazily-created headless engine (empty project).
/// Only used when the GUI bridge socket is unreachable.
async fn headless_call(
    slot: &mut Option<EditorMcp>,
    params: CallToolRequestParams,
) -> Result<Value, String> {
    let server = slot.get_or_insert_with(|| EditorMcp::new(EditorEngine::default()));
    let result = server
        .call(params)
        .await
        .map_err(|error| error.message.to_string())?;
    call_result_to_value(&result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_tiers_map_to_starship_risk_tiers() {
        assert_eq!(risk_tier_for("session.status"), 1);
        assert_eq!(risk_tier_for("session.resume"), 2);
        assert_eq!(risk_tier_for("definitely.unknown_tool"), 2);
    }

    #[tokio::test]
    async fn hello_maps_tools_to_plugin_shape() {
        let server = EditorMcp::new(EditorEngine::default());
        let hello = hello_result(&server).await;
        assert_eq!(hello["appId"], "eep");
        let tools = hello["tools"].as_array().expect("tools array");
        assert!(!tools.is_empty());
        for tool in tools {
            assert!(
                tool.get("parameters").is_some(),
                "missing parameters: {tool}"
            );
            assert!(tool.get("riskTier").is_some(), "missing riskTier: {tool}");
        }
        assert!(
            tools
                .iter()
                .any(|tool| tool["name"] == "session.status" && tool["riskTier"] == 1),
            "session.status must advertise as safe tier"
        );
    }
}
