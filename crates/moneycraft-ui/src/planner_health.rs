//! Planner tab for US health insurance costs: the plan's premium, deductible,
//! coinsurance and out-of-pocket maximum, and a health savings account.
//! USA only; in Austria health insurance is part of the social insurance on
//! the Income tab.

use crate::i18n::{money, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{
    amount, card, estimate_footer, headline, hint, line, line_in, rate, rows, warning,
};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::Ui;
use moneycraft_core::planner::{
    us_health, us_rules, Coverage, UsHealthInput, UsHealthReport, UsRules, UsTakeHomeInput,
};

/// Catalog id of a coverage name.
fn coverage_id(coverage: Coverage) -> &'static str {
    match coverage {
        Coverage::SelfOnly => "ui.plan.health.coverage.self",
        Coverage::Family => "ui.plan.health.coverage.family",
    }
}

/// The health plan with wages, filing status, 401(k) and age from the Income
/// tab, where they are entered once.
pub(crate) fn filled_input(state: &PlannerState) -> UsHealthInput {
    UsHealthInput {
        gross_annual: state.us_salary.gross_annual,
        filing_status: state.us_salary.filing_status,
        k401_traditional: state.us_salary.k401_traditional,
        age: state.us_salary.age,
        ..state.us_health.clone()
    }
}

/// The input for the take-home pay: the Income tab's numbers, plus the
/// premium and the worker's own HSA contribution from the Health tab when
/// the user wants them taken off the pay.
pub(crate) fn us_pay_input(state: &PlannerState, rules: &UsRules) -> UsTakeHomeInput {
    let mut input = state.us_salary.clone();
    if state.us_health_in_pay {
        let report = us_health(&filled_input(state), rules);
        input.health_premium = report.premium_annual;
        input.health_premium_pretax = state.us_health.premium_pretax;
        input.hsa_contribution = report.hsa_counted;
        input.hsa_via_payroll = state.us_health.hsa_via_payroll;
    }
    input
}

pub(crate) fn health_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.us.year;
    let Some(rules) = us_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let report = us_health(&filled_input(state), rules);
    let input = &mut state.us_health;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.health.plan"), |ui| {
                rows(ui, "plan_health_in", |ui| {
                    ui.label(tl!("ui.plan.health.coverage"));
                    egui::ComboBox::from_id_salt("plan_health_coverage")
                        .selected_text(tl(coverage_id(input.coverage)))
                        .show_ui(ui, |ui| {
                            for coverage in Coverage::ALL {
                                ui.selectable_value(
                                    &mut input.coverage,
                                    coverage,
                                    tl(coverage_id(coverage)),
                                );
                            }
                        });
                    ui.end_row();
                    amount(
                        ui,
                        tl!("ui.plan.health.premium"),
                        &mut input.premium_monthly,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.health.deductible"),
                        &mut input.deductible,
                        sym,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.health.coinsurance"),
                        &mut input.coinsurance,
                        1.0,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.health.oop_max"),
                        &mut input.out_of_pocket_max,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.health.care"),
                        &mut input.expected_care,
                        sym,
                    );
                });
                ui.checkbox(
                    &mut input.premium_pretax,
                    tl!("ui.plan.health.premium_pretax"),
                );
                hint(ui, tl!("ui.plan.health.plan_hint"));
            });
        },
        |ui| result_card(ui, pal, &report, year, sym),
    );
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.health.hsa"), |ui| {
                rows(ui, "plan_health_hsa", |ui| {
                    amount(ui, tl!("ui.plan.health.hsa_own"), &mut input.hsa_own, sym);
                    amount(
                        ui,
                        tl!("ui.plan.health.hsa_employer"),
                        &mut input.hsa_employer,
                        sym,
                    );
                });
                ui.checkbox(
                    &mut input.hsa_via_payroll,
                    tl!("ui.plan.health.hsa_payroll"),
                );
                ui.checkbox(
                    &mut input.hsa_eligible_stated,
                    tl!("ui.plan.health.hsa_stated"),
                );
                hint(
                    ui,
                    tlf!(
                        "ui.plan.health.hsa_limit",
                        year = year,
                        limit = money(report.hsa_limit, sym, 0)
                    ),
                );
                hint(
                    ui,
                    tlf!(
                        "ui.plan.health.hdhp_rule",
                        year = year,
                        deductible = money(report.hdhp_min_deductible, sym, 0),
                        max = money(report.hdhp_max_out_of_pocket, sym, 0)
                    ),
                );
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.health.notes"), |ui| {
                ui.label(tl!("ui.plan.health.worst_hint"));
                hint(ui, tl!("ui.plan.health.budget_hint"));
                hint(ui, tl!("ui.plan.health.wages_hint"));
                hint(ui, tl!("ui.plan.health.scope"));
            });
        },
    );
    estimate_footer(ui, year, rules.sources);
}

fn result_card(ui: &mut Ui, pal: &Palette, report: &UsHealthReport, year: u16, sym: &str) {
    card(ui, tl!("ui.plan.health.result"), |ui| {
        headline(
            ui,
            tl!("ui.plan.health.typical_month"),
            money(report.typical_monthly, sym, 0),
            pal.accent,
        );
        rows(ui, "plan_health_out", |ui| {
            line(
                ui,
                tl!("ui.plan.health.premiums_year"),
                money(report.premium_annual, sym, 0),
            );
            line(
                ui,
                tl!("ui.plan.health.expected"),
                money(report.expected_out_of_pocket, sym, 0),
            );
            line(
                ui,
                tl!("ui.plan.health.typical_year"),
                money(report.typical_year, sym, 0),
            );
            line_in(
                ui,
                tl!("ui.plan.health.worst_year"),
                money(report.worst_year, sym, 0),
                pal.bad,
            );
            line_in(
                ui,
                tl!("ui.plan.health.tax_saved"),
                money(report.tax_saved, sym, 0),
                pal.good,
            );
            line(
                ui,
                tl!("ui.plan.health.after_tax"),
                money(report.typical_year_after_tax, sym, 0),
            );
            line(
                ui,
                tl!("ui.plan.health.hsa_total"),
                money(report.hsa_total, sym, 0),
            );
        });
        let legal = money(report.legal_out_of_pocket_max, sym, 0);
        if report.out_of_pocket_max_assumed {
            warning(
                ui,
                pal,
                tlf!("ui.plan.health.max_assumed", year = year, limit = legal),
            );
        } else if report.out_of_pocket_max_above_legal {
            warning(
                ui,
                pal,
                tlf!("ui.plan.health.max_above", year = year, limit = legal),
            );
        }
        // Only worth saying when HSA money was planned.
        if report.hsa_capped && !report.hsa_eligible {
            warning(ui, pal, tl!("ui.plan.health.not_eligible"));
        } else if report.hsa_capped {
            warning(
                ui,
                pal,
                tlf!(
                    "ui.plan.health.hsa_capped",
                    amount = money(report.hsa_counted, sym, 0)
                ),
            );
        }
    });
}
