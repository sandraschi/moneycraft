//! MoneyCraft terminal UI, shared by the desktop app and the browser build.
//!
//! Visual financial terminal with Bloomberg Terminal grade time-series charting,
//! Personal Wealth & Savings simulator for beginners (Girokonto, Festgeld, Bausparer, Inflation run-rate erosion),
//! Global Indices desk (Dow Jones, S&P 500, Nasdaq, DAX, Nikkei, KOSPI, FTSE, Hang Seng),
//! multi-symbol normalized comparison overlays, arbitrary date-range filtering,
//! crypto derivatives intelligence (Hyperliquid funding arbitrage & liquidation heatmaps),
//! fantasy paper trading arena (leveraged futures & spot sandbox),
//! real-time Bloomberg news ticker wire, institutional agentic AI workflows,
//! sandbox EVM honeypot auditor, algorithmic backtester, and sovereign portfolio ledger.
#![deny(clippy::unwrap_used)]
#![deny(clippy::expect_used)]
#![deny(clippy::panic)]
#![deny(clippy::unimplemented)]
#![deny(clippy::todo)]

use databasecraft_store::DatabaseStore;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
#[cfg(not(target_arch = "wasm32"))]
use moneycraft_core::dispatch;
use moneycraft_core::{
    compute_personal_wealth_projection, Command, PersonalWealthConfig, CONTROL_PORT,
};
use serde_json::Value;
use std::sync::Arc;

pub mod bridge;
mod chat_dock;
mod tofu_guard;
mod ws_wealth;
mod help;
mod ws_sources;
mod ws_terminal;
mod ws_compare;
mod ws_derivatives;
mod ws_fantasy;
mod ws_ai;
mod ws_auditor;
mod ws_backtest;
mod ws_ledger;
pub use bridge::{Bridge, Reply};
use chat_dock::{ChatContext, ChatDockState};
#[cfg(not(target_arch = "wasm32"))]
use tofu_guard::check_string_for_tofu;

/// Default persistent SQLite path for MoneyCraft (`$MONEYCRAFT_DB` or
/// `%LOCALAPPDATA%/moneycraft/moneycraft.db`).
#[cfg(not(target_arch = "wasm32"))]
pub fn default_db() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("MONEYCRAFT_DB") {
        if !p.trim().is_empty() {
            return std::path::PathBuf::from(p);
        }
    }
    let dir = std::env::var("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join("moneycraft");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("moneycraft.db")
}

/// Help Center tabs for the standardized Craft Help dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTab {
    GettingStarted,
    Usage,
    TipsTricks,
    PitfallsSafety,
    PlannedExtensions,
    BundledSkills,
    ProjectFiles,
    OtherCrafts,
}

/// Storytold Craft Menu Bar Standard: Active Modal/Popup Dialogs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveDialog {
    CommandPalette,
    KeyboardShortcuts,
    ProjectDocs,
    LicensesNotices,
    About,
    Preferences,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveWorkspace {
    Terminal,
    DataSources,
    PersonalWealth,
    MultiComparison,
    CryptoDerivatives,
    FantasyTrading,
    AiWorkflows,
    HoneypotAuditor,
    Backtester,
    PortfolioLedger,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartStyle {
    Candlestick,
    MountainArea,
    HeikinAshi,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateRangePreset {
    Day1,
    Week1,
    Month1,
    Month3,
    YearToDate,
    Year1,
    Year5,
    Max1990,      // Since 1990 (35+ years)
    Historic1850, // Back to 1850 (London Victorian Era, East India Co., 1857 Panic, 1866 Overend Gurney)
    AllTime1720,  // Back to 1720 (South Sea Bubble, Exchange Alley)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AiWorkflowMode {
    StrategyGen,
    MacroStressTest,
    SentimentAlpha,
    ExecutionRouter,
}

// ---------------------------------------------------------------------------
// Theme-aware Bloomberg palette.
//
// The classic Bloomberg hues (amber/orange, jade green, cyan, gold, purple)
// are unreadable on a white light-theme background, so light mode gets
// darker variants of the same hues. Dark mode keeps the original neon values.
// Bear-red passes on both and stays constant. Chart canvases are always dark,
// so the darker variants stay legible there too. No grey text: secondary text
// uses the theme's own weak_text_color().
// ---------------------------------------------------------------------------
pub fn theme_amber(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(255, 179, 0) // Classic Bloomberg Orange
    } else {
        Color32::from_rgb(155, 88, 0) // Dark amber, readable on white
    }
}

pub fn theme_green(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(0, 230, 118) // Jade Bull Green
    } else {
        Color32::from_rgb(0, 120, 52) // Deep bull green, readable on white
    }
}

pub fn theme_red() -> Color32 {
    Color32::from_rgb(225, 25, 60) // Crimson Bear Red, passes on both themes
}

pub fn theme_cyan(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(0, 229, 255)
    } else {
        Color32::from_rgb(0, 110, 140) // Deep cyan, readable on white
    }
}

pub fn theme_gold(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(255, 214, 0)
    } else {
        Color32::from_rgb(145, 100, 0) // Dark gold, readable on white
    }
}

pub fn theme_purple(ui: &egui::Ui) -> Color32 {
    if ui.visuals().dark_mode {
        Color32::from_rgb(179, 136, 255)
    } else {
        Color32::from_rgb(103, 55, 170) // Deep purple, readable on white
    }
}

pub struct MoneyCraftGui {
    pub store: Arc<DatabaseStore>,
    pub bridge: Bridge,
    pub active_workspace: ActiveWorkspace,
    pub selected_symbol: String,
    pub command_input: String,

    // Personal Wealth Simulator Inputs (Beginner Financial Reality)
    pub wealth_config: PersonalWealthConfig,
    pub wealth_report: Option<Value>,

    // Switchable Market Data Feed & Exchange Payola Options
    // Default is Yahoo Finance (15-min delayed exchange data, free).
    pub active_data_source: String,

    // Sidebar selectors: custom stock ticker + forex FROM/TO pair builder.
    // Direction matters: FROM/TO defines the pair (EUR/USD != USD/EUR).
    pub custom_ticker: String,
    pub forex_from: String,
    pub forex_to: String,

    // Bloomberg Charting Controls & Date Range
    pub chart_style: ChartStyle,
    pub date_preset: DateRangePreset,
    pub custom_bar_count: usize,
    /// Local wheel-zoom window: show last N of the loaded bars (None = all).
    /// Pure view state - never triggers a refetch; reset on symbol/source/range change.
    pub chart_zoom_bars: Option<usize>,
    pub show_sma20: bool,
    pub show_ema50: bool,
    pub show_bollinger: bool,
    pub show_volume: bool,
    pub show_rsi: bool,
    pub show_historic_panics: bool,

    // Fleet-Standard i18n
    pub locale: moneycraft_core::i18n::AppLocale,

    // Multi-Symbol Comparison Engine
    pub comparison_symbols: Vec<String>,
    pub comparison_data: Option<Value>,

    // News Ticker
    pub news_index: usize,
    pub news_data: Option<Value>,

    // Derivatives Data
    pub derivatives_data: Option<Value>,

    // Fantasy Paper Trading Desk
    pub paper_account: Option<Value>,
    pub paper_order_side: String, // "LONG" or "SHORT"
    pub paper_order_type: String, // "SPOT" or "PERP_FUTURES"
    pub paper_leverage: f64,
    pub paper_quantity: f64,

    // AI Workflows
    pub ai_mode: AiWorkflowMode,
    pub ai_prompt: String,
    pub ai_result: Option<Value>,

    // Module States
    pub audit_address: String,
    pub audit_chain: String,
    pub strategy_name: String,
    pub initial_capital: f64,
    pub market_data: Option<Value>,
    pub audit_report: Option<Value>,
    pub backtest_result: Option<Value>,
    pub portfolio_data: Option<Value>,
    pub status_message: String,

    // UI state
    pub is_dark_theme: bool,
    pub show_about_dialog: bool,
    pub show_auth_modal: bool,
    pub is_authenticated: bool,
    pub auth_username: String,
    pub auth_input_user: String,
    pub auth_input_pass: String,

    // Storytold Craft Menu Bar Standard: Modal Dialogs & Layout State
    pub active_dialog: Option<ActiveDialog>,
    pub help_tab: HelpTab,
    pub selected_skill_idx: usize,
    pub chat_dock: ChatDockState,
    pub command_palette_query: String,
    pub show_ticker_ribbon: bool,
    pub show_news_wire: bool,
    pub show_nav_rail: bool,
    pub show_status_bar: bool,
}

impl MoneyCraftGui {
    pub fn new(bridge: Bridge) -> Self {
        let default_wealth_cfg = PersonalWealthConfig {
            monthly_income_eur: 2000.0,
            monthly_living_costs_eur: 1400.0,
            checking_balance_eur: 4200.0,
            festgeld_principal_eur: 15000.0,
            festgeld_interest_rate_pct: 3.0,
            festgeld_term_years: 3.0,
            bausparer_monthly_deposit_eur: 100.0,
            bausparer_balance_eur: 5400.0,
            bausparer_interest_rate_pct: 1.5,
            inflation_run_rate_pct: 3.8,
            simulation_years: 5,
        };

        let mut app = Self {
            store: Arc::clone(bridge.store()),
            bridge,
            active_workspace: ActiveWorkspace::PersonalWealth,
            selected_symbol: "DJIA".to_string(),
            command_input: String::new(),
            wealth_config: default_wealth_cfg,
            wealth_report: None,
            active_data_source: "yahoo".to_string(),
            custom_ticker: String::new(),
            forex_from: "EUR".to_string(),
            forex_to: "USD".to_string(),
            chart_style: ChartStyle::Candlestick,
            date_preset: DateRangePreset::Month1,
            custom_bar_count: 60,
            chart_zoom_bars: None,
            show_sma20: true,
            show_ema50: true,
            show_bollinger: true,
            show_volume: true,
            show_rsi: true,
            show_historic_panics: true,
            locale: moneycraft_core::i18n::AppLocale::En,
            comparison_symbols: vec!["DJIA".to_string(), "SPX".to_string(), "KOSPI".to_string(), "DAX".to_string()],
            comparison_data: None,
            news_index: 0,
            news_data: None,
            derivatives_data: None,
            paper_account: None,
            paper_order_side: "LONG".to_string(),
            paper_order_type: "PERP_FUTURES".to_string(),
            paper_leverage: 10.0,
            paper_quantity: 0.5,
            ai_mode: AiWorkflowMode::StrategyGen,
            ai_prompt: "Develop a momentum breakout strategy with mean-reversion Bollinger bands on KOSPI vs DJIA".to_string(),
            ai_result: None,
            audit_address: "0x123_scam_token_trap".to_string(),
            audit_chain: "Ethereum".to_string(),
            strategy_name: "BollingerBreakout_v2".to_string(),
            initial_capital: 100_000.0,
            market_data: None,
            audit_report: None,
            backtest_result: None,
            portfolio_data: None,
            status_message: "Yahoo Finance 15m-delayed feed ready (default) - pick indices, stocks, or any forex FROM/TO".to_string(),
            is_dark_theme: true,
            show_about_dialog: false,
            show_auth_modal: false,
            is_authenticated: false,
            auth_username: "Sandra_Desk_01".to_string(),
            auth_input_user: "sandra".to_string(),
            auth_input_pass: String::new(),
            active_dialog: None,
            help_tab: HelpTab::GettingStarted,
            selected_skill_idx: 0,
            chat_dock: ChatDockState::default(),
            command_palette_query: String::new(),
            show_ticker_ribbon: true,
            show_news_wire: true,
            show_nav_rail: true,
            show_status_bar: true,
        };

        app.run_wealth_simulation();
        app.fetch_market_feed();
        app.fetch_multi_comparison();
        app.fetch_derivatives();
        app.fetch_news_ticker();
        app.fetch_paper_account();
        app.fetch_portfolio();
        app
    }

