//! The MCP stdio server: the JSON-RPC loop, protocol negotiation, resources and prompts.
//! stdout is 100% JSON-RPC, diagnostics go to stderr.

use crate::mcp_call::call_tool;
use crate::mcp_tools::tool_definitions;
use databasecraft_store::DatabaseStore;
use moneycraft_core::APP_VERSION;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use tokio::runtime::Runtime;

/// Newest MCP revision this server speaks.
const PROTOCOL_VERSION: &str = "2026-07-28";
/// Revisions this server can answer in. On `initialize` the client's requested version is
/// echoed when listed, else [`PROTOCOL_VERSION`] (MCP version negotiation, as in devcraft).
/// Claude Code rejected a fixed 2026-07-28 reply ("protocol version is not supported").
const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &[
    PROTOCOL_VERSION,
    "2025-11-25",
    "2025-06-18",
    "2025-03-26",
    "2024-11-05",
];

fn negotiate_protocol(params: Option<&Value>) -> &'static str {
    let asked = params
        .and_then(|p| p.get("protocolVersion"))
        .and_then(Value::as_str);
    SUPPORTED_PROTOCOL_VERSIONS
        .iter()
        .copied()
        .find(|v| Some(*v) == asked)
        .unwrap_or(PROTOCOL_VERSION)
}

pub(crate) fn run_mcp_stdio(rt: &Runtime, store: &DatabaseStore) {
    eprintln!("[moneycraft-mcp] Starting MCP stdio loop");
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": negotiate_protocol(req.get("params")),
                    "capabilities": { "tools": {}, "prompts": {}, "resources": {} },
                    "serverInfo": { "name": "moneycraft-mcp", "version": APP_VERSION }
                }
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "tools": tool_definitions()
                }
            }),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));

                let tool_res = call_tool(tool_name, &args, rt, store);
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": { "content": [{ "type": "text", "text": tool_res.to_string() }] }
                })
            }
            "resources/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "resources": moneycraft_core::skills::mcp_resources()
                }
            }),
            "resources/read" => {
                let uri = req
                    .get("params")
                    .and_then(|p| p.get("uri"))
                    .and_then(|u| u.as_str())
                    .unwrap_or("");
                if let Some(skill) = moneycraft_core::skills::skill_by_uri(uri) {
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "contents": [{
                                "uri": skill.uri,
                                "mimeType": "text/markdown",
                                "text": skill.content
                            }]
                        }
                    })
                } else {
                    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32602, "message": format!("Unknown resource '{uri}'")}})
                }
            }
            "prompts/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "prompts": [
                        {
                            "name": "moneycraft-operator-manual",
                            "description": "How to use the MoneyCraft tools: discovery order, paper-vs-real boundaries, delay semantics.",
                            "arguments": []
                        }
                    ]
                }
            }),
            "prompts/get" => {
                let name = req
                    .get("params")
                    .and_then(|p| p.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("");
                if name == "moneycraft-operator-manual" {
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "description": "MoneyCraft operator manual for agents.",
                            "messages": [
                                {
                                    "role": "user",
                                    "content": {
                                        "type": "text",
                                        "text": "MoneyCraft is a paper-trading terminal. No tool here moves real money - finance_place_order always refuses. Start with finance_universe to discover tickers (indices, 15 stocks, any FROM/TO forex cross of 20 majors, BTC/ETH/SOL quotes). Prices: finance_ticker (yahoo = 15-min delayed default, binance/hyperliquid = live crypto, ecb = daily fixing, synthetic = offline model). Compare baskets with finance_compare, derivatives with finance_derivatives, wire with finance_news. Fantasy desk: finance_paper_account/open/close/reset are stateless demo calls. Real books: finance_ledger_add/holdings/transactions/import/valuation backed by moneycraft-ledger.db (FIFO lots, SELL without lots refused, crypto refused, KESt 27.5% estimate labeled estimate). finance_fx_convert is offline indicative math. finance_universe lists everything queryable. Brokers: finance_brokers shows compiled venues (paper only - this binary cannot send real orders); finance_broker_place validates against venue limits and fills against the synthetic reference or dry-runs. Delays are labeled on every response; synthetic fallbacks say so. Never present delayed, synthetic, or demo numbers as live tradable quotes."
                                    }
                                }
                            ]
                        }
                    })
                } else {
                    json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32602, "message": format!("Unknown prompt '{name}'")}})
                }
            }
            _ => {
                json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32601, "message": "Method not found"}})
            }
        };

        let _ = writeln!(stdout, "{resp}");
        let _ = stdout.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_echoes_a_supported_client_version() {
        let p = |v: &str| json!({ "protocolVersion": v });
        assert_eq!(negotiate_protocol(Some(&p("2024-11-05"))), "2024-11-05");
        assert_eq!(negotiate_protocol(Some(&p("2025-06-18"))), "2025-06-18");
        assert_eq!(negotiate_protocol(Some(&p("1999-01-01"))), PROTOCOL_VERSION);
        assert_eq!(negotiate_protocol(None), PROTOCOL_VERSION);
    }
}
