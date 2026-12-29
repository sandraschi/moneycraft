use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_fantasy_trading(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);
        let cyan = theme_cyan(ui);

        ui.heading(egui::RichText::new(tl!("ui.fantasy.title")).color(amber));
        ui.label(tl!("ui.fantasy.intro"));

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
                            egui::RichText::new(tlf!(
                                "ui.fantasy.equity",
                                amount = format!("{equity:.2}")
                            ))
                            .size(15.0)
                            .strong(),
                        );
                        ui.colored_label(
                            if un_pnl >= 0.0 { green } else { red },
                            tlf!("ui.fantasy.account_pnl", amount = format!("{un_pnl:+.2}")),
                        );
                        ui.separator();
                        ui.label(tlf!("ui.fantasy.available", amount = format!("{avail:.2}")));
                        ui.label(tlf!(
                            "ui.fantasy.margin_used",
                            amount = format!("{margin:.2}")
                        ));
                        ui.separator();
                        ui.colored_label(green, tlf!("ui.fantasy.wins", count = wins));
                        ui.colored_label(red, tlf!("ui.fantasy.losses", count = losses));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(tl!("ui.fantasy.reset_account")).clicked() {
                                do_reset = true;
                            }
                        });
                    });
                });

                ui.add_space(10.0);
                // Order Placement Ticket
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.strong(egui::RichText::new(tl!("ui.fantasy.ticket_title")).color(amber));
                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.fantasy.target_asset"));
                        ui.colored_label(cyan, &self.selected_symbol);
                        ui.separator();

                        ui.label(tl!("ui.fantasy.side"));
                        if ui
                            .selectable_label(
                                self.paper_order_side == "LONG",
                                egui::RichText::new(tl!("ui.fantasy.side_long")).color(green),
                            )
                            .clicked()
                        {
                            self.paper_order_side = "LONG".to_string();
                        }
                        if ui
                            .selectable_label(
                                self.paper_order_side == "SHORT",
                                egui::RichText::new(tl!("ui.fantasy.side_short")).color(red),
                            )
                            .clicked()
                        {
                            self.paper_order_side = "SHORT".to_string();
                        }

                        ui.separator();
                        ui.label(tl!("ui.fantasy.order_type"));
                        if ui
                            .selectable_label(
                                self.paper_order_type == "PERP_FUTURES",
                                tl!("ui.fantasy.type_perp"),
                            )
                            .clicked()
                        {
                            self.paper_order_type = "PERP_FUTURES".to_string();
                        }
                        if ui
                            .selectable_label(
                                self.paper_order_type == "SPOT",
                                tl!("ui.fantasy.type_spot"),
                            )
                            .clicked()
                        {
                            self.paper_order_type = "SPOT".to_string();
                        }
                    });

                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.fantasy.order_size"));
                        ui.add(
                            egui::DragValue::new(&mut self.paper_quantity)
                                .range(0.01..=1_000_000.0)
                                .speed(0.1),
                        );

                        if self.paper_order_type == "PERP_FUTURES" {
                            ui.separator();
                            ui.label(tl!("ui.fantasy.leverage_slider"));
                            ui.add(
                                egui::Slider::new(&mut self.paper_leverage, 1.0..=50.0)
                                    .text(tl!("ui.fantasy.leverage_unit")),
                            );
                        }

                        ui.separator();
                        if ui
                            .button(
                                egui::RichText::new(tlf!(
                                    "ui.fantasy.execute_order",
                                    side = self.paper_order_side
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
                ui.strong(egui::RichText::new(tl!("ui.fantasy.positions_title")).color(amber));
                if let Some(positions) = acc["positions"].as_array() {
                    egui::Grid::new("paper_positions_grid")
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong(tl!("ui.fantasy.col_id"));
                            ui.strong(tl!("ui.fantasy.col_symbol"));
                            ui.strong(tl!("ui.fantasy.col_side"));
                            ui.strong(tl!("ui.fantasy.col_leverage"));
                            ui.strong(tl!("ui.fantasy.col_size"));
                            ui.strong(tl!("ui.fantasy.col_entry"));
                            ui.strong(tl!("ui.fantasy.col_mark"));
                            ui.strong(tl!("ui.fantasy.col_liq_price"));
                            ui.strong(tl!("ui.fantasy.col_margin"));
                            ui.strong(tl!("ui.fantasy.col_pnl"));
                            ui.strong(tl!("ui.fantasy.col_action"));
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

                                if ui.small_button(tl!("ui.fantasy.close_position")).clicked() {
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
