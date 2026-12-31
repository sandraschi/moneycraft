//! The Planner for the United Kingdom: the Income and Retirement tabs and
//! their lines in the plan report. Tax year 2026 to 2027, income tax for
//! England, Wales and Northern Ireland.

use crate::i18n::{money, percent};
use crate::planner_report::{amount as cell, count, share};
use crate::planner_state::{PlanTab, PlannerState};
use crate::planner_ui::{
    amount, card, estimate_footer, headline, hint, line, line_in, rate, rows, warning, whole,
};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::Ui;
use moneycraft_core::planner::{
    uk_net_salary, uk_retirement, uk_rules, ReportSection, UkRetirementInput, UkRetirementReport,
    UkRules, UkSalaryReport,
};

/// Pay, tax and National Insurance of the pay on the Income tab.
pub(crate) fn pay(state: &PlannerState, rules: &UkRules) -> UkSalaryReport {
    uk_net_salary(&state.uk_salary, rules)
}

/// The retirement input with pay and contribution rates from the Income
/// tab, so they are typed once.
pub(crate) fn retirement_input(state: &PlannerState) -> UkRetirementInput {
    UkRetirementInput {
        gross_annual: state.uk_salary.gross_annual,
        pension_rate: state.uk_salary.pension_rate,
        employer_pension_rate: state.uk_salary.employer_pension_rate,
        ..state.uk_retirement.clone()
    }
}

pub(crate) fn retirement(state: &PlannerState, rules: &UkRules) -> UkRetirementReport {
    uk_retirement(&retirement_input(state), rules)
}

/// "67 years" or "66 years and 4 months".
pub(crate) fn age_text(months: u32) -> String {
    if months.is_multiple_of(12) {
        tlf!("ui.plan.uk.age_years", years = months / 12)
    } else {
        tlf!(
            "ui.plan.uk.age_years_months",
            years = months / 12,
            months = months % 12
        )
    }
}

pub(crate) fn income_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.uk.year;
    let Some(rules) = uk_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let report = pay(state, rules);
    let mut use_in_budget = false;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.uk.income.inputs"), |ui| {
                rows(ui, "plan_income_uk_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.income.us.gross"),
                        &mut state.uk_salary.gross_annual,
                        sym,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.uk.income.pension_rate"),
                        &mut state.uk_salary.pension_rate,
                        1.0,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.uk.income.employer_rate"),
                        &mut state.uk_salary.employer_pension_rate,
                        1.0,
                    );
                });
                ui.checkbox(
                    &mut state.uk_salary.scotland,
                    tl!("ui.plan.uk.income.scotland"),
                );
                if state.uk_salary.scotland {
                    hint(ui, tl!("ui.plan.uk.income.scotland_note"));
                }
                hint(
                    ui,
                    tlf!(
                        "ui.plan.uk.income.pension_hint",
                        lower = money(rules.qualifying_earnings.0, sym, 0),
                        upper = money(rules.qualifying_earnings.1, sym, 0),
                        own = percent(rules.min_contribution.0, 0),
                        employer = percent(rules.min_contribution.1, 0)
                    ),
                );
                if !report.auto_enrolled && report.gross_annual > 0.0 {
                    hint(
                        ui,
                        tlf!(
                            "ui.plan.uk.income.not_enrolled",
                            trigger = money(rules.auto_enrol_trigger, sym, 0)
                        ),
                    );
                }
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
                rows(ui, "plan_income_uk_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.income.net_year"),
                        money(report.net_annual, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.income.allowance"),
                        money(report.personal_allowance, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.us.taxable"),
                        money(report.taxable_income, sym, 2),
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.uk.income.tax"),
                        money(report.income_tax, sym, 2),
                        pal.bad,
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.uk.income.ni"),
                        money(report.national_insurance, sym, 2),
                        pal.bad,
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.income.pension_own"),
                        money(report.pension_own, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.income.pension_employer"),
                        money(report.pension_employer, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.income.effective"),
                        percent(report.deduction_rate, 1),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.income.marginal"),
                        percent(report.marginal_rate, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.income.employer_cost"),
                        money(report.employer_cost, sym, 0),
                    );
                });
                ui.add_space(6.0);
                use_in_budget = ui.button(tl!("ui.plan.income.use_in_budget")).clicked();
                hint(ui, tl!("ui.plan.uk.income.scope"));
            });
        },
    );
    if use_in_budget {
        state.uk.budget.net_income = report.net_monthly.round();
        state.tab = PlanTab::Budget;
    }
    estimate_footer(ui, year, rules.sources);
}

