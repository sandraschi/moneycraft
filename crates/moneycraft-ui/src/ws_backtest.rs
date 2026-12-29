use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_backtester(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);

        ui.heading(egui::RichText::new("⚙️ HIGH-SPEED MONTE CARLO BACKTESTER").color(amber));
        ui.label(
            "Simulate quantitative strategies over multi-asset historical tick distributions:",
        );

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Strategy ID:");
                ui.text_edit_singleline(&mut self.strategy_name);
            });
            ui.horizontal(|ui| {
                ui.label("Initial Capital ($):");
                ui.add(
                    egui::DragValue::new(&mut self.initial_capital)
                        .range(1000.0..=10_000_000.0)
                        .speed(5000.0),
                );
            });
            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new("▶ Run 10,000-Path Simulation")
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
                ui.strong(egui::RichText::new("SIMULATION SUMMARY").color(green));
                ui.separator();
                ui.label(format!(
                    "Strategy: {}",
                    res["strategy"].as_str().unwrap_or("")
                ));
                ui.label(format!(
                    "Final Capital: ${:.2}",
                    res["final_equity"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Net Profit: ${:.2} (+{:.1}%)",
                    res["net_profit"].as_f64().unwrap_or(0.0),
                    res["roi_percentage"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Sharpe Ratio: {:.2}",
                    res["sharpe_ratio"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Max Drawdown: {:.1}%",
                    res["max_drawdown_pct"].as_f64().unwrap_or(0.0)
                ));
                ui.label(format!(
                    "Win Rate: {:.1}%",
                    res["win_rate"].as_f64().unwrap_or(0.0) * 100.0
                ));
                ui.label(format!(
                    "Total Simulated Trades: {}",
                    res["trades_count"].as_u64().unwrap_or(0)
                ));
            });
        }
    }
}
