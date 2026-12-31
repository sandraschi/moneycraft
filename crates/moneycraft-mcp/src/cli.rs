//! The clap types of `moneycraft-cli`: the top-level flags and every subcommand.

use clap::{Parser, Subcommand};
use moneycraft_core::APP_VERSION;

#[derive(Parser)]
#[command(name = "moneycraft-cli")]
#[command(about = "MoneyCraft: Local-First Financial Intelligence terminal (paper-trading only - no live orders, no real funds)", version = APP_VERSION)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Option<Commands>,
    /// Run as MCP 2026-07-28 stdio server
    #[arg(long)]
    pub(crate) mcp: bool,
}

#[derive(Subcommand)]
pub(crate) enum Commands {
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
    /// Personal finance planner: budget, housing_cost, emergency, net_worth, goal, debt,
    /// savings, salary, retirement, health (USA), student_loan (USA), rules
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
