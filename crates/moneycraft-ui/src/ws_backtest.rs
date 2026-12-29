use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_backtester(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);

        ui.heading(egui::RichText::new(tl!("ui.backtest.title")).color(amber));
        ui.label(tl!("ui.backtest.intro"));
        crate::planner_ui::warning(
            ui,
            &crate::skin::palette(ui.ctx()),
            tl!("ui.common.example_data"),
        );

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(tl!("ui.backtest.strategy_id"));
                ui.text_edit_singleline(&mut self.strategy_name);
            });
            ui.horizontal(|ui| {
                ui.label(tl!("ui.backtest.initial_capital"));
                ui.add(
                    egui::DragValue::new(&mut self.initial_capital)
                        .range(1000.0..=10_000_000.0)
                        .speed(5000.0),
                );
            });
            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new(tl!("ui.backtest.run"))
                        .color(amber)
                        .strong(),
                )
                .clicked()
            {
                self.run_backtest();
            }
        });

        if let Some(ref res) = self.backtest_result {
            ui.add_space(12.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong(egui::RichText::new(tl!("ui.backtest.summary_title")).color(green));
                ui.separator();
                ui.label(tlf!(
                    "ui.backtest.strategy",
                    name = res["strategy"].as_str().unwrap_or("")
                ));
                ui.label(tlf!(
                    "ui.backtest.final_capital",
                    amount = format!("{:.2}", res["final_equity"].as_f64().unwrap_or(0.0))
                ));
                ui.label(tlf!(
                    "ui.backtest.net_profit",
                    amount = format!("{:.2}", res["net_profit"].as_f64().unwrap_or(0.0)),
                    roi = format!("{:.1}", res["roi_percentage"].as_f64().unwrap_or(0.0))
                ));
                ui.label(tlf!(
                    "ui.backtest.sharpe_ratio",
                    ratio = format!("{:.2}", res["sharpe_ratio"].as_f64().unwrap_or(0.0))
                ));
                ui.label(tlf!(
                    "ui.backtest.max_drawdown",
                    pct = format!("{:.1}", res["max_drawdown_pct"].as_f64().unwrap_or(0.0))
                ));
                ui.label(tlf!(
                    "ui.backtest.win_rate",
                    pct = format!("{:.1}", res["win_rate"].as_f64().unwrap_or(0.0) * 100.0)
                ));
                ui.label(tlf!(
                    "ui.backtest.total_trades",
                    count = res["trades_count"].as_u64().unwrap_or(0)
                ));
            });
        }
    }
}
