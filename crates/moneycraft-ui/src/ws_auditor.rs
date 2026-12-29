use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_honeypot_auditor(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);

        ui.heading(egui::RichText::new(tl!("ui.auditor.title")).color(amber));
        ui.label(tl!("ui.auditor.intro"));

        ui.add_space(8.0);
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(tl!("ui.auditor.contract_address"));
                ui.text_edit_singleline(&mut self.audit_address);
            });
            ui.horizontal(|ui| {
                ui.label(tl!("ui.auditor.blockchain"));
                ui.text_edit_singleline(&mut self.audit_chain);
            });
            ui.add_space(6.0);
            if ui
                .button(
                    egui::RichText::new(tl!("ui.auditor.run"))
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
                        (tl!("ui.auditor.status_honeypot"), red)
                    } else {
                        (tl!("ui.auditor.status_clean"), green)
                    };

                    ui.colored_label(
                        score_color,
                        egui::RichText::new(status_text).strong().size(15.0),
                    );
                    ui.label(tlf!("ui.auditor.risk_score", score = score));
                    ui.label(tlf!("ui.auditor.verdict", verdict = verdict));
                    ui.separator();

                    ui.label(tlf!("ui.auditor.buy_tax", pct = report["buy_tax_pct"]));
                    ui.label(tlf!("ui.auditor.sell_tax", pct = report["sell_tax_pct"]));
                    ui.label(tlf!(
                        "ui.auditor.can_mint",
                        value = report["can_mint_tokens"]
                    ));
                    ui.label(tlf!(
                        "ui.auditor.can_blacklist",
                        value = report["can_blacklist_wallets"]
                    ));
                    ui.label(tlf!(
                        "ui.auditor.liquidity_locked",
                        value = report["liquidity_locked"]
                    ));
                });
            }
        }
    }
}