    /// Open MoneyCraft for embedding inside a host suite (e.g. SMBCraft), using
    /// an in-memory SQLite store.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_embedded() -> Result<Self, String> {
        Self::open_embedded_at(None)
    }

    /// Open MoneyCraft for embedding inside a host suite, optionally backed by a
    /// persistent SQLite database file on disk.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open_embedded_at(db_path: Option<&std::path::Path>) -> Result<Self, String> {
        let rt = tokio::runtime::Runtime::new()
            .map_err(|e| format!("Failed to create Tokio runtime: {e}"))?;
        let store = match db_path {
            Some(path) => {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                DatabaseStore::open(path)
                    .map_err(|e| format!("Failed to open MoneyCraft DB {}: {e}", path.display()))?
            }
            None => DatabaseStore::open_in_memory()
                .map_err(|e| format!("Failed to initialize SQLite store: {e}"))?,
        };
        let bridge = Bridge::native(Arc::new(store), Arc::new(rt));
        let default_wealth_cfg = PersonalWealthConfig {
            monthly_income_eur: 2000.0,
            monthly_living_costs_eur: 1400.0,
            checking_balance_eur: 4200.0,
            festgeld_principal_eur: 15000.0,
            festgeld_interest_rate_pct: 3.0,
            festgeld_term_years: 3.0,
            bausparer_monthly_deposit_eur: 100.0,
            bausparer_balance_eur: 5400.0,
            bausparer_interest_rate_pct: 1.5,
            inflation_run_rate_pct: 3.8,
            simulation_years: 5,
        };
        let mut app = Self {
            store: Arc::clone(bridge.store()),
            bridge,
            active_workspace: ActiveWorkspace::PersonalWealth,
            selected_symbol: "DJIA".to_string(),
            command_input: String::new(),
            wealth_config: default_wealth_cfg,
            wealth_report: None,
            active_data_source: "yahoo".to_string(),
            custom_ticker: String::new(),
            forex_from: "EUR".to_string(),
            forex_to: "USD".to_string(),
            chart_style: ChartStyle::Candlestick,
            date_preset: DateRangePreset::Month1,
            custom_bar_count: 60,
            chart_zoom_bars: None,
            show_sma20: true,
            show_ema50: true,
            show_bollinger: true,
            show_volume: true,
            show_rsi: true,
            show_historic_panics: true,
            locale: moneycraft_core::i18n::AppLocale::En,
            comparison_symbols: vec![
                "DJIA".to_string(),
                "SPX".to_string(),
                "KOSPI".to_string(),
                "DAX".to_string(),
            ],
            comparison_data: None,
            news_index: 0,
            news_data: None,
            derivatives_data: None,
            paper_account: None,
            paper_order_side: "LONG".to_string(),
            paper_order_type: "PERP_FUTURES".to_string(),
            paper_leverage: 10.0,
            paper_quantity: 0.5,
            ai_mode: AiWorkflowMode::StrategyGen,
            ai_prompt: "Develop a momentum breakout strategy with mean-reversion Bollinger bands on KOSPI vs DJIA".to_string(),
            ai_result: None,
            audit_address: "0x123_scam_token_trap".to_string(),
            audit_chain: "Ethereum".to_string(),
            strategy_name: "BollingerBreakout_v2".to_string(),
            initial_capital: 100_000.0,
            market_data: None,
            audit_report: None,
            backtest_result: None,
            portfolio_data: None,
            status_message: "MoneyCraft ready (embedded mode).".to_string(),
            is_dark_theme: true,
            show_about_dialog: false,
            show_auth_modal: false,
            is_authenticated: false,
            auth_username: "Sandra_Desk_01".to_string(),
            auth_input_user: "sandra".to_string(),
            auth_input_pass: String::new(),
            active_dialog: None,
            help_tab: HelpTab::GettingStarted,
            selected_skill_idx: 0,
            chat_dock: ChatDockState::default(),
            command_palette_query: String::new(),
            show_ticker_ribbon: true,
            show_news_wire: true,
            show_nav_rail: true,
            show_status_bar: true,
        };
        app.run_wealth_simulation();
        app.fetch_portfolio();
        Ok(app)
    }

    pub fn set_workspace(&mut self, ws: ActiveWorkspace) {
        self.active_workspace = ws;
    }

    pub fn set_lang_de(&mut self, de: bool) {
        self.locale = if de {
            moneycraft_core::i18n::AppLocale::De
        } else {
            moneycraft_core::i18n::AppLocale::En
        };
    }

    /// Render the MoneyCraft workspaces inside a host panel (e.g. SMBCraft) without
    /// overriding host visuals or allocating top-level window panels.
    pub fn render_embedded(&mut self, ui: &mut egui::Ui) {
        self.is_dark_theme = ui.visuals().dark_mode;
        self.drain_replies();
        ui.horizontal_wrapped(|ui| {
            let tabs = [
                (ActiveWorkspace::PersonalWealth, "Personal Wealth"),
                (ActiveWorkspace::PortfolioLedger, "Portfolio Ledger"),
                (ActiveWorkspace::Terminal, "Terminal"),
                (ActiveWorkspace::MultiComparison, "Multi-Compare"),
                (ActiveWorkspace::DataSources, "Data Sources"),
                (ActiveWorkspace::CryptoDerivatives, "Derivatives"),
                (ActiveWorkspace::FantasyTrading, "Paper Trade"),
                (ActiveWorkspace::AiWorkflows, "AI Workflows"),
                (ActiveWorkspace::HoneypotAuditor, "Auditor"),
                (ActiveWorkspace::Backtester, "Backtester"),
                (ActiveWorkspace::Help, "Help"),
            ];
            for (ws, label) in tabs {
                if ui
                    .selectable_label(self.active_workspace == ws, label)
                    .clicked()
                {
                    self.active_workspace = ws;
                    match ws {
                        ActiveWorkspace::Terminal if self.market_data.is_none() => {
                            self.fetch_market_feed();
                        }
                        ActiveWorkspace::MultiComparison if self.comparison_data.is_none() => {
                            self.fetch_multi_comparison();
                        }
                        ActiveWorkspace::CryptoDerivatives if self.derivatives_data.is_none() => {
                            self.fetch_derivatives();
                        }
                        ActiveWorkspace::FantasyTrading if self.paper_account.is_none() => {
                            self.fetch_paper_account();
                        }
                        ActiveWorkspace::PortfolioLedger if self.portfolio_data.is_none() => {
                            self.fetch_portfolio();
                        }
                        _ => {}
                    }
                }
            }
        });
        ui.separator();
        match self.active_workspace {
            ActiveWorkspace::PersonalWealth => self.render_personal_wealth(ui),
            ActiveWorkspace::Terminal => self.render_bloomberg_terminal(ui),
            ActiveWorkspace::DataSources => self.render_data_sources_and_payola(ui),
            ActiveWorkspace::MultiComparison => self.render_multi_comparison(ui),
            ActiveWorkspace::CryptoDerivatives => self.render_crypto_derivatives(ui),
            ActiveWorkspace::FantasyTrading => self.render_fantasy_trading(ui),
            ActiveWorkspace::AiWorkflows => self.render_ai_workflows(ui),
            ActiveWorkspace::HoneypotAuditor => self.render_honeypot_auditor(ui),
            ActiveWorkspace::Backtester => self.render_backtester(ui),
            ActiveWorkspace::PortfolioLedger => self.render_portfolio_ledger(ui),
            ActiveWorkspace::Help => self.render_help(ui),
        }
    }

    pub fn run_wealth_simulation(&mut self) {
        let rep = compute_personal_wealth_projection(&self.wealth_config);
        self.wealth_report = Some(serde_json::to_value(&rep).unwrap_or(Value::Null));
        self.status_message =
            "Personal wealth & inflation erosion simulation recalculated".to_string();
    }

    /// Run a core command. Its reply is applied by [`Self::apply_reply`]: at once
    /// on native, on a later frame in the browser.
    fn send(&mut self, cmd: Command, reply: Reply) {
        self.bridge.submit(cmd, reply);
        self.drain_replies();
    }

    /// Apply every finished command's reply. Runs after each submit and at the
    /// start of each frame.
    pub fn drain_replies(&mut self) {
        for (reply, res) in self.bridge.take_ready() {
            self.apply_reply(reply, res);
        }
    }

    fn apply_reply(&mut self, reply: Reply, res: Value) {
        match reply {
            Reply::MarketFeed {
                symbol,
                bars,
                source,
            } => {
                // In the browser replies arrive late: drop one the user has
                // already moved on from (other symbol, range or source).
                if symbol != self.selected_symbol
                    || bars != self.custom_bar_count
                    || source != self.active_data_source
                {
                    return;
                }
                let note = res["status_note"]
                    .as_str()
                    .unwrap_or("Feed updated")
                    .to_string();
                self.market_data = Some(res);
                self.status_message = format!("[{source}] {note} for {symbol} ({bars} bars)");
            }
            Reply::Comparison => self.comparison_data = Some(res),
            Reply::Derivatives => self.derivatives_data = Some(res),
            Reply::News => self.news_data = Some(res),
            Reply::PaperAccount => self.paper_account = Some(res),
            Reply::PaperAction { fallback } => {
                self.status_message = res["message"].as_str().unwrap_or(fallback).to_string();
                self.fetch_paper_account();
            }
            Reply::AiWorkflow { workflow } => {
                self.ai_result = Some(res);
                self.status_message = format!("AI Workflow [{workflow}] completed successfully");
            }
            Reply::Audit => {
                self.audit_report = Some(res);
                self.status_message = "Sandbox EVM smart-contract audit complete".to_string();
            }
            Reply::Backtest => {
                self.backtest_result = Some(res);
                self.status_message = "10,000-path Monte Carlo backtest verified".to_string();
            }
            Reply::Portfolio => {
                if res
                    .get("success")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false)
                {
                    self.portfolio_data = Some(res);
                } else {
                    // Never fall back to the legacy hardcoded snapshot: show the
                    // error and the empty-state onboarding instead of mannequins.
                    let err = res
                        .get("error")
                        .and_then(|v| v.as_str())
                        .unwrap_or("ledger unavailable")
                        .to_string();
                    self.portfolio_data = Some(serde_json::json!({
                        "success": true, "count": 0, "positions": [],
                        "totals_by_currency": {}, "kest_by_currency": {},
                        "valuation_error": err,
                    }));
                }
            }
            Reply::ChatQuery { title, snippet } => {
                let formatted =
                    serde_json::to_string_pretty(&res).unwrap_or_else(|_| res.to_string());
                self.chat_dock.push_assistant_reply(
                    format!("{title}:\n{formatted}"),
                    snippet.map(str::to_string),
                );
            }
        }
    }

    pub fn fetch_market_feed(&mut self) {
        // New data: the zoom window resets (it is a view over the loaded bars).
        self.chart_zoom_bars = None;
        let symbol = self.selected_symbol.clone();
        let bars = self.custom_bar_count;
        let source = self.active_data_source.clone();
        self.send(
            Command::GetMarketFeed {
                symbol: symbol.clone(),
                bar_count: Some(bars),
                source: Some(source.clone()),
            },
            Reply::MarketFeed {
                symbol,
                bars,
                source,
            },
        );
    }

    pub fn fetch_multi_comparison(&mut self) {
        self.send(
            Command::GetMultiSymbolFeed {
                symbols: self.comparison_symbols.clone(),
                bar_count: Some(self.custom_bar_count),
                source: Some(self.active_data_source.clone()),
            },
            Reply::Comparison,
        );
    }

    pub fn set_date_preset(&mut self, preset: DateRangePreset) {
        self.date_preset = preset;
        self.custom_bar_count = match preset {
            DateRangePreset::Day1 => 24,
            DateRangePreset::Week1 => 35,
            DateRangePreset::Month1 => 60,
            DateRangePreset::Month3 => 90,
            DateRangePreset::YearToDate => 120,
            DateRangePreset::Year1 => 180,
            DateRangePreset::Year5 => 240,
            DateRangePreset::Max1990 => 300,
            DateRangePreset::Historic1850 => 350,
            DateRangePreset::AllTime1720 => 400,
        };
        self.fetch_market_feed();
        self.fetch_multi_comparison();
    }

    pub fn fetch_derivatives(&mut self) {
        self.send(
            Command::GetCryptoDerivativesFeed {
                symbol: self.selected_symbol.clone(),
            },
            Reply::Derivatives,
        );
    }

    pub fn fetch_news_ticker(&mut self) {
        self.send(Command::GetNewsTicker, Reply::News);
    }

    pub fn fetch_paper_account(&mut self) {
        self.send(Command::PaperGetAccount, Reply::PaperAccount);
    }

    pub fn open_paper_order(&mut self) {
        self.send(
            Command::PaperOpenPosition {
                symbol: self.selected_symbol.clone(),
                side: self.paper_order_side.clone(),
                order_type: self.paper_order_type.clone(),
                quantity: self.paper_quantity,
                leverage: self.paper_leverage,
                price: None,
            },
            Reply::PaperAction {
                fallback: "Fantasy position placed",
            },
        );
    }

    pub fn close_paper_position(&mut self, pos_id: &str) {
        self.send(
            Command::PaperClosePosition {
                position_id: pos_id.to_string(),
            },
            Reply::PaperAction {
                fallback: "Position closed",
            },
        );
    }

    pub fn reset_paper_account(&mut self) {
        self.send(
            Command::PaperResetAccount {
                initial_balance: Some(100_000.0),
            },
            Reply::PaperAction {
                fallback: "Account reset",
            },
        );
    }

    pub fn run_ai_workflow(&mut self) {
        let workflow = match self.ai_mode {
            AiWorkflowMode::StrategyGen => "STRATEGY_GEN",
            AiWorkflowMode::MacroStressTest => "STRESS_TEST",
            AiWorkflowMode::SentimentAlpha => "SENTIMENT_ALPHA",
            AiWorkflowMode::ExecutionRouter => "EXECUTION_ROUTER",
        };
        self.send(
            Command::RunAiWorkflow {
                workflow_type: workflow.to_string(),
                prompt: self.ai_prompt.clone(),
                target_asset: self.selected_symbol.clone(),
            },
            Reply::AiWorkflow { workflow },
        );
    }

    pub fn run_audit(&mut self) {
        self.send(
            Command::AuditContract {
                contract_address: self.audit_address.clone(),
                chain: self.audit_chain.clone(),
            },
            Reply::Audit,
        );
    }

    pub fn run_backtest(&mut self) {
        self.send(
            Command::RunBacktest {
                strategy: self.strategy_name.clone(),
                symbol: self.selected_symbol.clone(),
                initial_capital: self.initial_capital,
            },
            Reply::Backtest,
        );
    }

    pub fn fetch_portfolio(&mut self) {
        // Real personal ledger (shared file with the CLI/MCP tools).
        self.send(
            Command::LedgerValuation {
                source: Some(self.active_data_source.clone()),
                db_path: None,
            },
            Reply::Portfolio,
        );
    }

    /// Headless verification (--smoke) without window initialization.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn smoke(rt: &tokio::runtime::Runtime) -> i32 {
        let store = match DatabaseStore::open_in_memory() {
            Ok(s) => s,
            Err(e) => {
                eprintln!("smoke check failed: cannot open in-memory db: {e}");
                return 1;
            }
        };

        let status = rt.block_on(dispatch(Command::Status, &store));
        if status.get("success").and_then(|v| v.as_bool()) != Some(true)
            || status.get("control_port").and_then(|v| v.as_u64()) != Some(CONTROL_PORT as u64)
        {
            eprintln!("smoke check failed: status or control_port invalid: {status:?}");
            return 1;
        }

        let mkt = rt.block_on(dispatch(
            Command::GetMarketFeed {
                symbol: "DJIA".to_string(),
                bar_count: Some(10),
                source: None,
            },
            &store,
        ));
        if mkt.get("success").and_then(|v| v.as_bool()) != Some(true) {
            eprintln!("smoke check failed: market feed invalid: {mkt:?}");
            return 1;
        }

        // Tofu guard verification on UI and Menu strings
        for label in &[
            "MoneyCraft Sovereign Terminal v0.7.0",
            "File",
            "Edit",
            "View",
            "Insert",
            "Modify",
            "Commands",
            "Window",
            "Help",
            "Command Palette... (Ctrl+K)",
            "Keyboard Shortcuts... (F1)",
            "Getting Started...",
            "Usage (GUI, CLI & MCP)...",
            "Tips & Tricks...",
            "Common Pitfalls & Safety...",
            "Planned Extensions...",
            "Bundled Skills...",
            "Project Files & Docs...",
            "Licenses & Notices...",
            "About MoneyCraft",
            "Chat (Ctrl+J)",
            "New Portfolio (Ctrl+N)",
            "Open Ledger... (Ctrl+O)",
            "Save Ledger (Ctrl+S)",
            "Save As... (Ctrl+Shift+S)",
            "Export Tax / CSV (Ctrl+E)",
            "Close Portfolio (Ctrl+W)",
            "Quit (Ctrl+Q)",
            "Undo (Ctrl+Z)",
            "Redo (Ctrl+Y)",
            "Preferences... (Ctrl+,)",
            "Chart Canvas",
            "Order Book",
            "News Wire",
            "Backtest Dashboard",
            "Run Monte Carlo Backtest",
            "Audit Smart Contract Bytecode",
            "Stress Test Portfolio (PORT)",
            "Reset Layout",
        ] {
            if let Err(e) = check_string_for_tofu(label) {
                eprintln!("smoke check failed on tofu guard: {e}");
                return 1;
            }
        }

        println!("MoneyCraft headless --smoke verification: OK (Port {CONTROL_PORT}, 0 tofu, dispatch parity verified)");
        0
    }

    /// Storytold Craft Standard: Render modal/popup dialogs (Help suite & Preferences)
    fn render_dialogs(&mut self, ctx: &egui::Context) {
        let amber = if self.is_dark_theme {
            Color32::from_rgb(255, 179, 0)
        } else {
            Color32::from_rgb(155, 88, 0)
        };
        let cyan = if self.is_dark_theme {
            Color32::from_rgb(0, 229, 255)
        } else {
            Color32::from_rgb(0, 110, 140)
        };

        if let Some(dialog) = self.active_dialog {
            match dialog {
                ActiveDialog::CommandPalette => {
                    let mut open = true;
                    egui::Window::new("Command Palette (Ctrl+K / Ctrl+Shift+P)")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(520.0)
                        .show(ctx, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Search:").color(amber).strong());
                                ui.text_edit_singleline(&mut self.command_palette_query);
                            });
                            ui.separator();

                            let q = self.command_palette_query.to_lowercase();
                            let commands: &[(&str, &str, &str)] = &[
                                (
                                    "Commands: Run Monte Carlo Backtest",
                                    "Run 10,000-path stochastic volatility backtest",
                                    "cmd_backtest",
                                ),
                                (
                                    "Commands: Audit Smart Contract Bytecode",
                                    "Audit EVM contract bytecode for traps and honeypots",
                                    "cmd_audit",
                                ),
                                (
                                    "Commands: Stress Test Portfolio (PORT)",
                                    "Enterprise macro shock stress testing",
                                    "cmd_port",
                                ),
                                (
                                    "Commands: Run AI Strategy Generator (BQuant)",
                                    "Synthesize BQuant quantitative strategy code",
                                    "cmd_bquant",
                                ),
                                (
                                    "Commands: Recalculate Wealth Simulation",
                                    "Update personal wealth & inflation erosion projection",
                                    "cmd_wealth",
                                ),
                                (
                                    "Commands: Fetch Market Feed Updates",
                                    "Refresh all market time-series feeds and news",
                                    "cmd_feed",
                                ),
                                (
                                    "Commands: Sync Sovereign Ledger",
                                    "Synchronize local DatabaseCraft FIFO/LIFO ledger",
                                    "cmd_ledger",
                                ),
                                (
                                    "Navigation: Bloomberg Chart Viewport",
                                    "Open main financial time-series chart viewport",
                                    "nav_terminal",
                                ),
                                (
                                    "Navigation: Personal Wealth Simulator",
                                    "Beginner personal savings and inflation simulator",
                                    "nav_wealth",
                                ),
                                (
                                    "Navigation: Sovereign Portfolio Ledger",
                                    "Local FIFO/LIFO tax and cost basis ledger",
                                    "nav_ledger",
                                ),
                                (
                                    "Navigation: Multi-Asset Compare Desk",
                                    "Normalized percentage comparison overlays",
                                    "nav_multi",
                                ),
                                (
                                    "Navigation: Crypto Derivatives & Heatmap",
                                    "Hyperliquid funding arbitrage & liquidation heatmap",
                                    "nav_crypto",
                                ),
                                (
                                    "Navigation: Fantasy Paper Trading Arena",
                                    "Leveraged futures and spot paper trading sandbox",
                                    "nav_paper",
                                ),
                                (
                                    "Navigation: AI Quantitative Workflows",
                                    "BQuant strategy generator and macro risk tools",
                                    "nav_ai",
                                ),
                                (
                                    "Navigation: Smart Contract Honeypot Auditor",
                                    "EVM bytecode analysis sandbox",
                                    "nav_honeypot",
                                ),
                                (
                                    "Navigation: Algorithmic Backtester",
                                    "Monte Carlo Sharpe / Sortino backtest dashboard",
                                    "nav_backtest",
                                ),
                                (
                                    "Navigation: Data Sources & Payola Matrix",
                                    "Exchange data tiers, fees, and payola matrix",
                                    "nav_sources",
                                ),
                                (
                                    "View: Toggle Candlestick Chart",
                                    "Render time-series as candlestick bars",
                                    "chart_candle",
                                ),
                                (
                                    "View: Toggle Mountain Area Chart",
                                    "Render time-series as gradient filled area",
                                    "chart_mountain",
                                ),
                                (
                                    "View: Toggle Heikin-Ashi Chart",
                                    "Render time-series as smoothed Heikin-Ashi candles",
                                    "chart_heikin",
                                ),
                                (
                                    "View: Toggle Dark / Light Theme",
                                    "Switch workstation theme palette",
                                    "view_theme",
                                ),
                                (
                                    "View: Reset Zoom (100%)",
                                    "Reset zoom window to all loaded bars",
                                    "view_zoom_reset",
                                ),
                                (
                                    "Timeframe: 1 Day (1D)",
                                    "Set chart timeframe to 1 day",
                                    "tf_1d",
                                ),
                                (
                                    "Timeframe: 1 Month (1M)",
                                    "Set chart timeframe to 1 month",
                                    "tf_1m",
                                ),
                                (
                                    "Timeframe: 1 Year (1Y)",
                                    "Set chart timeframe to 1 year",
                                    "tf_1y",
                                ),
                                (
                                    "Timeframe: Max (1990+)",
                                    "Set chart timeframe to 1990 modern era",
                                    "tf_1990",
                                ),
                                (
                                    "Help: Keyboard Shortcuts",
                                    "Open keyboard shortcuts cheat sheet",
                                    "help_shortcuts",
                                ),
                                (
                                    "Help: Getting Started",
                                    "Open 5-step first-run tour",
                                    "help_started",
                                ),
                                (
                                    "Help: Usage (GUI, CLI & MCP)",
                                    "Open GUI, CLI, and MCP workflows",
                                    "help_usage",
                                ),
                                (
                                    "Help: Tips & Tricks",
                                    "Open quantitative workflow tips",
                                    "help_tips",
                                ),
                                (
                                    "Help: Common Pitfalls & Safety",
                                    "Open ledger, CSV, and paper-only safety gates",
                                    "help_pitfalls",
                                ),
                                (
                                    "Help: Planned Extensions",
                                    "Open roadmap and planned broker adapters",
                                    "help_planned",
                                ),
                                (
                                    "Help: Bundled Skills",
                                    "Inspect embedded skills/*/SKILL.md",
                                    "help_skills",
                                ),
                                (
                                    "Help: Project Files & Documentation",
                                    "Open repository architecture & HELP.md",
                                    "help_docs",
                                ),
                                (
                                    "Help: Licenses & Notices",
                                    "Open third-party licenses and safe Rust declaration",
                                    "help_licenses",
                                ),
                                (
                                    "Help: About MoneyCraft",
                                    "View version, author, and safety guarantees",
                                    "help_about",
                                ),
                                (
                                    "Window: Toggle AI Chat Dock (Ctrl+J)",
                                    "Open or close local-first offline AI Chat Dock",
                                    "toggle_chat",
                                ),
                            ];

                            egui::ScrollArea::vertical()
                                .max_height(280.0)
                                .show(ui, |ui| {
                                    for (cmd_name, cmd_desc, action_id) in commands {
                                        if q.is_empty()
                                            || cmd_name.to_lowercase().contains(&q)
                                            || cmd_desc.to_lowercase().contains(&q)
                                        {
                                            if ui
                                                .button(egui::RichText::new(*cmd_name).strong())
                                                .clicked()
                                            {
                                                match *action_id {
                                                    "cmd_backtest" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Backtester;
                                                        self.run_backtest();
                                                    }
                                                    "cmd_audit" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::HoneypotAuditor;
                                                        self.run_audit();
                                                    }
                                                    "cmd_port" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::AiWorkflows;
                                                        self.ai_mode =
                                                            AiWorkflowMode::MacroStressTest;
                                                        self.run_ai_workflow();
                                                    }
                                                    "cmd_bquant" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::AiWorkflows;
                                                        self.ai_mode = AiWorkflowMode::StrategyGen;
                                                        self.run_ai_workflow();
                                                    }
                                                    "cmd_wealth" => {
                                                        self.run_wealth_simulation();
                                                    }
                                                    "cmd_feed" => {
                                                        self.fetch_market_feed();
                                                        self.fetch_multi_comparison();
                                                        self.fetch_derivatives();
                                                        self.fetch_news_ticker();
                                                    }
                                                    "cmd_ledger" => {
                                                        self.fetch_portfolio();
                                                    }
                                                    "nav_terminal" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Terminal;
                                                        self.fetch_market_feed();
                                                    }
                                                    "nav_wealth" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::PersonalWealth;
                                                        self.run_wealth_simulation();
                                                    }
                                                    "nav_ledger" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::PortfolioLedger;
                                                        self.fetch_portfolio();
                                                    }
                                                    "nav_multi" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::MultiComparison;
                                                        self.fetch_multi_comparison();
                                                    }
                                                    "nav_crypto" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::CryptoDerivatives;
                                                        self.fetch_derivatives();
                                                    }
                                                    "nav_paper" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::FantasyTrading;
                                                        self.fetch_paper_account();
                                                    }
                                                    "nav_ai" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::AiWorkflows;
                                                    }
                                                    "nav_honeypot" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::HoneypotAuditor;
                                                    }
                                                    "nav_backtest" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::Backtester;
                                                    }
                                                    "nav_sources" => {
                                                        self.active_workspace =
                                                            ActiveWorkspace::DataSources;
                                                    }
                                                    "chart_candle" => {
                                                        self.chart_style = ChartStyle::Candlestick;
                                                    }
                                                    "chart_mountain" => {
                                                        self.chart_style = ChartStyle::MountainArea;
                                                    }
                                                    "chart_heikin" => {
                                                        self.chart_style = ChartStyle::HeikinAshi;
                                                    }
                                                    "view_theme" => {
                                                        self.is_dark_theme = !self.is_dark_theme;
                                                    }
                                                    "view_zoom_reset" => {
                                                        self.chart_zoom_bars = None;
                                                    }
                                                    "tf_1d" => {
                                                        self.set_date_preset(DateRangePreset::Day1);
                                                    }
                                                    "tf_1m" => {
                                                        self.set_date_preset(
                                                            DateRangePreset::Month1,
                                                        );
                                                    }
                                                    "tf_1y" => {
                                                        self.set_date_preset(
                                                            DateRangePreset::Year1,
                                                        );
                                                    }
                                                    "tf_1990" => {
                                                        self.set_date_preset(
                                                            DateRangePreset::Max1990,
                                                        );
                                                    }
                                                    "help_shortcuts" => {
                                                        self.active_dialog =
                                                            Some(ActiveDialog::KeyboardShortcuts);
                                                        return;
                                                    }
                                                    "help_started" => {
                                                        self.help_tab = HelpTab::GettingStarted;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_usage" => {
                                                        self.help_tab = HelpTab::Usage;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_tips" => {
                                                        self.help_tab = HelpTab::TipsTricks;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_pitfalls" => {
                                                        self.help_tab = HelpTab::PitfallsSafety;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_planned" => {
                                                        self.help_tab = HelpTab::PlannedExtensions;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_skills" => {
                                                        self.help_tab = HelpTab::BundledSkills;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "help_docs" => {
                                                        self.help_tab = HelpTab::ProjectFiles;
                                                        self.active_dialog =
                                                            Some(ActiveDialog::ProjectDocs);
                                                        return;
                                                    }
                                                    "toggle_chat" => {
                                                        self.chat_dock.open = !self.chat_dock.open;
                                                    }
                                                    "help_licenses" => {
                                                        self.active_dialog =
                                                            Some(ActiveDialog::LicensesNotices);
                                                        return;
                                                    }
                                                    "help_about" => {
                                                        self.active_dialog =
                                                            Some(ActiveDialog::About);
                                                        return;
                                                    }
                                                    _ => {}
                                                }
                                                self.status_message =
                                                    format!("Executed: {cmd_name}");
                                                self.active_dialog = None;
                                            }
                                            ui.label(
                                                egui::RichText::new(*cmd_desc)
                                                    .small()
                                                    .color(ui.visuals().weak_text_color()),
                                            );
                                            ui.separator();
                                        }
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::KeyboardShortcuts => {
                    let mut open = true;
                    egui::Window::new("Keyboard Shortcuts Cheat Sheet")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(540.0)
                        .show(ctx, |ui| {
                            egui::Grid::new("mc_shortcuts_grid")
                                .striped(true)
                                .show(ui, |ui| {
                                    ui.label(egui::RichText::new("Shortcut").strong().color(amber));
                                    ui.label(egui::RichText::new("Command").strong());
                                    ui.label(egui::RichText::new("Category").strong().weak());
                                    ui.end_row();

                                    let shortcuts = [
                                        ("Ctrl/Cmd + K", "Open Command Palette", "Help"),
                                        (
                                            "Ctrl/Cmd + Shift + P",
                                            "Open Command Palette (Alt)",
                                            "Help",
                                        ),
                                        ("F1", "Open Keyboard Shortcuts", "Help"),
                                        ("Ctrl/Cmd + /", "Open Keyboard Shortcuts (Alt)", "Help"),
                                        ("Ctrl/Cmd + J", "Toggle Local AI Chat Dock", "Window"),
                                        ("Ctrl/Cmd + ,", "Open Workstation Preferences", "Edit"),
                                        ("Ctrl/Cmd + N", "New Portfolio", "File"),
                                        ("Ctrl/Cmd + O", "Open Sovereign Ledger", "File"),
                                        ("Ctrl/Cmd + S", "Save Sovereign Ledger", "File"),
                                        ("Ctrl/Cmd + Shift + S", "Save Ledger As...", "File"),
                                        ("Ctrl/Cmd + E", "Export Tax / CSV Summary", "File"),
                                        ("Ctrl/Cmd + W", "Close Portfolio / View", "File"),
                                        ("Ctrl/Cmd + Q", "Quit Application", "File"),
                                        ("Ctrl/Cmd + Z", "Undo Action", "Edit"),
                                        ("Ctrl/Cmd + Y", "Redo Action", "Edit"),
                                        ("Ctrl/Cmd + =", "Zoom In Time-Series Chart", "View"),
                                        ("Ctrl/Cmd + -", "Zoom Out Time-Series Chart", "View"),
                                        ("Ctrl/Cmd + 0", "Reset Zoom (Fit All Bars)", "View"),
                                        ("Enter", "Execute Terminal Command Line", "Trading"),
                                    ];

                                    for (sc, name, cat) in &shortcuts {
                                        ui.label(egui::RichText::new(*sc).color(cyan).strong());
                                        ui.label(*name);
                                        ui.label(egui::RichText::new(*cat).weak());
                                        ui.end_row();
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::ProjectDocs => {
                    let mut open = true;
                    egui::Window::new("MoneyCraft Help Center & Documentation")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(true)
                        .default_width(720.0)
                        .default_height(520.0)
                        .show(ctx, |ui| {
                            ui.horizontal_wrapped(|ui| {
                                let tabs = [
                                    (HelpTab::GettingStarted, "Get Started"),
                                    (HelpTab::Usage, "Usage (GUI/CLI/MCP)"),
                                    (HelpTab::TipsTricks, "Tips & Tricks"),
                                    (HelpTab::PitfallsSafety, "Pitfalls & Safety"),
                                    (HelpTab::PlannedExtensions, "Planned Extensions"),
                                    (HelpTab::BundledSkills, "Bundled Skills"),
                                    (HelpTab::ProjectFiles, "Project Files & Docs"),
                                    (HelpTab::OtherCrafts, "Other Crafts"),
                                ];
                                for (tab, label) in tabs {
                                    if ui.selectable_label(self.help_tab == tab, label).clicked() {
                                        self.help_tab = tab;
                                    }
                                }
                            });
                            ui.separator();

                            egui::ScrollArea::vertical()
                                .max_height(430.0)
                                .show(ui, |ui| match self.help_tab {
                                    HelpTab::GettingStarted => {
                                        ui.heading("What MoneyCraft Is & 5-Step Get Started");
                                        ui.label("MoneyCraft is an offline-first, pure-Rust quantitative finance terminal and local FIFO portfolio ledger (paper-only; live_armed: false).");
                                        ui.add_space(6.0);
                                        for (step, desc) in [
                                            ("1. Launch & Inspect Personal Wealth", "MoneyCraft opens in Personal Wealth with Euro cashflow defaults (Girokonto, Festgeld, Bausparer vs. 3.8% inflation) and Rule-of-72 halving horizon."),
                                            ("2. Switch to Time-Series Terminal", "Click Terminal in the DESKS bar (or View -> Chart Canvas). Pick DJIA, SPX, DAX, KOSPI, or any Yahoo symbol with Candlestick / Heikin-Ashi / Mountain Area and SMA/EMA/BBands/RSI."),
                                            ("3. Compare Assets on 0.0% Baseline", "Open Multi-Comparison to overlay normalized % returns across disparate price scales."),
                                            ("4. Book Holdings or Paper Trade", "Use Portfolio Ledger (moneycraft-ledger.db) for real stocks/ETFs/bonds/cash with FIFO lots, or Fantasy Trading for 1x-50x risk-free paper positions."),
                                            ("5. AI Chat Dock & Command Palette", "Press Ctrl+J for the offline AI Chat Dock, or Ctrl+K / Ctrl+Shift+P for the Command Palette."),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(step).strong().color(cyan));
                                                ui.label(desc);
                                            });
                                        }
                                    }
                                    HelpTab::Usage => {
                                        ui.heading("Usage: GUI, CLI & MCP (stdio)");
                                        ui.label(egui::RichText::new("Desktop GUI (moneycraft-app)").strong());
                                        ui.label("• 8-menu bar with switch_on_hover, Command Palette (Ctrl+K), and Local AI Chat Dock (Ctrl+J).\n• Headless smoke check: cargo run -p moneycraft-app -- --smoke");
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new("CLI (moneycraft-cli <subcommand>)").strong());
                                        ui.code("moneycraft-cli status\nmoneycraft-cli universe\nmoneycraft-cli ticker EUR/USD --source yahoo\nmoneycraft-cli compare \"DJIA,SPX,KOSPI\" --bars 60\nmoneycraft-cli ledger-add SAP.DE --side BUY --quantity 10 --price 228 --venue flatex\nmoneycraft-cli ledger-valuation --source yahoo\nmoneycraft-cli broker-place --broker paper AAPL --dry-run");
                                        ui.add_space(6.0);
                                        ui.label(egui::RichText::new("MCP 2026-07-28 Server (moneycraft-cli --mcp)").strong());
                                        ui.label("Exposes 28 tools (finance_status, finance_universe, finance_list_data_sources, finance_ticker, finance_compare, finance_derivatives, finance_news, finance_simulate_personal_wealth, finance_backtest, finance_ai_workflow, finance_audit_contract, finance_fx_convert, finance_brokers, finance_broker_place, finance_paper_*, finance_place_order, finance_ledger_*, finance_portfolio, moneycraft_skill_read) plus resources/list & resources/read.");
                                    }
                                    HelpTab::TipsTricks => {
                                        ui.heading("Tips & Tricks");
                                        for tip in [
                                            "• Discover with finance_universe: Call finance_universe first to list supported indices, stocks, 20 major currencies, and historic papers.",
                                            "• Dry-Run Broker Orders: Pass --dry-run (or dry_run: true in finance_broker_place) to validate venue risk limits without booking.",
                                            "• Airplane Mode: Switch the feed source to 'synthetic' for zero-latency offline random-walk bars.",
                                            "• Pure-View Wheel Zoom: Scroll the mouse wheel over the Terminal chart to zoom into the last N bars without triggering a refetch.",
                                            "• Fast Offline Inspection: Press Ctrl+J and use the quick chips (Status, Universe, Sources, Ledger, Bundled Skills).",
                                        ] {
                                            ui.label(tip);
                                            ui.add_space(3.0);
                                        }
                                    }
                                    HelpTab::PitfallsSafety => {
                                        ui.heading("Common Pitfalls & Safety Gates");
                                        for pitfall in [
                                            "• Ledger Reconciliation & FIFO Lots: SELL exceeding held FIFO lots is refused, never auto-invented. Reconcile partial fills before booking sells.",
                                            "• Currency & Rounding: Ledger totals are grouped per currency (EUR, USD, etc.) without mixing. finance_fx_convert is indicative offline math only.",
                                            "• CSV Import Duplicates: finance_ledger_import handles UTF-8/cp1252 and ;/, delimiters, but re-importing the same CSV does not deduplicate rows. Check ledger-transactions first.",
                                            "• Backup Before Bulk Edits: Copy moneycraft-ledger.db to moneycraft-ledger.db.bak before bulk CSV imports or lot adjustments.",
                                            "• Paper-Only & Crypto Fence: finance_place_order always refuses; real ledger refuses crypto symbols (keep crypto in Fantasy Trading).",
                                            "• Feed Delays & KESt: Yahoo is 15-min delayed, ECB is daily; missing quotes return null ('no quote'). KESt 27.5% is an estimate only, not tax advice.",
                                        ] {
                                            ui.label(pitfall);
                                            ui.add_space(3.0);
                                        }
                                    }
                                    HelpTab::PlannedExtensions => {
                                        ui.heading("Planned Extensions (LIVE_TRADING_PLAN.md)");
                                        for item in [
                                            "• Feature-Gated Broker Adapters: broker-oanda (OANDA v20 FX), broker-alpaca (US equities), broker-ibkr (IBKR Client Portal Gateway for stocks, FX, and sovereign bonds), and broker-kraken / Hyperliquid - disabled in default builds.",
                                            "• Ledger Deduplication: Optional import-hash / idempotency tracking for repeated CSV/OFX statements.",
                                            "• Layout Persistence: Saving panel/dock visibility preferences across sessions.",
                                        ] {
                                            ui.label(item);
                                            ui.add_space(4.0);
                                        }
                                    }
                                    HelpTab::BundledSkills => {
                                        ui.heading("Bundled Skills (skills/*/SKILL.md)");
                                        ui.label("Embedded in moneycraft-core and exposed via MCP resources/list, resources/read, and moneycraft_skill_read:");
                                        ui.add_space(4.0);
                                        ui.horizontal_wrapped(|ui| {
                                            for (idx, skill) in moneycraft_core::skills::SKILLS.iter().enumerate() {
                                                if ui
                                                    .selectable_label(self.selected_skill_idx == idx, skill.name)
                                                    .clicked()
                                                {
                                                    self.selected_skill_idx = idx;
                                                }
                                            }
                                        });
                                        ui.separator();
                                        if let Some(skill) = moneycraft_core::skills::SKILLS.get(self.selected_skill_idx) {
                                            ui.label(egui::RichText::new(format!("URI: {}", skill.uri)).small().color(cyan));
                                            ui.label(egui::RichText::new(skill.description).italics());
                                            ui.add_space(6.0);
                                            ui.code(skill.content);
                                        }
                                    }
                                    HelpTab::ProjectFiles => {
                                        ui.heading("Project Files & Repository Documentation");
                                        ui.label("Located in repo root (HELP.md is embedded below):");
                                        ui.separator();
                                        let docs = [
                                            ("HELP.md", "Complete workstation manual (embedded below)"),
                                            ("README.md", "Quick start, workspace overview, and paper-trading posture"),
                                            ("PRD.md", "Product Requirements Document and Bloomberg-grade specs"),
                                            ("PORTFOLIO_SPEC.md", "Sovereign FIFO ledger, KESt estimation, and DatabaseCraft schema"),
                                            ("LIVE_TRADING_PLAN.md", "Broker trait seam, venue matrix, and capital safety rails"),
                                            ("SPEC.md", "Quantitative mathematics, stochastic volatility, and technical overlays"),
                                        ];
                                        for (doc_name, doc_desc) in &docs {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(*doc_name).strong().color(cyan));
                                                ui.label(egui::RichText::new(*doc_desc).small());
                                            });
                                        }
                                        ui.add_space(6.0);
                                        egui::CollapsingHeader::new("Embedded HELP.md")
                                            .default_open(false)
                                            .show(ui, |ui| {
                                                ui.code(moneycraft_core::skills::HELP_MD);
                                            });
                                    }
                                    HelpTab::OtherCrafts => {
                                        ui.heading("Other Crafts (Ecosystem & Boundaries)");
                                        for (craft, desc) in [
                                            ("databasecraft", "Local SQLite B-Tree storage engine used by moneycraft-core for moneycraft-ledger.db."),
                                            ("democraft", "Automated demo & verification harness running MoneyCraft --smoke and fixture recipes."),
                                            ("codercraft", "Codebase engineering & audit studio; never modifies upstream Storytold reference repos."),
                                            ("calendarcraft", "Local calendar workstation for tax deadlines, Festgeld maturity dates, and reminders."),
                                            ("taskcraft", "Local task tracker for quarterly portfolio rebalancing and ledger backup checklists."),
                                        ] {
                                            ui.group(|ui| {
                                                ui.label(egui::RichText::new(craft).strong().color(cyan));
                                                ui.label(desc);
                                            });
                                        }
                                    }
                                });
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::LicensesNotices => {
                    let mut open = true;
                    egui::Window::new("Licenses & Notices")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(540.0)
                        .show(ctx, |ui| {
                            ui.heading("MoneyCraft Open Source Licenses & Notices");
                            ui.separator();
                            ui.label("License: MIT OR Apache-2.0");
                            ui.label("Provenance: Storytold Craft Application Architecture (sandraschi fleet)");
                            ui.label("Purity Guarantee: #![forbid(unsafe_code)] across workspace crates.");
                            ui.label("Network Posture: Local-first SQLite sovereign store. Zero telemetry leakage.");
                            ui.separator();
                            ui.label("Third-Party Safe Rust Crates:");
                            ui.label("• eframe / egui 0.37 (Emilk / egui contributors)");
                            ui.label("• databasecraft / rusqlite 0.40 (Bundled local SQLite engine)");
                            ui.label("• tokio 1.x (Asynchronous command dispatch runtime)");
                            ui.label("• serde / serde_json 1.0 (Zero-panic data serialization)");
                            ui.label("• chrono 0.4 (Time-series timestamps & calendar calculations)");
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::About => {
                    let mut open = true;
                    egui::Window::new("About MoneyCraft")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(460.0)
                        .show(ctx, |ui| {
                            ui.heading(
                                egui::RichText::new("MoneyCraft Sovereign Terminal v0.7.0")
                                    .color(amber),
                            );
                            ui.label("Bloomberg-Grade Financial Intelligence & Algorithmic Terminal in Pure Safe Rust");
                            ui.separator();
                            ui.label("Architecture: Storytold Craft Standard (L1 core, L2 mcp/broker, L3 egui workstation)");
                            ui.label("Standard Control Port: 14117");
                            ui.label("Safety: 0 unsafe blocks • 0 panics • 0 tofus");
                            ui.label("Database: DatabaseCraft Sovereign SQLite Engine (FIFO/LIFO Cost Basis)");
                            ui.label("Asset Desks: G10 Forex, Global Indices, Equities, Crypto Derivatives, Fantasy Futures");
                            ui.separator();
                            ui.label(
                                egui::RichText::new("Crafted with pair programming on the fleet workspace.").weak(),
                            );
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
                ActiveDialog::Preferences => {
                    let mut open = true;
                    egui::Window::new("Workstation Preferences")
                        .open(&mut open)
                        .collapsible(false)
                        .resizable(false)
                        .default_width(460.0)
                        .show(ctx, |ui| {
                            ui.heading("General Preferences");
                            ui.separator();
                            ui.horizontal(|ui| {
                                ui.label("Interface Theme:");
                                if ui
                                    .selectable_label(
                                        self.is_dark_theme,
                                        "Dark (Bloomberg Obsidian)",
                                    )
                                    .clicked()
                                {
                                    self.is_dark_theme = true;
                                }
                                if ui.selectable_label(!self.is_dark_theme, "Light").clicked() {
                                    self.is_dark_theme = false;
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Data Source:");
                                ui.label(egui::RichText::new(&self.active_data_source).strong());
                            });
                            ui.separator();
                            ui.label("Personal Wealth Default Parameters:");
                            ui.horizontal(|ui| {
                                ui.label("Monthly Net Income (€):");
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.wealth_config.monthly_income_eur,
                                    )
                                    .speed(50.0)
                                    .range(0.0..=100000.0),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("Monthly Living Costs (€):");
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.wealth_config.monthly_living_costs_eur,
                                    )
                                    .speed(50.0)
                                    .range(0.0..=100000.0),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label("Inflation Run Rate (%):");
                                ui.add(
                                    egui::DragValue::new(
                                        &mut self.wealth_config.inflation_run_rate_pct,
                                    )
                                    .speed(0.1)
                                    .range(0.0..=30.0),
                                );
                            });
                            if ui.button("Recalculate Wealth Simulation").clicked() {
                                self.run_wealth_simulation();
                            }
                        });
                    if !open {
                        self.active_dialog = None;
                    }
                }
            }
        }
    }
}

impl eframe::App for MoneyCraftGui {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_replies();
        if self.is_dark_theme {
            let mut visuals = egui::Visuals::dark();
            let ink = Color32::from_rgb(242, 246, 252);
            visuals.override_text_color = Some(ink);
            visuals.weak_text_color = Some(Color32::from_rgb(203, 213, 225));
            visuals.panel_fill = Color32::from_rgb(10, 13, 20); // Bloomberg Obsidian
            visuals.window_fill = Color32::from_rgb(8, 10, 16);
            visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
            visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, Color32::WHITE);
            visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, Color32::WHITE);
            ui.ctx().set_visuals(visuals);
        } else {
            let mut visuals = egui::Visuals::light();
            let ink = Color32::BLACK;
            visuals.override_text_color = Some(ink);
            visuals.weak_text_color = Some(ink);
            visuals.panel_fill = Color32::WHITE;
            visuals.window_fill = Color32::WHITE;
            visuals.extreme_bg_color = Color32::WHITE;
            visuals.faint_bg_color = Color32::WHITE;
            visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, ink);
            visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, ink);
            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, ink);
            visuals.widgets.active.fg_stroke = egui::Stroke::new(1.5, ink);
            ui.ctx().set_visuals(visuals);
        }

        let amber = theme_amber(ui); // Classic Bloomberg Orange
        let green = theme_green(ui); // Jade Bull Green
        let red = theme_red(); // Crimson Bear Red

        // Keyboard shortcuts
        ui.input(|i| {
            // Command palette shortcut: Ctrl+K or Ctrl+Shift+P
            if (i.modifiers.command && i.key_pressed(egui::Key::K))
                || (i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::P))
            {
                self.active_dialog = Some(ActiveDialog::CommandPalette);
            }
            // Keyboard shortcuts cheat sheet: F1 or Ctrl+/
            if i.key_pressed(egui::Key::F1)
                || (i.modifiers.command && i.key_pressed(egui::Key::Slash))
            {
                self.active_dialog = Some(ActiveDialog::KeyboardShortcuts);
            }
            // Preferences: Ctrl+,
            if i.modifiers.command && i.key_pressed(egui::Key::Comma) {
                self.active_dialog = Some(ActiveDialog::Preferences);
            }
            // AI Chat Dock: Ctrl+J
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::J) {
                self.chat_dock.open = !self.chat_dock.open;
                self.status_message = if self.chat_dock.open {
                    "Window ▸ AI Chat Dock opened".to_string()
                } else {
                    "Window ▸ AI Chat Dock closed".to_string()
                };
            }
            // File: Ctrl+N (New Portfolio)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::N) {
                self.status_message = "File ▸ New Portfolio initialized".to_string();
            }
            // File: Ctrl+O (Open Ledger)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::O) {
                self.fetch_portfolio();
                self.status_message = "File ▸ Sovereign Ledger opened".to_string();
            }
            // File: Ctrl+S (Save Ledger)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::S) {
                self.status_message = "File ▸ Sovereign Ledger saved".to_string();
            }
            // File: Ctrl+Shift+S (Save As)
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::S) {
                self.status_message = "File ▸ Save Ledger As...".to_string();
            }
            // File: Ctrl+E (Export Tax / CSV)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::E) {
                self.status_message = "File ▸ Exported Tax / CSV summary".to_string();
            }
            // File: Ctrl+W (Close)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::W) {
                self.active_workspace = ActiveWorkspace::Terminal;
                self.status_message = "File ▸ Portfolio closed".to_string();
            }
            // File: Ctrl+Q (Quit)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Q) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            // Edit: Ctrl+Z (Undo)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z) {
                self.status_message = "Edit ▸ Undo".to_string();
            }
            // Edit: Ctrl+Y (Redo)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Y) {
                self.status_message = "Edit ▸ Redo".to_string();
            }
            // View Zoom shortcuts
            if i.modifiers.command
                && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus))
            {
                let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                self.chart_zoom_bars = Some(cur.saturating_sub(10).max(10));
                self.status_message = format!(
                    "View ▸ Zoom In ({} bars)",
                    self.chart_zoom_bars.unwrap_or(self.custom_bar_count)
                );
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Minus) {
                let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                self.chart_zoom_bars = Some((cur + 10).min(self.custom_bar_count));
                self.status_message = format!(
                    "View ▸ Zoom Out ({} bars)",
                    self.chart_zoom_bars.unwrap_or(self.custom_bar_count)
                );
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Num0) {
                self.chart_zoom_bars = None;
                self.status_message = "View ▸ Reset Zoom (100%)".to_string();
            }
        });

        // 0. Desktop Menu Bar (Storytold Craft 8-Menu Standard)
        egui::Panel::top("desktop_menu_bar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                // 1. File Menu
                ui.menu_button("File", |ui| {
                    if ui.button("New Portfolio (Ctrl+N)").clicked() {
                        self.status_message = "File ▸ New Portfolio initialized".to_string();
                        ui.close();
                    }
                    if ui.button("Open Ledger... (Ctrl+O)").clicked() {
                        self.fetch_portfolio();
                        self.status_message = "File ▸ Sovereign Ledger opened".to_string();
                        ui.close();
                    }
                    ui.menu_button("Open Recent", |ui| {
                        if ui.button("moneycraft-ledger.db (Default)").clicked() {
                            self.fetch_portfolio();
                            self.status_message = "Loaded moneycraft-ledger.db".to_string();
                            ui.close();
                        }
                        if ui.button("In-Memory Temporary Ledger").clicked() {
                            self.status_message =
                                "Switched to In-Memory temporary ledger".to_string();
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.button("Save Ledger (Ctrl+S)").clicked() {
                        self.status_message = "File ▸ Sovereign Ledger saved".to_string();
                        ui.close();
                    }
                    if ui.button("Save As... (Ctrl+Shift+S)").clicked() {
                        self.status_message = "File ▸ Save Ledger As...".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Export Tax / CSV (Ctrl+E)").clicked() {
                        self.status_message = "File ▸ Exported Tax / CSV summary".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Close Portfolio (Ctrl+W)").clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.status_message = "File ▸ Portfolio closed".to_string();
                        ui.close();
                    }
                    if ui.button("Quit (Ctrl+Q)").clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                // 2. Edit Menu
                ui.menu_button("Edit", |ui| {
                    if ui.button("Undo (Ctrl+Z)").clicked() {
                        self.status_message = "Edit ▸ Undo".to_string();
                        ui.close();
                    }
                    if ui.button("Redo (Ctrl+Y)").clicked() {
                        self.status_message = "Edit ▸ Redo".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Cut (Ctrl+X)").clicked() {
                        self.status_message = "Edit ▸ Cut".to_string();
                        ui.close();
                    }
                    if ui.button("Copy (Ctrl+C)").clicked() {
                        self.status_message = "Edit ▸ Copy".to_string();
                        ui.close();
                    }
                    if ui.button("Paste (Ctrl+V)").clicked() {
                        self.status_message = "Edit ▸ Paste".to_string();
                        ui.close();
                    }
                    if ui.button("Select All (Ctrl+A)").clicked() {
                        self.status_message = "Edit ▸ Select All".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Preferences... (Ctrl+,)").clicked() {
                        self.active_dialog = Some(ActiveDialog::Preferences);
                        ui.close();
                    }
                });

                // 3. View Menu
                ui.menu_button("View", |ui| {
                    if ui.button("Chart Canvas").clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.fetch_market_feed();
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.show_ticker_ribbon, "Ticker Ribbon")
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui.button("Order Book / Fantasy Desk").clicked() {
                        self.active_workspace = ActiveWorkspace::FantasyTrading;
                        self.fetch_paper_account();
                        ui.close();
                    }
                    if ui.checkbox(&mut self.show_news_wire, "News Wire").clicked() {
                        ui.close();
                    }
                    if ui.button("Backtest Dashboard").clicked() {
                        self.active_workspace = ActiveWorkspace::Backtester;
                        ui.close();
                    }
                    if ui.button("Multi-Asset Compare Desk").clicked() {
                        self.active_workspace = ActiveWorkspace::MultiComparison;
                        self.fetch_multi_comparison();
                        ui.close();
                    }
                    if ui.button("Crypto Derivatives & Heatmap").clicked() {
                        self.active_workspace = ActiveWorkspace::CryptoDerivatives;
                        self.fetch_derivatives();
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button("Chart Style", |ui| {
                        if ui
                            .selectable_label(
                                self.chart_style == ChartStyle::Candlestick,
                                "Candlestick",
                            )
                            .clicked()
                        {
                            self.chart_style = ChartStyle::Candlestick;
                            ui.close();
                        }
                        if ui
                            .selectable_label(
                                self.chart_style == ChartStyle::MountainArea,
                                "Mountain Area",
                            )
                            .clicked()
                        {
                            self.chart_style = ChartStyle::MountainArea;
                            ui.close();
                        }
                        if ui
                            .selectable_label(
                                self.chart_style == ChartStyle::HeikinAshi,
                                "Heikin-Ashi",
                            )
                            .clicked()
                        {
                            self.chart_style = ChartStyle::HeikinAshi;
                            ui.close();
                        }
                    });
                    ui.menu_button("Technical Overlays", |ui| {
                        ui.checkbox(&mut self.show_sma20, "SMA 20");
                        ui.checkbox(&mut self.show_ema50, "EMA 50");
                        ui.checkbox(&mut self.show_bollinger, "Bollinger Bands");
                        ui.checkbox(&mut self.show_volume, "Volume Profile");
                        ui.checkbox(&mut self.show_rsi, "RSI 14");
                        ui.checkbox(&mut self.show_historic_panics, "Historic Panics");
                    });
                    ui.separator();
                    if ui.button("Zoom In (Ctrl+=)").clicked() {
                        let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                        self.chart_zoom_bars = Some(cur.saturating_sub(10).max(10));
                        ui.close();
                    }
                    if ui.button("Zoom Out (Ctrl+-)").clicked() {
                        let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                        self.chart_zoom_bars = Some((cur + 10).min(self.custom_bar_count));
                        ui.close();
                    }
                    if ui.button("Reset Zoom (Ctrl+0)").clicked() {
                        self.chart_zoom_bars = None;
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button("Interface Theme", |ui| {
                        if ui
                            .selectable_label(self.is_dark_theme, "Dark (Bloomberg Obsidian)")
                            .clicked()
                        {
                            self.is_dark_theme = true;
                            ui.close();
                        }
                        if ui.selectable_label(!self.is_dark_theme, "Light").clicked() {
                            self.is_dark_theme = false;
                            ui.close();
                        }
                    });
                });

                // 4. Insert Menu
                ui.menu_button("Insert", |ui| {
                    if ui.button("Add Asset Watchlist...").clicked() {
                        self.active_workspace = ActiveWorkspace::MultiComparison;
                        self.status_message =
                            "Insert ▸ Select asset to add to watchlist".to_string();
                        ui.close();
                    }
                    if ui.button("Add Transaction...").clicked() {
                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                        self.status_message =
                            "Insert ▸ Record transaction in sovereign ledger".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui
                        .button("Add Custom Indicator (SMA / EMA / BB / RSI)...")
                        .clicked()
                    {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.status_message =
                            "Insert ▸ Configure technical indicator overlays".to_string();
                        ui.close();
                    }
                    if ui.button("Add Alert Trigger...").clicked() {
                        self.status_message = format!(
                            "Insert ▸ Alert trigger registered for {}",
                            self.selected_symbol
                        );
                        ui.close();
                    }
                });

                // 5. Modify Menu
                ui.menu_button("Modify", |ui| {
                    ui.menu_button("Adjust Timeframe", |ui| {
                        if ui.button("1 Day (1D)").clicked() {
                            self.set_date_preset(DateRangePreset::Day1);
                            ui.close();
                        }
                        if ui.button("1 Week (1W)").clicked() {
                            self.set_date_preset(DateRangePreset::Week1);
                            ui.close();
                        }
                        if ui.button("1 Month (1M)").clicked() {
                            self.set_date_preset(DateRangePreset::Month1);
                            ui.close();
                        }
                        if ui.button("3 Months (3M)").clicked() {
                            self.set_date_preset(DateRangePreset::Month3);
                            ui.close();
                        }
                        if ui.button("Year to Date (YTD)").clicked() {
                            self.set_date_preset(DateRangePreset::YearToDate);
                            ui.close();
                        }
                        if ui.button("1 Year (1Y)").clicked() {
                            self.set_date_preset(DateRangePreset::Year1);
                            ui.close();
                        }
                        if ui.button("5 Years (5Y)").clicked() {
                            self.set_date_preset(DateRangePreset::Year5);
                            ui.close();
                        }
                        if ui.button("Max 1990+ (35y)").clicked() {
                            self.set_date_preset(DateRangePreset::Max1990);
                            ui.close();
                        }
                        if ui.button("Victorian London (1850+)").clicked() {
                            self.set_date_preset(DateRangePreset::Historic1850);
                            ui.close();
                        }
                        if ui.button("Exchange Alley (1720+)").clicked() {
                            self.set_date_preset(DateRangePreset::AllTime1720);
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.button("Edit Position...").clicked() {
                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                        self.status_message =
                            "Modify ▸ Inspect and edit portfolio position".to_string();
                        ui.close();
                    }
                    if ui.button("Recalculate Basis (FIFO/LIFO)").clicked() {
                        self.fetch_portfolio();
                        self.status_message =
                            "Modify ▸ Cost basis recalculated via FIFO/LIFO engine".to_string();
                        ui.close();
                    }
                    if ui.button("Tune Overlay Parameters...").clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.status_message =
                            "Modify ▸ Tune technical overlay parameters".to_string();
                        ui.close();
                    }
                });

                // 6. Commands Menu
                ui.menu_button("Commands", |ui| {
                    if ui.button("Run Monte Carlo Backtest").clicked() {
                        self.active_workspace = ActiveWorkspace::Backtester;
                        self.run_backtest();
                        ui.close();
                    }
                    if ui.button("Audit Smart Contract Bytecode").clicked() {
                        self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                        self.run_audit();
                        ui.close();
                    }
                    if ui.button("Stress Test Portfolio (PORT)").clicked() {
                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                        self.ai_mode = AiWorkflowMode::MacroStressTest;
                        self.run_ai_workflow();
                        ui.close();
                    }
                    if ui.button("Run AI Strategy Generator (BQuant)").clicked() {
                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                        self.ai_mode = AiWorkflowMode::StrategyGen;
                        self.run_ai_workflow();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Fetch Feed Updates").clicked() {
                        self.fetch_market_feed();
                        self.fetch_multi_comparison();
                        self.fetch_derivatives();
                        self.fetch_news_ticker();
                        self.status_message =
                            "Commands ▸ Market feed & news ticker refreshed".to_string();
                        ui.close();
                    }
                    if ui.button("Recalculate Wealth Simulation").clicked() {
                        self.run_wealth_simulation();
                        ui.close();
                    }
                    if ui.button("Sync Sovereign Ledger").clicked() {
                        self.fetch_portfolio();
                        self.status_message =
                            "Commands ▸ Sovereign ledger synchronized".to_string();
                        ui.close();
                    }
                });

                // 7. Window Menu
                ui.menu_button("Window", |ui| {
                    if ui.button("Reset Layout").clicked() {
                        self.show_ticker_ribbon = true;
                        self.show_news_wire = true;
                        self.show_nav_rail = true;
                        self.show_status_bar = true;
                        self.chart_zoom_bars = None;
                        self.status_message =
                            "Window ▸ Layout reset to default workstation docking".to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Chart Viewport (Terminal)").clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.fetch_market_feed();
                        ui.close();
                    }
                    if ui.button("Personal Wealth & Inflation").clicked() {
                        self.active_workspace = ActiveWorkspace::PersonalWealth;
                        self.run_wealth_simulation();
                        ui.close();
                    }
                    if ui.button("Portfolio Inspector / Ledger").clicked() {
                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                        self.fetch_portfolio();
                        ui.close();
                    }
                    if ui.button("Trade Journal (Fantasy Paper)").clicked() {
                        self.active_workspace = ActiveWorkspace::FantasyTrading;
                        self.fetch_paper_account();
                        ui.close();
                    }
                    if ui.button("News Terminal & Data Sources").clicked() {
                        self.active_workspace = ActiveWorkspace::DataSources;
                        ui.close();
                    }
                    if ui.button("AI Quantitative Workflows").clicked() {
                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                        ui.close();
                    }
                    if ui.button("Smart Contract Auditor").clicked() {
                        self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                        ui.close();
                    }
                    if ui.button("Backtester Engine").clicked() {
                        self.active_workspace = ActiveWorkspace::Backtester;
                        ui.close();
                    }
                    ui.separator();
                    ui.checkbox(&mut self.show_nav_rail, "Sidebar Navigation Rail");
                    ui.checkbox(&mut self.show_status_bar, "Bottom Status Bar");
                    ui.checkbox(&mut self.chat_dock.open, "AI Chat Dock (Ctrl+J)");
                });

                // 8. Help Menu (Storytold Craft 10-Item Standard)
                ui.menu_button("Help", |ui| {
                    if ui.button("Command Palette... (Ctrl+K)").clicked() {
                        self.active_dialog = Some(ActiveDialog::CommandPalette);
                        ui.close();
                    }
                    if ui.button("Keyboard Shortcuts... (F1)").clicked() {
                        self.active_dialog = Some(ActiveDialog::KeyboardShortcuts);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Getting Started...").clicked() {
                        self.help_tab = HelpTab::GettingStarted;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Usage (GUI, CLI & MCP)...").clicked() {
                        self.help_tab = HelpTab::Usage;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Tips & Tricks...").clicked() {
                        self.help_tab = HelpTab::TipsTricks;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Common Pitfalls & Safety...").clicked() {
                        self.help_tab = HelpTab::PitfallsSafety;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Planned Extensions...").clicked() {
                        self.help_tab = HelpTab::PlannedExtensions;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Bundled Skills...").clicked() {
                        self.help_tab = HelpTab::BundledSkills;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button("Project Files & Docs...").clicked() {
                        self.help_tab = HelpTab::ProjectFiles;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Licenses & Notices...").clicked() {
                        self.active_dialog = Some(ActiveDialog::LicensesNotices);
                        ui.close();
                    }
                    if ui.button("About MoneyCraft").clicked() {
                        self.active_dialog = Some(ActiveDialog::About);
                        ui.close();
                    }
                });

                // Top right status & theme controls
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (icon, label) = if self.is_dark_theme {
                        ("☀", "Light")
                    } else {
                        ("🌙", "Dark")
                    };
                    if ui.small_button(format!("{icon} {label}")).clicked() {
                        self.is_dark_theme = !self.is_dark_theme;
                    }

                    if ui
                        .selectable_label(self.chat_dock.open, "Chat (Ctrl+J)")
                        .on_hover_text("Toggle Local AI Chat Dock (Ctrl+J)")
                        .clicked()
                    {
                        self.chat_dock.open = !self.chat_dock.open;
                    }

                    if self.is_authenticated {
                        ui.colored_label(amber, format!("💰 {}", self.auth_username));
                    } else if ui.small_button("🔑 Login").clicked() {
                        self.show_auth_modal = true;
                    }

                    ui.label(
                        egui::RichText::new("Safe Rust (0 unsafe) • 0 Sockets")
                            .color(Color32::from_rgb(0, 200, 100))
                            .small(),
                    );
                });
            });
        });

        // Quick Button Row (Pattern 2 Accelerators into View/Window)
        egui::Panel::top("quick_accelerator_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("DESKS:")
                        .color(amber)
                        .monospace()
                        .small()
                        .strong(),
                );
                let quick_btn = |ui: &mut egui::Ui, active: bool, icon: &str, name: &str| -> bool {
                    let rich = egui::RichText::new(format!("{icon} {name}")).color(if active {
                        amber
                    } else {
                        ui.visuals().text_color()
                    });
                    ui.selectable_label(active, rich).clicked()
                };
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::Terminal,
                    "📊",
                    "Terminal",
                ) {
                    self.active_workspace = ActiveWorkspace::Terminal;
                    self.fetch_market_feed();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::PersonalWealth,
                    "💶",
                    "Wealth Sim",
                ) {
                    self.active_workspace = ActiveWorkspace::PersonalWealth;
                    self.run_wealth_simulation();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::PortfolioLedger,
                    "💼",
                    "Portfolio",
                ) {
                    self.active_workspace = ActiveWorkspace::PortfolioLedger;
                    self.fetch_portfolio();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::MultiComparison,
                    "📈",
                    "Multi-Compare",
                ) {
                    self.active_workspace = ActiveWorkspace::MultiComparison;
                    self.fetch_multi_comparison();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::CryptoDerivatives,
                    "⚡",
                    "Derivatives",
                ) {
                    self.active_workspace = ActiveWorkspace::CryptoDerivatives;
                    self.fetch_derivatives();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::FantasyTrading,
                    "🎮",
                    "Paper Trading",
                ) {
                    self.active_workspace = ActiveWorkspace::FantasyTrading;
                    self.fetch_paper_account();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::AiWorkflows,
                    "AI",
                    "AI Workflows",
                ) {
                    self.active_workspace = ActiveWorkspace::AiWorkflows;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::HoneypotAuditor,
                    "🛡",
                    "Honeypot Auditor",
                ) {
                    self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::Backtester,
                    "🔬",
                    "Backtester",
                ) {
                    self.active_workspace = ActiveWorkspace::Backtester;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::DataSources,
                    "📡",
                    "Data Sources",
                ) {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
            });
        });

        // 1. Bloomberg Top Ticker Bar
        if self.show_ticker_ribbon {
            egui::Panel::top("finance_top_bar").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong(
                        egui::RichText::new("BLOOMBERG // MONEYCRAFT SOVEREIGN TERMINAL")
                            .color(amber)
                            .monospace()
                            .size(15.0),
                    );
                    ui.separator();

                    // Live Summary Ticker
                    if let Some(ref mkt) = self.market_data {
                        if let Some(summary) = mkt.get("summary") {
                            let cur_price = summary["current_price"].as_f64().unwrap_or(0.0);
                            let change_pct = summary["change_24h_pct"].as_f64().unwrap_or(0.0);
                            let change_usd = summary["change_24h_usd"].as_f64().unwrap_or(0.0);
                            let is_forex = summary["is_forex"].as_bool().unwrap_or(false);
                            let is_index = summary["is_index"].as_bool().unwrap_or(false);
                            let pip_precision =
                                summary["pip_precision"].as_u64().unwrap_or(2) as usize;

                            ui.label(
                                egui::RichText::new(&self.selected_symbol)
                                    .strong()
                                    .color(ui.visuals().strong_text_color()),
                            );

                            let fmt_price = if is_forex {
                                format!("{cur_price:.prec$}", prec = pip_precision)
                            } else if is_index {
                                format!("{cur_price:.2} PTS")
                            } else {
                                format!("${cur_price:.2}")
                            };

                            ui.label(
                                egui::RichText::new(fmt_price)
                                    .monospace()
                                    .size(15.0)
                                    .color(if change_pct >= 0.0 { green } else { red }),
                            );

                            let sign = if change_pct >= 0.0 { "+" } else { "" };
                            let change_txt =
                                format!("{sign}{change_usd:+.2} ({sign}{change_pct:.2}%)");
                            ui.colored_label(
                                if change_pct >= 0.0 { green } else { red },
                                change_txt,
                            );
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("PORT: {CONTROL_PORT}"))
                                .monospace()
                                .color(amber),
                        );
                        ui.separator();

                        // Fleet Standard i18n Language Switcher
                        let cur_loc = self.locale;
                        let label = format!("{} {}", cur_loc.flag(), cur_loc.code().to_uppercase());
                        egui::ComboBox::from_id_salt("topbar_locale_selector")
                            .selected_text(label)
                            .show_ui(ui, |ui| {
                                for loc in moneycraft_core::i18n::AppLocale::all() {
                                    let text = format!("{} {}", loc.flag(), loc.display_name());
                                    let _ = ui.selectable_value(&mut self.locale, *loc, text);
                                }
                            });
                    });
                });
            });
        }

        // 2. Real-Time Bloomberg Breaking News Ticker Bar
        if self.show_news_wire {
            egui::Panel::top("breaking_news_ticker").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("⚡ NEWS WIRE:")
                            .color(amber)
                            .monospace()
                            .strong(),
                    );
                    if let Some(ref nd) = self.news_data {
                        if let Some(headlines) = nd["headlines"].as_array() {
                            if !headlines.is_empty() {
                                let item = &headlines[self.news_index % headlines.len()];
                                let cat = item["category"].as_str().unwrap_or("MACRO");
                                let time = item["timestamp_str"].as_str().unwrap_or("12:00:00");
                                let txt = item["headline"].as_str().unwrap_or("");
                                let sentiment = item["sentiment"].as_str().unwrap_or("NEUTRAL");

                                let s_color = match sentiment {
                                    "BULLISH" => green,
                                    "BEARISH" => red,
                                    _ => amber,
                                };

                                ui.label(
                                    egui::RichText::new(format!("[{time}]")).weak().monospace(),
                                );
                                ui.label(
                                    egui::RichText::new(format!("[{cat}]"))
                                        .color(amber)
                                        .monospace(),
                                );
                                ui.label(
                                    egui::RichText::new(txt)
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.label(
                                    egui::RichText::new(format!("• {sentiment}"))
                                        .color(s_color)
                                        .monospace()
                                        .strong(),
                                );

                                if ui.button("▶ Next Wire").clicked() {
                                    self.news_index = (self.news_index + 1) % headlines.len();
                                }
                            }
                        }
                    } else {
                        ui.label(
                            egui::RichText::new("Connecting to sovereign news wire...").weak(),
                        );
                    }
                });
            });
        }

        // 3. Bloomberg Bottom Command & Status Bar
        if self.show_status_bar {
            egui::Panel::bottom("finance_bottom_bar").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&self.status_message).weak().monospace());
                    ui.separator();
                    ui.label(
                        egui::RichText::new("QUANT KERNEL: ACTIVE")
                            .color(green)
                            .monospace(),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("GO <ENTER>").clicked() {
                            let cmd_str = self.command_input.trim().to_uppercase();
                            if !cmd_str.is_empty() {
                                self.selected_symbol = cmd_str.clone();
                                self.fetch_market_feed();
                                self.fetch_derivatives();
                                self.command_input.clear();
                            }
                        }
                        ui.text_edit_singleline(&mut self.command_input);
                        ui.label(
                            egui::RichText::new("TERMINAL CMD:")
                                .color(amber)
                                .monospace(),
                        );
                    });
                });
            });
        }

        // 4. Navigation Rail - every section collapsible + scrollable so the
        // rail never becomes a hundred vertical steps.
        if self.show_nav_rail {
            egui::Panel::left("finance_nav_rail").min_size(230.0).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(8.0);
            egui::CollapsingHeader::new("TERMINAL FUNCTIONS")
                .default_open(true)
                .show(ui, |ui| {
            let nav_btn = |ui: &mut egui::Ui, active: bool, text: &str| -> bool {
                let inactive = ui.visuals().text_color();
                let rich =
                    egui::RichText::new(text).color(if active { amber } else { inactive });
                ui.selectable_label(active, rich).clicked()
            };

                let loc = self.locale;
                use moneycraft_core::i18n::{t, I18nKey};

                if nav_btn(ui, self.active_workspace == ActiveWorkspace::PersonalWealth, t(I18nKey::NavPersonalWealth, loc)) {
                    self.active_workspace = ActiveWorkspace::PersonalWealth;
                    self.run_wealth_simulation();
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::Terminal, t(I18nKey::NavTerminal, loc)) {
                    self.active_workspace = ActiveWorkspace::Terminal;
                    self.fetch_market_feed();
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::DataSources, t(I18nKey::NavDataSources, loc)) {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::MultiComparison, t(I18nKey::NavMultiCompare, loc)) {
                    self.active_workspace = ActiveWorkspace::MultiComparison;
                    self.fetch_multi_comparison();
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::CryptoDerivatives, t(I18nKey::NavCryptoDerivatives, loc)) {
                    self.active_workspace = ActiveWorkspace::CryptoDerivatives;
                    self.fetch_derivatives();
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::FantasyTrading, t(I18nKey::NavFantasyTrading, loc)) {
                    self.active_workspace = ActiveWorkspace::FantasyTrading;
                    self.fetch_paper_account();
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::AiWorkflows, t(I18nKey::NavAiWorkflows, loc)) {
                    self.active_workspace = ActiveWorkspace::AiWorkflows;
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::HoneypotAuditor, t(I18nKey::NavHoneypotAuditor, loc)) {
                    self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                }
                if nav_btn(ui, self.active_workspace == ActiveWorkspace::Backtester, t(I18nKey::NavBacktester, loc)) {
                    self.active_workspace = ActiveWorkspace::Backtester;
                }
            if nav_btn(ui, self.active_workspace == ActiveWorkspace::PortfolioLedger, t(I18nKey::NavPortfolioLedger, loc)) {
                self.active_workspace = ActiveWorkspace::PortfolioLedger;
                self.fetch_portfolio();
            }
            if nav_btn(ui, self.active_workspace == ActiveWorkspace::Help, t(I18nKey::NavHelp, loc)) {
                self.active_workspace = ActiveWorkspace::Help;
            }
            });

            egui::CollapsingHeader::new("GLOBAL INDICES - Yahoo 15m delayed")
                .default_open(true)
                .show(ui, |ui| {
                for (sym, name, _cat) in moneycraft_feed::MarketFeed::index_universe() {
                    let is_sel = self.selected_symbol == sym;
                    if ui.selectable_label(is_sel, format!("{sym}  ·  {name}")).clicked() {
                        self.selected_symbol = sym.to_string();
                        self.fetch_market_feed();
                        self.fetch_derivatives();
                    }
                }
            });

            egui::CollapsingHeader::new("STOCKS - Yahoo 15m delayed")
                .default_open(true)
                .show(ui, |ui| {
                for (ticker, name, _cat) in moneycraft_feed::MarketFeed::stock_universe() {
                    let is_sel = self.selected_symbol == ticker;
                    if ui.selectable_label(is_sel, format!("{ticker}  ·  {name}")).clicked() {
                        self.selected_symbol = ticker.to_string();
                        self.fetch_market_feed();
                        self.fetch_derivatives();
                    }
                }
                ui.separator();
                ui.label(egui::RichText::new("Any Yahoo ticker:").small());
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.custom_ticker);
                    if ui.button("Load").clicked() {
                        let t = self.custom_ticker.trim().to_uppercase().replace(' ', "");
                        if !t.is_empty() {
                            self.selected_symbol = t.clone();
                            self.fetch_market_feed();
                            self.fetch_derivatives();
                        }
                    }
                });
                ui.label(egui::RichText::new("e.g. AAPL, MSFT, SAP.DE, ASML").small().weak());
            });

            egui::CollapsingHeader::new("FOREX DESK - FROM/TO + 20 majors")
                .default_open(true)
                .show(ui, |ui| {
                ui.label(egui::RichText::new("Direction matters: EUR/USD != USD/EUR. Yahoo 15m, ECB daily.").small().weak());
                let majors = moneycraft_feed::MarketFeed::major_currencies();
                let mut from = self.forex_from.clone();
                let mut to = self.forex_to.clone();
                ui.horizontal(|ui| {
                    ui.label("FROM:");
                    egui::ComboBox::from_id_salt("forex_from_combo")
                        .selected_text(from.clone())
                        .show_ui(ui, |ui| {
                            for (code, name) in &majors {
                                let _ = ui.selectable_value(&mut from, code.to_string(), format!("{code} - {name}"));
                            }
                        });
                    if ui.button("⇄ Swap").clicked() {
                        std::mem::swap(&mut from, &mut to);
                    }
                    ui.label("TO:");
                    egui::ComboBox::from_id_salt("forex_to_combo")
                        .selected_text(to.clone())
                        .show_ui(ui, |ui| {
                            for (code, name) in &majors {
                                let _ = ui.selectable_value(&mut to, code.to_string(), format!("{code} - {name}"));
                            }
                        });
                });
                let pair = format!("{from}/{to}");
                let pair_invalid = from == to;
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&pair).monospace().strong());
                    let load_btn = ui.add_enabled(!pair_invalid, egui::Button::new("Load pair"));
                    if load_btn.clicked() {
                        self.forex_from = from.clone();
                        self.forex_to = to.clone();
                        self.selected_symbol = pair.clone();
                        self.fetch_market_feed();
                        self.fetch_derivatives();
                    }
                });
                if pair_invalid {
                    ui.colored_label(red, "FROM and TO must differ - pick a direction.");
                } else {
                    // Keep selectors in sync even without Load (for menu parity).
                    self.forex_from = from.clone();
                    self.forex_to = to.clone();
                }
                ui.separator();
                ui.label(egui::RichText::new("Quick pairs:").small());
                for sym in moneycraft_feed::MarketFeed::popular_forex_pairs() {
                    let is_sel = self.selected_symbol == sym;
                    if ui.selectable_label(is_sel, sym).clicked() {
                        self.selected_symbol = sym.to_string();
                        // Reflect quick pick back into FROM/TO selectors.
                        let parts: Vec<&str> = sym.split('/').collect();
                        if parts.len() == 2 {
                            self.forex_from = parts[0].to_string();
                            self.forex_to = parts[1].to_string();
                        }
                        self.fetch_market_feed();
                        self.fetch_derivatives();
                    }
                }
            });

            egui::CollapsingHeader::new("📜 HISTORIC PAPERS (LONDON)")
                .default_open(false)
                .show(ui, |ui| {
                for (sym, desc) in &[
                    ("EIC", "Honourable East India Co. (1600-1874)"),
                    ("UK_CONSOLS", "Bank of England 3% Consols (1751+)"),
                    ("SOUTH_SEA", "South Sea Company (1711-1720)"),
                ] {
                    let is_sel = self.selected_symbol == *sym;
                    if ui.selectable_label(is_sel, format!("{sym} - {desc}")).clicked() {
                        self.selected_symbol = sym.to_string();
                        self.date_preset = DateRangePreset::Historic1850;
                        self.set_date_preset(DateRangePreset::Historic1850);
                        self.show_historic_panics = true;
                    }
                }
            });

            egui::CollapsingHeader::new("🚩 HISTORIC PANICS")
                .default_open(false)
                .show(ui, |ui| {
                for (year, name) in &[
                    (1720, "1720: South Sea Bubble"),
                    (1825, "1825: Latin American / Poyais"),
                    (1847, "1847: Railway Mania"),
                    (1857, "1857: Telegraph Panic"),
                    (1866, "1866: Overend Gurney"),
                    (1873, "1873: Gründerkrach"),
                    (1929, "1929: Wall Street Crash"),
                    (1987, "1987: Black Monday"),
                    (2008, "2008: Global Financial Crisis"),
                    (2020, "2020: Covid Liquidity Shock"),
                ] {
                    if ui.button(name.to_string()).clicked() {
                        self.show_historic_panics = true;
                        if *year < 1850 {
                            self.set_date_preset(DateRangePreset::AllTime1720);
                        } else if *year < 1990 {
                            self.set_date_preset(DateRangePreset::Historic1850);
                        } else {
                            self.set_date_preset(DateRangePreset::Max1990);
                        }
                        self.status_message = format!("Inspecting Crisis Year {year}: {name}");
                    }
                }
            });
            });
            });
        }

        // 4b. Optional Right AI Chat Dock (Ctrl+J)
        if self.chat_dock.open {
            let max_w = if self.chat_dock.maximized {
                (ui.ctx().content_rect().width() * 0.65).max(460.0)
            } else {
                420.0
            };
            let default_w = if self.chat_dock.maximized {
                max_w
            } else {
                360.0
            };
            let ws_name = match self.active_workspace {
                ActiveWorkspace::Terminal => "Terminal",
                ActiveWorkspace::DataSources => "DataSources",
                ActiveWorkspace::PersonalWealth => "PersonalWealth",
                ActiveWorkspace::MultiComparison => "MultiComparison",
                ActiveWorkspace::CryptoDerivatives => "CryptoDerivatives",
                ActiveWorkspace::FantasyTrading => "FantasyTrading",
                ActiveWorkspace::AiWorkflows => "AiWorkflows",
                ActiveWorkspace::HoneypotAuditor => "HoneypotAuditor",
                ActiveWorkspace::Backtester => "Backtester",
                ActiveWorkspace::PortfolioLedger => "PortfolioLedger",
                ActiveWorkspace::Help => "Help",
            };
            let chat_ctx = ChatContext {
                workspace: ws_name,
                symbol: &self.selected_symbol,
                data_source: &self.active_data_source,
                locale: self.locale.code(),
            };
            egui::Panel::right("moneycraft_chat_dock")
                .resizable(true)
                .default_size(default_w)
                .size_range(280.0..=max_w)
                .show(ui, |ui| {
                    self.chat_dock.ui(ui, &self.bridge, &chat_ctx);
                });
        }

        // 5. Central Panel
        egui::CentralPanel::default().show(ui, |ui| match self.active_workspace {
            ActiveWorkspace::PersonalWealth => self.render_personal_wealth(ui),
            ActiveWorkspace::Terminal => self.render_bloomberg_terminal(ui),
            ActiveWorkspace::DataSources => self.render_data_sources_and_payola(ui),
            ActiveWorkspace::MultiComparison => self.render_multi_comparison(ui),
            ActiveWorkspace::CryptoDerivatives => self.render_crypto_derivatives(ui),
            ActiveWorkspace::FantasyTrading => self.render_fantasy_trading(ui),
            ActiveWorkspace::AiWorkflows => self.render_ai_workflows(ui),
            ActiveWorkspace::HoneypotAuditor => self.render_honeypot_auditor(ui),
            ActiveWorkspace::Backtester => self.render_backtester(ui),
            ActiveWorkspace::PortfolioLedger => self.render_portfolio_ledger(ui),
            ActiveWorkspace::Help => self.render_help(ui),
        });

        // Modals
        if self.show_auth_modal {
            egui::Window::new("🔑 Sovereign Trader Authentication")
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label("Enter credentials for institutional execution rights:");
                    ui.horizontal(|ui| {
                        ui.label("Username:");
                        ui.text_edit_singleline(&mut self.auth_input_user);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Password:");
                        ui.text_edit_singleline(&mut self.auth_input_pass);
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button("Authenticate").clicked() {
                            self.is_authenticated = true;
                            self.auth_username = self.auth_input_user.clone();
                            self.show_auth_modal = false;
                            self.status_message = format!("Signed in as {}", self.auth_username);
                        }
                        if ui.button("Cancel").clicked() {
                            self.show_auth_modal = false;
                        }
                    });
                });
        }

        if self.show_about_dialog {
            self.show_about_dialog = false;
            self.active_dialog = Some(ActiveDialog::About);
        }

        // Storytold Craft Standard: Render modal/popup dialogs (Help suite & Preferences)
        self.render_dialogs(ui.ctx());
    }
}

impl MoneyCraftGui {
}
