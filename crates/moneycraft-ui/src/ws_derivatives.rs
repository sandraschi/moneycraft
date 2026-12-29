use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_crypto_derivatives(&mut self, ui: &mut egui::Ui) {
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
}
