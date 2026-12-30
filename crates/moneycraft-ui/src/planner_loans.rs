//! Planner tab for US federal student loans: what each repayment plan
//! costs, and the student loan interest deduction. USA only.

use crate::i18n::{money, number, percent};
use crate::planner_state::PlannerState;
use crate::planner_ui::{
    amount, card, estimate_footer, headline, hint, line, rate, rows, warning, whole,
};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::{
    us_rules, us_student_loan, us_take_home, PlanCost, RepaymentPlan, UsRules, UsStudentLoanInput,
    UsStudentLoanReport, FEDERAL_RATES,
};

/// The plan's name, with the period of the Tiered Standard Plan.
pub(crate) fn plan_name(plan: RepaymentPlan, tiered_years: u32) -> String {
    match plan {
        RepaymentPlan::Standard => tl!("ui.plan.loan.plan.standard").to_string(),
        RepaymentPlan::TieredStandard => tlf!("ui.plan.loan.plan.tiered", years = tiered_years),
        RepaymentPlan::Rap => tl!("ui.plan.loan.plan.rap").to_string(),
        RepaymentPlan::Ibr => tl!("ui.plan.loan.plan.ibr").to_string(),
    }
}

/// The plan comparison for the loan entered, for the tab and the report.
pub(crate) fn loan_report(state: &PlannerState, rules: &UsRules) -> UsStudentLoanReport {
    us_student_loan(&filled_loan_input(state, rules), rules)
}

/// The loan input with income and filing status from the Income tab.
fn filled_loan_input(state: &PlannerState, rules: &UsRules) -> UsStudentLoanInput {
    // Income and filing status are entered once, on the Income tab: wages
    // less the 401(k), a pre-tax health premium and the HSA contribution.
    let pay_input = crate::planner_health::us_pay_input(state, rules);
    let pay = us_take_home(&pay_input, rules);
    let pretax_premium = if pay_input.health_premium_pretax {
        pay.health_premium
    } else {
        0.0
    };
    let agi = (pay_input.gross_annual - pay.k401_counted - pretax_premium - pay.hsa_contribution)
        .max(0.0);
    UsStudentLoanInput {
        agi,
        filing_status: state.us_salary.filing_status,
        ..state.us_loan.clone()
    }
}

pub(crate) fn loans_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.us.year;
    let Some(rules) = us_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let filled = filled_loan_input(state, rules);
    let agi = filled.agi;
    let report = us_student_loan(&filled, rules);
    let input = &mut state.us_loan;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.loan.inputs"), |ui| {
                rows(ui, "plan_loan_in", |ui| {
                    amount(ui, tl!("ui.plan.loan.balance"), &mut input.balance, sym);
                    rate(ui, tl!("ui.plan.loan.rate"), &mut input.rate, 0.2);
                    whole(
                        ui,
                        tl!("ui.plan.loan.dependents"),
                        &mut input.dependents,
                        0..=15,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.loan.growth"),
                        &mut input.income_growth,
                        0.2,
                    );
                    line(ui, tl!("ui.plan.loan.income_line"), money(agi, sym, 0));
                });
                ui.checkbox(
                    &mut input.new_loan_from_july_2026,
                    tl!("ui.plan.loan.new_loan"),
                );
                ui.checkbox(
                    &mut input.borrowed_before_july_2014,
                    tl!("ui.plan.loan.before_2014"),
                );
                if report.rate_assumed {
                    warning(
                        ui,
                        pal,
                        tlf!(
                            "ui.plan.loan.rate_assumed",
                            rate = percent(report.rate_used, 2)
                        ),
                    );
                }
                hint(
                    ui,
                    tlf!(
                        "ui.plan.loan.rates_hint",
                        undergraduate = percent(FEDERAL_RATES.undergraduate, 2),
                        graduate = percent(FEDERAL_RATES.graduate, 2),
                        plus = percent(FEDERAL_RATES.plus, 2)
                    ),
                );
            });
        },
        |ui| pick_card(ui, pal, &report, year, sym),
    );
    plans_card(ui, pal, &report, sym);
    card(ui, tl!("ui.plan.loan.notes"), |ui| {
        ui.label(tl!("ui.plan.loan.new_rule"));
        hint(
            ui,
            tlf!(
                "ui.plan.loan.ibr_hint",
                protected = money(report.ibr_protected_income, sym, 0),
                size = report.family_size
            ),
        );
        hint(ui, tl!("ui.plan.loan.forgiven_hint"));
        hint(ui, tl!("ui.plan.loan.scope"));
    });
    estimate_footer(ui, year, rules.sources);
}

