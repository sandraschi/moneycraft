use super::*;
use crate::{tl, tlf};

impl eframe::App for MoneyCraftGui {
    /// The window is cleared to the skin's canvas, so no frame of the default
    /// grey shows through while panels are laid out.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        visuals.panel_fill.to_normalized_gamma_f32()
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_replies();
        self.skin.apply(ui.ctx());
        crate::skin::wheel_zoom(ui.ctx());

        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);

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
                    tl!("ui.shell.status.chat_opened").to_string()
                } else {
                    tl!("ui.shell.status.chat_closed").to_string()
                };
            }
            // File: Ctrl+N (New Portfolio)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::N) {
                self.status_message = tl!("ui.shell.status.file_new").to_string();
            }
            // File: Ctrl+O (Open Ledger)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::O) {
                self.fetch_portfolio();
                self.status_message = tl!("ui.shell.status.file_opened").to_string();
            }
            // File: Ctrl+S (Save Ledger)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::S) {
                self.status_message = tl!("ui.shell.status.file_saved").to_string();
            }
            // File: Ctrl+Shift+S (Save As)
            if i.modifiers.command && i.modifiers.shift && i.key_pressed(egui::Key::S) {
                self.status_message = tl!("ui.shell.status.file_save_as").to_string();
            }
            // File: Ctrl+E (Export Tax / CSV)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::E) {
                self.status_message = tl!("ui.shell.status.file_exported").to_string();
            }
            // File: Ctrl+W (Close)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::W) {
                self.active_workspace = ActiveWorkspace::Terminal;
                self.status_message = tl!("ui.shell.status.file_closed").to_string();
            }
            // File: Ctrl+Q (Quit)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Q) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
            // Edit: Ctrl+Z (Undo)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Z) {
                self.status_message = tl!("ui.shell.status.edit_undo").to_string();
            }
            // Edit: Ctrl+Y (Redo)
            if i.modifiers.command && !i.modifiers.shift && i.key_pressed(egui::Key::Y) {
                self.status_message = tl!("ui.shell.status.edit_redo").to_string();
            }
            // View Zoom shortcuts
            if i.modifiers.command
                && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus))
            {
                let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                self.chart_zoom_bars = Some(cur.saturating_sub(10).max(10));
                self.status_message = tlf!(
                    "ui.shell.status.zoom_in",
                    bars = self.chart_zoom_bars.unwrap_or(self.custom_bar_count)
                );
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Minus) {
                let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                self.chart_zoom_bars = Some((cur + 10).min(self.custom_bar_count));
                self.status_message = tlf!(
                    "ui.shell.status.zoom_out",
                    bars = self.chart_zoom_bars.unwrap_or(self.custom_bar_count)
                );
            }
            if i.modifiers.command && i.key_pressed(egui::Key::Num0) {
                self.chart_zoom_bars = None;
                self.status_message = tl!("ui.shell.status.zoom_reset").to_string();
            }
        });

        // 0. Desktop Menu Bar (Storytold Craft 8-Menu Standard)
        egui::Panel::top("desktop_menu_bar").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                // 1. File Menu
                ui.menu_button(tl!("menu.file.title"), |ui| {
                    if ui.button(tl!("menu.file.new_portfolio")).clicked() {
                        self.status_message = tl!("ui.shell.status.file_new").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.file.open_ledger")).clicked() {
                        self.fetch_portfolio();
                        self.status_message = tl!("ui.shell.status.file_opened").to_string();
                        ui.close();
                    }
                    ui.menu_button(tl!("menu.file.open_recent"), |ui| {
                        if ui.button(tl!("menu.file.recent_default")).clicked() {
                            self.fetch_portfolio();
                            self.status_message = tl!("ui.shell.status.recent_loaded").to_string();
                            ui.close();
                        }
                        if ui.button(tl!("menu.file.recent_memory")).clicked() {
                            self.status_message = tl!("ui.shell.status.recent_memory").to_string();
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.button(tl!("menu.file.save_ledger")).clicked() {
                        self.status_message = tl!("ui.shell.status.file_saved").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.file.save_as")).clicked() {
                        self.status_message = tl!("ui.shell.status.file_save_as").to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.file.export_tax_csv")).clicked() {
                        self.status_message = tl!("ui.shell.status.file_exported").to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.file.close_portfolio")).clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.status_message = tl!("ui.shell.status.file_closed").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.file.exit")).clicked() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });

                // 2. Edit Menu
                ui.menu_button(tl!("menu.edit.title"), |ui| {
                    if ui.button(tl!("menu.edit.undo")).clicked() {
                        self.status_message = tl!("ui.shell.status.edit_undo").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.edit.redo")).clicked() {
                        self.status_message = tl!("ui.shell.status.edit_redo").to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.edit.cut")).clicked() {
                        self.status_message = tl!("ui.shell.status.edit_cut").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.edit.copy")).clicked() {
                        self.status_message = tl!("ui.shell.status.edit_copy").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.edit.paste")).clicked() {
                        self.status_message = tl!("ui.shell.status.edit_paste").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.edit.select_all")).clicked() {
                        self.status_message = tl!("ui.shell.status.edit_select_all").to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.edit.preferences")).clicked() {
                        self.active_dialog = Some(ActiveDialog::Preferences);
                        ui.close();
                    }
                });

                // 3. View Menu
                ui.menu_button(tl!("menu.view.title"), |ui| {
                    if ui.button(tl!("menu.view.chart_canvas")).clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.fetch_market_feed();
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.show_ticker_ribbon, tl!("menu.view.ticker_ribbon"))
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui.button(tl!("menu.view.fantasy_desk")).clicked() {
                        self.active_workspace = ActiveWorkspace::FantasyTrading;
                        self.fetch_paper_account();
                        ui.close();
                    }
                    if ui
                        .checkbox(&mut self.show_news_wire, tl!("menu.view.news_wire"))
                        .clicked()
                    {
                        ui.close();
                    }
                    if ui.button(tl!("menu.view.backtest_dashboard")).clicked() {
                        self.active_workspace = ActiveWorkspace::Backtester;
                        ui.close();
                    }
                    if ui.button(tl!("menu.view.compare_desk")).clicked() {
                        self.active_workspace = ActiveWorkspace::MultiComparison;
                        self.fetch_multi_comparison();
                        ui.close();
                    }
                    if ui.button(tl!("menu.view.derivatives")).clicked() {
                        self.active_workspace = ActiveWorkspace::CryptoDerivatives;
                        self.fetch_derivatives();
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button(tl!("menu.view.chart_style"), |ui| {
                        if ui
                            .selectable_label(
                                self.chart_style == ChartStyle::Candlestick,
                                tl!("menu.view.style_candlestick"),
                            )
                            .clicked()
                        {
                            self.chart_style = ChartStyle::Candlestick;
                            ui.close();
                        }
                        if ui
                            .selectable_label(
                                self.chart_style == ChartStyle::MountainArea,
                                tl!("menu.view.style_mountain"),
                            )
                            .clicked()
                        {
                            self.chart_style = ChartStyle::MountainArea;
                            ui.close();
                        }
                        if ui
                            .selectable_label(
                                self.chart_style == ChartStyle::HeikinAshi,
                                tl!("menu.view.style_heikin_ashi"),
                            )
                            .clicked()
                        {
                            self.chart_style = ChartStyle::HeikinAshi;
                            ui.close();
                        }
                    });
                    ui.menu_button(tl!("menu.view.overlays"), |ui| {
                        ui.checkbox(&mut self.show_sma20, tl!("menu.view.overlay_sma20"));
                        ui.checkbox(&mut self.show_ema50, tl!("menu.view.overlay_ema50"));
                        ui.checkbox(&mut self.show_bollinger, tl!("menu.view.overlay_bollinger"));
                        ui.checkbox(&mut self.show_volume, tl!("menu.view.overlay_volume"));
                        ui.checkbox(&mut self.show_rsi, tl!("menu.view.overlay_rsi14"));
                        ui.checkbox(
                            &mut self.show_historic_panics,
                            tl!("menu.view.overlay_panics"),
                        );
                    });
                    ui.separator();
                    if ui.button(tl!("menu.view.zoom_in")).clicked() {
                        let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                        self.chart_zoom_bars = Some(cur.saturating_sub(10).max(10));
                        ui.close();
                    }
                    if ui.button(tl!("menu.view.zoom_out")).clicked() {
                        let cur = self.chart_zoom_bars.unwrap_or(self.custom_bar_count);
                        self.chart_zoom_bars = Some((cur + 10).min(self.custom_bar_count));
                        ui.close();
                    }
                    if ui.button(tl!("menu.view.zoom_reset")).clicked() {
                        self.chart_zoom_bars = None;
                        ui.close();
                    }
                    ui.separator();
                    ui.menu_button(tl!("menu.view.theme"), |ui| {
                        let light = self.skin.is_light();
                        if ui
                            .selectable_label(!light, tl!("menu.view.theme_dark"))
                            .clicked()
                        {
                            self.skin.set_light(false);
                            ui.close();
                        }
                        if ui
                            .selectable_label(light, tl!("menu.view.theme_light"))
                            .clicked()
                        {
                            self.skin.set_light(true);
                            ui.close();
                        }
                    });
                    ui.menu_button(tl!("menu.view.skin"), |ui| {
                        if self.skin_choices(ui) {
                            ui.close();
                        }
                    });
                });

                // 4. Insert Menu
                ui.menu_button(tl!("menu.insert.title"), |ui| {
                    if ui.button(tl!("menu.insert.watchlist")).clicked() {
                        self.active_workspace = ActiveWorkspace::MultiComparison;
                        self.status_message = tl!("ui.shell.status.insert_watchlist").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.insert.transaction")).clicked() {
                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                        self.status_message = tl!("ui.shell.status.insert_transaction").to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.insert.indicator")).clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.status_message = tl!("ui.shell.status.insert_indicator").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.insert.alert")).clicked() {
                        self.status_message = tlf!(
                            "ui.shell.status.insert_alert",
                            symbol = self.selected_symbol
                        );
                        ui.close();
                    }
                });

                // 5. Modify Menu
                ui.menu_button(tl!("menu.modify.title"), |ui| {
                    ui.menu_button(tl!("menu.modify.timeframe"), |ui| {
                        if ui.button(tl!("menu.modify.tf_1d")).clicked() {
                            self.set_date_preset(DateRangePreset::Day1);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_1w")).clicked() {
                            self.set_date_preset(DateRangePreset::Week1);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_1m")).clicked() {
                            self.set_date_preset(DateRangePreset::Month1);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_3m")).clicked() {
                            self.set_date_preset(DateRangePreset::Month3);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_ytd")).clicked() {
                            self.set_date_preset(DateRangePreset::YearToDate);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_1y")).clicked() {
                            self.set_date_preset(DateRangePreset::Year1);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_5y")).clicked() {
                            self.set_date_preset(DateRangePreset::Year5);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_max1990")).clicked() {
                            self.set_date_preset(DateRangePreset::Max1990);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_1850")).clicked() {
                            self.set_date_preset(DateRangePreset::Historic1850);
                            ui.close();
                        }
                        if ui.button(tl!("menu.modify.tf_1720")).clicked() {
                            self.set_date_preset(DateRangePreset::AllTime1720);
                            ui.close();
                        }
                    });
                    ui.separator();
                    if ui.button(tl!("menu.modify.edit_position")).clicked() {
                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                        self.status_message = tl!("ui.shell.status.modify_position").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.modify.recalc_basis")).clicked() {
                        self.fetch_portfolio();
                        self.status_message = tl!("ui.shell.status.modify_basis").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.modify.tune_overlays")).clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.status_message = tl!("ui.shell.status.modify_overlays").to_string();
                        ui.close();
                    }
                });

                // 6. Commands Menu
                ui.menu_button(tl!("menu.commands.title"), |ui| {
                    if ui.button(tl!("menu.commands.backtest")).clicked() {
                        self.active_workspace = ActiveWorkspace::Backtester;
                        self.run_backtest();
                        ui.close();
                    }
                    if ui.button(tl!("menu.commands.audit")).clicked() {
                        self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                        self.run_audit();
                        ui.close();
                    }
                    if ui.button(tl!("menu.commands.stress_test")).clicked() {
                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                        self.ai_mode = AiWorkflowMode::MacroStressTest;
                        self.run_ai_workflow();
                        ui.close();
                    }
                    if ui.button(tl!("menu.commands.strategy_gen")).clicked() {
                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                        self.ai_mode = AiWorkflowMode::StrategyGen;
                        self.run_ai_workflow();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.commands.fetch_feeds")).clicked() {
                        self.fetch_market_feed();
                        self.fetch_multi_comparison();
                        self.fetch_derivatives();
                        self.fetch_news_ticker();
                        self.status_message = tl!("ui.shell.status.feeds_refreshed").to_string();
                        ui.close();
                    }
                    if ui.button(tl!("menu.commands.wealth_sim")).clicked() {
                        self.run_wealth_simulation();
                        ui.close();
                    }
                    if ui.button(tl!("menu.commands.sync_ledger")).clicked() {
                        self.fetch_portfolio();
                        self.status_message = tl!("ui.shell.status.ledger_synced").to_string();
                        ui.close();
                    }
                });

                // 7. Window Menu
                ui.menu_button(tl!("menu.window.title"), |ui| {
                    if ui.button(tl!("menu.window.reset_layout")).clicked() {
                        self.show_ticker_ribbon = true;
                        self.show_news_wire = true;
                        self.show_nav_rail = true;
                        self.show_status_bar = true;
                        self.chart_zoom_bars = None;
                        self.status_message = tl!("ui.shell.status.layout_reset").to_string();
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.window.terminal")).clicked() {
                        self.active_workspace = ActiveWorkspace::Terminal;
                        self.fetch_market_feed();
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.wealth")).clicked() {
                        self.active_workspace = ActiveWorkspace::PersonalWealth;
                        self.run_wealth_simulation();
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.ledger")).clicked() {
                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                        self.fetch_portfolio();
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.fantasy")).clicked() {
                        self.active_workspace = ActiveWorkspace::FantasyTrading;
                        self.fetch_paper_account();
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.sources")).clicked() {
                        self.active_workspace = ActiveWorkspace::DataSources;
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.ai")).clicked() {
                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.auditor")).clicked() {
                        self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                        ui.close();
                    }
                    if ui.button(tl!("menu.window.backtest")).clicked() {
                        self.active_workspace = ActiveWorkspace::Backtester;
                        ui.close();
                    }
                    ui.separator();
                    ui.checkbox(&mut self.show_nav_rail, tl!("menu.window.nav_rail"));
                    ui.checkbox(&mut self.show_status_bar, tl!("menu.window.status_bar"));
                    ui.checkbox(&mut self.chat_dock.open, tl!("menu.window.chat_dock"));
                });

                // 8. Help Menu (Storytold Craft 10-Item Standard)
                ui.menu_button(tl!("menu.help.title"), |ui| {
                    if ui.button(tl!("menu.help.command_palette")).clicked() {
                        self.active_dialog = Some(ActiveDialog::CommandPalette);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.shortcuts")).clicked() {
                        self.active_dialog = Some(ActiveDialog::KeyboardShortcuts);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.help.welcome")).clicked() {
                        self.welcome.open = true;
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.getting_started")).clicked() {
                        self.help_tab = HelpTab::GettingStarted;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.usage")).clicked() {
                        self.help_tab = HelpTab::Usage;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.tips")).clicked() {
                        self.help_tab = HelpTab::TipsTricks;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.pitfalls")).clicked() {
                        self.help_tab = HelpTab::PitfallsSafety;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.planned")).clicked() {
                        self.help_tab = HelpTab::PlannedExtensions;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.skills")).clicked() {
                        self.help_tab = HelpTab::BundledSkills;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.project_files")).clicked() {
                        self.help_tab = HelpTab::ProjectFiles;
                        self.active_dialog = Some(ActiveDialog::ProjectDocs);
                        ui.close();
                    }
                    ui.separator();
                    if ui.button(tl!("menu.help.licenses")).clicked() {
                        self.active_dialog = Some(ActiveDialog::LicensesNotices);
                        ui.close();
                    }
                    if ui.button(tl!("menu.help.about")).clicked() {
                        self.active_dialog = Some(ActiveDialog::About);
                        ui.close();
                    }
                });

                // Top right status & theme controls
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.skin.is_light() {
                        tl!("ui.shell.theme_to_dark")
                    } else {
                        tl!("ui.shell.theme_to_light")
                    };
                    if ui.small_button(label).clicked() {
                        self.skin.toggle_light();
                    }

                    if ui
                        .selectable_label(self.chat_dock.open, tl!("ui.shell.chat_toggle"))
                        .on_hover_text(tl!("ui.shell.chat_toggle_tip"))
                        .clicked()
                    {
                        self.chat_dock.open = !self.chat_dock.open;
                    }

                    if self.is_authenticated {
                        ui.colored_label(amber, format!("💰 {}", self.auth_username));
                    } else if ui.small_button(tl!("ui.shell.login")).clicked() {
                        self.show_auth_modal = true;
                    }

                    ui.label(
                        egui::RichText::new(tl!("ui.shell.safety_badge"))
                            .color(green)
                            .small(),
                    );
                });
            });
        });

        // Quick Button Row (Pattern 2 Accelerators into View/Window)
        egui::Panel::top("quick_accelerator_bar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(tl!("ui.shell.desks"))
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
                    self.active_workspace == ActiveWorkspace::Planner,
                    "\u{2605}",
                    tl!("ui.shell.desk.planner"),
                ) {
                    self.active_workspace = ActiveWorkspace::Planner;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::Terminal,
                    "📊",
                    tl!("ui.shell.desk.terminal"),
                ) {
                    self.active_workspace = ActiveWorkspace::Terminal;
                    self.fetch_market_feed();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::PersonalWealth,
                    "💶",
                    tl!("ui.shell.desk.wealth"),
                ) {
                    self.active_workspace = ActiveWorkspace::PersonalWealth;
                    self.run_wealth_simulation();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::PortfolioLedger,
                    "💼",
                    tl!("ui.shell.desk.portfolio"),
                ) {
                    self.active_workspace = ActiveWorkspace::PortfolioLedger;
                    self.fetch_portfolio();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::MultiComparison,
                    "📈",
                    tl!("ui.shell.desk.compare"),
                ) {
                    self.active_workspace = ActiveWorkspace::MultiComparison;
                    self.fetch_multi_comparison();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::CryptoDerivatives,
                    "⚡",
                    tl!("ui.shell.desk.derivatives"),
                ) {
                    self.active_workspace = ActiveWorkspace::CryptoDerivatives;
                    self.fetch_derivatives();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::FantasyTrading,
                    "🎮",
                    tl!("ui.shell.desk.paper"),
                ) {
                    self.active_workspace = ActiveWorkspace::FantasyTrading;
                    self.fetch_paper_account();
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::AiWorkflows,
                    "\u{2726}",
                    tl!("ui.shell.desk.ai"),
                ) {
                    self.active_workspace = ActiveWorkspace::AiWorkflows;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::HoneypotAuditor,
                    "🛡",
                    tl!("ui.shell.desk.auditor"),
                ) {
                    self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::Backtester,
                    "🔬",
                    tl!("ui.shell.desk.backtest"),
                ) {
                    self.active_workspace = ActiveWorkspace::Backtester;
                }
                if quick_btn(
                    ui,
                    self.active_workspace == ActiveWorkspace::DataSources,
                    "📡",
                    tl!("ui.shell.desk.sources"),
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
                        egui::RichText::new(tl!("ui.shell.banner"))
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
                                tlf!("ui.shell.price_points", price = format!("{cur_price:.2}"))
                            } else {
                                format!("${cur_price:.2}")
                            };

                            ui.label(
                                egui::RichText::new(fmt_price)
                                    .monospace()
                                    .size(15.0)
                                    .color(if change_pct >= 0.0 { green } else { red }),
                            );

                            let change_txt = format!("{change_usd:+.2} ({change_pct:+.2}%)");
                            ui.colored_label(
                                if change_pct >= 0.0 { green } else { red },
                                change_txt,
                            );
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(tlf!("ui.shell.port", port = CONTROL_PORT))
                                .monospace()
                                .color(amber),
                        );
                        ui.separator();

                        self.language_picker(ui);
                    });
                });
            });
        }

        // 2. Real-Time Bloomberg Breaking News Ticker Bar
        if self.show_news_wire {
            egui::Panel::top("breaking_news_ticker").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tl!("ui.shell.news_wire"))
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

                                if ui.button(tl!("ui.shell.news_next")).clicked() {
                                    self.news_index = (self.news_index + 1) % headlines.len();
                                }
                            }
                        }
                    } else {
                        ui.label(egui::RichText::new(tl!("ui.shell.news_connecting")).weak());
                    }
                });
            });
        }

        // 3. Bloomberg Bottom Command & Status Bar
        if self.show_status_bar {
            egui::Panel::bottom("finance_bottom_bar").show(ui, |ui| {
                // The command box is laid out first, from the right; the
                // status text takes what is left and is cut with an ellipsis,
                // so the two never draw over each other.
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    {
                        if ui.button(tl!("ui.shell.go")).clicked() {
                            let cmd_str = self.command_input.trim().to_uppercase();
                            if !cmd_str.is_empty() {
                                self.selected_symbol = cmd_str.clone();
                                self.fetch_market_feed();
                                self.fetch_derivatives();
                                self.command_input.clear();
                            }
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.command_input)
                                .desired_width(220.0),
                        );
                        ui.label(
                            egui::RichText::new(tl!("ui.shell.command_prompt"))
                                .color(amber)
                                .monospace(),
                        );
                        ui.separator();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(tl!("ui.shell.kernel_active"))
                                .color(green)
                                .monospace(),
                        );
                        ui.separator();
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&self.status_message).weak().monospace(),
                            )
                            .truncate(),
                        );
                    });
                });
            });
        }

        // 4. Navigation Rail - every section collapsible + scrollable so the
        // rail never becomes a hundred vertical steps.
        if self.show_nav_rail {
            egui::Panel::left("finance_nav_rail")
                .min_size(230.0)
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.add_space(8.0);
                            egui::CollapsingHeader::new(tl!("ui.nav.section_functions"))
                                .default_open(true)
                                .show(ui, |ui| {
                                    let nav_btn =
                                        |ui: &mut egui::Ui, active: bool, text: &str| -> bool {
                                            let inactive = ui.visuals().text_color();
                                            let rich = egui::RichText::new(text).color(if active {
                                                amber
                                            } else {
                                                inactive
                                            });
                                            ui.selectable_label(active, rich).clicked()
                                        };

                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::Planner,
                                        tl!("ui.nav.planner"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::Planner;
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::PersonalWealth,
                                        tl!("ui.nav.wealth"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::PersonalWealth;
                                        self.run_wealth_simulation();
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::Terminal,
                                        tl!("ui.nav.terminal"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::Terminal;
                                        self.fetch_market_feed();
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::DataSources,
                                        tl!("ui.nav.sources"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::DataSources;
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::MultiComparison,
                                        tl!("ui.nav.compare"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::MultiComparison;
                                        self.fetch_multi_comparison();
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::CryptoDerivatives,
                                        tl!("ui.nav.derivatives"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::CryptoDerivatives;
                                        self.fetch_derivatives();
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::FantasyTrading,
                                        tl!("ui.nav.fantasy"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::FantasyTrading;
                                        self.fetch_paper_account();
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::AiWorkflows,
                                        tl!("ui.nav.ai"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::AiWorkflows;
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::HoneypotAuditor,
                                        tl!("ui.nav.auditor"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::HoneypotAuditor;
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::Backtester,
                                        tl!("ui.nav.backtest"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::Backtester;
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::PortfolioLedger,
                                        tl!("ui.nav.ledger"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::PortfolioLedger;
                                        self.fetch_portfolio();
                                    }
                                    if nav_btn(
                                        ui,
                                        self.active_workspace == ActiveWorkspace::Help,
                                        tl!("ui.nav.help"),
                                    ) {
                                        self.active_workspace = ActiveWorkspace::Help;
                                    }
                                });

                            egui::CollapsingHeader::new(tl!("ui.nav.section_indices"))
                                .default_open(true)
                                .show(ui, |ui| {
                                    for (sym, name, _cat) in
                                        moneycraft_feed::MarketFeed::index_universe()
                                    {
                                        let is_sel = self.selected_symbol == sym;
                                        if ui
                                            .selectable_label(is_sel, format!("{sym}  ·  {name}"))
                                            .clicked()
                                        {
                                            self.selected_symbol = sym.to_string();
                                            self.fetch_market_feed();
                                            self.fetch_derivatives();
                                        }
                                    }
                                });

                            egui::CollapsingHeader::new(tl!("ui.nav.section_stocks"))
                                .default_open(true)
                                .show(ui, |ui| {
                                    for (ticker, name, _cat) in
                                        moneycraft_feed::MarketFeed::stock_universe()
                                    {
                                        let is_sel = self.selected_symbol == ticker;
                                        if ui
                                            .selectable_label(
                                                is_sel,
                                                format!("{ticker}  ·  {name}"),
                                            )
                                            .clicked()
                                        {
                                            self.selected_symbol = ticker.to_string();
                                            self.fetch_market_feed();
                                            self.fetch_derivatives();
                                        }
                                    }
                                    ui.separator();
                                    ui.label(egui::RichText::new(tl!("ui.nav.any_ticker")).small());
                                    ui.horizontal(|ui| {
                                        ui.text_edit_singleline(&mut self.custom_ticker);
                                        if ui.button(tl!("ui.nav.load_ticker")).clicked() {
                                            let t = self
                                                .custom_ticker
                                                .trim()
                                                .to_uppercase()
                                                .replace(' ', "");
                                            if !t.is_empty() {
                                                self.selected_symbol = t.clone();
                                                self.fetch_market_feed();
                                                self.fetch_derivatives();
                                            }
                                        }
                                    });
                                    ui.label(
                                        egui::RichText::new(tl!("ui.nav.ticker_examples"))
                                            .small()
                                            .weak(),
                                    );
                                });

                            egui::CollapsingHeader::new(tl!("ui.nav.section_forex"))
                                .default_open(true)
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(tl!("ui.nav.forex_direction_note"))
                                            .small()
                                            .weak(),
                                    );
                                    let majors = moneycraft_feed::MarketFeed::major_currencies();
                                    let mut from = self.forex_from.clone();
                                    let mut to = self.forex_to.clone();
                                    ui.horizontal(|ui| {
                                        ui.label(tl!("ui.nav.forex_from"));
                                        egui::ComboBox::from_id_salt("forex_from_combo")
                                            .selected_text(from.clone())
                                            .show_ui(ui, |ui| {
                                                for (code, name) in &majors {
                                                    let _ = ui.selectable_value(
                                                        &mut from,
                                                        code.to_string(),
                                                        format!("{code} - {name}"),
                                                    );
                                                }
                                            });
                                        if ui.button(tl!("ui.nav.forex_swap")).clicked() {
                                            std::mem::swap(&mut from, &mut to);
                                        }
                                        ui.label(tl!("ui.nav.forex_to"));
                                        egui::ComboBox::from_id_salt("forex_to_combo")
                                            .selected_text(to.clone())
                                            .show_ui(ui, |ui| {
                                                for (code, name) in &majors {
                                                    let _ = ui.selectable_value(
                                                        &mut to,
                                                        code.to_string(),
                                                        format!("{code} - {name}"),
                                                    );
                                                }
                                            });
                                    });
                                    let pair = format!("{from}/{to}");
                                    let pair_invalid = from == to;
                                    ui.horizontal(|ui| {
                                        ui.label(egui::RichText::new(&pair).monospace().strong());
                                        let load_btn = ui.add_enabled(
                                            !pair_invalid,
                                            egui::Button::new(tl!("ui.nav.forex_load_pair")),
                                        );
                                        if load_btn.clicked() {
                                            self.forex_from = from.clone();
                                            self.forex_to = to.clone();
                                            self.selected_symbol = pair.clone();
                                            self.fetch_market_feed();
                                            self.fetch_derivatives();
                                        }
                                    });
                                    if pair_invalid {
                                        ui.colored_label(red, tl!("ui.nav.forex_must_differ"));
                                    } else {
                                        // Keep selectors in sync even without Load (for menu parity).
                                        self.forex_from = from.clone();
                                        self.forex_to = to.clone();
                                    }
                                    ui.separator();
                                    ui.label(
                                        egui::RichText::new(tl!("ui.nav.forex_quick_pairs"))
                                            .small(),
                                    );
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

                            egui::CollapsingHeader::new(tl!("ui.nav.section_papers"))
                                .default_open(false)
                                .show(ui, |ui| {
                                    for (sym, desc) in &[
                                        ("EIC", "ui.nav.paper.eic"),
                                        ("UK_CONSOLS", "ui.nav.paper.uk_consols"),
                                        ("SOUTH_SEA", "ui.nav.paper.south_sea"),
                                    ] {
                                        let desc = crate::i18n::tl(desc);
                                        let is_sel = self.selected_symbol == *sym;
                                        if ui
                                            .selectable_label(is_sel, format!("{sym} - {desc}"))
                                            .clicked()
                                        {
                                            self.selected_symbol = sym.to_string();
                                            self.date_preset = DateRangePreset::Historic1850;
                                            self.set_date_preset(DateRangePreset::Historic1850);
                                            self.show_historic_panics = true;
                                        }
                                    }
                                });

                            egui::CollapsingHeader::new(tl!("ui.nav.section_panics"))
                                .default_open(false)
                                .show(ui, |ui| {
                                    for (year, name) in &[
                                        (1720, "ui.nav.panic.y1720"),
                                        (1825, "ui.nav.panic.y1825"),
                                        (1847, "ui.nav.panic.y1847"),
                                        (1857, "ui.nav.panic.y1857"),
                                        (1866, "ui.nav.panic.y1866"),
                                        (1873, "ui.nav.panic.y1873"),
                                        (1929, "ui.nav.panic.y1929"),
                                        (1987, "ui.nav.panic.y1987"),
                                        (2008, "ui.nav.panic.y2008"),
                                        (2020, "ui.nav.panic.y2020"),
                                    ] {
                                        let name = crate::i18n::tl(name);
                                        if ui.button(name.to_string()).clicked() {
                                            self.show_historic_panics = true;
                                            if *year < 1850 {
                                                self.set_date_preset(DateRangePreset::AllTime1720);
                                            } else if *year < 1990 {
                                                self.set_date_preset(DateRangePreset::Historic1850);
                                            } else {
                                                self.set_date_preset(DateRangePreset::Max1990);
                                            }
                                            self.status_message = tlf!(
                                                "ui.shell.status.crisis_year",
                                                year = year,
                                                name = name
                                            );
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
                ActiveWorkspace::Planner => "Planner",
                ActiveWorkspace::Help => "Help",
            };
            let chat_ctx = ChatContext {
                workspace: ws_name,
                symbol: &self.selected_symbol,
                data_source: &self.active_data_source,
                locale: crate::i18n::active_code(),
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
            ActiveWorkspace::Planner => self.render_planner(ui),
            ActiveWorkspace::PortfolioLedger => self.render_portfolio_ledger(ui),
            ActiveWorkspace::Help => self.render_help(ui),
        });

        // Modals
        if self.show_auth_modal {
            egui::Window::new(tl!("ui.shell.auth.title"))
                .collapsible(false)
                .resizable(false)
                .show(ui.ctx(), |ui| {
                    ui.label(tl!("ui.shell.auth.prompt"));
                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.shell.auth.username"));
                        ui.text_edit_singleline(&mut self.auth_input_user);
                    });
                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.shell.auth.password"));
                        ui.text_edit_singleline(&mut self.auth_input_pass);
                    });
                    ui.separator();
                    ui.horizontal(|ui| {
                        if ui.button(tl!("ui.shell.auth.authenticate")).clicked() {
                            self.is_authenticated = true;
                            self.auth_username = self.auth_input_user.clone();
                            self.show_auth_modal = false;
                            self.status_message =
                                tlf!("ui.shell.status.signed_in", name = self.auth_username);
                        }
                        if ui.button(tl!("ui.shell.auth.cancel")).clicked() {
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
        self.render_welcome(ui.ctx());

        if let Some(capture) = &mut self.capture {
            capture.tick(ui.ctx());
        }
    }
}
