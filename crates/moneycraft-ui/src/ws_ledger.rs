use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_portfolio_ledger(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);

        ui.heading(egui::RichText::new(tl!("ui.ledger.title")).color(amber));
        ui.label(tl!("ui.ledger.intro"));

        ui.add_space(8.0);
        let Some(ref p) = self.portfolio_data else {
            ui.label(tl!("ui.ledger.not_loaded"));
            return;
        };
        if let Some(err) = p.get("valuation_error").and_then(|v| v.as_str()) {
            ui.colored_label(red, err);
        }
        let empty = p["count"].as_u64().unwrap_or(0) == 0;
        if empty {
            ui.label(egui::RichText::new(tl!("ui.ledger.empty")).strong());
            ui.label(tl!("ui.ledger.add_first"));
            ui.monospace("moneycraft-mcp ledger-add SAP.DE --side BUY --quantity 10 --price 228 --venue flatex");
            ui.monospace(
                "moneycraft-mcp ledger-add EUR --side BUY --quantity 3500 --price 1 --venue george",
            );
            ui.label(tl!("ui.ledger.import_csv"));
            ui.monospace("moneycraft-mcp ledger-import ~/export.csv --venue flatex");
            return;
        }

        if let Some(totals) = p["totals_by_currency"].as_object() {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                for (ccy, t) in totals {
                    let mv = t["market_value"].as_f64().unwrap_or(0.0);
                    let up = t["unrealized_pnl"].as_f64().unwrap_or(0.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{ccy}: {mv:.2}"))
                                .size(16.0)
                                .strong(),
                        );
                        ui.colored_label(
                            if up >= 0.0 { green } else { red },
                            tlf!("ui.ledger.unrealized", amount = format!("{up:+.2}")),
                        );
                    });
                }
            });
            ui.add_space(4.0);
        }

        if let Some(positions) = p["positions"].as_array() {
            egui::Grid::new("positions_grid")
                .striped(true)
                .min_col_width(80.0)
                .show(ui, |ui| {
                    ui.strong(tl!("ui.ledger.col_symbol"));
                    ui.strong(tl!("ui.ledger.col_class"));
                    ui.strong(tl!("ui.ledger.col_currency"));
                    ui.strong(tl!("ui.ledger.col_quantity"));
                    ui.strong(tl!("ui.ledger.col_avg_cost"));
                    ui.strong(tl!("ui.ledger.col_current"));
                    ui.strong(tl!("ui.ledger.col_market_value"));
                    ui.strong(tl!("ui.ledger.col_pnl"));
                    ui.end_row();

                    for pos in positions {
                        let sym = pos["symbol"].as_str().unwrap_or("");
                        let cls = pos["asset_class"].as_str().unwrap_or("");
                        let ccy = pos["currency"].as_str().unwrap_or("");
                        let qty = pos["quantity"].as_f64().unwrap_or(0.0);
                        let avg = pos["avg_cost"].as_f64().unwrap_or(0.0);
                        let cur = pos["current_price"].as_f64();
                        let mv = pos["market_value"].as_f64();
                        let pnl = pos["unrealized_pnl"].as_f64();

                        ui.label(sym);
                        ui.label(cls);
                        ui.label(ccy);
                        ui.label(format!("{qty:.2}"));
                        ui.label(format!("{avg:.4}"));
                        match cur {
                            Some(c) => ui.label(format!("{c:.4}")).highlight(),
                            None => ui.weak(tl!("ui.ledger.no_quote")),
                        };
                        match mv {
                            Some(m) => ui.label(format!("{m:.2}")).highlight(),
                            None => ui.weak("-"),
                        };
                        match pnl {
                            Some(v) => ui.colored_label(
                                if v >= 0.0 { green } else { red },
                                format!("{v:+.2}"),
                            ),
                            None => ui.weak("-"),
                        };
                        ui.end_row();
                    }
                });
        }

        ui.add_space(4.0);
        if let Some(kest) = p["kest_by_currency"].as_object() {
            for (ccy, k) in kest {
                let realized = k["realized_ytd"].as_f64().unwrap_or(0.0);
                let est = k["kest_estimate"].as_f64().unwrap_or(0.0);
                ui.label(tlf!(
                    "ui.ledger.realized_ytd",
                    currency = ccy,
                    realized = format!("{realized:+.2}"),
                    estimate = format!("{est:.2}")
                ));
            }
        }
        ui.label(
            egui::RichText::new(tl!("ui.ledger.kest_disclaimer"))
                .small()
                .weak(),
        );
    }
}
