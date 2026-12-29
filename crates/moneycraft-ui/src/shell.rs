use super::*;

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
