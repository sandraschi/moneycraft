use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_personal_wealth(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();
        let cyan = theme_cyan(ui);

        ui.heading(
            egui::RichText::new("PERSONAL WEALTH, SAVINGS & INFLATION EROSION SIMULATOR")
                .color(amber),
        );
        ui.label("Money for beginners: Visualize how inflation silently eats cash across checking accounts, fixed deposits, and Bausparer:");

        ui.add_space(8.0);
        let mut recompute = false;

        // 1. Interactive Inputs Panel
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.strong(egui::RichText::new("YOUR PERSONAL ACCOUNTS & CASHFLOW").color(amber));
            ui.columns(3, |cols| {
                // Column 1: Monthly Cashflow
                cols[0].label(egui::RichText::new("1. Monthly Cashflow").strong());
                cols[0].horizontal(|ui| {
                    ui.label("Monthly Income (In):");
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
                cols[0].horizontal(|ui| {
                    ui.label("Living Expenses (Out):");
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
                cols[0].horizontal(|ui| {
                    ui.label("Checking (Girokonto):");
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
                cols[1].label(egui::RichText::new("2. Savings Products").strong());
                cols[1].horizontal(|ui| {
                    ui.label("Festgeld (Bound):");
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
                cols[1].horizontal(|ui| {
                    ui.label("Festgeld Rate / Term:");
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
                    ui.label("for");
                    if ui
                        .add(
                            egui::DragValue::new(&mut self.wealth_config.festgeld_term_years)
                                .range(1.0..=10.0)
                                .speed(1.0)
                                .suffix(" yrs"),
                        )
                        .changed()
                    {
                        recompute = true;
                    }
                });
                cols[1].horizontal(|ui| {
                    ui.label("Bausparer Deposit/mo:");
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
                cols[1].horizontal(|ui| {
                    ui.label("Bausparer Balance:");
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
                cols[2].label(egui::RichText::new("3. Macro Inflation Drag").strong());
                cols[2].horizontal(|ui| {
                    ui.label("Inflation Run Rate:");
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
                cols[2].horizontal(|ui| {
                    ui.label("Simulate Forward:");
                    if ui
                        .add(
                            egui::Slider::new(&mut self.wealth_config.simulation_years, 1..=10)
                                .text("Years"),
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
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!("CURRENT SAVINGS: {total_liq:.0} €"))
                            .size(15.0)
                            .strong(),
                    );
                    ui.separator();
                    ui.colored_label(green, format!("MONTHLY SAVINGS FLOW: +{free_cf:.0} €/mo"));
                    ui.separator();
                    ui.label(format!("INTEREST EARNED: +{annual_interest:.0} €/yr"));
                    ui.separator();
                    ui.colored_label(
                        red,
                        format!("INFLATION EROSION: -{annual_inflation_drag:.0} €/yr"),
                    );
                    ui.separator();

                    let net_color = if net_real_yield >= 0.0 { green } else { red };
                    ui.colored_label(net_color, format!("NET REAL RETURN: {net_real_yield:+.2}%"));
                });
            });

            // 3. The Shocking Truth Callout Box
            if net_real_yield < 0.0 {
                ui.add_space(4.0);
                egui::Frame::group(ui.style())
                    .fill(ui.visuals().faint_bg_color)
                    .stroke(egui::Stroke::new(1.5, theme_red()))
                    .show(ui, |ui| {
                    ui.colored_label(red, egui::RichText::new(format!("INFLATION WARNING: Your capital is losing purchasing power at {net_real_yield:.2}% per year.")).strong());
                    ui.label(format!("At this run-rate, your money's real purchasing power will be cut in half in {halve_years:.1} years (Rule of 72)."));
                    ui.label("Your 3% Festgeld sounds safe, but inflation (3.8%) means you are guaranteed to end up poorer in real terms.");
                });
            }

            ui.add_space(10.0);
            // 4. Nominal vs Real Wealth Projections Table
            ui.strong(
                egui::RichText::new("NOMINAL ILLUSION VS. REAL PURCHASING POWER (YEAR-BY-YEAR)")
                    .color(amber),
            );
            if let Some(proj) = rep_val["projections"].as_array() {
                egui::ScrollArea::horizontal()
                    .id_salt("wealth_proj_hscroll")
                    .show(ui, |ui| {
                        egui::Grid::new("wealth_proj_grid")
                            .striped(true)
                            .min_col_width(90.0)
                            .show(ui, |ui| {
                                ui.strong("Year");
                                ui.strong("Checking");
                                ui.strong("Festgeld");
                                ui.strong("Bausparer");
                                ui.strong("Nominal Total");
                                ui.strong("Real Value");
                                ui.strong("Inflation Loss");
                                ui.strong("Value Kept");
                                ui.strong("Real Monthly");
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

                                    ui.label(format!("Year {y}"));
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
                                    ui.label(format!("{m_real:.0} €/mo"));
                                    ui.end_row();
                                }
                            });
                    });
            }

            ui.add_space(12.0);
            // 5. Educational Antidote Cards (Money for Beginners)
            ui.strong(
                egui::RichText::new("SOLUTIONS: HOW TO DEFEND YOUR CAPITAL (ACTIONABLE ROADMAP)")
                    .color(green),
            );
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
                                    format!("Estimated Real Yield: {net_y:+.1}%"),
                                );
                            });
                        });
                    }
                });
            }
        }
    }
}
