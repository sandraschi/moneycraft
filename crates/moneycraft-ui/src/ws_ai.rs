use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_ai_workflows(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("AGENTIC AI QUANT WORKFLOWS (BLOOMBERG ASKB // BQUANT)")
                .color(amber),
        );
        ui.label("Execute institutional generative workflows grounded in sovereign real-time market data:");

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::StrategyGen, "1. Code Strategy Gen (BQuant)").clicked() {
                self.ai_mode = AiWorkflowMode::StrategyGen;
                self.ai_prompt = "Build a mean-reverting statistical arbitrage model on KOSPI vs DJIA".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::MacroStressTest, "2. Macro Stress-Test (PORT)").clicked() {
                self.ai_mode = AiWorkflowMode::MacroStressTest;
                self.ai_prompt = "Simulate 50bps ECB rate cut coupled with hawkish BOJ 25bps hike".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::SentimentAlpha, "3. NLP Sentiment Alpha").clicked() {
                self.ai_mode = AiWorkflowMode::SentimentAlpha;
                self.ai_prompt = "Analyze breaking central bank speeches and quantify hawkish semantic drift".to_string();
            }
            if ui.selectable_label(self.ai_mode == AiWorkflowMode::ExecutionRouter, "4. Smart Order Routing (SOR)").clicked() {
                self.ai_mode = AiWorkflowMode::ExecutionRouter;
                self.ai_prompt = "Slice 5,000,000 EUR block order across dark pools and ECNs to minimize slippage".to_string();
            }
        });

        ui.add_space(10.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Target Symbol:").strong());
                ui.colored_label(cyan, &self.selected_symbol);
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Agent Prompt / Scenario Input:")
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
                    egui::RichText::new("⚡ Execute AI Quant Workflow")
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
                ui.strong(egui::RichText::new("WORKFLOW TELEMETRY & RESULTS").color(green));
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
