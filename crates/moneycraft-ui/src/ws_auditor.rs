use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_honeypot_auditor(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();

        ui.heading(egui::RichText::new("🛡️ EVM SMART CONTRACT HONEYPOT AUDITOR").color(amber));
        ui.label("Detect hidden transfer taxes, blacklist privileges, and malicious proxy traps:");

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Contract Address:");
                ui.text_edit_singleline(&mut self.audit_address);
            });
            ui.horizontal(|ui| {
                ui.label("Blockchain:");
                ui.text_edit_singleline(&mut self.audit_chain);
            });
            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new("🔍 Audit Contract In Sandbox")
                        .color(amber)
                        .strong(),
                )
                .clicked()
            {
                self.run_audit();
            }
        });

        if let Some(ref rep) = self.audit_report {
            if let Some(report) = rep.get("report") {
                ui.add_space(12.0);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    let is_hp = report["is_honeypot"].as_bool().unwrap_or(false);
                    let score = report["risk_score_0_to_100"].as_u64().unwrap_or(0);
                    let verdict = report["audit_verdict"].as_str().unwrap_or("");

                    let (status_text, score_color) = if is_hp {
                        ("🚨 HONEYPOT / HIGH-RISK SCAM DETECTED", red)
                    } else {
                        ("✅ VERIFIED CLEAN / SAFE CONTRACT", green)
                    };

                    ui.colored_label(
                        score_color,
                        egui::RichText::new(status_text).strong().size(15.0),
                    );
                    ui.label(format!("Risk Score: {score}/100"));
                    ui.label(format!("Verdict: {verdict}"));
                    ui.separator();

                    ui.label(format!("Buy Tax: {}%", report["buy_tax_pct"]));
                    ui.label(format!("Sell Tax: {}%", report["sell_tax_pct"]));
                    ui.label(format!("Can Mint Tokens: {}", report["can_mint_tokens"]));
                    ui.label(format!(
                        "Can Blacklist Wallets: {}",
                        report["can_blacklist_wallets"]
                    ));
                    ui.label(format!("Liquidity Locked: {}", report["liquidity_locked"]));
                });
            }
        }
    }
}
