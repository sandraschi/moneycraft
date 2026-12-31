//! The Planner workspace: personal finance for Austria or the USA. Header
//! with the country switch, the tab bar, the overview and the income tab.
//! The other tabs are in `planner_tabs.rs`.

use crate::i18n::{money, percent, tl};
use crate::planner_state::{years, PlanTab, PlannerState};
use crate::planner_ui::{
    amount, card, estimate_footer, headline, hint, line, line_in, rows, warning, whole,
};
use crate::skin::{self, Palette};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::{
    at_net_salary, at_retirement, at_rules, budget, debt_payoff, emergency_fund, net_worth,
    us_retirement, us_rules, us_take_home, Country, FilingStatus,
};

/// Left and right side by side when there is room, stacked otherwise.
pub(crate) fn two(ui: &mut Ui, left: impl FnOnce(&mut Ui), right: impl FnOnce(&mut Ui)) {
    // Below this width the longer translations no longer fit side by side.
    if ui.available_width() > 900.0 {
        ui.columns(2, |cols| {
            if let [a, b] = cols {
                left(a);
                right(b);
            }
        });
    } else {
        left(ui);
        right(ui);
    }
}

pub(crate) fn render(ui: &mut Ui, state: &mut PlannerState) {
    let pal = skin::palette(ui.ctx());
    egui::ScrollArea::vertical()
        .id_salt("planner_scroll")
        .auto_shrink(false)
        .show(ui, |ui| {
            header(ui, state, &pal);
            #[cfg(not(target_arch = "wasm32"))]
            crate::planner_export::status_line(ui, &pal);
            ui.add_space(6.0);
            if !state.tab.shown_for(state.country) {
                state.tab = PlanTab::Overview;
            }
            ui.horizontal_wrapped(|ui| {
                for tab in PlanTab::ALL {
                    if !tab.shown_for(state.country) {
                        continue;
                    }
                    if ui
                        .selectable_label(state.tab == tab, tl(tab.label_id()))
                        .clicked()
                    {
                        state.tab = tab;
                    }
                }
            });
            ui.separator();
            ui.add_space(6.0);
            match state.tab {
                PlanTab::Overview => overview(ui, state, &pal),
                PlanTab::Income => income(ui, state, &pal),
                PlanTab::Budget => crate::planner_tabs::budget_tab(ui, state, &pal),
                PlanTab::Safety => crate::planner_tabs::safety_tab(ui, state, &pal),
                PlanTab::Housing => crate::planner_housing::housing_tab(ui, state, &pal),
                PlanTab::Support => crate::planner_support::support_tab(ui, state, &pal),
                PlanTab::Health => crate::planner_health::health_tab(ui, state, &pal),
                PlanTab::Loans => crate::planner_loans::loans_tab(ui, state, &pal),
                PlanTab::NetWorth => crate::planner_tabs::net_worth_tab(ui, state, &pal),
                PlanTab::Goals => crate::planner_tabs::goals_tab(ui, state, &pal),
                PlanTab::Savings => crate::planner_tabs::savings_tab(ui, state, &pal),
                PlanTab::Retirement => crate::planner_tabs::retirement_tab(ui, state, &pal),
            }
        });
}

fn header(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    ui.label(
        RichText::new(tl!("ui.plan.title"))
            .color(pal.accent)
            .strong()
            .size(23.0),
    );
    ui.label(RichText::new(tl!("ui.plan.subtitle")).weak());
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(tl!("ui.plan.country"));
        for (country, id) in [
            (Country::At, "ui.plan.country.at"),
            (Country::Us, "ui.plan.country.us"),
            (Country::Uk, "ui.plan.country.uk"),
        ] {
            if ui
                .selectable_label(state.country == country, tl(id))
                .clicked()
            {
                state.country = country;
            }
        }
        ui.separator();
        ui.label(tl!("ui.plan.tax_year"));
        let country = state.country;
        let plan = state.plan();
        egui::ComboBox::from_id_salt("plan_tax_year")
            .selected_text(plan.year.to_string())
            .show_ui(ui, |ui| {
                for year in years(country) {
                    ui.selectable_value(&mut plan.year, *year, year.to_string());
                }
            });
        #[cfg(not(target_arch = "wasm32"))]
        {
            ui.separator();
            crate::planner_export::menu(ui, state);
        }
    });
}

