use super::*;
use crate::{tl, tlf};

impl MoneyCraftGui {
    pub(crate) fn render_personal_wealth(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red(ui);
        let cyan = theme_cyan(ui);

        ui.heading(egui::RichText::new(tl!("ui.wealth.title")).color(amber));
        ui.label(tl!("ui.wealth.intro"));

        ui.add_space(8.0);
        let mut recompute = false;

        // 1. Interactive Inputs Panel
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong(egui::RichText::new(tl!("ui.wealth.accounts_title")).color(amber));
            ui.columns(3, |cols| {
                // Column 1: Monthly Cashflow
                cols[0].label(egui::RichText::new(tl!("ui.wealth.section_cashflow")).strong());
                cols[0].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.monthly_income"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.monthly_income_eur)
                                .range(500.0..=20000.0)
                                .speed(50.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[0].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.living_expenses"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.monthly_living_costs_eur)
                                .range(200.0..=15000.0)
                                .speed(50.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[0].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.checking_balance"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.checking_balance_eur)
                                .range(0.0..=50000.0)
                                .speed(100.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });

                // Column 2: Fixed Income & Bausparer
                cols[1].label(egui::RichText::new(tl!("ui.wealth.section_savings")).strong());
                cols[1].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.festgeld_principal"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.festgeld_principal_eur)
                                .range(0.0..=200000.0)
                                .speed(500.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.festgeld_rate_term"));
                    if ui
                        .add(
                            egui::DragValue::new(
                                &mut self.wealth_config.festgeld_interest_rate_pct,
                            )
                            .range(0.1..=8.0)
                            .speed(0.1)
                            .suffix(" %"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                    ui.label(tl!("ui.wealth.festgeld_for"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.festgeld_term_years)
                                .range(1.0..=10.0)
                                .speed(1.0)
                                .suffix(tl!("ui.wealth.suffix_years")),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.bausparer_deposit"));
                    if ui
                        .add(
                            egui::DragValue::new(
                                &mut self.wealth_config.bausparer_monthly_deposit_eur,
                            )
                            .range(0.0..=500.0)
                            .speed(10.0)
                            .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.bausparer_balance"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.bausparer_balance_eur)
                                .range(0.0..=100000.0)
                                .speed(250.0)
                                .suffix(" €"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });

                // Column 3: The Inflation Monster
                cols[2].label(egui::RichText::new(tl!("ui.wealth.section_inflation")).strong());
                cols[2].horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.wealth.inflation_rate"));
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.inflation_run_rate_pct)
                                .range(0.5..=15.0)
                                .speed(0.1)
                                .suffix(" %"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                // Label and slider on separate lines: side by side they are wider
                // than the column and push the whole screen past the right edge.
                cols[2].vertical(|ui| {
                    ui.label(tl!("ui.wealth.simulate_forward"));
                    if ui
                        .add(
                            egui::Slider::new(&mut self.wealth_config.simulation_years, 1..=10)
                                .text(tl!("ui.wealth.slider_years")),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
            });
        });

        if recompute {
            self.run_wealth_simulation();
        }

        ui.add_space(8.0);
        if let Some(ref rep_val) = self.wealth_report {
            let total_liq = rep_val["current_total_liquid_eur"].as_f64().unwrap_or(0.0);
            let free_cf = rep_val["monthly_free_cashflow_eur"].as_f64().unwrap_or(0.0);
            let annual_interest = rep_val["annual_nominal_interest_eur"]
                .as_f64()
                .unwrap_or(0.0);
            let annual_inflation_drag =
                rep_val["annual_inflation_drag_eur"].as_f64().unwrap_or(0.0);
            let net_real_yield = rep_val["net_real_yield_pct"].as_f64().unwrap_or(0.0);
            let halve_years = rep_val["years_to_halve_purchasing_power"]
                .as_f64()
                .unwrap_or(0.0);

            // 2. Big Numbers Diagnostic HUD
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(tlf!(
                            "ui.wealth.hud_current_savings",
                            amount = format!("{total_liq:.0}")
                        ))
                        .size(15.0)
                        .strong(),
                    );
                    ui.separator();
                    ui.colored_label(
                        green,
                        tlf!(
                            "ui.wealth.hud_monthly_flow",
                            amount = format!("{free_cf:.0}")
                        ),
                    );
                    ui.separator();
                    ui.label(tlf!(
                        "ui.wealth.hud_interest_earned",
                        amount = format!("{annual_interest:.0}")
                    ));
                    ui.separator();
                    ui.colored_label(
                        red,
                        tlf!(
                            "ui.wealth.hud_inflation_erosion",
                            amount = format!("{annual_inflation_drag:.0}")
                        ),
                    );
                    ui.separator();

                    let net_color = if net_real_yield >= 0.0 { green } else { red };
                    ui.colored_label(
                        net_color,
                        tlf!(
                            "ui.wealth.hud_net_real_return",
                            rate = format!("{net_real_yield:+.2}")
                        ),
                    );
                });
            });

            // 3. The Shocking Truth Callout Box
            if net_real_yield < 0.0 {
                ui.add_space(4.0);
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().faint_bg_color)
                    .stroke(egui::Stroke::new(1.5, theme_red(ui)))
                    .show(ui, |ui| {
                        ui.colored_label(
                            red,
                            egui::RichText::new(tlf!(
                                "ui.wealth.warning_losing_power",
                                rate = format!("{net_real_yield:.2}")
                            ))
                            .strong(),
                        );
                        ui.label(tlf!(
                            "ui.wealth.warning_halving",
                            years = format!("{halve_years:.1}")
                        ));
                        ui.label(tl!("ui.wealth.warning_festgeld"));
                    });
            }

            ui.add_space(10.0);
            // 4. Nominal vs Real Wealth Projections Table
            ui.strong(egui::RichText::new(tl!("ui.wealth.projection_title")).color(amber));
            if let Some(proj) = rep_val["projections"].as_array() {
                egui::ScrollArea::horizontal()
                    .id_salt("wealth_proj_hscroll")
                    .show(ui, |ui| {
                        egui::Grid::new("wealth_proj_grid")
                            .striped(true)
                            .min_col_width(90.0)
                            .show(ui, |ui| {
                                ui.strong(tl!("ui.wealth.col_year"));
                                ui.strong(tl!("ui.wealth.col_checking"));
                                ui.strong(tl!("ui.wealth.col_festgeld"));
                                ui.strong(tl!("ui.wealth.col_bausparer"));
                                ui.strong(tl!("ui.wealth.col_nominal_total"));
                                ui.strong(tl!("ui.wealth.col_real_value"));
                                ui.strong(tl!("ui.wealth.col_inflation_loss"));
                                ui.strong(tl!("ui.wealth.col_value_kept"));
                                ui.strong(tl!("ui.wealth.col_real_monthly"));
                                ui.end_row();

                                for p in proj {
                                    let y = p["year"].as_u64().unwrap_or(0);
                                    let chk = p["checking_eur"].as_f64().unwrap_or(0.0);
                                    let fest = p["festgeld_nominal_eur"].as_f64().unwrap_or(0.0);
                                    let bau = p["bausparer_nominal_eur"].as_f64().unwrap_or(0.0);
                                    let nom = p["total_nominal_wealth_eur"].as_f64().unwrap_or(0.0);
                                    let real = p["total_real_wealth_eur"].as_f64().unwrap_or(0.0);
                                    let loss =
                                        p["cumulative_inflation_loss_eur"].as_f64().unwrap_or(0.0);
                                    let ret =
                                        p["purchasing_power_retention_pct"].as_f64().unwrap_or(0.0);
                                    let m_real =
                                        p["monthly_purchasing_power_eur"].as_f64().unwrap_or(0.0);

                                    ui.label(tlf!("ui.wealth.row_year", year = y));
                                    ui.label(format!("{chk:.0} €"));
                                    ui.label(format!("{fest:.0} €"));
                                    ui.label(format!("{bau:.0} €"));
                                    ui.colored_label(cyan, format!("{nom:.0} €"));
                                    ui.colored_label(
                                        if real >= nom * 0.9 { green } else { amber },
                                        format!("{real:.0} €"),
                                    );
                                    ui.colored_label(red, format!("-{loss:.0} €"));
                                    ui.label(format!("{ret:.1}%"));
                                    ui.label(tlf!(
                                        "ui.wealth.row_real_monthly",
                                        amount = format!("{m_real:.0}")
                                    ));
                                    ui.end_row();
                                }
                            });
                    });
            }

            ui.add_space(12.0);
            // 5. Educational Antidote Cards (Money for Beginners)
            ui.strong(egui::RichText::new(tl!("ui.wealth.solutions_title")).color(green));
            if let Some(tips) = rep_val["inflation_antidotes"].as_array() {
                ui.horizontal_wrapped(|ui| {
                    for t in tips {
                        let title = t["title"].as_str().unwrap_or("");
                        let cat = t["category"].as_str().unwrap_or("");
                        let exp = t["explanation"].as_str().unwrap_or("");
                        let net_y = t["projected_real_yield_pct"].as_f64().unwrap_or(0.0);

                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.set_max_width(280.0);
                                ui.label(
                                    egui::RichText::new(format!("[{cat}]"))
                                        .color(amber)
                                        .monospace(),
                                );
                                ui.strong(title);
                                ui.label(exp);
                                ui.separator();
                                let col = if net_y >= 0.0 { green } else { red };
                                ui.colored_label(
                                    col,
                                    tlf!(
                                        "ui.wealth.estimated_real_yield",
                                        rate = format!("{net_y:+.1}")
                                    ),
                                );
                            });
                        });
                    }
                });
            }
        }
    }
}
