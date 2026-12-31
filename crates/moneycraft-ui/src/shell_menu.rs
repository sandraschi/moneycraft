use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    /// The desktop menu bar, the first top panel of the shell.
    pub(crate) fn shell_menu_bar(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);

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
                    if ui.button(tl!("ui.menu.user_guide")).clicked() {
                        let url = moneycraft_user_guide_url();
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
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
                    // Its usual place, the header ribbon, is hidden there.
                    if self.active_workspace == ActiveWorkspace::Planner {
                        self.language_picker(ui);
                    }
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
    }
}

fn moneycraft_user_guide_url() -> String {
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..4 {
            if let Some(d) = dir {
                let candidate = d.join("docs").join("guide").join("index.md");
                if candidate.is_file() {
                    let normalized = candidate.to_string_lossy().replace('\\', "/");
                    return format!("file:///{normalized}");
                }
                dir = d.parent();
            } else {
                break;
            }
        }
    }
    "https://github.com/sandraschi/moneycraft/blob/master/docs/guide/index.md".to_string()
}