/// The currency symbol of the selected country.
pub(crate) fn symbol(state: &PlannerState) -> &'static str {
    state.country.currency().symbol()
}

/// Net pay per month from the Income tab, for the overview and the budget.
pub(crate) fn net_pay_monthly(state: &PlannerState) -> Option<f64> {
    match state.country {
        Country::At => at_rules(state.at.year)
            .map(|rules| at_net_salary(&state.at_salary, rules).net_monthly_average),
        Country::Us => us_rules(state.us.year).map(|rules| {
            us_take_home(&crate::planner_health::us_pay_input(state, rules), rules).net_monthly
        }),
        Country::Uk => moneycraft_core::planner::uk_rules(state.uk.year)
            .map(|rules| crate::planner_uk::pay(state, rules).net_monthly),
    }
}

/// Summary tiles, as many per row as fit.
/// Each tile: label, value, the value's role colour, and a share between 0
/// and 1 to draw as a bar, where the value is progress toward something.
/// Rows are even (six tiles give three and three, not five and one) and
/// fill the width.
fn tiles(ui: &mut Ui, pal: &Palette, items: &[(&str, String, egui::Color32, Option<f64>)]) {
    const MIN_WIDTH: f32 = 214.0;
    const GAP: f32 = 10.0;
    const MARGIN: f32 = 14.0;
    let available = ui.available_width();
    let fit = (((available + GAP) / (MIN_WIDTH + GAP)).floor() as usize).max(1);
    let row_count = items.len().div_ceil(fit).max(1);
    let per_row = items.len().div_ceil(row_count).max(1);
    // Four points stay free on the right for the scroll bar.
    let width = ((available - 4.0 - GAP * (per_row as f32 - 1.0)) / per_row as f32).floor();
    for row in items.chunks(per_row) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GAP;
            for (label, value, color, share) in row {
                let frame = egui::Frame::new()
                    .fill(pal.card)
                    .stroke(egui::Stroke::new(1.0, pal.border))
                    .corner_radius(8)
                    .inner_margin(MARGIN)
                    .show(ui, |ui| {
                        // Frame margin and stroke on both sides.
                        ui.set_width(width - 2.0 * MARGIN - 2.0);
                        ui.set_min_height(74.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new(*label).weak());
                            ui.label(RichText::new(value).color(*color).strong().size(24.0));
                            if let Some(share) = share {
                                crate::planner_ui::bar(ui, *share, *color);
                            }
                        });
                    });
                // A stripe in the value's colour down the left edge.
                let rect = frame.response.rect;
                let stripe = egui::Rect::from_min_max(
                    rect.left_top() + egui::vec2(1.0, 8.0),
                    rect.left_bottom() + egui::vec2(4.0, -8.0),
                );
                // Plain figures get the skin colour; black would be heavy.
                let tint = if *color == pal.text {
                    pal.accent
                } else {
                    *color
                };
                ui.painter().rect_filled(stripe, 2.0, tint);
            }
        });
        ui.add_space(GAP);
    }
}

/// The sibling app for scenario planning of the whole economy.
pub(crate) const UBICRAFT_URL: &str = "https://github.com/sandraschi/ubicraft";

