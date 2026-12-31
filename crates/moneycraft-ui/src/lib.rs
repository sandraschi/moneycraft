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

mod actions;
mod app;
pub mod bridge;
pub mod capture;
mod chat_dock;
mod dialogs;
#[cfg(test)]
mod dialogs_tests;
mod help;
pub mod housing_state;
pub mod i18n;
#[cfg(not(target_arch = "wasm32"))]
pub mod planner_export;
mod planner_flows;
mod planner_guide;
mod planner_health;
mod planner_housing;
mod planner_housing_buy;
mod planner_housing_local;
mod planner_housing_more;
mod planner_housing_time;
mod planner_job_loss;
mod planner_loans;
mod planner_pension_extras;
pub mod planner_report;
mod planner_sickness;
pub mod planner_state;
mod planner_support;
mod planner_tabs;
mod planner_ui;
mod planner_uk;
mod planner_work;
mod shell;
mod shell_bars;
mod shell_menu;
mod shell_panels;
pub mod skin;
mod smoke;
mod tofu_guard;
pub mod welcome;
mod welcome_art;
mod ws_ai;
mod ws_auditor;
mod ws_backtest;
mod ws_compare;
mod ws_derivatives;
mod ws_fantasy;
mod ws_ledger;
mod ws_planner;
mod ws_sources;
mod ws_terminal;
mod ws_wealth;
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
    MoneyBasics,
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
    Planner,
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
    skin::palette(ui.ctx()).accent
}

pub fn theme_green(ui: &egui::Ui) -> Color32 {
    skin::palette(ui.ctx()).good
}

pub fn theme_red(ui: &egui::Ui) -> Color32 {
    skin::palette(ui.ctx()).bad
}

pub fn theme_cyan(ui: &egui::Ui) -> Color32 {
    skin::palette(ui.ctx()).info
}

pub fn theme_gold(ui: &egui::Ui) -> Color32 {
    skin::palette(ui.ctx()).warn
}

pub fn theme_purple(ui: &egui::Ui) -> Color32 {
    skin::palette(ui.ctx()).special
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

    /// A font with Chinese, Japanese and Korean glyphs is loaded, so those
    /// languages may be offered in the picker.
    pub cjk_font: bool,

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
    pub skin: skin::SkinHost,
    /// Set by `--screenshot`: save one picture of the window, then close.
    pub capture: Option<capture::Capture>,
    /// The personal finance plan, and the copy last written to disk.
    pub planner: planner_state::PlannerState,
    pub welcome: welcome::WelcomeState,
    pub(crate) planner_saved: planner_state::PlannerState,
    /// Why the plan could not be written, shown in the Planner, which has
    /// no status bar.
    pub(crate) planner_save_error: Option<String>,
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