/// The best plan by total cost, and the interest deduction of its first year.
fn pick_card(ui: &mut Ui, pal: &Palette, report: &UsStudentLoanReport, year: u16, sym: &str) {
    card(ui, tl!("ui.plan.loan.result"), |ui| {
        let find = |plan: Option<RepaymentPlan>| -> Option<&PlanCost> {
            report.plans.iter().find(|p| Some(p.plan) == plan)
        };
        let Some(best) = find(report.lowest_total) else {
            ui.label(tl!("ui.plan.loan.none"));
            return;
        };
        headline(
            ui,
            &tlf!(
                "ui.plan.loan.lowest_total",
                plan = plan_name(best.plan, report.tiered_years)
            ),
            money(best.monthly_first, sym, 2),
            pal.accent,
        );
        rows(ui, "plan_loan_out", |ui| {
            line(
                ui,
                tl!("ui.plan.loan.col.total"),
                money(best.total_paid, sym, 0),
            );
            if let Some(low) = find(report.lowest_payment) {
                line(
                    ui,
                    &tlf!(
                        "ui.plan.loan.lowest_payment",
                        plan = plan_name(low.plan, report.tiered_years)
                    ),
                    money(low.monthly_first, sym, 2),
                );
            }
            line(
                ui,
                tl!("ui.plan.loan.first_year_interest"),
                money(best.first_year_interest, sym, 0),
            );
            line(
                ui,
                tl!("ui.plan.loan.deduction"),
                money(best.deduction, sym, 0),
            );
            line(
                ui,
                tl!("ui.plan.loan.tax_saved"),
                money(best.tax_saved, sym, 0),
            );
        });
        hint(
            ui,
            tlf!(
                "ui.plan.loan.deduction_hint",
                year = year,
                max = money(report.deduction_max, sym, 0),
                start = money(report.deduction_phase_out.0, sym, 0),
                end = money(report.deduction_phase_out.1, sym, 0)
            ),
        );
    });
}

/// One row per plan: payment now, years, total, interest, forgiven balance.
fn plans_card(ui: &mut Ui, pal: &Palette, report: &UsStudentLoanReport, sym: &str) {
    card(ui, tl!("ui.plan.loan.table"), |ui| {
        egui::ScrollArea::horizontal()
            .id_salt("plan_loan_table_scroll")
            .show(ui, |ui| {
                egui::Grid::new("plan_loan_table")
                    .striped(true)
                    .spacing([18.0, 6.0])
                    .show(ui, |ui| {
                        for id in [
                            "ui.plan.loan.col.plan",
                            "ui.plan.loan.col.month",
                            "ui.plan.loan.col.years",
                            "ui.plan.loan.col.total",
                            "ui.plan.loan.col.interest",
                            "ui.plan.loan.col.forgiven",
                        ] {
                            ui.label(RichText::new(crate::i18n::tl(id)).strong());
                        }
                        ui.end_row();
                        for plan in &report.plans {
                            let name = plan_name(plan.plan, report.tiered_years);
                            if plan.available {
                                ui.label(name);
                            } else {
                                ui.label(
                                    RichText::new(format!(
                                        "{name} ({})",
                                        tl!("ui.plan.loan.closed")
                                    ))
                                    .color(pal.text_dim),
                                );
                            }
                            let cells = [
                                money(plan.monthly_first, sym, 2),
                                number(f64::from(plan.months) / 12.0, 1),
                                money(plan.total_paid, sym, 0),
                                money(plan.total_interest, sym, 0),
                                money(plan.forgiven, sym, 0),
                            ];
                            for cell in cells {
                                if plan.available {
                                    ui.label(cell);
                                } else {
                                    ui.label(RichText::new(cell).color(pal.text_dim));
                                }
                            }
                            ui.end_row();
                        }
                    });
            });
        if let Some(rap) = report.plans.iter().find(|p| {
            p.plan == RepaymentPlan::Rap && (p.interest_waived > 0.0 || p.principal_matched > 0.0)
        }) {
            hint(
                ui,
                tlf!(
                    "ui.plan.loan.rap_help",
                    waived = money(rap.interest_waived, sym, 0),
                    matched = money(rap.principal_matched, sym, 0)
                ),
            );
        }
        hint(ui, tl!("ui.plan.loan.month_hint"));
    });
}
