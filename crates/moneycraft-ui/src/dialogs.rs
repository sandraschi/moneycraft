use super::*;

impl MoneyCraftGui {
    /// Storytold Craft Standard: Render modal/popup dialogs (Help suite & Preferences)
    pub(crate) fn render_dialogs(&mut self, ctx: &egui::Context) {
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
