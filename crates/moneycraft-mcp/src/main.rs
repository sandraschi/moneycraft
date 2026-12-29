//! MoneyCraft MCP Server & Universal CLI.
//!
//! Follows the MCP 2026-07-28 standard: stdout is 100% JSON-RPC, diagnostics go to stderr.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]
// The tools/list payload is one big json! literal; keep the macro happy.
#![recursion_limit = "256"]

use clap::{Parser, Subcommand};
use databasecraft_store::DatabaseStore;
use moneycraft_core::{dispatch, Command, APP_VERSION};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use tokio::runtime::Runtime;

#[derive(Parser)]
#[command(name = "moneycraft-cli")]
#[command(about = "MoneyCraft: Local-First Financial Intelligence terminal (paper-trading only - no live orders, no real funds)", version = APP_VERSION)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    /// Run as MCP 2026-07-28 stdio server
    #[arg(long)]
    mcp: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Check MoneyCraft status and quantitative modules
    Status,
    /// List all switchable Market Data Sources, delays, and Exchange Payola tiers
    Sources,
    /// Fetch candlestick bars and volume for ticker symbol
    Ticker {
        #[arg(default_value = "BTC/USD")]
        symbol: String,
        #[arg(long, default_value = "synthetic")]
        source: String,
    },
    /// Audit smart contract bytecode for honeypots and malicious backdoors
    Audit {
        address: String,
        #[arg(long, default_value = "Ethereum")]
        chain: String,
    },
    /// Run high-speed Monte Carlo strategy backtest
    Backtest {
        strategy: String,
        #[arg(long, default_value = "BTC")]
        symbol: String,
        #[arg(long, default_value_t = 10000.0)]
        capital: f64,
    },
    /// Real ledger valuation: holdings, unrealized PnL, realized YTD, KESt estimate
    Portfolio,
    /// List historical financial crises and systemic market panics (1720-2026)
    Panics,
    /// List historical papers and indices (London East India Co, Consols, South Sea)
    HistoricInstruments,
    /// Simulate personal wealth growth and real purchasing power erosion against inflation
    SimulateWealth {
        #[arg(long, default_value_t = 2000.0)]
        income: f64,
        #[arg(long, default_value_t = 1400.0)]
        living_costs: f64,
        #[arg(long, default_value_t = 4000.0)]
        checking: f64,
        #[arg(long, default_value_t = 15000.0)]
        festgeld: f64,
        #[arg(long, default_value_t = 3.0)]
        festgeld_interest: f64,
        #[arg(long, default_value_t = 3.0)]
        festgeld_term: f64,
        #[arg(long, default_value_t = 100.0)]
        bausparer_monthly: f64,
        #[arg(long, default_value_t = 5000.0)]
        bausparer_balance: f64,
        #[arg(long, default_value_t = 1.5)]
        bausparer_interest: f64,
        #[arg(long, default_value_t = 3.8)]
        inflation: f64,
        #[arg(long, default_value_t = 5)]
        years: usize,
    },
    /// Personal finance planner: budget, emergency, net_worth, goal, debt,
    /// savings, salary, retirement, rules
    Plan {
        /// Topic to calculate
        topic: String,
        /// Country for salary, retirement and rules: at or us
        #[arg(long)]
        country: Option<String>,
        /// Tax year (default: the newest rule table)
        #[arg(long)]
        year: Option<u16>,
        /// Inputs as a JSON object; a wrong shape prints an example
        #[arg(long, default_value = "{}")]
        json: String,
    },
    /// Fetch normalized % overlays for several symbols at once (compare workspace)
    Compare {
        /// Symbols, comma-separated (e.g. "DJIA,SPX,KOSPI")
        symbols: String,
        #[arg(long, default_value_t = 60)]
        bars: usize,
        #[arg(long, default_value = "synthetic")]
        source: String,
    },
    /// Fetch crypto derivatives intel: funding rates + liquidation heatmap (fantasy data, no live venue)
    Derivatives {
        #[arg(default_value = "BTC/USD")]
        symbol: String,
    },
    /// Print the breaking-news wire headlines with sentiment tags
    News,
    /// Run an agentic quant workflow: STRATEGY_GEN, STRESS_TEST, SENTIMENT_ALPHA, EXECUTION_ROUTER (illustrative templates, no execution)
    Ai {
        /// Workflow name
        workflow: String,
        #[arg(
            long,
            default_value = "momentum breakout with Bollinger mean-reversion"
        )]
        prompt: String,
        #[arg(long, default_value = "BTC/USD")]
        asset: String,
    },
    /// Show the fantasy paper-trading account (demo positions, no real funds)
    PaperAccount,
    /// Open a fantasy paper position (1x-50x, sandbox only - never a real order)
    PaperOpen {
        #[arg(default_value = "BTC/USD")]
        symbol: String,
        #[arg(long, default_value = "LONG")]
        side: String,
        #[arg(long, default_value = "PERP_FUTURES")]
        order_type: String,
        #[arg(long, default_value_t = 1.0)]
        quantity: f64,
        #[arg(long, default_value_t = 10.0)]
        leverage: f64,
        #[arg(long)]
        price: Option<f64>,
    },
    /// Close a fantasy paper position by id (stateless demo close)
    PaperClose { position_id: String },
    /// Reset the fantasy bankroll (default $100,000, sandbox only)
    PaperReset {
        #[arg(long)]
        balance: Option<f64>,
    },
    /// Attempt a live order (always refuses: live routing is not implemented)
    PlaceOrder {
        #[arg(default_value = "BTC/USD")]
        symbol: String,
        #[arg(long, default_value = "LONG")]
        side: String,
        #[arg(long, default_value_t = 1.0)]
        quantity: f64,
        #[arg(long)]
        price: Option<f64>,
    },
    /// Book a real holding into the personal ledger (stocks, ETFs, bonds, cash - no crypto)
    LedgerAdd {
        symbol: String,
        #[arg(long, default_value = "BUY")]
        side: String,
        #[arg(long)]
        quantity: f64,
        #[arg(long)]
        price: f64,
        #[arg(long)]
        asset_class: Option<String>,
        #[arg(long, default_value = "EUR")]
        currency: String,
        #[arg(long, default_value = "manual")]
        venue: String,
        #[arg(long)]
        date: Option<String>,
        #[arg(long, default_value_t = 0.0)]
        fees: f64,
        #[arg(long)]
        note: Option<String>,
        #[arg(long)]
        db: Option<String>,
    },
    /// Show FIFO holdings with cost basis (no market prices)
    LedgerHoldings {
        #[arg(long)]
        db: Option<String>,
    },
    /// List raw ledger bookings, newest first
    LedgerTransactions {
        #[arg(long)]
        symbol: Option<String>,
        #[arg(long, default_value_t = 200)]
        limit: usize,
        #[arg(long)]
        db: Option<String>,
    },
    /// Import a broker/bank CSV export (semicolon/comma, UTF-8/cp1252)
    LedgerImport {
        path: String,
        #[arg(long, default_value = "csv-import")]
        venue: String,
        #[arg(long)]
        db: Option<String>,
    },
    /// Full valuation: live prices, unrealized PnL, realized YTD, KESt estimate
    LedgerValuation {
        #[arg(long, default_value = "yahoo")]
        source: String,
        #[arg(long)]
        db: Option<String>,
    },
    /// Check Stripe configuration (keys present, test vs live) - never prints secrets
    StripeStatus,
    /// Sync Stripe objects into the local billing mirror (fixtures or live API)
    StripeSync {
        /// Resource to sync (customers, products, prices, subscriptions, invoices); omit for all
        #[arg(long)]
        resource: Option<String>,
        /// SQLite file to persist the mirror into (omit = in-memory, reported, not persisted)
        #[arg(long)]
        db: Option<String>,
        /// Directory of recorded fixture JSON files (offline mode, no network)
        #[arg(long)]
        fixtures: Option<String>,
    },
    /// List subscriptions with status rollup (mirror DB or fixtures/live)
    StripeSubscriptions {
        /// SQLite file holding the mirror (omit = parse fixtures/live directly)
        #[arg(long)]
        db: Option<String>,
        /// Recorded fixture directory (offline mode)
        #[arg(long)]
        fixtures: Option<String>,
    },
    /// Reconcile local mirror vs fresh data; reports missing + drift, changes nothing
    StripeReconcile {
        /// SQLite file holding the mirror to compare
        #[arg(long)]
        db: Option<String>,
        /// Fresh fixture directory (offline mode)
        #[arg(long)]
        fixtures: Option<String>,
        /// Baseline fixture directory to seed an empty mirror first (tests/CI)
        #[arg(long)]
        fixtures_base: Option<String>,
    },
    /// List every tradable symbol + the 20 majors (discover what to query)
    Universe,
    /// Offline FX math: convert an amount FROM one major TO another (indicative, not tradable)
    Fx {
        amount: f64,
        #[arg(long, default_value = "USD")]
        from: String,
        #[arg(long, default_value = "EUR")]
        to: String,
    },
    /// List compiled broker venues + risk limits (paper only until a live adapter ships)
    Brokers,
    /// Place an order through a broker venue (paper only; dry-run supported)
    BrokerPlace {
        #[arg(long, default_value = "paper")]
        broker: String,
        #[arg(default_value = "AAPL")]
        symbol: String,
        #[arg(long, default_value = "LONG")]
        side: String,
        #[arg(long, default_value = "SPOT")]
        order_type: String,
        #[arg(long, default_value_t = 1.0)]
        quantity: f64,
        #[arg(long, default_value_t = 1.0)]
        leverage: f64,
        #[arg(long)]
        price: Option<f64>,
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },
}

