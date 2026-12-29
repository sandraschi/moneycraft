use super::*;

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

    /// Run a core command. Its reply is applied by [`Self::apply_reply`]: at once
    /// on native, on a later frame in the browser.
    pub(crate) fn send(&mut self, cmd: Command, reply: Reply) {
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

    pub(crate) fn apply_reply(&mut self, reply: Reply, res: Value) {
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
}
