use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_data_sources_and_payola(&mut self, ui: &mut egui::Ui) {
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
}