fn overview(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    crate::planner_guide::guide(ui, state, pal);
    let sym = symbol(state);
    let country = state.country;
    let net_pay = net_pay_monthly(state);
    let retirement_income = match country {
        Country::At => at_rules(state.at.year)
            .map(|rules| at_retirement(&state.at_retirement, rules).gross_pension_monthly),
        Country::Us => us_rules(state.us.year).map(|rules| {
            let r = us_retirement(&state.us_retirement, rules);
            r.social_security_monthly + r.savings_income_monthly
        }),
        Country::Uk => moneycraft_core::planner::uk_rules(state.uk.year).map(|rules| {
            let r = crate::planner_uk::retirement(state, rules);
            r.state_pension_monthly + r.pot_income_monthly
        }),
    };
    let plan = state.plan().clone();
    let b = budget(&plan.budget);
    let e = emergency_fund(&plan.emergency);
    let n = net_worth(&plan.net_worth);
    let d = debt_payoff(&plan.debt);

    let mut items: Vec<(&str, String, egui::Color32, Option<f64>)> = Vec::new();
    if let Some(net) = net_pay {
        items.push((
            tl!("ui.plan.tile.net_pay"),
            money(net, sym, 0),
            pal.text,
            None,
        ));
    }
    items.push((
        tl!("ui.plan.tile.leftover"),
        money(b.leftover, sym, 0),
        if b.overspent { pal.bad } else { pal.good },
        None,
    ));
    items.push((
        tl!("ui.plan.tile.emergency"),
        tlf!(
            "ui.plan.tile.emergency_value",
            have = format!("{:.1}", e.months_covered),
            want = format!("{:.0}", plan.emergency.months_wanted)
        ),
        if e.months_covered >= plan.emergency.months_wanted {
            pal.good
        } else {
            pal.warn
        },
        Some(if plan.emergency.months_wanted > 0.0 {
            e.months_covered / plan.emergency.months_wanted
        } else {
            1.0
        }),
    ));
    let h = crate::planner_housing::cost_report(state);
    items.push((
        tl!("ui.plan.tile.housing"),
        money(h.monthly, sym, 0),
        if h.above_level { pal.warn } else { pal.accent },
        h.share_of_income,
    ));
    items.push((
        tl!("ui.plan.tile.net_worth"),
        money(n.total, sym, 0),
        if n.total >= 0.0 { pal.text } else { pal.bad },
        None,
    ));
    let debt_text = match (plan.debt.debts.is_empty(), d.months) {
        (true, _) => tl!("ui.plan.tile.no_debt").to_string(),
        (false, Some(months)) => crate::planner_tabs::duration(months),
        (false, None) => tl!("ui.plan.never").to_string(),
    };
    items.push((
        tl!("ui.plan.tile.debt_free"),
        debt_text,
        if plan.debt.debts.is_empty() || d.months.is_some() {
            pal.text
        } else {
            pal.bad
        },
        None,
    ));
    if let Some(income) = retirement_income {
        let label = match country {
            Country::At => tl!("ui.plan.tile.pension_at"),
            Country::Us | Country::Uk => tl!("ui.plan.tile.pension_us"),
        };
        items.push((label, money(income, sym, 0), pal.info, None));
    }
    tiles(ui, pal, &items);

    card(ui, tl!("ui.plan.next.title"), |ui| {
        let mut steps: Vec<(String, PlanTab)> = Vec::new();
        if b.overspent {
            steps.push((
                tlf!(
                    "ui.plan.next.overspent",
                    amount = money(-b.leftover, sym, 0)
                ),
                PlanTab::Budget,
            ));
        }
        if e.months_covered < 3.0 {
            steps.push((tl!("ui.plan.next.emergency").to_string(), PlanTab::Safety));
        }
        if plan
            .debt
            .debts
            .iter()
            .any(|debt| debt.apr >= 0.08 && debt.balance > 0.0)
        {
            steps.push((tl!("ui.plan.next.debt").to_string(), PlanTab::Safety));
        }
        if let (true, Some(share)) = (h.above_level, h.share_of_income) {
            let level = crate::housing_state::cost_input(state).warn_share;
            steps.push((
                crate::planner_housing::above_text(share, level),
                PlanTab::Housing,
            ));
        }
        if !b.overspent && b.savings_rate < 0.10 {
            steps.push((
                tlf!("ui.plan.next.save_more", rate = percent(b.savings_rate, 0)),
                PlanTab::Budget,
            ));
        }
        if steps.is_empty() {
            steps.push((tl!("ui.plan.next.all_good").to_string(), PlanTab::Savings));
        }
        for (number, (text, tab)) in steps.into_iter().enumerate() {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("{}.", number + 1))
                        .color(pal.accent)
                        .strong(),
                );
                ui.label(text);
                if ui.small_button(tl(tab.label_id())).clicked() {
                    state.tab = tab;
                }
            });
        }
        hint(ui, tl!("ui.plan.next.order"));
    });
    card(ui, tl!("ui.plan.future.title"), |ui| {
        ui.label(tl!("ui.plan.future.text"));
        ui.hyperlink_to(tl!("ui.plan.future.open"), UBICRAFT_URL);
    });
    // The guide at the top says the same while it is shown.
    if state.guide_hidden {
        ui.label(RichText::new(tl!("ui.plan.example_note")).weak());
    }
}

