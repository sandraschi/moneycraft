use super::*;
use crate::tl;

impl MoneyCraftGui {
    pub(crate) fn render_ai_workflows(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let cyan = theme_cyan(ui);

        ui.heading(egui::RichText::new(tl!("ui.ai.title")).color(amber));
        ui.label(tl!("ui.ai.intro"));
        crate::planner_ui::warning(
            ui,
            &crate::skin::palette(ui.ctx()),
            tl!("ui.common.example_data"),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::StrategyGen, tl!("ui.ai.mode_strategy_gen")).clicked() {
                self.ai_mode = AiWorkflowMode::StrategyGen;
                self.ai_prompt = "Build a mean-reverting statistical arbitrage model on KOSPI vs DJIA".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::MacroStressTest, tl!("ui.ai.mode_macro_stress")).clicked() {
                self.ai_mode = AiWorkflowMode::MacroStressTest;
                self.ai_prompt = "Simulate 50bps ECB rate cut coupled with hawkish BOJ 25bps hike".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::SentimentAlpha, tl!("ui.ai.mode_sentiment")).clicked() {
                self.ai_mode = AiWorkflowMode::SentimentAlpha;
                self.ai_prompt = "Analyze breaking central bank speeches and quantify hawkish semantic drift".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::ExecutionRouter, tl!("ui.ai.mode_order_routing")).clicked() {
                self.ai_mode = AiWorkflowMode::ExecutionRouter;
                self.ai_prompt = "Slice 5,000,000 EUR block order across dark pools and ECNs to minimize slippage".to_string();
            }
        });

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(tl!("ui.ai.target_symbol")).strong());
                ui.colored_label(cyan, &self.selected_symbol);
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(tl!("ui.ai.prompt_label"))
                    .monospace()
                    .color(amber),
            );
            ui.add(
                egui::TextEdit::multiline(&mut self.ai_prompt)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );

            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new(tl!("ui.ai.execute"))
                        .color(amber)
                        .strong(),
                )
                .clicked()
            {
                self.run_ai_workflow();
            }
        });

        ui.add_space(12.0);
        if let Some(ref res) = self.ai_result {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.strong(egui::RichText::new(tl!("ui.ai.results_title")).color(green));
                ui.separator();
                let pretty_json = serde_json::to_string_pretty(res).unwrap_or_default();
                ui.add(
                    egui::TextEdit::multiline(&mut pretty_json.as_str())
                        .font(egui::TextStyle::Monospace)
                        .desired_rows(15)
                        .desired_width(f32::INFINITY),
                );
            });
        }
    }
}
