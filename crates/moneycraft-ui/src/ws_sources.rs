use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_data_sources_and_payola(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let cyan = theme_cyan(ui);
        let purple = theme_purple(ui);

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(egui::RichText::new(tl!("ui.sources.title")).color(amber));
            ui.label(tl!("ui.sources.intro"));
            ui.add_space(8.0);

            // 1. Diagnostics HUD Bar
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(tlf!(
                            "ui.sources.active_provider",
                            provider = self.active_data_source.to_uppercase()
                        ))
                        .strong()
                        .size(15.0),
                    );
                    ui.separator();
                    ui.colored_label(
                        green,
                        tlf!("ui.sources.your_data_fee", fee = "0.00 \u{20ac}"),
                    );
                    ui.separator();
                    ui.colored_label(
                        cyan,
                        tlf!(
                            "ui.sources.bloomberg_avoided",
                            low = "24,000 $",
                            high = "32,000 $"
                        ),
                    );
                    ui.separator();
                    if self.active_data_source == "synthetic" {
                        ui.colored_label(cyan, tl!("ui.sources.mode_synthetic"));
                    } else if self.active_data_source == "yahoo" {
                        ui.colored_label(amber, tl!("ui.sources.mode_delayed"));
                    } else {
                        ui.colored_label(green, tl!("ui.sources.mode_live"));
                    }
                });
            });

            ui.add_space(10.0);
            ui.strong(egui::RichText::new(tl!("ui.sources.available_providers")).color(amber));
            ui.add_space(4.0);

            let sources = moneycraft_feed::MarketFeed::list_data_sources();
            egui::Grid::new("data_sources_grid")
                .num_columns(3)
                .spacing([12.0, 12.0])
                .show(ui, |ui| {
                    let mut col_count = 0;
                    for s in sources {
                        let is_active = self.active_data_source.eq_ignore_ascii_case(&s.id);
                        let border_color = if is_active {
                            green
                        } else {
                            ui.visuals().widgets.noninteractive.bg_stroke.color
                        };

                        egui::Frame::group(ui.style())
                            .stroke(Stroke::new(if is_active { 2.0 } else { 1.0 }, border_color))
                            .fill(ui.visuals().faint_bg_color)
                            .show(ui, |ui| {
                                ui.set_width(280.0);
                                ui.set_height(260.0);

                                ui.horizontal(|ui| {
                                    ui.strong(egui::RichText::new(&s.name).size(14.0));
                                    if is_active {
                                        ui.colored_label(green, tl!("ui.sources.active_badge"));
                                    }
                                });

                                ui.horizontal(|ui| {
                                    let delay_color = if s.delay_seconds == 0 {
                                        green
                                    } else if s.delay_seconds <= 900 {
                                        amber
                                    } else {
                                        cyan
                                    };
                                    ui.colored_label(delay_color, &s.delay_label);
                                    ui.separator();
                                    let cost_color = if !s.is_payola { green } else { purple };
                                    ui.colored_label(cost_color, &s.cost_label);
                                });

                                ui.label(
                                    egui::RichText::new(tlf!(
                                        "ui.sources.auth",
                                        auth = s.auth_type
                                    ))
                                    .small()
                                    .monospace(),
                                );
                                ui.label(&s.description);
                                ui.separator();
                                ui.label(
                                    egui::RichText::new(&s.payola_breakdown)
                                        .small()
                                        .color(ui.visuals().weak_text_color()),
                                );

                                ui.add_space(4.0);
                                if is_active {
                                    ui.colored_label(green, tl!("ui.sources.currently_feeding"));
                                } else {
                                    let btn_label = if s.is_payola {
                                        tlf!("ui.sources.test_select", provider = s.name)
                                    } else {
                                        tlf!("ui.sources.switch_to", provider = s.name)
                                    };
                                    if ui.button(btn_label).clicked() {
                                        self.active_data_source = s.id.clone();
                                        self.fetch_market_feed();
                                        self.fetch_multi_comparison();
                                    }
                                }
                            });

                        col_count += 1;
                        if col_count % 3 == 0 {
                            ui.end_row();
                        }
                    }
                });

            ui.add_space(16.0);
            // 3. Deep Dive Educational Guide on Exchange Payola
            egui::Frame::group(ui.style())
                .fill(ui.visuals().faint_bg_color)
                .show(ui, |ui| {
                    ui.strong(
                        egui::RichText::new(tl!("ui.sources.guide_title"))
                            .color(cyan)
                            .size(15.0),
                    );
                    ui.add_space(6.0);

                    ui.label(egui::RichText::new(tl!("ui.sources.guide_monopoly_head")).strong());
                    ui.label(tl!("ui.sources.guide_monopoly_body"));
                    ui.add_space(4.0);

                    ui.label(egui::RichText::new(tl!("ui.sources.guide_delay_head")).strong());
                    ui.label(tl!("ui.sources.guide_delay_body"));
                    ui.add_space(4.0);

                    ui.label(egui::RichText::new(tl!("ui.sources.guide_crypto_head")).strong());
                    ui.label(tl!("ui.sources.guide_crypto_body"));
                    ui.add_space(4.0);

                    ui.label(
                        egui::RichText::new(tlf!("ui.sources.guide_quants_head", cost = "$30,000"))
                            .strong(),
                    );
                    ui.label(tlf!(
                        "ui.sources.guide_quants_body",
                        opra_fee = "$1.50",
                        network_fee = "$1.25",
                        port = 7496
                    ));
                });
        });
    }
}