fn income(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    match state.country {
        Country::At => income_at(ui, state, pal),
        Country::Us => income_us(ui, state, pal),
        Country::Uk => crate::planner_uk::income_tab(ui, state, pal),
    }
}

fn income_at(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.at.year;
    let Some(rules) = at_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let report = at_net_salary(&state.at_salary, rules);
    let mut use_in_budget = false;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.income.at.inputs"), |ui| {
                rows(ui, "plan_income_at_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.income.at.gross"),
                        &mut state.at_salary.gross_monthly,
                        sym,
                    );
                });
                ui.checkbox(&mut state.at_salary.vienna, tl!("ui.plan.income.at.vienna"));
                if year >= 2027 {
                    ui.checkbox(
                        &mut state.at_salary.job_existed_2026,
                        tl!("ui.plan.income.at.job_existed"),
                    );
                }
                hint(ui, tl!("ui.plan.income.at.fourteen"));
            });
            card(ui, tl!("ui.plan.income.at.payslips"), |ui| {
                egui::Grid::new("plan_income_at_slips")
                    .num_columns(5)
                    .spacing([16.0, 6.0])
                    .striped(true)
                    .show(ui, |ui| {
                        for id in [
                            "ui.plan.income.col.payment",
                            "ui.plan.income.col.gross",
                            "ui.plan.income.col.insurance",
                            "ui.plan.income.col.tax",
                            "ui.plan.income.col.net",
                        ] {
                            ui.label(RichText::new(tl(id)).weak());
                        }
                        ui.end_row();
                        for (id, slip) in [
                            ("ui.plan.income.at.regular", report.month),
                            ("ui.plan.income.at.thirteenth", report.thirteenth),
                            ("ui.plan.income.at.fourteenth", report.fourteenth),
                        ] {
                            ui.label(tl(id));
                            ui.label(money(slip.gross, sym, 2));
                            ui.label(money(slip.social_insurance, sym, 2));
                            ui.label(money(slip.wage_tax, sym, 2));
                            ui.label(RichText::new(money(slip.net, sym, 2)).strong());
                            ui.end_row();
                        }
                    });
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.income.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.income.at.net_regular"),
                    money(report.month.net, sym, 2),
                    pal.good,
                );
                rows(ui, "plan_income_at_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.income.net_year"),
                        money(report.net_annual, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.at.net_average"),
                        money(report.net_monthly_average, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.gross_year"),
                        money(report.gross_annual, sym, 2),
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.income.at.insurance_year"),
                        money(report.social_insurance_annual, sym, 2),
                        pal.bad,
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.income.at.tax_year"),
                        money(report.wage_tax_annual, sym, 2),
                        pal.bad,
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.effective"),
                        percent(report.effective_rate, 1),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.at.employer_bv"),
                        money(report.employer_bv_annual, sym, 2),
                    );
                });
                if report.marginal_employment {
                    warning(ui, pal, tl!("ui.plan.income.at.marginal"));
                }
                ui.add_space(6.0);
                use_in_budget = ui.button(tl!("ui.plan.income.use_in_budget")).clicked();
                hint(ui, tl!("ui.plan.income.at.scope"));
            });
        },
    );
    if use_in_budget {
        state.at.budget.net_income = report.net_monthly_average.round();
        state.tab = PlanTab::Budget;
    }
    estimate_footer(ui, year, rules.sources);
}