fn main() {
    let cli = Cli::parse();
    let rt = Runtime::new().unwrap_or_else(|e| {
        eprintln!("Failed to create tokio runtime: {e}");
        std::process::exit(1);
    });

    let store = DatabaseStore::open_in_memory().unwrap_or_else(|e| {
        eprintln!("Failed to open in-memory store: {e}");
        std::process::exit(1);
    });

    if cli.mcp {
        run_mcp_stdio(&rt, &store);
        return;
    }

    match cli.command {
        Some(Commands::Status) => {
            let res = rt.block_on(dispatch(Command::Status, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Sources) => {
            let res = rt.block_on(dispatch(Command::ListDataSources, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Ticker { symbol, source }) => {
            let res = rt.block_on(dispatch(
                Command::GetMarketFeed {
                    symbol,
                    bar_count: Some(60),
                    source: Some(source),
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Audit { address, chain }) => {
            let res = rt.block_on(dispatch(
                Command::AuditContract {
                    contract_address: address,
                    chain,
                },
                &store,
            ));
            println!(
                "{}",
                serde_json::to_string_pretty(&res["report"]).unwrap_or_default()
            );
        }
        Some(Commands::Backtest {
            strategy,
            symbol,
            capital,
        }) => {
            let res = rt.block_on(dispatch(
                Command::RunBacktest {
                    strategy,
                    symbol,
                    initial_capital: capital,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Portfolio) => {
            let res = rt.block_on(dispatch(Command::PortfolioSummary, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Panics) => {
            let res = rt.block_on(dispatch(Command::GetHistoricPanics, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::HistoricInstruments) => {
            let res = rt.block_on(dispatch(Command::GetHistoricInstruments, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::SimulateWealth {
            income,
            living_costs,
            checking,
            festgeld,
            festgeld_interest,
            festgeld_term,
            bausparer_monthly,
            bausparer_balance,
            bausparer_interest,
            inflation,
            years,
        }) => {
            let cfg = moneycraft_core::PersonalWealthConfig {
                monthly_income_eur: income,
                monthly_living_costs_eur: living_costs,
                checking_balance_eur: checking,
                festgeld_principal_eur: festgeld,
                festgeld_interest_rate_pct: festgeld_interest,
                festgeld_term_years: festgeld_term,
                bausparer_monthly_deposit_eur: bausparer_monthly,
                bausparer_balance_eur: bausparer_balance,
                bausparer_interest_rate_pct: bausparer_interest,
                inflation_run_rate_pct: inflation,
                simulation_years: years,
            };
            let res = rt.block_on(dispatch(
                Command::SimulatePersonalWealth { config: cfg },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Plan {
            topic,
            country,
            year,
            json,
        }) => {
            let res = match serde_json::from_str::<serde_json::Value>(&json) {
                Ok(input) => rt.block_on(dispatch(
                    Command::Plan {
                        topic,
                        country,
                        year,
                        input,
                    },
                    &store,
                )),
                Err(e) => json!({
                    "success": false,
                    "error": format!("--json is not valid JSON: {e}."),
                    "hint": "Pass an object, for example --json '{\"gross_monthly\": 3500}'."
                }),
            };
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Compare {
            symbols,
            bars,
            source,
        }) => {
            let syms: Vec<String> = symbols
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let res = rt.block_on(dispatch(
                Command::GetMultiSymbolFeed {
                    symbols: syms,
                    bar_count: Some(bars),
                    source: Some(source),
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Derivatives { symbol }) => {
            let res = rt.block_on(dispatch(
                Command::GetCryptoDerivativesFeed { symbol },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::News) => {
            let res = rt.block_on(dispatch(Command::GetNewsTicker, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Ai {
            workflow,
            prompt,
            asset,
        }) => {
            let res = rt.block_on(dispatch(
                Command::RunAiWorkflow {
                    workflow_type: workflow,
                    prompt,
                    target_asset: asset,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperAccount) => {
            let res = rt.block_on(dispatch(Command::PaperGetAccount, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperOpen {
            symbol,
            side,
            order_type,
            quantity,
            leverage,
            price,
        }) => {
            let res = rt.block_on(dispatch(
                Command::PaperOpenPosition {
                    symbol,
                    side,
                    order_type,
                    quantity,
                    leverage,
                    price,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperClose { position_id }) => {
            let res = rt.block_on(dispatch(
                Command::PaperClosePosition { position_id },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperReset { balance }) => {
            let res = rt.block_on(dispatch(
                Command::PaperResetAccount {
                    initial_balance: balance,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PlaceOrder {
            symbol,
            side,
            quantity,
            price,
        }) => {
            let res = rt.block_on(dispatch(
                Command::PlaceOrder {
                    symbol,
                    side,
                    quantity,
                    price,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerAdd {
            symbol,
            side,
            quantity,
            price,
            asset_class,
            currency,
            venue,
            date,
            fees,
            note,
            db,
        }) => {
            let acquired = date
                .as_deref()
                .and_then(moneycraft_core::ledger::parse_date_ms);
            let res = rt.block_on(dispatch(
                Command::LedgerAdd {
                    symbol,
                    asset_class,
                    side,
                    quantity,
                    price,
                    currency: Some(currency),
                    venue: Some(venue),
                    acquired_ms: acquired,
                    fees: Some(fees),
                    note,
                    db_path: db,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerHoldings { db }) => {
            let res = rt.block_on(dispatch(Command::LedgerHoldings { db_path: db }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerTransactions { symbol, limit, db }) => {
            let res = rt.block_on(dispatch(
                Command::LedgerTransactions {
                    symbol,
                    limit: Some(limit),
                    db_path: db,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerImport { path, venue, db }) => {
            let res = rt.block_on(dispatch(
                Command::LedgerImportCsv {
                    path,
                    venue: Some(venue),
                    db_path: db,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerValuation { source, db }) => {
            let res = rt.block_on(dispatch(
                Command::LedgerValuation {
                    source: Some(source),
                    db_path: db,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeStatus) => {
            let res = rt.block_on(dispatch(Command::StripeStatus, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeSync {
            resource,
            db,
            fixtures,
        }) => {
            let res = rt.block_on(dispatch(
                Command::StripeSync {
                    resource,
                    db_path: db,
                    fixtures_dir: fixtures,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeSubscriptions { db, fixtures }) => {
            let res = rt.block_on(dispatch(
                Command::StripeSubscriptions {
                    db_path: db,
                    fixtures_dir: fixtures,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeReconcile {
            db,
            fixtures,
            fixtures_base,
        }) => {
            let res = rt.block_on(dispatch(
                Command::StripeReconcile {
                    db_path: db,
                    fixtures_dir: fixtures,
                    fixtures_base,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Universe) => {
            let res = rt.block_on(dispatch(Command::Universe, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Fx { amount, from, to }) => {
            let res = rt.block_on(dispatch(Command::FxConvert { amount, from, to }, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Brokers) => {
            let res = rt.block_on(dispatch(Command::BrokerStatus, &store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::BrokerPlace {
            broker,
            symbol,
            side,
            order_type,
            quantity,
            leverage,
            price,
            dry_run,
        }) => {
            let res = rt.block_on(dispatch(
                Command::BrokerPlace {
                    broker: Some(broker),
                    symbol,
                    side,
                    order_type,
                    quantity,
                    leverage,
                    price,
                    dry_run,
                },
                &store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        None => {
            println!("MoneyCraft CLI v{APP_VERSION}");
            println!("Use --help to view available commands or --mcp to start JSON-RPC server.");
        }
    }
}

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

fn run_mcp_stdio(rt: &Runtime, store: &DatabaseStore) {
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
                    "tools": [
                        { "name": "finance_status", "description": "Check MoneyCraft status and quantitative modules", "inputSchema": { "type": "object", "properties": {} } },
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
                            "description": "Personal finance planner for Austria and the USA. Topics: budget, emergency (fund), net_worth, goal, debt (payoff), savings (after tax and inflation), salary (gross to net: AT Lohnsteuer and Sozialversicherung with 13th and 14th salary; US federal tax and FICA), retirement (AT Pensionskonto and Abfertigung neu; US 401(k) and Social Security), rules (the tax-year table with sources). Results carrying tax rules are estimates, not tax advice; each names its tax year and sources. A wrong input shape returns an example.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "topic": { "type": "string", "enum": ["budget", "emergency", "net_worth", "goal", "debt", "savings", "salary", "retirement", "rules"] },
                                    "country": { "type": "string", "enum": ["at", "us"], "description": "Needed for salary, retirement and rules" },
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
                    ]
                }
            }),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));

                let tool_res = match tool_name {
                    "finance_status" => rt.block_on(dispatch(Command::Status, store)),
                    "finance_list_data_sources" => {
                        rt.block_on(dispatch(Command::ListDataSources, store))
                    }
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
                    "finance_historic_panics" => {
                        rt.block_on(dispatch(Command::GetHistoricPanics, store))
                    }
                    "finance_historic_instruments" => {
                        rt.block_on(dispatch(Command::GetHistoricInstruments, store))
                    }
                    "finance_simulate_personal_wealth" => {
                        let cfg = moneycraft_core::PersonalWealthConfig {
                            monthly_income_eur: args["income"].as_f64().unwrap_or(2000.0),
                            monthly_living_costs_eur: args["living_costs"]
                                .as_f64()
                                .unwrap_or(1400.0),
                            checking_balance_eur: args["checking"].as_f64().unwrap_or(4000.0),
                            festgeld_principal_eur: args["festgeld"].as_f64().unwrap_or(15000.0),
                            festgeld_interest_rate_pct: args["festgeld_interest"]
                                .as_f64()
                                .unwrap_or(3.0),
                            festgeld_term_years: args["festgeld_term"].as_f64().unwrap_or(3.0),
                            bausparer_monthly_deposit_eur: args["bausparer_monthly"]
                                .as_f64()
                                .unwrap_or(100.0),
                            bausparer_balance_eur: args["bausparer_balance"]
                                .as_f64()
                                .unwrap_or(5000.0),
                            bausparer_interest_rate_pct: args["bausparer_interest"]
                                .as_f64()
                                .unwrap_or(1.5),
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
                    "finance_paper_account" => {
                        rt.block_on(dispatch(Command::PaperGetAccount, store))
                    }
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
                };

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
