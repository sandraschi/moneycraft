use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    /// The desk (workspace) button row under the menu bar.
    pub(crate) fn shell_desks(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);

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
    }

    /// The header ribbon: banner, live summary of the selected symbol and
    /// the language picker.
    pub(crate) fn shell_header(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);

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
                        self.language_picker(ui);
                    });
                });
            });
        }
    }

    /// The news wire panel under the header ribbon.
    pub(crate) fn shell_news_wire(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);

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
                    ui.label(egui::RichText::new(tl!("ui.shell.news_example")).weak())
                        .on_hover_text(tl!("ui.common.example_data"));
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
    }

    /// The bottom status bar with the command box.
    pub(crate) fn shell_status_bar(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);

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
    }
}
