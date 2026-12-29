use super::*;
use crate::tl;

impl MoneyCraftGui {
    pub(crate) fn render_help(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(egui::RichText::new(tl!("ui.help.title")).color(amber));
            ui.label(tl!("ui.help.intro"));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button(tl!("ui.help.go_terminal")).clicked() {
                    self.active_workspace = ActiveWorkspace::Terminal;
                    self.fetch_market_feed();
                }
                if ui.button(tl!("ui.help.go_data_sources")).clicked() {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
                if ui.button(tl!("ui.help.go_wealth_sim")).clicked() {
                    self.active_workspace = ActiveWorkspace::PersonalWealth;
                    self.run_wealth_simulation();
                }
                if ui.button(tl!("ui.help.go_paper_trading")).clicked() {
                    self.active_workspace = ActiveWorkspace::FantasyTrading;
                    self.fetch_paper_account();
                }
            });
            ui.add_space(8.0);

            egui::CollapsingHeader::new(tl!("ui.help.around.heading"))
                .id_salt("ui.help.around.heading")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.around.sidebar"));
                    ui.label(tl!("ui.help.around.menu_bar"));
                    ui.label(tl!("ui.help.around.top_right"));
                    ui.label(tl!("ui.help.around.news_wire"));
                    ui.label(tl!("ui.help.around.status_line"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.chart.heading"))
                .id_salt("ui.help.chart.heading")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.chart.feed_source"));
                    ui.label(tl!("ui.help.chart.range"));
                    ui.label(tl!("ui.help.chart.style"));
                    ui.label(tl!("ui.help.chart.overlays"));
                    ui.label(tl!("ui.help.chart.panics"));
                    ui.label(tl!("ui.help.chart.hover"));
                    ui.colored_label(green, tl!("ui.help.chart.wheel_zoom"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.symbols.heading"))
                .id_salt("ui.help.symbols.heading")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.symbols.indices"));
                    ui.label(tl!("ui.help.symbols.stocks"));
                    ui.label(tl!("ui.help.symbols.forex"));
                    ui.label(tl!("ui.help.symbols.majors"));
                    ui.colored_label(red, tl!("ui.help.symbols.delayed_only"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.sources.heading"))
                .id_salt("ui.help.sources.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.sources.synthetic"));
                    ui.label(tl!("ui.help.sources.crypto"));
                    ui.label(tl!("ui.help.sources.yahoo"));
                    ui.label(tl!("ui.help.sources.ecb"));
                    ui.label(tl!("ui.help.sources.payola"));
                    if ui.button(tl!("ui.help.sources.open_matrix")).clicked() {
                        self.active_workspace = ActiveWorkspace::DataSources;
                    }
                });

            egui::CollapsingHeader::new(tl!("ui.help.compare.heading"))
                .id_salt("ui.help.compare.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.compare.normalized"));
                    ui.label(tl!("ui.help.compare.legend"));
                    ui.label(tl!("ui.help.compare.base_line"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.derivatives.heading"))
                .id_salt("ui.help.derivatives.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.derivatives.funding"));
                    ui.label(tl!("ui.help.derivatives.heatmap"));
                    ui.label(tl!("ui.help.derivatives.scope"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.paper.heading"))
                .id_salt("ui.help.paper.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.paper.orders"));
                    ui.label(tl!("ui.help.paper.liquidation"));
                    ui.label(tl!("ui.help.paper.reset"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.ai.heading"))
                .id_salt("ui.help.ai.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.ai.strategy_gen"));
                    ui.label(tl!("ui.help.ai.stress_test"));
                    ui.label(tl!("ui.help.ai.sentiment_alpha"));
                    ui.label(tl!("ui.help.ai.execution_router"));
                    ui.label(tl!("ui.help.ai.prompt_box"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.tools.heading"))
                .id_salt("ui.help.tools.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.tools.auditor"));
                    ui.label(tl!("ui.help.tools.backtester"));
                    ui.label(tl!("ui.help.tools.ledger"));
                });

            egui::CollapsingHeader::new(tl!("ui.help.notes.heading"))
                .id_salt("ui.help.notes.heading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label(tl!("ui.help.notes.mouse"));
                    ui.label(tl!("ui.help.notes.contrast"));
                    ui.colored_label(red, tl!("ui.help.notes.honesty"));
                });
        });
    }
}