pub(crate) fn retirement_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.uk.year;
    let Some(rules) = uk_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let report = retirement(state, rules);
    let gross = state.uk_salary.gross_annual;
    let input = &mut state.uk_retirement;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.retire.inputs"), |ui| {
                rows(ui, "plan_retire_uk_in", |ui| {
                    whole(ui, tl!("ui.plan.age"), &mut input.age, 16..=80);
                    whole(
                        ui,
                        tl!("ui.plan.retire.at.birth_year"),
                        &mut input.birth_year,
                        1940..=2010,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.retire.at.birth_month"),
                        &mut input.birth_month,
                        1..=12,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.uk.retire.birth_day"),
                        &mut input.birth_day,
                        1..=31,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.uk.retire.years_now"),
                        &mut input.qualifying_years,
                        0..=60,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.uk.retire.defer_weeks"),
                        &mut input.defer_weeks,
                        0..=520,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.uk.retire.forecast"),
                        &mut input.forecast_weekly,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.uk.retire.pot_now"),
                        &mut input.pot_now,
                        sym,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.uk.retire.pot_age"),
                        &mut input.retire_age,
                        50..=80,
                    );
                    rate(ui, tl!("ui.plan.return"), &mut input.annual_return, 0.2);
                    rate(
                        ui,
                        tl!("ui.plan.inflation"),
                        &mut input.annual_inflation,
                        0.2,
                    );
                });
                ui.checkbox(
                    &mut input.keep_building,
                    tl!("ui.plan.uk.retire.keep_building"),
                );
                hint(
                    ui,
                    tlf!(
                        "ui.plan.uk.retire.pay_from_income",
                        pay = money(gross, sym, 0)
                    ),
                );
                hint(ui, tl!("ui.plan.uk.retire.forecast_hint"));
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.retire.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.uk.retire.state_month"),
                    money(report.state_pension_monthly, sym, 0),
                    pal.info,
                );
                if !report.qualifies {
                    warning(
                        ui,
                        pal,
                        tlf!(
                            "ui.plan.uk.retire.too_few",
                            years = report.years_at_pension_age,
                            needed = rules.state_pension_years.0
                        ),
                    );
                }
                rows(ui, "plan_retire_uk_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.uk.retire.pension_age"),
                        tlf!(
                            "ui.plan.uk.retire.pension_age_value",
                            age = age_text(report.pension_age_months),
                            month = format!("{:02}", report.pension_month),
                            year = report.pension_year
                        ),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.retire.state_week"),
                        money(report.state_pension_weekly, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.retire.state_year"),
                        money(report.state_pension_yearly, sym, 0),
                    );
                    if !report.from_forecast {
                        line(
                            ui,
                            tl!("ui.plan.uk.retire.years_then"),
                            tlf!(
                                "ui.plan.uk.retire.years_of",
                                years = report.years_counted,
                                full = rules.state_pension_years.1
                            ),
                        );
                        line(
                            ui,
                            tl!("ui.plan.uk.retire.share_full"),
                            percent(report.share_of_full, 0),
                        );
                        if report.years_missing > 0 {
                            line(
                                ui,
                                tl!("ui.plan.uk.retire.per_year"),
                                money(report.weekly_per_year, sym, 2),
                            );
                        }
                    }
                    if report.defer_factor > 1.0 {
                        line(
                            ui,
                            tl!("ui.plan.uk.retire.deferred"),
                            percent(report.defer_factor - 1.0, 1),
                        );
                    }
                    line(
                        ui,
                        tl!("ui.plan.uk.retire.pot_real"),
                        money(report.pot_real, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.uk.retire.lump_sum"),
                        money(report.tax_free_lump_sum, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.us.from_savings"),
                        money(report.pot_income_monthly, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.retire.us.income"),
                        money(
                            report.state_pension_monthly + report.pot_income_monthly,
                            sym,
                            0,
                        ),
                        pal.good,
                    );
                });
                hint(ui, tl!("ui.plan.uk.retire.scope"));
                hint(ui, tl!("ui.plan.retire.today_money"));
            });
        },
    );
    estimate_footer(ui, year, rules.sources);
}

