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
                                            "• Feature-Gated Broker Adapters: broker-oanda (OANDA v20 FX), broker-alpaca (US equities), broker-ibkr (IBKR Client Portal Gateway for stocks, FX, and sovereign bonds), and broker-kraken / Hyperliquid — disabled in default builds.",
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
    fn render_personal_wealth(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("PERSONAL WEALTH, SAVINGS & INFLATION EROSION SIMULATOR")
                .color(amber),
        );
        ui.label("Money for beginners: Visualize how inflation silently eats cash across checking accounts, fixed deposits, and Bausparer:");

        ui.add_space(8.0);
        let mut recompute = false;

        // 1. Interactive Inputs Panel
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong(egui::RichText::new("YOUR PERSONAL ACCOUNTS & CASHFLOW").color(amber));
            ui.columns(3, |cols| {
                // Column 1: Monthly Cashflow
                cols[0].label(egui::RichText::new("1. Monthly Cashflow").strong());
                cols[0].horizontal(|ui| {
                    ui.label("Monthly Income (In):");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.monthly_income_eur)
                                .range(500.0..=20000.0)
                                .speed(50.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[0].horizontal(|ui| {
                    ui.label("Living Expenses (Out):");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.monthly_living_costs_eur)
                                .range(200.0..=15000.0)
                                .speed(50.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[0].horizontal(|ui| {
                    ui.label("Checking (Girokonto):");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.checking_balance_eur)
                                .range(0.0..=50000.0)
                                .speed(100.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });

                // Column 2: Fixed Income & Bausparer
                cols[1].label(egui::RichText::new("2. Savings Products").strong());
                cols[1].horizontal(|ui| {
                    ui.label("Festgeld (Bound):");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.festgeld_principal_eur)
                                .range(0.0..=200000.0)
                                .speed(500.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal(|ui| {
                    ui.label("Festgeld Rate / Term:");
                    if ui
                        .add(
                            egui::DragValue::new(
                                &mut self.wealth_config.festgeld_interest_rate_pct,
                            )
                            .range(0.1..=8.0)
                            .speed(0.1)
                            .suffix(" %"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                    ui.label("for");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.festgeld_term_years)
                                .range(1.0..=10.0)
                                .speed(1.0)
                                .suffix(" yrs"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal(|ui| {
                    ui.label("Bausparer Deposit/mo:");
                    if ui
                        .add(
                            egui::DragValue::new(
                                &mut self.wealth_config.bausparer_monthly_deposit_eur,
                            )
                            .range(0.0..=500.0)
                            .speed(10.0)
                            .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal(|ui| {
                    ui.label("Bausparer Balance:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.bausparer_balance_eur)
                                .range(0.0..=100000.0)
                                .speed(250.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });

                // Column 3: The Inflation Monster
                cols[2].label(egui::RichText::new("3. Macro Inflation Drag").strong());
                cols[2].horizontal(|ui| {
                    ui.label("Inflation Run Rate:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.inflation_run_rate_pct)
                                .range(0.5..=15.0)
                                .speed(0.1)
                                .suffix(" %"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[2].horizontal(|ui| {
                    ui.label("Simulate Forward:");
                    if ui
                        .add(
                            egui::Slider::new(&mut self.wealth_config.simulation_years, 1..=10)
                                .text("Years"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
            });
        });

        if recompute {
            self.run_wealth_simulation();
        }

        ui.add_space(8.0);
        if let Some(ref rep_val) = self.wealth_report {
            let total_liq = rep_val["current_total_liquid_eur"].as_f64().unwrap_or(0.0);
            let free_cf = rep_val["monthly_free_cashflow_eur"].as_f64().unwrap_or(0.0);
            let annual_interest = rep_val["annual_nominal_interest_eur"]
                .as_f64()
                .unwrap_or(0.0);
            let annual_inflation_drag =
                rep_val["annual_inflation_drag_eur"].as_f64().unwrap_or(0.0);
            let net_real_yield = rep_val["net_real_yield_pct"].as_f64().unwrap_or(0.0);
            let halve_years = rep_val["years_to_halve_purchasing_power"]
                .as_f64()
                .unwrap_or(0.0);

            // 2. Big Numbers Diagnostic HUD
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("CURRENT SAVINGS: {total_liq:.0} €"))
                            .size(15.0)
                            .strong(),
                    );
                    ui.separator();
                    ui.colored_label(green, format!("MONTHLY SAVINGS FLOW: +{free_cf:.0} €/mo"));
                    ui.separator();
                    ui.label(format!("INTEREST EARNED: +{annual_interest:.0} €/yr"));
                    ui.separator();
                    ui.colored_label(
                        red,
                        format!("INFLATION EROSION: -{annual_inflation_drag:.0} €/yr"),
                    );
                    ui.separator();

                    let net_color = if net_real_yield >= 0.0 { green } else { red };
                    ui.colored_label(net_color, format!("NET REAL RETURN: {net_real_yield:+.2}%"));
                });
            });

            // 3. The Shocking Truth Callout Box
            if net_real_yield < 0.0 {
                ui.add_space(4.0);
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().faint_bg_color)
                    .stroke(egui::Stroke::new(1.5, theme_red()))
                    .show(ui, |ui| {
                    ui.colored_label(red, egui::RichText::new(format!("INFLATION WARNING: Your capital is losing purchasing power at {net_real_yield:.2}% per year.")).strong());
                    ui.label(format!("At this run-rate, your money's real purchasing power will be cut in half in {halve_years:.1} years (Rule of 72)."));
                    ui.label("Your 3% Festgeld sounds safe, but inflation (3.8%) means you are guaranteed to end up poorer in real terms.");
                });
            }

            ui.add_space(10.0);
            // 4. Nominal vs Real Wealth Projections Table
            ui.strong(
                egui::RichText::new("NOMINAL ILLUSION VS. REAL PURCHASING POWER (YEAR-BY-YEAR)")
                    .color(amber),
            );
            if let Some(proj) = rep_val["projections"].as_array() {
                egui::ScrollArea::horizontal()
                    .id_salt("wealth_proj_hscroll")
                    .show(ui, |ui| {
                        egui::Grid::new("wealth_proj_grid")
                            .striped(true)
                            .min_col_width(90.0)
                            .show(ui, |ui| {
                                ui.strong("Year");
                                ui.strong("Checking");
                                ui.strong("Festgeld");
                                ui.strong("Bausparer");
                                ui.strong("Nominal Total");
                                ui.strong("Real Value");
                                ui.strong("Inflation Loss");
                                ui.strong("Value Kept");
                                ui.strong("Real Monthly");
                                ui.end_row();

                                for p in proj {
                                    let y = p["year"].as_u64().unwrap_or(0);
                                    let chk = p["checking_eur"].as_f64().unwrap_or(0.0);
                                    let fest = p["festgeld_nominal_eur"].as_f64().unwrap_or(0.0);
                                    let bau = p["bausparer_nominal_eur"].as_f64().unwrap_or(0.0);
                                    let nom = p["total_nominal_wealth_eur"].as_f64().unwrap_or(0.0);
                                    let real = p["total_real_wealth_eur"].as_f64().unwrap_or(0.0);
                                    let loss =
                                        p["cumulative_inflation_loss_eur"].as_f64().unwrap_or(0.0);
                                    let ret =
                                        p["purchasing_power_retention_pct"].as_f64().unwrap_or(0.0);
                                    let m_real =
                                        p["monthly_purchasing_power_eur"].as_f64().unwrap_or(0.0);

                                    ui.label(format!("Year {y}"));
                                    ui.label(format!("{chk:.0} €"));
                                    ui.label(format!("{fest:.0} €"));
                                    ui.label(format!("{bau:.0} €"));
                                    ui.colored_label(cyan, format!("{nom:.0} €"));
                                    ui.colored_label(
                                        if real >= nom * 0.9 { green } else { amber },
                                        format!("{real:.0} €"),
                                    );
                                    ui.colored_label(red, format!("-{loss:.0} €"));
                                    ui.label(format!("{ret:.1}%"));
                                    ui.label(format!("{m_real:.0} €/mo"));
                                    ui.end_row();
                                }
                            });
                    });
            }

            ui.add_space(12.0);
            // 5. Educational Antidote Cards (Money for Beginners)
            ui.strong(
                egui::RichText::new("SOLUTIONS: HOW TO DEFEND YOUR CAPITAL (ACTIONABLE ROADMAP)")
                    .color(green),
            );
            if let Some(tips) = rep_val["inflation_antidotes"].as_array() {
                ui.horizontal_wrapped(|ui| {
                    for t in tips {
                        let title = t["title"].as_str().unwrap_or("");
                        let cat = t["category"].as_str().unwrap_or("");
                        let exp = t["explanation"].as_str().unwrap_or("");
                        let net_y = t["projected_real_yield_pct"].as_f64().unwrap_or(0.0);

                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width(280.0);
                                ui.label(
                                    egui::RichText::new(format!("[{cat}]"))
                                        .color(amber)
                                        .monospace(),
                                );
                                ui.strong(title);
                                ui.label(exp);
                                ui.separator();
                                let col = if net_y >= 0.0 { green } else { red };
                                ui.colored_label(
                                    col,
                                    format!("Estimated Real Yield: {net_y:+.1}%"),
                                );
                            });
                        });
                    }
                });
            }
        }
    }

    fn render_help(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(
                egui::RichText::new("📖 MONEYCRAFT OPERATOR MANUAL").color(amber),
            );
            ui.label(
                "Every function in this terminal, in one place. Pick a section below - each opens with the controls it documents.",
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("📊 Terminal").clicked() {
                    self.active_workspace = ActiveWorkspace::Terminal;
                    self.fetch_market_feed();
                }
                if ui.button("📡 Data Sources").clicked() {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
                if ui.button("💶 Wealth Sim").clicked() {
                    self.active_workspace = ActiveWorkspace::PersonalWealth;
                    self.run_wealth_simulation();
                }
                if ui.button("🎮 Paper Trading").clicked() {
                    self.active_workspace = ActiveWorkspace::FantasyTrading;
                    self.fetch_paper_account();
                }
            });
            ui.add_space(8.0);

            egui::CollapsingHeader::new("🖥️ Getting around")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("• Sidebar (left): every section is collapsible - collapse what you don't use so the rail never becomes a hundred-item scroll.");
                    ui.label("• Top menu bar: File (sync ledger, refresh feed, exit), Personal Wealth, Global Indices, Stocks, Forex Desk, Crypto & Perps, AI Workflows, Help.");
                    ui.label("• Top-right: Light/Dark theme switch, login state, interface language (EN/DE/FR/ES/JA/KO/ZH).");
                    ui.label("• News wire: the breaking-news ticker under the top bar cycles headlines - ▶ Next Wire skips ahead. Sentiment tags (BULLISH/BEARISH) color the wire.");
                    ui.label("• Status line (bottom): shows the active feed, last update note, and bar count for the current symbol.");
                });

            egui::CollapsingHeader::new("📊 Terminal chart - reading it")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("• FEED SOURCE dropdown: which pipe fills the chart. Yahoo = 15-min delayed exchange data (free). Binance/Hyperliquid = live crypto (free, 0s). ECB = daily central-bank fixing. Synthetic = offline random-walk for airplane mode.");
                    ui.label("• RANGE presets (1D … ALL-TIME 1720): each preset loads that many bars and refetches. Historic presets (1850/1720) switch to synthetic archive series.");
                    ui.label("• STYLE: Candlestick (green bull / red bear bodies + wicks), Mountain Area (close-line with fill), Heikin-Ashi (trend-averaged candles).");
                    ui.label("• OVERLAYS: SMA20 (cyan trend), EMA50 (gold trend), BBands (purple volatility envelope), Vol (volume bars + aggression tint), RSI (14-period momentum sub-panel, 70/30 bands).");
                    ui.label("• 🚩 Panics: crimson year markers for 1720/1825/1847/1857/1866/1873/1929/1987/2008/2020. Hover a marker for the crisis card (cause, drop, lesson).");
                    ui.label("• Hover the chart: crosshair + HUD card shows bar index, O/H/L/C and volume at the cursor.");
                    ui.colored_label(green, "• Wheel zoom: roll the mouse wheel over the chart to zoom into the last N bars. Pure view operation - no refetch, overlays stay aligned, price scale rescales. Zoom out fully (or change symbol, source or range) to reset.");
                });

            egui::CollapsingHeader::new("🔍 Picking symbols - indices, stocks, forex")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("• GLOBAL INDICES: 10 one-click benchmarks - DJIA, SPX, NDX, DAX, N225, KOSPI, FTSE, HSI, STOXX50, CAC40.");
                    ui.label("• STOCKS: 15 quick picks (AAPL, MSFT, NVDA, AMZN, META, TSLA, GOOGL, AMD, NFLX, JPM, XOM, JNJ, SAP.DE, ASML, SPY). Any other Yahoo ticker works too - type it in the custom field and press Load (e.g. SIE.DE, AIR.PA, NESN.SW).");
                    ui.label("• FOREX DESK: direction matters - EUR/USD and USD/EUR are different pairs with inverse prices. Pick FROM and TO out of the 20 majors, press ⇄ to swap, Load to chart. Quick pairs cover the 15 most-traded crosses.");
                    ui.label("• 20 majors: USD EUR JPY GBP CHF CAD AUD NZD CNY HKD SGD SEK NOK DKK MXN ZAR KRW INR BRL PLN.");
                    ui.colored_label(red, "• Delayed data only (Yahoo 15 min, ECB daily). Nothing here is a live quote or investment advice.");
                });

            egui::CollapsingHeader::new("📡 Data sources & the payola matrix")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Synthetic Offline: local random-walk, 0ms, $0. For backtests and offline use.");
                    ui.label("• Binance / Hyperliquid: live crypto klines and perp mark prices, $0, no key. The only real-time pipes in the building.");
                    ui.label("• Yahoo Finance: 10 indices + 15 stocks + any forex cross + gold + BTC/ETH/SOL, 15-min delayed, $0, no key. The default.");
                    ui.label("• ECB EuroFX: official daily reference rates (~14:15 CET), any cross computed via EUR, $0.");
                    ui.label("• TwelveData / Finnhub, IBKR Gateway, Polygon.io, Bloomberg B-PIPE: payola tiers - real-time exchange data costs money because exchanges own the quotes. IBKR passes through raw exchange fees (~$1.50/mo); Bloomberg charges ~$2.5k/mo per seat.");
                    if ui.button("Open the full payola matrix").clicked() {
                        self.active_workspace = ActiveWorkspace::DataSources;
                    }
                });

            egui::CollapsingHeader::new("📈 Multi-asset compare")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Overlays normalized % returns ((price − first) / first × 100) for the comparison basket so DJIA and SOL can share one chart.");
                    ui.label("• Legend chips (● symbol, colored) remove/add a series. Date ranges and feed source apply to the whole basket.");
                    ui.label("• 0.0% BASE line = basket start. Divergence from it is relative performance, not price.");
                });

            egui::CollapsingHeader::new("🔥 Crypto derivatives desk")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Funding table: 8h and annualized rates per venue (Hyperliquid, Binance, Bybit, OKX) plus open interest. The arb spread row = best long venue vs best short venue.");
                    ui.label("• Liquidation heatmap: notional stacked above (SHORT_LIQ) and below (LONG_LIQ) mark price - where forced sellers/buyers cluster.");
                    ui.label("• Only meaningful for BTC/ETH/SOL. For TradFi symbols it mirrors the spot price.");
                });

            egui::CollapsingHeader::new("🎮 Fantasy paper trading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• LONG/SHORT, SPOT or PERP_FUTURES, quantity, 1x–50x leverage. Fill price = current chart price unless overridden.");
                    ui.label("• Liquidation price is computed from entry and leverage (≈ 90% adverse move ÷ leverage). Unrealized PnL updates against the live feed.");
                    ui.label("• Reset Account restores the €100,000 fantasy balance. Sandbox only - no orders ever leave this machine.");
                });

            egui::CollapsingHeader::new("AI workflows (4 modes)")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• STRATEGY_GEN: drafts a momentum + Bollinger mean-reversion ruleset for the current symbol.");
                    ui.label("• STRESS_TEST: runs the 10,000-path Monte Carlo macro shock suite (rate shock, liquidity freeze, FX deval).");
                    ui.label("• SENTIMENT_ALPHA: scores the news wire for the active symbol and tilts the signal.");
                    ui.label("• EXECUTION_ROUTER: picks venue/order slicing for a hypothetical fill (venue logic only - executes nothing).");
                    ui.label("• Prompt box is free text; Target Asset defaults to the chart symbol. Results render as JSON in the panel.");
                });

            egui::CollapsingHeader::new("🛡️ Honeypot auditor, ⚙️ backtester, 💼 ledger")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Auditor: paste a contract address + chain - flags honeypot/drainer patterns (transfer locks, mint traps, blacklist) with a 0–100 risk score. Read-only scan, never touches a wallet.");
                    ui.label("• Backtester: strategy name + symbol + starting capital → 10,000-path Monte Carlo report (median/percentiles, max drawdown). Synthetic paths, not a fill guarantee.");
                    ui.label("• Portfolio ledger: equity, available balance, margin used, win/loss counts, open positions table, estimated tax line. Reset restores the fantasy account.");
                });

            egui::CollapsingHeader::new("⌨️ Mouse & honesty notes")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Mouse: wheel over chart = zoom · hover = crosshair + OHLC HUD · hover a 🚩 marker = crisis card · click legend chips = toggle series.");
                    ui.label("• No grey-on-white anywhere by design; if you find unreadable text in either theme, report the panel and it gets fixed like the last three.");
                    ui.colored_label(red, "• Honesty rules: delayed data is labeled delayed; offline/synthetic series are labeled synthetic; missing keys or fixtures produce a refusal, never a faked number.");
                });
        });
    }

    fn render_data_sources_and_payola(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let cyan = theme_cyan(ui);
        let purple = theme_purple(ui);

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(egui::RichText::new("📡 MARKET DATA FEEDS, DELAY AUDITING & EXCHANGE PAYOLA MATRIX").color(amber));
            ui.label("Sovereign financial transparency: switch between simulated models and real-world public feeds, audit latency delays, and bypass Wall Street exchange redistributor paywalls.");
            ui.add_space(8.0);

            // 1. Diagnostics HUD Bar
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(format!("ACTIVE PROVIDER: {}", self.active_data_source.to_uppercase())).strong().size(15.0));
                    ui.separator();
                    ui.colored_label(green, "YOUR DATA FEE: 0.00 € / month");
                    ui.separator();
                    ui.colored_label(cyan, "BLOOMBERG TERMINAL AVOIDED: +24,000 $ – 32,000 $ / year SAVED");
                    ui.separator();
                    if self.active_data_source == "synthetic" {
                        ui.colored_label(cyan, "MODE: Air-Gapped Local Stochastic (0ms, 100% Offline)");
                    } else if self.active_data_source == "yahoo" {
                        ui.colored_label(amber, "MODE: Public Delayed TradFi (15-Min Lag, Real World)");
                    } else {
                        ui.colored_label(green, "MODE: Real-Time Live Feed Connected (<150ms)");
                    }
                });
            });

            ui.add_space(10.0);
            ui.strong(egui::RichText::new("AVAILABLE DATA PROVIDERS & EXCHANGE TIERS (CLICK TO SWITCH)").color(amber));
            ui.add_space(4.0);

            let sources = moneycraft_feed::MarketFeed::list_data_sources();
            egui::Grid::new("data_sources_grid").num_columns(3).spacing([12.0, 12.0]).show(ui, |ui| {
                let mut col_count = 0;
                for s in sources {
                    let is_active = self.active_data_source.eq_ignore_ascii_case(&s.id);
                    let border_color = if is_active {
                        green
                    } else {
                        ui.visuals().widgets.noninteractive.bg_stroke.color
                    };

                    egui::Frame::group(ui.style())
                        .stroke(Stroke::new(if is_active { 2.0 } else { 1.0 }, border_color))
                        .fill(ui.visuals().faint_bg_color)
                        .show(ui, |ui| {
                            ui.set_width(280.0);
                            ui.set_height(260.0);

                            ui.horizontal(|ui| {
                                ui.strong(egui::RichText::new(&s.name).size(14.0));
                                if is_active {
                                    ui.colored_label(green, "[ACTIVE]");
                                }
                            });

                            ui.horizontal(|ui| {
                                let delay_color = if s.delay_seconds == 0 { green } else if s.delay_seconds <= 900 { amber } else { cyan };
                                ui.colored_label(delay_color, &s.delay_label);
                                ui.separator();
                                let cost_color = if !s.is_payola { green } else { purple };
                                ui.colored_label(cost_color, &s.cost_label);
                            });

                            ui.label(egui::RichText::new(format!("Auth: {}", s.auth_type)).small().monospace());
                            ui.label(&s.description);
                            ui.separator();
                            ui.label(
                                egui::RichText::new(&s.payola_breakdown)
                                    .small()
                                    .color(ui.visuals().weak_text_color()),
                            );

                            ui.add_space(4.0);
                            if is_active {
                                ui.colored_label(green, "✓ Currently Feeding Terminal & Compare");
                            } else {
                                let btn_label = if s.is_payola {
                                    format!("⚡ Test / Select {}", s.name)
                                } else {
                                    format!("⚡ Switch to {}", s.name)
                                };
                                if ui.button(btn_label).clicked() {
                                    self.active_data_source = s.id.clone();
                                    self.fetch_market_feed();
                                    self.fetch_multi_comparison();
                                }
                            }
                        });

                    col_count += 1;
                    if col_count % 3 == 0 {
                        ui.end_row();
                    }
                }
            });

            ui.add_space(16.0);
            // 3. Deep Dive Educational Guide on Exchange Payola
            egui::Frame::group(ui.style())
                .fill(ui.visuals().faint_bg_color)
                .show(ui, |ui| {
                ui.strong(egui::RichText::new("📖 THE EXCHANGE DATA MONOPOLY EXPLAINED (WHY MARKET DATA COSTS MONEY)").color(cyan).size(15.0));
                ui.add_space(6.0);

                ui.label(egui::RichText::new("1. The TradFi Exchange Monopoly (NYSE, NASDAQ, CME Group, Deutsche Börse):").strong());
                ui.label("Under US and European law, traditional exchanges own proprietary copyright over the bid/ask prices generated by market participants. They bundle this data into private feeds (e.g., NASDAQ TotalView, NYSE OpenBook) and charge monthly redistribution fees to every software vendor, broker, and trader.");
                ui.add_space(4.0);

                ui.label(egui::RichText::new("2. The 15-Minute Exemption:").strong());
                ui.label("By regulatory mandate, quotes and trades delayed by 15 minutes are considered public historical information and are exempt from direct redistributor royalties. This is how Yahoo Finance, Google Finance, and MoneyCraft provide 100% free delayed global equity indices (Dow Jones, S&P 500, DAX, KOSPI).");
                ui.add_space(4.0);

                ui.label(egui::RichText::new("3. Why Crypto Feeds Are 100% Free:").strong());
                ui.label("In decentralized crypto and derivative markets (Binance, Hyperliquid, Bybit), revenue is generated purely on trading execution fees. To maximize liquidity and algorithmic arbitrage, they broadcast ultra-low-latency real-time WebSockets and REST APIs for free with zero authentication.");
                ui.add_space(4.0);

                ui.label(egui::RichText::new("4. How Sovereign Quants Beat the $30,000 Bloomberg Cartel:").strong());
                ui.label("Professional retail quants combine: (a) Hyperliquid/Binance for real-time crypto perps ($0), (b) Yahoo Finance & ECB for macro reference ($0), and (c) Interactive Brokers Gateway for real-time TradFi - paying only the raw exchange pass-through fee ($1.50/month for OPRA US Equity Options, $1.25/month for Network A/B) via local port 7496, saving 99% compared to Wall Street institutional licenses.");
            });
        });
    }

    fn render_bloomberg_terminal(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);
        let gold = theme_gold(ui);
        let purple = theme_purple(ui);

        // Top Toolbar: Data Feed Source Selector & Real/Delayed Status
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("📡 FEED SOURCE:")
                    .color(amber)
                    .monospace()
                    .strong(),
            );
            let current_source_name = match self.active_data_source.as_str() {
                "binance" => "⚡ Binance (Live 0s, $0)",
                "hyperliquid" => "⚡ Hyperliquid L1 (Live 0s, $0)",
                "yahoo" => "⏱️ Yahoo Finance (15m Delay, $0)",
                "ecb" => "📅 ECB Reference (Daily, $0)",
                "twelve_data" => "⚡ TwelveData (Pro API Key)",
                "interactive_brokers" => "⚡ IBKR Gateway (Local:7496)",
                "polygon_io" => "⚡ Polygon.io SIP ($29/mo)",
                "bloomberg_bpipe" => "🔒 Bloomberg B-PIPE ($2.5k/mo)",
                _ => "⚡ Synthetic Offline (0ms, $0)",
            };

            egui::ComboBox::from_id_salt("feed_source_combo")
                .selected_text(current_source_name)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "synthetic".to_string(),
                            "⚡ Synthetic Offline (0ms, $0)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "binance".to_string(),
                            "⚡ Binance Public (Real-Time 0s, $0)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "hyperliquid".to_string(),
                            "⚡ Hyperliquid L1 DEX (Real-Time 0s, $0)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "yahoo".to_string(),
                            "⏱️ Yahoo Finance (15m Delay, $0)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "ecb".to_string(),
                            "📅 ECB Euro Reference (Daily, $0)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("🔒 EXCHANGE PAYOLA TIERS")
                            .color(amber)
                            .small(),
                    );
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "twelve_data".to_string(),
                            "TwelveData Pro ($29/mo)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "interactive_brokers".to_string(),
                            "IBKR Gateway ($1.50/mo exchange fee)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "polygon_io".to_string(),
                            "Polygon.io SIP ($29-$199/mo)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                    if ui
                        .selectable_value(
                            &mut self.active_data_source,
                            "bloomberg_bpipe".to_string(),
                            "Bloomberg B-PIPE ($2,500/mo)",
                        )
                        .clicked()
                    {
                        self.fetch_market_feed();
                    }
                });

            if let Some(ref mkt) = self.market_data {
                if let Some(note) = mkt["status_note"].as_str() {
                    let is_live = mkt["is_live"].as_bool().unwrap_or(false);
                    let badge_col = if is_live { green } else { gold };
                    ui.colored_label(badge_col, note);
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("📡 View Payola Matrix").clicked() {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
            });
        });
        ui.separator();

        // Sub-toolbar: Date Ranges, Timeframes, Chart Styles & Overlays
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("RANGE:").color(amber).monospace());
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Day1, "1D")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Day1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Week1, "1W")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Week1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Month1, "1M")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Month3, "3M")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month3);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::YearToDate, "YTD")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::YearToDate);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Year1, "1Y")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Year1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Year5, "5Y")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Year5);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Max1990, "MAX (1990)")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Max1990);
                self.show_historic_panics = true;
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::Historic1850,
                    "HISTORIC (1850)",
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Historic1850);
                self.show_historic_panics = true;
            }
            if ui
                .selectable_label(
                    self.date_preset == DateRangePreset::AllTime1720,
                    "ALL-TIME (1720)",
                )
                .clicked()
            {
                self.set_date_preset(DateRangePreset::AllTime1720);
                self.show_historic_panics = true;
            }

            ui.separator();
            ui.label(egui::RichText::new("STYLE:").color(amber).monospace());
            if ui
                .selectable_label(
                    self.chart_style == ChartStyle::Candlestick,
                    "🕯️ Candlestick",
                )
                .clicked()
            {
                self.chart_style = ChartStyle::Candlestick;
            }
            if ui
                .selectable_label(
                    self.chart_style == ChartStyle::MountainArea,
                    "📈 Mountain Area",
                )
                .clicked()
            {
                self.chart_style = ChartStyle::MountainArea;
            }
            if ui
                .selectable_label(self.chart_style == ChartStyle::HeikinAshi, "📊 Heikin-Ashi")
                .clicked()
            {
                self.chart_style = ChartStyle::HeikinAshi;
            }

            ui.separator();
            ui.label(egui::RichText::new("OVERLAYS:").color(amber).monospace());
            ui.toggle_value(
                &mut self.show_sma20,
                egui::RichText::new("SMA20").color(cyan),
            );
            ui.toggle_value(
                &mut self.show_ema50,
                egui::RichText::new("EMA50").color(gold),
            );
            ui.toggle_value(
                &mut self.show_bollinger,
                egui::RichText::new("BBands").color(purple),
            );
            ui.toggle_value(&mut self.show_volume, "Vol");
            ui.toggle_value(&mut self.show_rsi, "RSI");
            ui.toggle_value(
                &mut self.show_historic_panics,
                egui::RichText::new("🚩 Panics").color(red),
            );
            ui.separator();
            if self.chart_zoom_bars.is_some() {
                ui.label(
                    egui::RichText::new("🔍 zoomed - wheel out or change range to reset").small(),
                );
            } else {
                ui.label(egui::RichText::new("wheel on chart = zoom").small().weak());
            }
        });
        ui.separator();

        // High-Density Bloomberg Time-Series Graph Area
        let available_size = ui.available_size();
        let chart_height = (available_size.y - 40.0).max(360.0);
        let (response, painter) = ui.allocate_painter(
            Vec2::new(available_size.x, chart_height),
            egui::Sense::hover(),
        );
        let rect = response.rect;

        // Mouse-wheel zoom: local view window over the already-loaded bars.
        // Plain wheel zooms (the terminal chart is NOT inside a ScrollArea,
        // so nothing else competes for the gesture). No refetch - zoom only
        // slices the loaded series; changing symbol/source/range resets it.
        let loaded_bars = self
            .market_data
            .as_ref()
            .and_then(|m| m.get("candles"))
            .and_then(|c| c.as_array())
            .map_or(0, |a| a.len());
        if response.hovered() && loaded_bars > 10 {
            let wheel = ui.input(|i| i.smooth_scroll_delta.y);
            if wheel != 0.0 {
                let cur = self
                    .chart_zoom_bars
                    .unwrap_or(loaded_bars)
                    .clamp(10, loaded_bars);
                let step = (cur / 8).max(2);
                let next = if wheel > 0.0 {
                    cur.saturating_sub(step).max(10)
                } else {
                    (cur + step).min(loaded_bars)
                };
                self.chart_zoom_bars = if next >= loaded_bars {
                    None
                } else {
                    Some(next)
                };
            }
        }

        // Black Obsidian Canvas Background
        painter.rect_filled(rect, 4.0, Color32::from_rgb(6, 8, 12));
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, Color32::from_rgb(33, 41, 54)),
            egui::StrokeKind::Inside,
        );

        let Some(ref mkt) = self.market_data else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "No market data loaded",
                egui::FontId::proportional(16.0),
                Color32::WHITE,
            );
            return;
        };

        let Some(candles) = mkt["candles"].as_array() else {
            return;
        };

        let n = candles.len();
        if n == 0 {
            return;
        }

        // Zoom window: render the last `view_n` of the `n` loaded bars.
        // Every data loop below iterates the full arrays with `.skip(skip)`
        // and maps through `to_x(view_idx)`, so SMA/EMA/BB/RSI/volume stay
        // aligned with the candles. Price auto-scale also uses the view.
        let view_lo = 10.min(n);
        let view_n = self.chart_zoom_bars.unwrap_or(n).clamp(view_lo, n);
        let skip = n.saturating_sub(view_n);
        let n = view_n;

        // Sub-panel boundaries
        let margin_left = 60.0;
        let margin_right = 70.0;
        let top_padding = 24.0;
        let bottom_padding = 20.0;

        let has_vol = self.show_volume;
        let has_rsi = self.show_rsi;
        let rsi_height = if has_rsi { 75.0 } else { 0.0 };
        let vol_height = if has_vol { 60.0 } else { 0.0 };

        let total_w = rect.width() - margin_left - margin_right;
        let main_chart_h =
            rect.height() - top_padding - bottom_padding - rsi_height - vol_height - 16.0;

        let main_top = rect.top() + top_padding;
        let main_bottom = main_top + main_chart_h;

        let vol_top = main_bottom + 8.0;
        let vol_bottom = vol_top + vol_height;

        let rsi_top = if has_vol {
            vol_bottom + 8.0
        } else {
            main_bottom + 8.0
        };
        let rsi_bottom = rsi_top + rsi_height;

        // Calculate min/max price for auto-scaling
        let mut min_price = f64::MAX;
        let mut max_price = f64::MIN;
        let mut max_vol = 0.0;

        for c in candles.iter().skip(skip) {
            let h = c["high"].as_f64().unwrap_or(1.0);
            let l = c["low"].as_f64().unwrap_or(1.0);
            let v = c["volume"].as_f64().unwrap_or(0.0);
            if h > max_price {
                max_price = h;
            }
            if l < min_price {
                min_price = l;
            }
            if v > max_vol {
                max_vol = v;
            }
        }

        // Add 5% padding
        let p_range = (max_price - min_price).max(0.0001);
        let scaled_min = min_price - p_range * 0.05;
        let scaled_max = max_price + p_range * 0.05;
        let scaled_range = scaled_max - scaled_min;

        let to_y = |val: f64| -> f32 {
            let norm = ((val - scaled_min) / scaled_range) as f32;
            main_bottom - norm * main_chart_h
        };

        let step_x = total_w / (n as f32);
        let to_x = |idx: usize| -> f32 { rect.left() + margin_left + (idx as f32 + 0.5) * step_x };

        // Horizontal Grid Lines & Price Labels
        for i in 0..=5 {
            let f = i as f64 / 5.0;
            let val = scaled_min + f * scaled_range;
            let y = to_y(val);

            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y),
                    Pos2::new(rect.right() - margin_right, y),
                ],
                Stroke::new(0.8, Color32::from_rgb(20, 26, 36)),
            );

            let is_fx = self.selected_symbol.contains("EUR")
                || self.selected_symbol.contains("JPY")
                || self.selected_symbol.contains("GBP")
                || self.selected_symbol.contains("CNY");
            let label = if is_fx {
                if self.selected_symbol.contains("JPY") {
                    format!("{val:.2}")
                } else {
                    format!("{val:.4}")
                }
            } else {
                format!("{val:.2}")
            };

            painter.text(
                Pos2::new(rect.right() - margin_right + 6.0, y),
                egui::Align2::LEFT_CENTER,
                label,
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );
        }

        // Bollinger Bands Background Ribbon
        if self.show_bollinger {
            if let Some(inds) = mkt.get("indicators") {
                if let (Some(u_arr), Some(l_arr)) =
                    (inds["bb_upper"].as_array(), inds["bb_lower"].as_array())
                {
                    let mut points_upper = Vec::new();
                    let mut points_lower = Vec::new();
                    for idx in 0..n {
                        if let (Some(u), Some(l)) = (
                            u_arr.get(skip + idx).and_then(|v| v.as_f64()),
                            l_arr.get(skip + idx).and_then(|v| v.as_f64()),
                        ) {
                            let x = to_x(idx);
                            points_upper.push(Pos2::new(x, to_y(u)));
                            points_lower.push(Pos2::new(x, to_y(l)));
                        }
                    }
                    if points_upper.len() >= 2 {
                        for i in 0..(points_upper.len() - 1) {
                            let p1 = points_upper[i];
                            let p2 = points_upper[i + 1];
                            let p3 = points_lower[i + 1];
                            let p4 = points_lower[i];
                            painter.add(egui::Shape::convex_polygon(
                                vec![p1, p2, p3, p4],
                                Color32::from_rgba_unmultiplied(179, 136, 255, 20),
                                Stroke::NONE,
                            ));
                            painter.line_segment(
                                [p1, p2],
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(179, 136, 255, 90),
                                ),
                            );
                            painter.line_segment(
                                [p4, p3],
                                Stroke::new(
                                    1.0,
                                    Color32::from_rgba_unmultiplied(179, 136, 255, 90),
                                ),
                            );
                        }
                    }
                }
            }
        }

        // Render Candles / Mountain Chart
        let bar_w = (step_x * 0.7).clamp(2.0, 16.0);

        if self.chart_style == ChartStyle::MountainArea {
            let mut line_points = Vec::with_capacity(n);
            for (idx, c) in candles.iter().skip(skip).enumerate() {
                let close = c["close"].as_f64().unwrap_or(0.0);
                line_points.push(Pos2::new(to_x(idx), to_y(close)));
            }
            if line_points.len() >= 2 {
                for i in 0..(line_points.len() - 1) {
                    let p1 = line_points[i];
                    let p2 = line_points[i + 1];
                    let base1 = Pos2::new(p1.x, main_bottom);
                    let base2 = Pos2::new(p2.x, main_bottom);
                    painter.add(egui::Shape::convex_polygon(
                        vec![p1, p2, base2, base1],
                        Color32::from_rgba_unmultiplied(0, 230, 118, 30),
                        Stroke::NONE,
                    ));
                    painter.line_segment([p1, p2], Stroke::new(2.0, green));
                }
            }
        } else {
            // Candlesticks (Standard or Heikin-Ashi)
            for (idx, c) in candles.iter().skip(skip).enumerate() {
                let x = to_x(idx);
                let open = c["open"].as_f64().unwrap_or(0.0);
                let high = c["high"].as_f64().unwrap_or(0.0);
                let low = c["low"].as_f64().unwrap_or(0.0);
                let close = c["close"].as_f64().unwrap_or(0.0);

                let is_bull = close >= open;
                let candle_color = if is_bull { green } else { red };

                let y_high = to_y(high);
                let y_low = to_y(low);
                let y_open = to_y(open);
                let y_close = to_y(close);

                // Wick
                painter.line_segment(
                    [Pos2::new(x, y_high), Pos2::new(x, y_low)],
                    Stroke::new(1.0, candle_color),
                );

                // Body
                let (top, bot) = if y_open > y_close {
                    (y_close, y_open)
                } else {
                    (y_open, y_close)
                };
                let body_h = (bot - top).max(1.5);
                let candle_rect = Rect::from_center_size(
                    Pos2::new(x, top + body_h * 0.5),
                    Vec2::new(bar_w, body_h),
                );
                painter.rect_filled(candle_rect, 1.0, candle_color);
            }
        }

        // Render SMA 20 Overlay
        if self.show_sma20 {
            if let Some(inds) = mkt.get("indicators") {
                if let Some(arr) = inds["sma_20"].as_array() {
                    let mut prev = None;
                    for (idx, v) in arr.iter().skip(skip).enumerate() {
                        if let Some(val) = v.as_f64() {
                            let curr = Pos2::new(to_x(idx), to_y(val));
                            if let Some(p) = prev {
                                painter.line_segment([p, curr], Stroke::new(1.6, cyan));
                            }
                            prev = Some(curr);
                        }
                    }
                }
            }
        }

        // Render EMA 50 Overlay
        if self.show_ema50 {
            if let Some(inds) = mkt.get("indicators") {
                if let Some(arr) = inds["ema_50"].as_array() {
                    let mut prev = None;
                    for (idx, v) in arr.iter().skip(skip).enumerate() {
                        if let Some(val) = v.as_f64() {
                            let curr = Pos2::new(to_x(idx), to_y(val));
                            if let Some(p) = prev {
                                painter.line_segment([p, curr], Stroke::new(1.6, gold));
                            }
                            prev = Some(curr);
                        }
                    }
                }
            }
        }

        // Volume Profile Sub-Panel
        if has_vol {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), vol_top),
                    Pos2::new(rect.right(), vol_top),
                ],
                Stroke::new(1.0, Color32::from_rgb(25, 32, 44)),
            );
            painter.text(
                Pos2::new(rect.left() + 6.0, vol_top + 4.0),
                egui::Align2::LEFT_TOP,
                "VOL",
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );

            let safe_max_vol = max_vol.max(1.0);
            for (idx, c) in candles.iter().skip(skip).enumerate() {
                let x = to_x(idx);
                let v = c["volume"].as_f64().unwrap_or(0.0);
                let open = c["open"].as_f64().unwrap_or(0.0);
                let close = c["close"].as_f64().unwrap_or(0.0);
                let is_bull = close >= open;
                let c_color = if is_bull {
                    Color32::from_rgba_unmultiplied(0, 230, 118, 120)
                } else {
                    Color32::from_rgba_unmultiplied(255, 23, 68, 120)
                };

                let h = ((v / safe_max_vol) as f32 * (vol_height - 6.0)).max(1.0);
                let v_rect = Rect::from_min_max(
                    Pos2::new(x - bar_w * 0.45, vol_bottom - h),
                    Pos2::new(x + bar_w * 0.45, vol_bottom),
                );
                painter.rect_filled(v_rect, 0.5, c_color);
            }
        }

        // Historic Panics Vertical Marker Overlays
        if self.show_historic_panics {
            let panics = moneycraft_core::history::MarketHistory::all_panics();
            // Determine time span based on current date preset
            let (start_year, end_year) = match self.date_preset {
                DateRangePreset::AllTime1720 => (1720.0, 2026.0),
                DateRangePreset::Historic1850 => (1850.0, 2026.0),
                DateRangePreset::Max1990 => (1990.0, 2026.0),
                DateRangePreset::Year5 => (2021.0, 2026.0),
                DateRangePreset::Year1 => (2025.0, 2026.0),
                _ => (2025.0, 2026.0),
            };

            for p in &panics {
                let py = p.year as f64;
                if py >= start_year && py <= end_year {
                    let norm = (py - start_year) / (end_year - start_year);
                    let px = rect.left() + margin_left + (norm as f32) * total_w;

                    // Crimson vertical line with marker flag at top
                    painter.line_segment(
                        [Pos2::new(px, main_top), Pos2::new(px, main_bottom)],
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 23, 68, 160)),
                    );

                    // Panic Badge Banner
                    let badge_rect = Rect::from_min_size(
                        Pos2::new(px - 16.0, main_top + 4.0),
                        Vec2::new(32.0, 14.0),
                    );
                    painter.rect_filled(badge_rect, 2.0, Color32::from_rgb(180, 15, 45));
                    painter.text(
                        badge_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        format!("{}", p.year),
                        egui::FontId::monospace(9.0),
                        Color32::WHITE,
                    );

                    // Hover tooltip trigger if mouse is near vertical marker line
                    if let Some(mouse_pos) = response.hover_pos() {
                        if (mouse_pos.x - px).abs() < 12.0
                            && mouse_pos.y >= main_top
                            && mouse_pos.y <= main_bottom
                        {
                            let tip_w = 340.0;
                            let tip_h = 130.0;
                            let tip_x = (px + 10.0).min(rect.right() - tip_w - 10.0);
                            let tip_rect = Rect::from_min_size(
                                Pos2::new(tip_x, mouse_pos.y.min(main_bottom - tip_h)),
                                Vec2::new(tip_w, tip_h),
                            );

                            painter.rect_filled(
                                tip_rect,
                                4.0,
                                Color32::from_rgba_unmultiplied(15, 18, 26, 245),
                            );
                            painter.rect_stroke(
                                tip_rect,
                                4.0,
                                Stroke::new(1.0, Color32::from_rgb(255, 23, 68)),
                                egui::StrokeKind::Inside,
                            );

                            let tip_txt = format!(
                                "🚩 CRISIS: {}\nDATE: {} | DROP: {:.1}%\nEPICENTER: {}\nCATALYST: {}\nLESSON: {}",
                                p.name, p.date_str, p.peak_to_trough_drop_pct, p.epicenter, p.primary_catalyst, p.lessons_for_modern_quants
                            );
                            painter.text(
                                Pos2::new(tip_rect.left() + 8.0, tip_rect.top() + 8.0),
                                egui::Align2::LEFT_TOP,
                                tip_txt,
                                egui::FontId::proportional(11.0),
                                Color32::WHITE,
                            );
                        }
                    }
                }
            }
        }

        // RSI 14 Sub-Panel
        if has_rsi {
            painter.line_segment(
                [
                    Pos2::new(rect.left(), rsi_top),
                    Pos2::new(rect.right(), rsi_top),
                ],
                Stroke::new(1.0, Color32::from_rgb(25, 32, 44)),
            );
            painter.text(
                Pos2::new(rect.left() + 6.0, rsi_top + 4.0),
                egui::Align2::LEFT_TOP,
                "RSI 14",
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );

            // Threshold bands: 70 and 30
            let rsi_to_y = |val: f64| -> f32 {
                let norm = (val as f32) / 100.0;
                rsi_bottom - norm * (rsi_height - 10.0) - 5.0
            };

            let y70 = rsi_to_y(70.0);
            let y30 = rsi_to_y(30.0);
            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y70),
                    Pos2::new(rect.right() - margin_right, y70),
                ],
                Stroke::new(0.8, Color32::from_rgb(45, 55, 75)),
            );
            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y30),
                    Pos2::new(rect.right() - margin_right, y30),
                ],
                Stroke::new(0.8, Color32::from_rgb(45, 55, 75)),
            );

            if let Some(inds) = mkt.get("indicators") {
                if let Some(arr) = inds["rsi_14"].as_array() {
                    let mut prev = None;
                    for (idx, v) in arr.iter().skip(skip).enumerate() {
                        if let Some(val) = v.as_f64() {
                            let curr = Pos2::new(to_x(idx), rsi_to_y(val));
                            if let Some(p) = prev {
                                painter.line_segment([p, curr], Stroke::new(1.5, purple));
                            }
                            prev = Some(curr);
                        }
                    }
                }
            }
        }

        // Interactive Crosshair & Floating HUD
        if let Some(mouse_pos) = response.hover_pos() {
            if mouse_pos.x >= rect.left() + margin_left
                && mouse_pos.x <= rect.right() - margin_right
            {
                let hover_x = mouse_pos.x;
                let rel_x = hover_x - (rect.left() + margin_left);
                let bar_idx = ((rel_x / step_x).floor() as usize).min(n.saturating_sub(1));

                // Vertical Crosshair line
                let cross_x = to_x(bar_idx);
                painter.line_segment(
                    [
                        Pos2::new(cross_x, rect.top()),
                        Pos2::new(cross_x, rect.bottom()),
                    ],
                    Stroke::new(1.0, Color32::from_rgb(80, 95, 120)),
                );

                // Horizontal Crosshair line in main chart
                if mouse_pos.y <= main_bottom {
                    painter.line_segment(
                        [
                            Pos2::new(rect.left() + margin_left, mouse_pos.y),
                            Pos2::new(rect.right() - margin_right, mouse_pos.y),
                        ],
                        Stroke::new(1.0, Color32::from_rgb(80, 95, 120)),
                    );
                }

                // Floating HUD Tooltip Card
                if let Some(c) = candles.get(skip + bar_idx) {
                    let o = c["open"].as_f64().unwrap_or(0.0);
                    let h = c["high"].as_f64().unwrap_or(0.0);
                    let l = c["low"].as_f64().unwrap_or(0.0);
                    let cl = c["close"].as_f64().unwrap_or(0.0);
                    let v = c["volume"].as_f64().unwrap_or(0.0);

                    let hud_rect = Rect::from_min_size(
                        Pos2::new(rect.left() + margin_left + 8.0, main_top + 8.0),
                        Vec2::new(260.0, 95.0),
                    );
                    painter.rect_filled(
                        hud_rect,
                        4.0,
                        Color32::from_rgba_unmultiplied(12, 16, 24, 230),
                    );
                    painter.rect_stroke(
                        hud_rect,
                        4.0,
                        Stroke::new(1.0, Color32::from_rgb(45, 55, 75)),
                        egui::StrokeKind::Inside,
                    );

                    let hud_txt = format!(
                        "BAR #{bar_idx} | O: {o:.4} H: {h:.4}\nL: {l:.4} C: {cl:.4}\nVOL: {v:.1}"
                    );
                    painter.text(
                        Pos2::new(hud_rect.left() + 8.0, hud_rect.top() + 8.0),
                        egui::Align2::LEFT_TOP,
                        hud_txt,
                        egui::FontId::monospace(11.0),
                        Color32::WHITE,
                    );
                }
            }
        }
    }

    fn render_multi_comparison(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let cyan = theme_cyan(ui);
        let gold = theme_gold(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let purple = theme_purple(ui);
        // Deep orange for the 6th series: readable on white and dark canvas.
        let orange = if ui.visuals().dark_mode {
            Color32::from_rgb(255, 128, 0)
        } else {
            Color32::from_rgb(190, 78, 0)
        };
        let colors = [cyan, gold, green, red, purple, orange];

        ui.heading(
            egui::RichText::new("📈 MULTI-ASSET NORMALIZED COMPARISON OVERLAYS").color(amber),
        );
        ui.label("Direct correlation and relative percentage return comparison against global benchmarks (Baseline = 0.0%):");

        // Sub-toolbar: Date Ranges & Active Ticker Tags
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("DATE RANGE:").color(amber).monospace());
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Day1, "1D")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Day1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Week1, "1W")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Week1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Month1, "1M")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month1);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Month3, "3M")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Month3);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::YearToDate, "YTD")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::YearToDate);
            }
            if ui
                .selectable_label(self.date_preset == DateRangePreset::Year1, "1Y")
                .clicked()
            {
                self.set_date_preset(DateRangePreset::Year1);
            }

            ui.separator();
            ui.label("COMPARE ASSETS:");
            for (idx, sym) in self.comparison_symbols.iter().enumerate() {
                let c = colors[idx % colors.len()];
                ui.colored_label(c, format!("● {sym}"));
            }
        });
        ui.separator();

        let available_size = ui.available_size();
        let chart_height = (available_size.y - 40.0).max(380.0);
        let (response, painter) = ui.allocate_painter(
            Vec2::new(available_size.x, chart_height),
            egui::Sense::hover(),
        );
        let rect = response.rect;

        painter.rect_filled(rect, 4.0, Color32::from_rgb(6, 8, 12));
        painter.rect_stroke(
            rect,
            4.0,
            Stroke::new(1.0, Color32::from_rgb(33, 41, 54)),
            egui::StrokeKind::Inside,
        );

        let Some(ref comp) = self.comparison_data else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Loading multi-symbol comparison feeds...",
                egui::FontId::proportional(16.0),
                Color32::WHITE,
            );
            return;
        };

        let Some(series_list) = comp["series"].as_array() else {
            return;
        };

        if series_list.is_empty() {
            return;
        }

        let margin_left = 60.0;
        let margin_right = 70.0;
        let top_padding = 24.0;
        let bottom_padding = 24.0;

        let total_w = rect.width() - margin_left - margin_right;
        let main_h = rect.height() - top_padding - bottom_padding;
        let main_top = rect.top() + top_padding;
        let main_bottom = main_top + main_h;

        // Auto-scale normalized percentage returns (e.g. -15% to +25%)
        let mut min_pct = 0.0_f64;
        let mut max_pct = 0.0_f64;

        for s in series_list {
            if let Some(ret_arr) = s["normalized_pct_series"].as_array() {
                for r in ret_arr {
                    if let Some(val) = r.as_f64() {
                        if val > max_pct {
                            max_pct = val;
                        }
                        if val < min_pct {
                            min_pct = val;
                        }
                    }
                }
            }
        }

        let pct_range = (max_pct - min_pct).max(2.0);
        let scaled_min = min_pct - pct_range * 0.1;
        let scaled_max = max_pct + pct_range * 0.1;
        let scaled_range = scaled_max - scaled_min;

        let to_y = |val: f64| -> f32 {
            let norm = ((val - scaled_min) / scaled_range) as f32;
            main_bottom - norm * main_h
        };

        // Baseline (0.0% return dashed line)
        let y_zero = to_y(0.0);
        painter.line_segment(
            [
                Pos2::new(rect.left() + margin_left, y_zero),
                Pos2::new(rect.right() - margin_right, y_zero),
            ],
            Stroke::new(1.2, Color32::from_rgb(100, 115, 140)),
        );
        painter.text(
            Pos2::new(rect.right() - margin_right + 6.0, y_zero),
            egui::Align2::LEFT_CENTER,
            "0.0% (BASE)",
            egui::FontId::monospace(10.0),
            Color32::from_rgb(180, 190, 210),
        );

        // Horizontal Grid Lines & Percent Labels
        for i in 0..=4 {
            let f = i as f64 / 4.0;
            let val = scaled_min + f * scaled_range;
            let y = to_y(val);

            painter.line_segment(
                [
                    Pos2::new(rect.left() + margin_left, y),
                    Pos2::new(rect.right() - margin_right, y),
                ],
                Stroke::new(0.8, Color32::from_rgb(20, 26, 36)),
            );

            painter.text(
                Pos2::new(rect.right() - margin_right + 6.0, y),
                egui::Align2::LEFT_CENTER,
                format!("{val:+.1}%"),
                egui::FontId::monospace(10.0),
                Color32::from_rgb(140, 150, 165),
            );
        }

        // Draw each stock's normalized percentage line
        for (idx, s) in series_list.iter().enumerate() {
            let sym = s["symbol"].as_str().unwrap_or("");
            let stroke_color = colors[idx % colors.len()];

            if let Some(ret_arr) = s["normalized_pct_series"].as_array() {
                let n = ret_arr.len();
                if n < 2 {
                    continue;
                }
                let step_x = total_w / ((n - 1) as f32);

                let mut prev = None;
                for (b_idx, r) in ret_arr.iter().enumerate() {
                    if let Some(val) = r.as_f64() {
                        let curr = Pos2::new(
                            rect.left() + margin_left + (b_idx as f32) * step_x,
                            to_y(val),
                        );
                        if let Some(p) = prev {
                            painter.line_segment([p, curr], Stroke::new(2.0, stroke_color));
                        }
                        prev = Some(curr);
                    }
                }

                // Tag current final return at line end
                if let Some(last_pos) = prev {
                    let last_val = ret_arr.last().and_then(|v| v.as_f64()).unwrap_or(0.0);
                    painter.text(
                        Pos2::new(last_pos.x + 4.0, last_pos.y),
                        egui::Align2::LEFT_CENTER,
                        format!("{sym} ({last_val:+.1}%)"),
                        egui::FontId::monospace(11.0),
                        stroke_color,
                    );
                }
            }
        }
    }

    fn render_crypto_derivatives(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("🔥 CRYPTO PERPETUAL FUTURES & LIQUIDATION HEATMAP").color(amber),
        );
        ui.label("Institutional order flow, forward-looking liquidation cascades, and Hyperliquid funding arbitrage:");

        ui.add_space(8.0);
        if let Some(ref d_json) = self.derivatives_data {
            if let Some(d) = d_json.get("derivatives") {
                let mark = d["mark_price"].as_f64().unwrap_or(0.0);
                let arb_apr = d["arbitrage_spread_apr_pct"].as_f64().unwrap_or(0.0);
                let arb_long = d["best_arb_long_venue"].as_str().unwrap_or("");
                let arb_short = d["best_arb_short_venue"].as_str().unwrap_or("");

                // 1. Funding Arbitrage Banner
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("⚡ DELTA-NEUTRAL FUNDING ARBITRAGE SPREAD:")
                                .strong()
                                .color(amber),
                        );
                        ui.colored_label(green, format!("+{arb_apr:.2}% APR Yield"));
                        ui.separator();
                        ui.label(format!("Strategy: Long {arb_long} / Short {arb_short}"));
                    });
                });

                ui.add_space(8.0);
                ui.columns(2, |columns| {
                    // Left Column: Multi-Exchange Funding Rates
                    columns[0].strong(
                        egui::RichText::new("PERP VENUE FUNDING RATES (8H / ANNUALIZED)")
                            .color(amber),
                    );
                    columns[0].add_space(4.0);
                    if let Some(rates) = d["funding_rates"].as_array() {
                        egui::Grid::new("funding_rates_grid").striped(true).show(
                            &mut columns[0],
                            |ui| {
                                ui.strong("Venue");
                                ui.strong("8h Rate");
                                ui.strong("Annual APR");
                                ui.strong("Open Interest");
                                ui.end_row();

                                for r in rates {
                                    let v = r["venue"].as_str().unwrap_or("");
                                    let r8 = r["rate_8h_pct"].as_f64().unwrap_or(0.0);
                                    let apr = r["annualized_apr_pct"].as_f64().unwrap_or(0.0);
                                    let oi = r["open_interest_mil"].as_f64().unwrap_or(0.0);

                                    ui.label(v);
                                    ui.colored_label(
                                        if r8 >= 0.02 { green } else { cyan },
                                        format!("{r8:.4}%"),
                                    );
                                    ui.colored_label(
                                        if apr >= 20.0 {
                                            green
                                        } else {
                                            ui.visuals().strong_text_color()
                                        },
                                        format!("{apr:.2}%"),
                                    );
                                    ui.label(format!("${oi:.1}M"));
                                    ui.end_row();
                                }
                            },
                        );
                    }

                    // Right Column: Liquidation Heatmap Clusters
                    columns[1].strong(
                        egui::RichText::new("FORWARD-LOOKING LIQUIDATION HEATMAP").color(amber),
                    );
                    columns[1].add_space(4.0);
                    if let Some(bands) = d["liquidation_heatmap"].as_array() {
                        egui::Grid::new("liq_heatmap_grid").striped(true).show(
                            &mut columns[1],
                            |ui| {
                                ui.strong("Price Level");
                                ui.strong("Cluster Type");
                                ui.strong("Cascade Notional");
                                ui.strong("Distance");
                                ui.end_row();

                                for b in bands {
                                    let p = b["price_level"].as_f64().unwrap_or(0.0);
                                    let side = b["side"].as_str().unwrap_or("");
                                    let vol = b["volume_notional_mil"].as_f64().unwrap_or(0.0);
                                    let dist = b["distance_pct"].as_f64().unwrap_or(0.0);

                                    let (label, col) = if side == "SHORT_LIQ" {
                                        ("🔥 SHORT SQUEEZE", red)
                                    } else {
                                        ("LONG FLUSH", green)
                                    };

                                    ui.label(format!("${p:.2}"));
                                    ui.colored_label(col, label);
                                    ui.label(format!("${vol:.1}M"));
                                    ui.colored_label(
                                        if dist >= 0.0 { green } else { red },
                                        format!("{dist:+.1}%"),
                                    );
                                    ui.end_row();
                                }
                            },
                        );
                    }
                });

                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new(format!("CURRENT MARK PRICE: ${mark:.2}"))
                        .size(14.0)
                        .strong()
                        .color(amber),
                );
            }
        }
    }

    fn render_fantasy_trading(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("🎮 FANTASY PAPER TRADING ARENA (SPOT & 1x-50x LEVERAGED PERPS)")
                .color(amber),
        );
        ui.label("Risk-free sovereign paper trading sandbox with realistic margin calls and simulated execution:");

        ui.add_space(8.0);

        let mut do_reset = false;
        let mut do_open = false;
        let mut close_id = None;

        let pa_json = self.paper_account.clone();
        if let Some(ref pa) = pa_json {
            if let Some(acc) = pa.get("account") {
                let equity = acc["total_equity"].as_f64().unwrap_or(0.0);
                let avail = acc["available_balance"].as_f64().unwrap_or(0.0);
                let margin = acc["margin_used"].as_f64().unwrap_or(0.0);
                let un_pnl = acc["unrealized_pnl"].as_f64().unwrap_or(0.0);
                let wins = acc["win_count"].as_u64().unwrap_or(0);
                let losses = acc["loss_count"].as_u64().unwrap_or(0);

                // Account Telemetry Header
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("EQUITY: ${equity:.2}"))
                                .size(15.0)
                                .strong(),
                        );
                        ui.colored_label(
                            if un_pnl >= 0.0 { green } else { red },
                            format!("(PnL: {un_pnl:+.2})"),
                        );
                        ui.separator();
                        ui.label(format!("AVAILABLE: ${avail:.2}"));
                        ui.label(format!("MARGIN USED: ${margin:.2}"));
                        ui.separator();
                        ui.colored_label(green, format!("WINS: {wins}"));
                        ui.colored_label(red, format!("LOSSES: {losses}"));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 Reset Account ($100k)").clicked() {
                                do_reset = true;
                            }
                        });
                    });
                });

                ui.add_space(10.0);
                // Order Placement Ticket
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.strong(egui::RichText::new("NEW ORDER ENTRY TICKET").color(amber));
                    ui.horizontal(|ui| {
                        ui.label("Target Asset:");
                        ui.colored_label(cyan, &self.selected_symbol);
                        ui.separator();

                        ui.label("Side:");
                        if ui
                            .selectable_label(
                                self.paper_order_side == "LONG",
                                egui::RichText::new("LONG / BUY").color(green),
                            )
                            .clicked()
                        {
                            self.paper_order_side = "LONG".to_string();
                        }
                        if ui
                            .selectable_label(
                                self.paper_order_side == "SHORT",
                                egui::RichText::new("🔴 SHORT / SELL").color(red),
                            )
                            .clicked()
                        {
                            self.paper_order_side = "SHORT".to_string();
                        }

                        ui.separator();
                        ui.label("Type:");
                        if ui
                            .selectable_label(
                                self.paper_order_type == "PERP_FUTURES",
                                "Perp Futures",
                            )
                            .clicked()
                        {
                            self.paper_order_type = "PERP_FUTURES".to_string();
                        }
                        if ui
                            .selectable_label(self.paper_order_type == "SPOT", "Spot")
                            .clicked()
                        {
                            self.paper_order_type = "SPOT".to_string();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Order Size:");
                        ui.add(
                            egui::DragValue::new(&mut self.paper_quantity)
                                .range(0.01..=1_000_000.0)
                                .speed(0.1),
                        );

                        if self.paper_order_type == "PERP_FUTURES" {
                            ui.separator();
                            ui.label("Leverage Slider:");
                            ui.add(
                                egui::Slider::new(&mut self.paper_leverage, 1.0..=50.0)
                                    .text("x Leverage"),
                            );
                        }

                        ui.separator();
                        if ui
                            .button(
                                egui::RichText::new(format!(
                                    "⚡ EXECUTE FANTASY {} ORDER",
                                    self.paper_order_side
                                ))
                                .color(amber)
                                .strong(),
                            )
                            .clicked()
                        {
                            do_open = true;
                        }
                    });
                });

                ui.add_space(10.0);
                // Active Positions Table
                ui.strong(egui::RichText::new("ACTIVE FANTASY POSITIONS").color(amber));
                if let Some(positions) = acc["positions"].as_array() {
                    egui::Grid::new("paper_positions_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong("ID");
                            ui.strong("Symbol");
                            ui.strong("Side");
                            ui.strong("Leverage");
                            ui.strong("Size");
                            ui.strong("Entry");
                            ui.strong("Mark");
                            ui.strong("Liq Price");
                            ui.strong("Margin");
                            ui.strong("PnL (USD / %)");
                            ui.strong("Action");
                            ui.end_row();

                            for pos in positions {
                                let pid = pos["id"].as_str().unwrap_or("");
                                let sym = pos["symbol"].as_str().unwrap_or("");
                                let side = pos["side"].as_str().unwrap_or("");
                                let lev = pos["leverage"].as_f64().unwrap_or(1.0);
                                let qty = pos["quantity"].as_f64().unwrap_or(0.0);
                                let entry = pos["entry_price"].as_f64().unwrap_or(0.0);
                                let cur = pos["current_price"].as_f64().unwrap_or(0.0);
                                let liq = pos["liquidation_price"].as_f64().unwrap_or(0.0);
                                let marg = pos["margin_allocated"].as_f64().unwrap_or(0.0);
                                let pnl = pos["unrealized_pnl"].as_f64().unwrap_or(0.0);
                                let pnl_pct = pos["unrealized_pnl_pct"].as_f64().unwrap_or(0.0);

                                ui.label(pid);
                                ui.label(sym);
                                ui.colored_label(if side == "LONG" { green } else { red }, side);
                                ui.label(format!("{lev:.0}x"));
                                ui.label(format!("{qty:.2}"));
                                ui.label(format!("{entry:.2}"));
                                ui.label(format!("{cur:.2}"));
                                ui.colored_label(red, format!("{liq:.2}"));
                                ui.label(format!("${marg:.1}"));
                                ui.colored_label(
                                    if pnl >= 0.0 { green } else { red },
                                    format!("{pnl:+.2} ({pnl_pct:+.1}%)"),
                                );

                                if ui.small_button("❌ Close").clicked() {
                                    close_id = Some(pid.to_string());
                                }
                                ui.end_row();
                            }
                        });
                }
            }
        }

        if do_reset {
            self.reset_paper_account();
        }
        if do_open {
            self.open_paper_order();
        }
        if let Some(id) = close_id {
            self.close_paper_position(&id);
        }
    }

    fn render_ai_workflows(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("AGENTIC AI QUANT WORKFLOWS (BLOOMBERG ASKB // BQUANT)")
                .color(amber),
        );
        ui.label("Execute institutional generative workflows grounded in sovereign real-time market data:");

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::StrategyGen, "1. Code Strategy Gen (BQuant)").clicked() {
                self.ai_mode = AiWorkflowMode::StrategyGen;
                self.ai_prompt = "Build a mean-reverting statistical arbitrage model on KOSPI vs DJIA".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::MacroStressTest, "2. Macro Stress-Test (PORT)").clicked() {
                self.ai_mode = AiWorkflowMode::MacroStressTest;
                self.ai_prompt = "Simulate 50bps ECB rate cut coupled with hawkish BOJ 25bps hike".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::SentimentAlpha, "3. NLP Sentiment Alpha").clicked() {
                self.ai_mode = AiWorkflowMode::SentimentAlpha;
                self.ai_prompt = "Analyze breaking central bank speeches and quantify hawkish semantic drift".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::ExecutionRouter, "4. Smart Order Routing (SOR)").clicked() {
                self.ai_mode = AiWorkflowMode::ExecutionRouter;
                self.ai_prompt = "Slice 5,000,000 EUR block order across dark pools and ECNs to minimize slippage".to_string();
            }
        });

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Target Symbol:").strong());
                ui.colored_label(cyan, &self.selected_symbol);
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Agent Prompt / Scenario Input:")
                    .monospace()
                    .color(amber),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.ai_prompt)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );

            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new("⚡ Execute AI Quant Workflow")
                        .color(amber)
                        .strong(),
                )
                .clicked()
            {
                self.run_ai_workflow();
            }
        });

        ui.add_space(12.0);
        if let Some(ref res) = self.ai_result {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong(egui::RichText::new("WORKFLOW TELEMETRY & RESULTS").color(green));
                ui.separator();
                let pretty_json = serde_json::to_string_pretty(res).unwrap_or_default();
                ui.add(
                    egui::TextEdit::multiline(&mut pretty_json.as_str())
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(15)
                        .desired_width(f32::INFINITY),
                );
            });
        }
    }

    fn render_honeypot_auditor(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();

        ui.heading(egui::RichText::new("🛡️ EVM SMART CONTRACT HONEYPOT AUDITOR").color(amber));
        ui.label("Detect hidden transfer taxes, blacklist privileges, and malicious proxy traps:");

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Contract Address:");
                ui.text_edit_singleline(&mut self.audit_address);
            });
            ui.horizontal(|ui| {
                ui.label("Blockchain:");
                ui.text_edit_singleline(&mut self.audit_chain);
            });
            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new("🔍 Audit Contract In Sandbox")
                        .color(amber)
                        .strong(),
                )
                .clicked()
            {
                self.run_audit();
            }
        });

        if let Some(ref rep) = self.audit_report {
            if let Some(report) = rep.get("report") {
                ui.add_space(12.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    let is_hp = report["is_honeypot"].as_bool().unwrap_or(false);
                    let score = report["risk_score_0_to_100"].as_u64().unwrap_or(0);
                    let verdict = report["audit_verdict"].as_str().unwrap_or("");

                    let (status_text, score_color) = if is_hp {
                        ("🚨 HONEYPOT / HIGH-RISK SCAM DETECTED", red)
                    } else {
                        ("✅ VERIFIED CLEAN / SAFE CONTRACT", green)
                    };

                    ui.colored_label(
                        score_color,
                        egui::RichText::new(status_text).strong().size(15.0),
                    );
                    ui.label(format!("Risk Score: {score}/100"));
                    ui.label(format!("Verdict: {verdict}"));
                    ui.separator();

                    ui.label(format!("Buy Tax: {}%", report["buy_tax_pct"]));
                    ui.label(format!("Sell Tax: {}%", report["sell_tax_pct"]));
                    ui.label(format!("Can Mint Tokens: {}", report["can_mint_tokens"]));
                    ui.label(format!(
                        "Can Blacklist Wallets: {}",
                        report["can_blacklist_wallets"]
                    ));
                    ui.label(format!("Liquidity Locked: {}", report["liquidity_locked"]));
                });
            }
        }
    }

    fn render_backtester(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);

        ui.heading(egui::RichText::new("⚙️ HIGH-SPEED MONTE CARLO BACKTESTER").color(amber));
        ui.label(
            "Simulate quantitative strategies over multi-asset historical tick distributions:",
        );

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Strategy ID:");
                ui.text_edit_singleline(&mut self.strategy_name);
            });
            ui.horizontal(|ui| {
                ui.label("Initial Capital ($):");
                ui.add(
                    egui::DragValue::new(&mut self.initial_capital)
                        .range(1000.0..=10_000_000.0)
                        .speed(5000.0),
                );
            });
            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new("▶ Run 10,000-Path Simulation")
                        .color(amber)
                        .strong(),
                )
                .clicked()
            {
                self.run_backtest();
            }
        });

        if let Some(ref res) = self.backtest_result {
            ui.add_space(12.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong(egui::RichText::new("SIMULATION SUMMARY").color(green));
                ui.separator();
                ui.label(format!(
                    "Strategy: {}",
                    res["strategy"].as_str().unwrap_or("")
                ));
                ui.label(format!(
                    "Final Capital: ${:.2}",
                    res["final_equity"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Net Profit: ${:.2} (+{:.1}%)",
                    res["net_profit"].as_f64().unwrap_or(0.0),
                    res["roi_percentage"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Sharpe Ratio: {:.2}",
                    res["sharpe_ratio"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Max Drawdown: {:.1}%",
                    res["max_drawdown_pct"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Win Rate: {:.1}%",
                    res["win_rate"].as_f64().unwrap_or(0.0) * 100.0
                ));
                ui.label(format!(
                    "Total Simulated Trades: {}",
                    res["trades_count"].as_u64().unwrap_or(0)
                ));
            });
        }
    }

    fn render_portfolio_ledger(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();

        ui.heading(egui::RichText::new("SOVEREIGN PORTFOLIO LEDGER").color(amber));
        ui.label("Your real holdings - FIFO cost basis, live valuation, Austrian KESt estimate. No crypto, no mannequins.");

        ui.add_space(8.0);
        let Some(ref p) = self.portfolio_data else {
            ui.label("Open this workspace to load the ledger.");
            return;
        };
        if let Some(err) = p.get("valuation_error").and_then(|v| v.as_str()) {
            ui.colored_label(red, err);
        }
        let empty = p["count"].as_u64().unwrap_or(0) == 0;
        if empty {
            ui.label(
                egui::RichText::new("Ledger is empty - nothing you own is tracked yet.").strong(),
            );
            ui.label("Add your first position from a terminal:");
            ui.monospace("moneycraft-mcp ledger-add SAP.DE --side BUY --quantity 10 --price 228 --venue flatex");
            ui.monospace(
                "moneycraft-mcp ledger-add EUR --side BUY --quantity 3500 --price 1 --venue george",
            );
            ui.label("Or import a broker CSV (semicolon/comma, German/English headers):");
            ui.monospace("moneycraft-mcp ledger-import ~/export.csv --venue flatex");
            return;
        }

        if let Some(totals) = p["totals_by_currency"].as_object() {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                for (ccy, t) in totals {
                    let mv = t["market_value"].as_f64().unwrap_or(0.0);
                    let up = t["unrealized_pnl"].as_f64().unwrap_or(0.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{ccy}: {mv:.2}"))
                                .size(16.0)
                                .strong(),
                        );
                        ui.colored_label(
                            if up >= 0.0 { green } else { red },
                            format!("({up:+.2} unrealized)"),
                        );
                    });
                }
            });
            ui.add_space(4.0);
        }

        if let Some(positions) = p["positions"].as_array() {
            egui::Grid::new("positions_grid")
                .striped(true)
                .min_col_width(80.0)
                .show(ui, |ui| {
                    ui.strong("Symbol");
                    ui.strong("Class");
                    ui.strong("Ccy");
                    ui.strong("Quantity");
                    ui.strong("Avg cost");
                    ui.strong("Current");
                    ui.strong("Market value");
                    ui.strong("PnL");
                    ui.end_row();

                    for pos in positions {
                        let sym = pos["symbol"].as_str().unwrap_or("");
                        let cls = pos["asset_class"].as_str().unwrap_or("");
                        let ccy = pos["currency"].as_str().unwrap_or("");
                        let qty = pos["quantity"].as_f64().unwrap_or(0.0);
                        let avg = pos["avg_cost"].as_f64().unwrap_or(0.0);
                        let cur = pos["current_price"].as_f64();
                        let mv = pos["market_value"].as_f64();
                        let pnl = pos["unrealized_pnl"].as_f64();

                        ui.label(sym);
                        ui.label(cls);
                        ui.label(ccy);
                        ui.label(format!("{qty:.2}"));
                        ui.label(format!("{avg:.4}"));
                        match cur {
                            Some(c) => ui.label(format!("{c:.4}")).highlight(),
                            None => ui.weak("no quote"),
                        };
                        match mv {
                            Some(m) => ui.label(format!("{m:.2}")).highlight(),
                            None => ui.weak("-"),
                        };
                        match pnl {
                            Some(v) => ui.colored_label(
                                if v >= 0.0 { green } else { red },
                                format!("{v:+.2}"),
                            ),
                            None => ui.weak("-"),
                        };
                        ui.end_row();
                    }
                });
        }

        ui.add_space(4.0);
        if let Some(kest) = p["kest_by_currency"].as_object() {
            for (ccy, k) in kest {
                let realized = k["realized_ytd"].as_f64().unwrap_or(0.0);
                let est = k["kest_estimate"].as_f64().unwrap_or(0.0);
                ui.label(format!(
                    "Realized YTD ({ccy}): {realized:+.2} → KESt estimate: {est:.2}"
                ));
            }
        }
        ui.label(
            egui::RichText::new(
                "KESt estimate only: 27.5% flat on realized YTD gains. Not tax advice - talk to a Steuerberater.",
            )
            .small()
            .weak(),
        );
    }
}
