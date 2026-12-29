use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_fantasy_trading(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("🎮 FANTASY PAPER TRADING ARENA (SPOT & 1x-50x LEVERAGED PERPS)")
                .color(amber),
        );
        ui.label("Risk-free sovereign paper trading sandbox with realistic margin calls and simulated execution:");

        ui.add_space(8.0);

        let mut do_reset = false;
        let mut do_open = false;
        let mut close_id = None;

        let pa_json = self.paper_account.clone();
        if let Some(ref pa) = pa_json {
            if let Some(acc) = pa.get("account") {
                let equity = acc["total_equity"].as_f64().unwrap_or(0.0);
                let avail = acc["available_balance"].as_f64().unwrap_or(0.0);
                let margin = acc["margin_used"].as_f64().unwrap_or(0.0);
                let un_pnl = acc["unrealized_pnl"].as_f64().unwrap_or(0.0);
                let wins = acc["win_count"].as_u64().unwrap_or(0);
                let losses = acc["loss_count"].as_u64().unwrap_or(0);

                // Account Telemetry Header
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("EQUITY: ${equity:.2}"))
                                .size(15.0)
                                .strong(),
                        );
                        ui.colored_label(
                            if un_pnl >= 0.0 { green } else { red },
                            format!("(PnL: {un_pnl:+.2})"),
                        );
                        ui.separator();
                        ui.label(format!("AVAILABLE: ${avail:.2}"));
                        ui.label(format!("MARGIN USED: ${margin:.2}"));
                        ui.separator();
                        ui.colored_label(green, format!("WINS: {wins}"));
                        ui.colored_label(red, format!("LOSSES: {losses}"));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("🔄 Reset Account ($100k)").clicked() {
                                do_reset = true;
                            }
                        });
                    });
                });

                ui.add_space(10.0);
                // Order Placement Ticket
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.strong(egui::RichText::new("NEW ORDER ENTRY TICKET").color(amber));
                    ui.horizontal(|ui| {
                        ui.label("Target Asset:");
                        ui.colored_label(cyan, &self.selected_symbol);
                        ui.separator();

                        ui.label("Side:");
                        if ui
                            .selectable_label(
                                self.paper_order_side == "LONG",
                                egui::RichText::new("LONG / BUY").color(green),
                            )
                            .clicked()
                        {
                            self.paper_order_side = "LONG".to_string();
                        }
                        if ui
                            .selectable_label(
                                self.paper_order_side == "SHORT",
                                egui::RichText::new("🔴 SHORT / SELL").color(red),
                            )
                            .clicked()
                        {
                            self.paper_order_side = "SHORT".to_string();
                        }

                        ui.separator();
                        ui.label("Type:");
                        if ui
                            .selectable_label(
                                self.paper_order_type == "PERP_FUTURES",
                                "Perp Futures",
                            )
                            .clicked()
                        {
                            self.paper_order_type = "PERP_FUTURES".to_string();
                        }
                        if ui
                            .selectable_label(self.paper_order_type == "SPOT", "Spot")
                            .clicked()
                        {
                            self.paper_order_type = "SPOT".to_string();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label("Order Size:");
                        ui.add(
                            egui::DragValue::new(&mut self.paper_quantity)
                                .range(0.01..=1_000_000.0)
                                .speed(0.1),
                        );

                        if self.paper_order_type == "PERP_FUTURES" {
                            ui.separator();
                            ui.label("Leverage Slider:");
                            ui.add(
                                egui::Slider::new(&mut self.paper_leverage, 1.0..=50.0)
                                    .text("x Leverage"),
                            );
                        }

                        ui.separator();
                        if ui
                            .button(
                                egui::RichText::new(format!(
                                    "⚡ EXECUTE FANTASY {} ORDER",
                                    self.paper_order_side
                                ))
                                .color(amber)
                                .strong(),
                            )
                            .clicked()
                        {
                            do_open = true;
                        }
                    });
                });

                ui.add_space(10.0);
                // Active Positions Table
                ui.strong(egui::RichText::new("ACTIVE FANTASY POSITIONS").color(amber));
                if let Some(positions) = acc["positions"].as_array() {
                    egui::Grid::new("paper_positions_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong("ID");
                            ui.strong("Symbol");
                            ui.strong("Side");
                            ui.strong("Leverage");
                            ui.strong("Size");
                            ui.strong("Entry");
                            ui.strong("Mark");
                            ui.strong("Liq Price");
                            ui.strong("Margin");
                            ui.strong("PnL (USD / %)");
                            ui.strong("Action");
                            ui.end_row();

                            for pos in positions {
                                let pid = pos["id"].as_str().unwrap_or("");
                                let sym = pos["symbol"].as_str().unwrap_or("");
                                let side = pos["side"].as_str().unwrap_or("");
                                let lev = pos["leverage"].as_f64().unwrap_or(1.0);
                                let qty = pos["quantity"].as_f64().unwrap_or(0.0);
                                let entry = pos["entry_price"].as_f64().unwrap_or(0.0);
                                let cur = pos["current_price"].as_f64().unwrap_or(0.0);
                                let liq = pos["liquidation_price"].as_f64().unwrap_or(0.0);
                                let marg = pos["margin_allocated"].as_f64().unwrap_or(0.0);
                                let pnl = pos["unrealized_pnl"].as_f64().unwrap_or(0.0);
                                let pnl_pct = pos["unrealized_pnl_pct"].as_f64().unwrap_or(0.0);

                                ui.label(pid);
                                ui.label(sym);
                                ui.colored_label(if side == "LONG" { green } else { red }, side);
                                ui.label(format!("{lev:.0}x"));
                                ui.label(format!("{qty:.2}"));
                                ui.label(format!("{entry:.2}"));
                                ui.label(format!("{cur:.2}"));
                                ui.colored_label(red, format!("{liq:.2}"));
                                ui.label(format!("${marg:.1}"));
                                ui.colored_label(
                                    if pnl >= 0.0 { green } else { red },
                                    format!("{pnl:+.2} ({pnl_pct:+.1}%)"),
                                );

                                if ui.small_button("❌ Close").clicked() {
                                    close_id = Some(pid.to_string());
                                }
                                ui.end_row();
                            }
                        });
                }
            }
        }

        if do_reset {
            self.reset_paper_account();
        }
        if do_open {
            self.open_paper_order();
        }
        if let Some(id) = close_id {
            self.close_paper_position(&id);
        }
    }
}