fn income_us(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.us.year;
    let Some(rules) = us_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let report = us_take_home(&crate::planner_health::us_pay_input(state, rules), rules);
    let health_in_pay = state.us_health_in_pay;
    let mut use_in_budget = false;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.income.us.inputs"), |ui| {
                rows(ui, "plan_income_us_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.income.us.gross"),
                        &mut state.us_salary.gross_annual,
                        sym,
                    );
                    ui.label(tl!("ui.plan.income.us.status"));
                    egui::ComboBox::from_id_salt("plan_us_status")
                        .selected_text(tl(status_id(state.us_salary.filing_status)))
                        .show_ui(ui, |ui| {
                            for status in FilingStatus::ALL {
                                ui.selectable_value(
                                    &mut state.us_salary.filing_status,
                                    status,
                                    tl(status_id(status)),
                                );
                            }
                        });
                    ui.end_row();
                    amount(
                        ui,
                        tl!("ui.plan.income.us.k401"),
                        &mut state.us_salary.k401_traditional,
                        sym,
                    );
                    whole(ui, tl!("ui.plan.age"), &mut state.us_salary.age, 16..=100);
                });
                hint(
                    ui,
                    tlf!(
                        "ui.plan.income.us.k401_limit",
                        limit = money(rules.k401_limit_at_age(state.us_salary.age), sym, 0)
                    ),
                );
                ui.checkbox(
                    &mut state.us_health_in_pay,
                    tl!("ui.plan.income.us.health_in_pay"),
                );
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.income.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.income.us.net_month"),
                    money(report.net_monthly, sym, 2),
                    pal.good,
                );
                rows(ui, "plan_income_us_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.income.net_year"),
                        money(report.net_annual, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.us.taxable"),
                        money(report.taxable_income, sym, 2),
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.income.us.federal"),
                        money(report.federal_income_tax, sym, 2),
                        pal.bad,
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.income.us.social_security"),
                        money(report.social_security, sym, 2),
                        pal.bad,
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.income.us.medicare"),
                        money(report.medicare, sym, 2),
                        pal.bad,
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.us.k401_counted"),
                        money(report.k401_counted, sym, 2),
                    );
                    if health_in_pay {
                        line(
                            ui,
                            tl!("ui.plan.income.us.health_premium"),
                            money(report.health_premium, sym, 2),
                        );
                        line(
                            ui,
                            tl!("ui.plan.income.us.hsa"),
                            money(report.hsa_contribution, sym, 2),
                        );
                    }
                    line(
                        ui,
                        tl!("ui.plan.income.effective"),
                        percent(report.effective_rate, 1),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.us.marginal"),
                        percent(report.marginal_rate, 0),
                    );
                });
                if report.k401_capped {
                    warning(ui, pal, tl!("ui.plan.income.us.capped"));
                }
                ui.add_space(6.0);
                use_in_budget = ui.button(tl!("ui.plan.income.use_in_budget")).clicked();
                hint(ui, tl!("ui.plan.income.us.scope"));
            });
        },
    );
    if use_in_budget {
        state.us.budget.net_income = report.net_monthly.round();
        state.tab = PlanTab::Budget;
    }
    estimate_footer(ui, year, rules.sources);
}

/// Catalog id of a filing status name.
pub(crate) fn status_id(status: FilingStatus) -> &'static str {
    match status {
        FilingStatus::Single => "ui.plan.us.status.single",
        FilingStatus::MarriedJoint => "ui.plan.us.status.married",
        FilingStatus::HeadOfHousehold => "ui.plan.us.status.head",
    }
}
