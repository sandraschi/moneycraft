use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    /// The left navigation panel.
    pub(crate) fn shell_nav(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let red = theme_red(ui);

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
                                .id_salt("ui.nav.section_functions")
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
                                .id_salt("ui.nav.section_indices")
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
                                .id_salt("ui.nav.section_stocks")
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
                                .id_salt("ui.nav.section_forex")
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
                                .id_salt("ui.nav.section_papers")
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
                                .id_salt("ui.nav.section_panics")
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
    }

    /// The optional right chat dock, then the central panel that draws the
    /// active workspace. The central panel must come after every side panel.
    pub(crate) fn shell_central(&mut self, ui: &mut egui::Ui) {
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
    }
}