/// The Income section of the plan report.
pub(crate) fn income_lines(state: &PlannerState, s: &mut ReportSection, sym: &str) {
    let Some(rules) = uk_rules(state.uk.year) else {
        return;
    };
    let r = pay(state, rules);
    s.line(tl!("ui.plan.income.us.gross"), cell(r.gross_annual, sym));
    s.line(tl!("ui.plan.income.us.net_month"), cell(r.net_monthly, sym));
    s.line(tl!("ui.plan.income.net_year"), cell(r.net_annual, sym));
    s.line(
        tl!("ui.plan.uk.income.allowance"),
        cell(r.personal_allowance, sym),
    );
    s.line(
        tl!("ui.plan.income.us.taxable"),
        cell(r.taxable_income, sym),
    );
    s.line(tl!("ui.plan.uk.income.tax"), cell(r.income_tax, sym));
    s.line(tl!("ui.plan.uk.income.ni"), cell(r.national_insurance, sym));
    s.line(
        tl!("ui.plan.uk.income.pension_own"),
        cell(r.pension_own, sym),
    );
    s.line(
        tl!("ui.plan.uk.income.pension_employer"),
        cell(r.pension_employer, sym),
    );
    s.line(tl!("ui.plan.income.effective"), share(r.deduction_rate));
    if state.uk_salary.scotland {
        s.note(tl!("ui.plan.uk.income.scotland_note"));
    }
    s.note(tl!("ui.plan.uk.income.scope"));
}

/// The Retirement section of the plan report.
pub(crate) fn retirement_lines(state: &PlannerState, s: &mut ReportSection, sym: &str) {
    let Some(rules) = uk_rules(state.uk.year) else {
        return;
    };
    let r = retirement(state, rules);
    s.line(
        tl!("ui.plan.uk.retire.pension_age"),
        moneycraft_core::planner::Cell::text(tlf!(
            "ui.plan.uk.retire.pension_age_value",
            age = age_text(r.pension_age_months),
            month = format!("{:02}", r.pension_month),
            year = r.pension_year
        )),
    );
    s.line(
        tl!("ui.plan.uk.retire.years_then"),
        count(f64::from(r.years_at_pension_age), 0),
    );
    s.line(
        tl!("ui.plan.uk.retire.state_month"),
        cell(r.state_pension_monthly, sym),
    );
    s.line(
        tl!("ui.plan.uk.retire.state_year"),
        cell(r.state_pension_yearly, sym),
    );
    s.line(tl!("ui.plan.uk.retire.share_full"), share(r.share_of_full));
    s.line(tl!("ui.plan.uk.retire.pot_real"), cell(r.pot_real, sym));
    s.line(
        tl!("ui.plan.uk.retire.lump_sum"),
        cell(r.tax_free_lump_sum, sym),
    );
    s.line(
        tl!("ui.plan.retire.us.from_savings"),
        cell(r.pot_income_monthly, sym),
    );
    s.line(
        tl!("ui.plan.retire.us.income"),
        cell(r.state_pension_monthly + r.pot_income_monthly, sym),
    );
    s.note(tl!("ui.plan.uk.retire.scope"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retirement_takes_pay_and_rates_from_the_income_tab() {
        let mut state = PlannerState::default();
        state.uk_salary.gross_annual = 61_000.0;
        state.uk_salary.pension_rate = 0.07;
        let input = retirement_input(&state);
        assert_eq!(input.gross_annual, 61_000.0);
        assert_eq!(input.pension_rate, 0.07);
        assert_eq!(input.qualifying_years, state.uk_retirement.qualifying_years);
    }

    #[test]
    fn the_example_pay_matches_the_example_budget() {
        let state = PlannerState::default();
        assert!(uk_rules(state.uk.year).is_some());
        let Some(rules) = uk_rules(state.uk.year) else {
            return;
        };
        let net = pay(&state, rules).net_monthly;
        // 42,000 a year with 5 % into the pension: about 2,694 a month.
        assert!((net - 2694.1).abs() < 0.01, "{net}");
        assert!((state.uk.budget.net_income - net).abs() < 10.0);
    }

    #[test]
    fn the_report_has_uk_lines_and_none_from_other_countries() {
        let state = PlannerState {
            country: moneycraft_core::planner::Country::Uk,
            ..Default::default()
        };
        let report = crate::planner_report::build(&state);
        let text = report.to_html(false);
        assert!(text.contains(tl!("ui.plan.uk.income.ni")));
        assert!(text.contains(tl!("ui.plan.uk.retire.state_month")));
        assert!(!text.contains(tl!("ui.plan.income.at.gross")));
        assert!(!text.contains(tl!("ui.plan.income.us.federal")));
        assert!(text.contains('\u{a3}'));
        assert!(!report.letter_paper);
    }
}
