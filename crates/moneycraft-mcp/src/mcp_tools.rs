//! The `tools/list` payload: the definition (name, description, input schema) of every MCP tool.

use serde_json::{json, Value};

/// The array answered under `result.tools` for `tools/list`.
pub(crate) fn tool_definitions() -> Value {
    json!([
        { "name": "finance_status", "description": "Check MoneyCraft status and quantitative modules","inputSchema": { "type": "object", "properties": {} } },
        { "name": "finance_list_data_sources", "description": "List all switchable real and simulated market data sources, latency delays, and Exchange Payola tiers", "inputSchema": { "type": "object", "properties": {} } },
        {
            "name": "finance_ticker",
            "description": "Fetch real-time or delayed candlestick bars and volume for ticker symbol from selected source",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string" },
                    "source": { "type": "string", "description": "Data provider ID: synthetic, binance, hyperliquid, yahoo, or ecb" },
                    "bar_count": { "type": "integer" }
                },
                "required": ["symbol"]
            }
        },
        {
            "name": "finance_audit_contract",
            "description": "Audit EVM smart contract for honeypots, hidden taxes, and backdoors",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "address": { "type": "string" },
                    "chain": { "type": "string" }
                },
                "required": ["address"]
            }
        },
        {
            "name": "finance_backtest",
            "description": "Run Monte Carlo event-driven algorithmic strategy backtest",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "strategy": { "type": "string" },
                    "symbol": { "type": "string" },
                    "capital": { "type": "number" }
                },
                "required": ["strategy"]
            }
        },
        { "name": "finance_portfolio", "description": "Real personal ledger valuation: FIFO holdings, live prices, unrealized PnL, realized YTD, Austrian KESt estimate. Empty ledger yields empty portfolio, never demo numbers.", "inputSchema": { "type": "object", "properties": {} } },
        {
            "name": "finance_stripe_status",
            "description": "Check Stripe configuration (keys present, test vs live) - never reveals secrets",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "finance_stripe_sync",
            "description": "Sync Stripe objects (customers, products, prices, subscriptions, invoices) into the local billing mirror, from fixtures or the live API",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "resource": { "type": "string" },
                    "db": { "type": "string" },
                    "fixtures": { "type": "string" }
                }
            }
        },
        {
            "name": "finance_stripe_subscriptions",
            "description": "List subscriptions with status rollup (mirror DB or fixtures/live)",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "db": { "type": "string" },
                    "fixtures": { "type": "string" }
                }
            }
        },
        {
            "name": "finance_stripe_reconcile",
            "description": "Reconcile local billing mirror vs fresh data (fixtures or live API); reports missing + drift, changes nothing",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "db": { "type": "string" },
                    "fixtures": { "type": "string" },
                    "fixtures_base": { "type": "string" }
                }
            }
        },
        {
            "name": "finance_universe",
            "description": "List every queryable symbol (indices, stocks, forex, crypto, historic) plus the 20 major currencies. Start here to discover valid tickers.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "finance_fx_convert",
            "description": "Offline FX math: convert an amount between major currencies via USD anchor. Indicative synthetic rate, not a tradable quote.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "amount": { "type": "number" },
                    "from": { "type": "string", "description": "e.g. USD" },
                    "to": { "type": "string", "description": "e.g. EUR" }
                },
                "required": ["amount", "from", "to"]
            }
        },
        {
            "name": "finance_brokers",
            "description": "List compiled broker venues, risk limits, and whether any live venue is armed. Paper only until a live adapter ships.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "finance_broker_place",
            "description": "Place an order through a broker venue. Only 'paper' exists: validates against venue limits, fills against the synthetic reference price or dry-runs. Unknown venues are refused. No real funds anywhere.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "broker": { "type": "string", "description": "'paper' (the only compiled venue)" },
                    "symbol": { "type": "string" },
                    "side": { "type": "string", "description": "LONG/BUY or SHORT/SELL" },
                    "order_type": { "type": "string", "description": "SPOT or PERP_FUTURES" },
                    "quantity": { "type": "number" },
                    "leverage": { "type": "number" },
                    "price": { "type": "number", "description": "Limit price; omit for reference-price fill" },
                    "dry_run": { "type": "boolean", "description": "Validate only, book nothing" }
                },
                "required": ["symbol"]
            }
        },
        { "name": "finance_historic_panics", "description": "List all 19 major historical financial crises and market panics from 1720 South Sea Bubble to modern day", "inputSchema": { "type": "object", "properties": {} } },
        { "name": "finance_historic_instruments", "description": "List historical London Exchange Alley sovereign papers and equities (EIC, Consols, South Sea)", "inputSchema": { "type": "object", "properties": {} } },
        {
            "name": "finance_simulate_personal_wealth",
            "description": "Simulate beginner personal wealth compounding across checking, festgeld, and bausparer vs true inflation erosion",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "income": { "type": "number", "description": "Monthly net income in EUR (e.g. 2000.0)" },
                    "living_costs": { "type": "number", "description": "Monthly living expenses in EUR (e.g. 1400.0)" },
                    "checking": { "type": "number", "description": "Current checking account balance (Girokonto) in EUR" },
                    "festgeld": { "type": "number", "description": "Festgeld principal in EUR" },
                    "festgeld_interest": { "type": "number", "description": "Festgeld annual interest rate % (e.g. 3.0)" },
                    "festgeld_term": { "type": "number", "description": "Festgeld term in years (default 3.0)" },
                    "bausparer_interest": { "type": "number", "description": "Bausparer annual interest rate %" },
                    "bausparer_monthly": { "type": "number", "description": "Monthly deposit into Bausparvertrag in EUR" },
                    "bausparer_balance": { "type": "number", "description": "Current Bausparer balance in EUR" },
                    "inflation": { "type": "number", "description": "Annual inflation run-rate % (e.g. 3.8)" },
                    "years": { "type": "integer", "description": "Simulation horizon in years (1 to 10)" }
                }
            }
        },
        {
            "name": "finance_plan",
            "description": "Personal finance planner for Austria and the USA. Topics: budget, housing_cost (what the home costs per month and year and its share of net income; the warning level is set by the caller, no built-in rule), emergency (fund), net_worth, goal, debt (payoff), savings (after tax and inflation), salary (gross to net: AT Lohnsteuer and Sozialversicherung with 13th and 14th salary; US federal tax and FICA), retirement (AT Pensionskonto and Abfertigung neu; US 401(k) and Social Security), health (US only: a year of health insurance costs from premium, deductible, coinsurance and out-of-pocket maximum, with the HSA limit and the tax saved), student_loan (US only: what the federal repayment plans cost - Standard, Tiered Standard, Repayment Assistance Plan, Income-Based Repayment - and the student loan interest deduction), rules (the tax-year table with sources). Results carrying tax rules are estimates, not tax advice; each names its tax year and sources. A wrong input shape returns an example.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "topic": { "type": "string", "enum": ["budget", "housing_cost", "moving", "energy", "purchase", "mortgage", "rent_or_buy", "wohn_ticket", "coop_flat", "new_build", "inherited_home", "uk_home", "emergency", "net_worth", "goal", "debt", "savings", "salary", "retirement", "health", "student_loan", "support", "job_loss", "sickness", "pension_extras", "work", "rules"] },
                    "country": { "type": "string", "enum": ["at", "us", "uk"], "description": "Needed for salary, retirement, health (us only), student_loan (us only) and rules" },
                    "year": { "type": "integer", "description": "Tax year, 2026 or 2027. Default: newest table. An unknown year is an error, never a fallback." },
                    "input": { "type": "object", "description": "Inputs for the topic, e.g. salary/at: {\"gross_monthly\": 3500, \"vienna\": true}; salary/us: {\"gross_annual\": 85000, \"filing_status\": \"Single\"}" }
                },
                "required": ["topic"]
            }
        },
        {
            "name": "finance_compare",
            "description": "Fetch normalized percentage-return overlays for several symbols at once (multi-asset compare workspace)",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbols": { "type": "array", "items": { "type": "string" }, "description": "Symbols, e.g. [\"DJIA\",\"SPX\",\"KOSPI\"]" },
                    "source": { "type": "string" },
                    "bar_count": { "type": "integer" }
                },
                "required": ["symbols"]
            }
        },
        {
            "name": "finance_derivatives",
            "description": "Fetch crypto derivatives intel: funding rates and liquidation heatmap (illustrative venue data, not live tradable quotes)",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string" }
                },
                "required": ["symbol"]
            }
        },
        {
            "name": "finance_news",
            "description": "Print the breaking-news wire headlines with sentiment tags",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "finance_ai_workflow",
            "description": "Run an agentic quant workflow: STRATEGY_GEN, STRESS_TEST, SENTIMENT_ALPHA or EXECUTION_ROUTER. Illustrative templates only - EXECUTION_ROUTER plans, never executes.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "workflow_type": { "type": "string" },
                    "prompt": { "type": "string" },
                    "target_asset": { "type": "string" }
                },
                "required": ["workflow_type"]
            }
        },
        {
            "name": "finance_paper_account",
            "description": "Show the fantasy paper-trading account: demo positions, margin, PnL. No real funds, no real orders.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "finance_paper_open",
            "description": "Open a fantasy paper position, 1x-50x leverage. Sandbox only - never a real order, nothing leaves this machine.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string" },
                    "side": { "type": "string", "description": "LONG or SHORT" },
                    "order_type": { "type": "string", "description": "SPOT or PERP_FUTURES" },
                    "quantity": { "type": "number" },
                    "leverage": { "type": "number" },
                    "price": { "type": "number", "description": "Limit price override; omit for mark price" }
                },
                "required": ["symbol"]
            }
        },
        {
            "name": "finance_paper_close",
            "description": "Close a fantasy paper position by id. Stateless demo close - no ledger, no real funds moved.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "position_id": { "type": "string" }
                },
                "required": ["position_id"]
            }
        },
        {
            "name": "finance_paper_reset",
            "description": "Reset the fantasy bankroll (default $100,000). Sandbox only.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "initial_balance": { "type": "number" }
                }
            }
        },
        {
            "name": "finance_place_order",
            "description": "Attempt a live order. Always refuses: live routing is not implemented, MoneyCraft is paper-trading only. Use finance_paper_open for the fantasy desk.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string" },
                    "side": { "type": "string" },
                    "quantity": { "type": "number" },
                    "price": { "type": "number" }
                },
                "required": ["symbol"]
            }
        },
        {
            "name": "finance_ledger_add",
            "description": "Book a real holding into the personal ledger (stocks, ETFs, bonds, cash). Crypto is refused - it belongs in the fantasy desk.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string", "description": "e.g. AAPL, SAP.DE, EUR (cash)" },
                    "side": { "type": "string", "description": "BUY or SELL" },
                    "quantity": { "type": "number" },
                    "price": { "type": "number", "description": "Per-unit price in currency" },
                    "asset_class": { "type": "string", "description": "EQUITY, ETF, BOND, FOREX, CASH, COMMODITY (auto-detected if omitted)" },
                    "currency": { "type": "string" },
                    "venue": { "type": "string", "description": "Broker/bank label, e.g. flatex, George, manual" },
                    "date": { "type": "string", "description": "YYYY-MM-DD or DD.MM.YYYY; default now" },
                    "fees": { "type": "number" },
                    "note": { "type": "string" },
                    "db": { "type": "string", "description": "Ledger file; default moneycraft-ledger.db" }
                },
                "required": ["symbol", "quantity", "price"]
            }
        },
        {
            "name": "finance_ledger_holdings",
            "description": "FIFO holdings with cost basis per symbol (no market prices - see finance_ledger_valuation).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "db": { "type": "string" }
                }
            }
        },
        {
            "name": "finance_ledger_transactions",
            "description": "Raw ledger bookings, newest first, with optional symbol filter.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "symbol": { "type": "string" },
                    "limit": { "type": "integer" },
                    "db": { "type": "string" }
                }
            }
        },
        {
            "name": "finance_ledger_import",
            "description": "Import a broker/bank CSV export (semicolon/comma, UTF-8/cp1252, German or English headers). Reports imported + skipped rows.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "path": { "type": "string" },
                    "venue": { "type": "string" },
                    "db": { "type": "string" }
                },
                "required": ["path"]
            }
        },
        {
            "name": "finance_ledger_valuation",
            "description": "Full valuation: live prices, unrealized PnL, realized YTD, Austrian KESt estimate (27.5%, estimate only, not tax advice).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "source": { "type": "string", "description": "yahoo (15-min delayed), synthetic, ecb" },
                    "db": { "type": "string" }
                }
            }
        },
        {
            "name": "moneycraft_skill_read",
            "description": "Read a bundled MoneyCraft skill markdown manual (moneycraft-workflow, moneycraft-ledger).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Skill name, e.g. moneycraft-workflow or moneycraft-ledger" }
                },
                "required": ["name"]
            }
        }
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_plan_tool_lists_every_planner_topic() {
        let tools = tool_definitions();
        let plan = tools
            .as_array()
            .and_then(|all| all.iter().find(|tool| tool["name"] == "finance_plan"));
        let listed: Vec<&str> = plan
            .and_then(|tool| tool["inputSchema"]["properties"]["topic"]["enum"].as_array())
            .map(|names| names.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        assert_eq!(listed, moneycraft_core::planner::api::TOPICS);
    }
}
