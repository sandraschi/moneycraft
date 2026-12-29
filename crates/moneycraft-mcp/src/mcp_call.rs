//! The `tools/call` handler: maps a tool name and its arguments to a
//! `moneycraft_core::Command` and returns the result.

use databasecraft_store::DatabaseStore;
use moneycraft_core::{dispatch, Command};
use serde_json::{json, Value};
use tokio::runtime::Runtime;

/// Run the MCP tool `tool_name` with `args`; an unknown name answers with an error object.
pub(crate) fn call_tool(
    tool_name: &str,
    args: &Value,
    rt: &Runtime,
    store: &DatabaseStore,
) -> Value {
    match tool_name {
        "finance_status" => rt.block_on(dispatch(Command::Status, store)),
        "finance_list_data_sources" => rt.block_on(dispatch(Command::ListDataSources, store)),
        "finance_ticker" => {
            let sym = args["symbol"].as_str().unwrap_or("BTC/USD").to_string();
            let bars = args["bar_count"].as_u64().map(|b| b as usize);
            let src = args["source"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::GetMarketFeed {
                    symbol: sym,
                    bar_count: bars,
                    source: src,
                },
                store,
            ))
        }
        "finance_audit_contract" => {
            let addr = args["address"].as_str().unwrap_or("").to_string();
            let ch = args["chain"].as_str().unwrap_or("Ethereum").to_string();
            rt.block_on(dispatch(
                Command::AuditContract {
                    contract_address: addr,
                    chain: ch,
                },
                store,
            ))
        }
        "finance_backtest" => {
            let strat = args["strategy"].as_str().unwrap_or("Momentum").to_string();
            let sym = args["symbol"].as_str().unwrap_or("BTC").to_string();
            let cap = args["capital"].as_f64().unwrap_or(10000.0);
            rt.block_on(dispatch(
                Command::RunBacktest {
                    strategy: strat,
                    symbol: sym,
                    initial_capital: cap,
                },
                store,
            ))
        }
        "finance_portfolio" => rt.block_on(dispatch(Command::PortfolioSummary, store)),
        "finance_universe" => rt.block_on(dispatch(Command::Universe, store)),
        "finance_fx_convert" => {
            let amt = args["amount"].as_f64().unwrap_or(0.0);
            let from = args["from"].as_str().unwrap_or("").to_string();
            let to = args["to"].as_str().unwrap_or("").to_string();
            rt.block_on(dispatch(
                Command::FxConvert {
                    amount: amt,
                    from,
                    to,
                },
                store,
            ))
        }
        "finance_brokers" => rt.block_on(dispatch(Command::BrokerStatus, store)),
        "finance_broker_place" => {
            let venue = args["broker"].as_str().map(|s| s.to_string());
            let sym = args["symbol"].as_str().unwrap_or("").to_string();
            let side = args["side"].as_str().unwrap_or("LONG").to_string();
            let ot = args["order_type"].as_str().unwrap_or("SPOT").to_string();
            let qty = args["quantity"].as_f64().unwrap_or(1.0);
            let lev = args["leverage"].as_f64().unwrap_or(1.0);
            let price = args["price"].as_f64();
            let dry = args["dry_run"].as_bool().unwrap_or(false);
            rt.block_on(dispatch(
                Command::BrokerPlace {
                    broker: venue,
                    symbol: sym,
                    side,
                    order_type: ot,
                    quantity: qty,
                    leverage: lev,
                    price,
                    dry_run: dry,
                },
                store,
            ))
        }
        "finance_historic_panics" => rt.block_on(dispatch(Command::GetHistoricPanics, store)),
        "finance_historic_instruments" => {
            rt.block_on(dispatch(Command::GetHistoricInstruments, store))
        }
        "finance_simulate_personal_wealth" => {
            let cfg = moneycraft_core::PersonalWealthConfig {
                monthly_income_eur: args["income"].as_f64().unwrap_or(2000.0),
                monthly_living_costs_eur: args["living_costs"].as_f64().unwrap_or(1400.0),
                checking_balance_eur: args["checking"].as_f64().unwrap_or(4000.0),
                festgeld_principal_eur: args["festgeld"].as_f64().unwrap_or(15000.0),
                festgeld_interest_rate_pct: args["festgeld_interest"].as_f64().unwrap_or(3.0),
                festgeld_term_years: args["festgeld_term"].as_f64().unwrap_or(3.0),
                bausparer_monthly_deposit_eur: args["bausparer_monthly"].as_f64().unwrap_or(100.0),
                bausparer_balance_eur: args["bausparer_balance"].as_f64().unwrap_or(5000.0),
                bausparer_interest_rate_pct: args["bausparer_interest"].as_f64().unwrap_or(1.5),
                inflation_run_rate_pct: args["inflation"].as_f64().unwrap_or(3.8),
                simulation_years: args["years"].as_u64().unwrap_or(5) as usize,
            };
            rt.block_on(dispatch(
                Command::SimulatePersonalWealth { config: cfg },
                store,
            ))
        }
        "finance_plan" => rt.block_on(dispatch(
            Command::Plan {
                topic: args["topic"].as_str().unwrap_or_default().to_string(),
                country: args["country"].as_str().map(str::to_string),
                year: args["year"].as_u64().and_then(|y| u16::try_from(y).ok()),
                input: args["input"].clone(),
            },
            store,
        )),
        "finance_compare" => {
            let syms: Vec<String> = args["symbols"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            let bars = args["bar_count"].as_u64().map(|b| b as usize);
            let src = args["source"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::GetMultiSymbolFeed {
                    symbols: syms,
                    bar_count: bars,
                    source: src,
                },
                store,
            ))
        }
        "finance_derivatives" => {
            let sym = args["symbol"].as_str().unwrap_or("BTC/USD").to_string();
            rt.block_on(dispatch(
                Command::GetCryptoDerivativesFeed { symbol: sym },
                store,
            ))
        }
        "finance_news" => rt.block_on(dispatch(Command::GetNewsTicker, store)),
        "finance_ai_workflow" => {
            let wf = args["workflow_type"]
                .as_str()
                .unwrap_or("STRATEGY_GEN")
                .to_string();
            let p = args["prompt"].as_str().unwrap_or("").to_string();
            let asset = args["target_asset"]
                .as_str()
                .unwrap_or("BTC/USD")
                .to_string();
            rt.block_on(dispatch(
                Command::RunAiWorkflow {
                    workflow_type: wf,
                    prompt: p,
                    target_asset: asset,
                },
                store,
            ))
        }
        "finance_paper_account" => rt.block_on(dispatch(Command::PaperGetAccount, store)),
        "finance_paper_open" => {
            let sym = args["symbol"].as_str().unwrap_or("BTC/USD").to_string();
            let side = args["side"].as_str().unwrap_or("LONG").to_string();
            let ot = args["order_type"]
                .as_str()
                .unwrap_or("PERP_FUTURES")
                .to_string();
            let qty = args["quantity"].as_f64().unwrap_or(1.0);
            let lev = args["leverage"].as_f64().unwrap_or(10.0);
            let price = args["price"].as_f64();
            rt.block_on(dispatch(
                Command::PaperOpenPosition {
                    symbol: sym,
                    side,
                    order_type: ot,
                    quantity: qty,
                    leverage: lev,
                    price,
                },
                store,
            ))
        }
        "finance_paper_close" => {
            let pid = args["position_id"].as_str().unwrap_or("").to_string();
            rt.block_on(dispatch(
                Command::PaperClosePosition { position_id: pid },
                store,
            ))
        }
        "finance_paper_reset" => {
            let bal = args["initial_balance"].as_f64();
            rt.block_on(dispatch(
                Command::PaperResetAccount {
                    initial_balance: bal,
                },
                store,
            ))
        }
        "finance_place_order" => {
            let sym = args["symbol"].as_str().unwrap_or("").to_string();
            let side = args["side"].as_str().unwrap_or("").to_string();
            let qty = args["quantity"].as_f64().unwrap_or(0.0);
            let price = args["price"].as_f64();
            rt.block_on(dispatch(
                Command::PlaceOrder {
                    symbol: sym,
                    side,
                    quantity: qty,
                    price,
                },
                store,
            ))
        }
        "finance_ledger_add" => {
            let sym = args["symbol"].as_str().unwrap_or("").to_string();
            let side = args["side"].as_str().unwrap_or("BUY").to_string();
            let qty = args["quantity"].as_f64().unwrap_or(0.0);
            let price = args["price"].as_f64().unwrap_or(0.0);
            let class = args["asset_class"].as_str().map(|s| s.to_string());
            let ccy = args["currency"].as_str().map(|s| s.to_string());
            let venue = args["venue"].as_str().map(|s| s.to_string());
            let acquired = args["date"]
                .as_str()
                .and_then(moneycraft_core::ledger::parse_date_ms);
            let fees = args["fees"].as_f64();
            let note = args["note"].as_str().map(|s| s.to_string());
            let db = args["db"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::LedgerAdd {
                    symbol: sym,
                    asset_class: class,
                    side,
                    quantity: qty,
                    price,
                    currency: ccy,
                    venue,
                    acquired_ms: acquired,
                    fees,
                    note,
                    db_path: db,
                },
                store,
            ))
        }
        "finance_ledger_holdings" => {
            let db = args["db"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(Command::LedgerHoldings { db_path: db }, store))
        }
        "finance_ledger_transactions" => {
            let sym = args["symbol"].as_str().map(|s| s.to_string());
            let limit = args["limit"].as_u64().map(|l| l as usize);
            let db = args["db"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::LedgerTransactions {
                    symbol: sym,
                    limit,
                    db_path: db,
                },
                store,
            ))
        }
        "finance_ledger_import" => {
            let path = args["path"].as_str().unwrap_or("").to_string();
            let venue = args["venue"].as_str().map(|s| s.to_string());
            let db = args["db"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::LedgerImportCsv {
                    path,
                    venue,
                    db_path: db,
                },
                store,
            ))
        }
        "finance_ledger_valuation" => {
            let src = args["source"].as_str().map(|s| s.to_string());
            let db = args["db"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::LedgerValuation {
                    source: src,
                    db_path: db,
                },
                store,
            ))
        }
        "moneycraft_skill_read" => {
            let name = args["name"].as_str().unwrap_or("");
            match moneycraft_core::skills::skill_read(name) {
                Ok(v) => v,
                Err(e) => json!({ "success": false, "error": e }),
            }
        }
        "finance_stripe_status" => rt.block_on(dispatch(Command::StripeStatus, store)),
        "finance_stripe_sync" => {
            let r = args["resource"].as_str().map(|s| s.to_string());
            let d = args["db"].as_str().map(|s| s.to_string());
            let f = args["fixtures"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::StripeSync {
                    resource: r,
                    db_path: d,
                    fixtures_dir: f,
                },
                store,
            ))
        }
        "finance_stripe_subscriptions" => {
            let d = args["db"].as_str().map(|s| s.to_string());
            let f = args["fixtures"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::StripeSubscriptions {
                    db_path: d,
                    fixtures_dir: f,
                },
                store,
            ))
        }
        "finance_stripe_reconcile" => {
            let d = args["db"].as_str().map(|s| s.to_string());
            let f = args["fixtures"].as_str().map(|s| s.to_string());
            let b = args["fixtures_base"].as_str().map(|s| s.to_string());
            rt.block_on(dispatch(
                Command::StripeReconcile {
                    db_path: d,
                    fixtures_dir: f,
                    fixtures_base: b,
                },
                store,
            ))
        }
        unknown => {
            json!({ "success": false, "error": format!("Unknown tool '{unknown}'") })
        }
    }
}
