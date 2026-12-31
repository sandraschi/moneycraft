//! The plan as a report: every tab's result written down in the active
//! language, for export as a web page, PDF, Word file, workbook or
//! designed layout. Reads the Planner's numbers; changes nothing.

use crate::i18n::{money, number, percent};
use crate::planner_state::PlannerState;
use crate::planner_tabs::duration;
use crate::{tl, tlf};
use moneycraft_core::planner::{
    at_net_salary, at_retirement, at_rules, budget, debt_payoff, emergency_fund, goal, net_worth,
    savings, us_health, us_retirement, us_rules, us_take_home, Cell, Country, PlanReport,
    ReportSection, ReportTable,
};

/// Today's date as `2026-12-30`, from the computer's clock (UTC).
/// `None` when the clock is before 1970.
pub fn today() -> Option<String> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    Some(date_of_day(seconds / 86_400))
}

/// The date of a day counted from 1970-01-01.
fn date_of_day(days: u64) -> String {
    // Days to civil date, after Howard Hinnant's algorithm.
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub(crate) fn amount(value: f64, sym: &str) -> Cell {
    Cell::number(money(value, sym, 0), value.round())
}

pub(crate) fn exact(value: f64, sym: &str) -> Cell {
    Cell::number(money(value, sym, 2), (value * 100.0).round() / 100.0)
}

pub(crate) fn share(ratio: f64) -> Cell {
    Cell::number(percent(ratio, 1), ratio)
}

pub(crate) fn count(value: f64, decimals: usize) -> Cell {
    let scale = 10f64.powi(decimals as i32);
    Cell::number(number(value, decimals), (value * scale).round() / scale)
}

/// The report for the country the Planner is set to.
pub fn build(state: &PlannerState) -> PlanReport {
    let country = state.country;
    let us = country == Country::Us;
    let plan = state.plan_ref();
    let sym = country.currency().symbol();
    let country_name = if us {
        tl!("ui.plan.country.us")
    } else if country == Country::Uk {
        tl!("ui.plan.country.uk")
    } else {
        tl!("ui.plan.country.at")
    };
    let mut sections: Vec<ReportSection> = Vec::new();

    let b = budget(&plan.budget);
    let e = emergency_fund(&plan.emergency);
    let n = net_worth(&plan.net_worth);
    let d = debt_payoff(&plan.debt);
    let debt_free = match (plan.debt.debts.is_empty(), d.months) {
        (true, _) => tl!("ui.plan.tile.no_debt").to_string(),
        (false, Some(months)) => duration(months),
        (false, None) => tl!("ui.plan.never").to_string(),
    };

    // Overview: the same six figures as the Planner's first tab.
    let mut s = ReportSection::new(tl!("ui.plan.tab.overview"));
    if let Some(net) = crate::ws_planner::net_pay_monthly(state) {
        s.line(tl!("ui.plan.tile.net_pay"), amount(net, sym));
    }
    s.line(tl!("ui.plan.tile.leftover"), amount(b.leftover, sym));
    s.line(
        tl!("ui.plan.tile.emergency"),
        Cell::text(tlf!(
            "ui.plan.tile.emergency_value",
            have = format!("{:.1}", e.months_covered),
            want = format!("{:.0}", plan.emergency.months_wanted)
        )),
    );
    s.line(tl!("ui.plan.tile.net_worth"), amount(n.total, sym));
    s.line(tl!("ui.plan.tile.debt_free"), Cell::text(debt_free.clone()));
    sections.push(s);

    // Income.
    let mut s = ReportSection::new(tl!("ui.plan.tab.income"));
    if us {
        if let Some(rules) = us_rules(plan.year) {
            let input = crate::planner_health::us_pay_input(state, rules);
            let r = us_take_home(&input, rules);
            s.line(
                tl!("ui.plan.income.us.gross"),
                amount(input.gross_annual, sym),
            );
            s.line(
                tl!("ui.plan.income.us.status"),
                Cell::text(crate::i18n::tl(crate::ws_planner::status_id(
                    input.filing_status,
                ))),
            );
            s.line(
                tl!("ui.plan.income.us.net_month"),
                amount(r.net_monthly, sym),
            );
            s.line(tl!("ui.plan.income.net_year"), amount(r.net_annual, sym));
            s.line(
                tl!("ui.plan.income.us.taxable"),
                amount(r.taxable_income, sym),
            );
            s.line(
                tl!("ui.plan.income.us.federal"),
                amount(r.federal_income_tax, sym),
            );
            s.line(
                tl!("ui.plan.income.us.social_security"),
                amount(r.social_security, sym),
            );
            s.line(tl!("ui.plan.income.us.medicare"), amount(r.medicare, sym));
            s.line(
                tl!("ui.plan.income.us.k401_counted"),
                amount(r.k401_counted, sym),
            );
            if r.health_premium > 0.0 {
                s.line(
                    tl!("ui.plan.income.us.health_premium"),
                    amount(r.health_premium, sym),
                );
            }
            if r.hsa_contribution > 0.0 {
                s.line(
                    tl!("ui.plan.income.us.hsa"),
                    amount(r.hsa_contribution, sym),
                );
            }
            s.line(tl!("ui.plan.income.effective"), share(r.effective_rate));
            s.line(tl!("ui.plan.income.us.marginal"), share(r.marginal_rate));
            s.note(tl!("ui.plan.income.us.scope"));
        }
    } else if country == Country::Uk {
        crate::planner_uk::income_lines(state, &mut s, sym);
    } else if let Some(rules) = at_rules(plan.year) {
        let r = at_net_salary(&state.at_salary, rules);
        s.line(
            tl!("ui.plan.income.at.gross"),
            amount(state.at_salary.gross_monthly, sym),
        );
        s.line(
            tl!("ui.plan.income.at.net_regular"),
            exact(r.month.net, sym),
        );
        s.line(
            tl!("ui.plan.income.at.net_average"),
            exact(r.net_monthly_average, sym),
        );
        s.line(
            tl!("ui.plan.income.gross_year"),
            amount(r.gross_annual, sym),
        );
        s.line(tl!("ui.plan.income.net_year"), amount(r.net_annual, sym));
        s.line(
            tl!("ui.plan.income.at.insurance_year"),
            amount(r.social_insurance_annual, sym),
        );
        s.line(
            tl!("ui.plan.income.at.tax_year"),
            amount(r.wage_tax_annual, sym),
        );
        s.line(tl!("ui.plan.income.effective"), share(r.effective_rate));
        let slip = |name: &str, p: &moneycraft_core::planner::Payslip| {
            vec![
                Cell::text(name),
                exact(p.gross, sym),
                exact(p.social_insurance, sym),
                exact(p.wage_tax, sym),
                exact(p.net, sym),
            ]
        };
        s.table = Some(ReportTable {
            headers: vec![
                tl!("ui.plan.income.col.payment").to_string(),
                tl!("ui.plan.income.col.gross").to_string(),
                tl!("ui.plan.income.col.insurance").to_string(),
                tl!("ui.plan.income.col.tax").to_string(),
                tl!("ui.plan.income.col.net").to_string(),
            ],
            rows: vec![
                slip(tl!("ui.plan.income.at.regular"), &r.month),
                slip(tl!("ui.plan.income.at.thirteenth"), &r.thirteenth),
                slip(tl!("ui.plan.income.at.fourteenth"), &r.fourteenth),
            ],
        });
        s.note(tl!("ui.plan.income.at.scope"));
    }
    if !s.lines.is_empty() {
        sections.push(s);
    }

    // Budget.
    let mut s = ReportSection::new(tl!("ui.plan.tab.budget"));
    s.line(
        tl!("ui.plan.budget.income"),
        amount(plan.budget.net_income, sym),
    );
    s.line(tl!("ui.plan.budget.needs"), amount(plan.budget.needs, sym));
    s.line(tl!("ui.plan.budget.wants"), amount(plan.budget.wants, sym));
    s.line(
        tl!("ui.plan.budget.saving"),
        amount(plan.budget.saving, sym),
    );
    s.line(tl!("ui.plan.budget.leftover"), amount(b.leftover, sym));
    if b.overspent {
        s.note(tl!("ui.plan.budget.overspent"));
    }
    sections.push(s);

    // Safety: the emergency fund, then the debts.
    let mut s = ReportSection::new(tl!("ui.plan.emergency.title"));
    s.line(
        tl!("ui.plan.emergency.costs"),
        amount(plan.emergency.monthly_costs, sym),
    );
    s.line(
        tl!("ui.plan.emergency.months"),
        count(plan.emergency.months_wanted, 0),
    );
    s.line(
        tl!("ui.plan.emergency.cash"),
        amount(plan.emergency.cash_now, sym),
    );
    s.line(tl!("ui.plan.emergency.target"), amount(e.target, sym));
    s.line(tl!("ui.plan.emergency.gap"), amount(e.gap, sym));
    s.line(
        tl!("ui.plan.emergency.when"),
        Cell::text(match e.months_to_target {
            Some(0) => tl!("ui.plan.emergency.reached").to_string(),
            Some(months) => duration(months),
            None => tl!("ui.plan.never").to_string(),
        }),
    );
    sections.push(s);

    if !plan.debt.debts.is_empty() {
        let mut s = ReportSection::new(tl!("ui.plan.debt.title"));
        s.line(
            tl!("ui.plan.debt.extra"),
            amount(plan.debt.extra_monthly, sym),
        );
        s.line(tl!("ui.plan.debt.payment"), amount(d.monthly_payment, sym));
        s.line(tl!("ui.plan.debt.interest"), amount(d.total_interest, sym));
        s.line(tl!("ui.plan.tile.debt_free"), Cell::text(debt_free));
        s.table = Some(ReportTable {
            headers: vec![
                tl!("ui.plan.debt.col.name").to_string(),
                tl!("ui.plan.debt.col.balance").to_string(),
                tl!("ui.plan.debt.col.rate").to_string(),
                tl!("ui.plan.debt.col.minimum").to_string(),
            ],
            rows: plan
                .debt
                .debts
                .iter()
                .map(|debt| {
                    vec![
                        Cell::text(debt.name.clone()),
                        amount(debt.balance, sym),
                        share(debt.apr),
                        amount(debt.minimum, sym),
                    ]
                })
                .collect(),
        });
        if d.months.is_none() {
            s.note(tl!("ui.plan.debt.never"));
        }
        sections.push(s);
    }

    // USA only: health costs and federal student loans.
    if us {
        if let Some(rules) = us_rules(plan.year) {
            let h = us_health(&crate::planner_health::filled_input(state), rules);
            let mut s = ReportSection::new(tl!("ui.plan.health.result"));
            s.line(
                tl!("ui.plan.health.typical_month"),
                amount(h.typical_monthly, sym),
            );
            s.line(
                tl!("ui.plan.health.premiums_year"),
                amount(h.premium_annual, sym),
            );
            s.line(
                tl!("ui.plan.health.expected"),
                amount(h.expected_out_of_pocket, sym),
            );
            s.line(
                tl!("ui.plan.health.typical_year"),
                amount(h.typical_year, sym),
            );
            s.line(tl!("ui.plan.health.worst_year"), amount(h.worst_year, sym));
            s.note(tl!("ui.plan.health.scope"));
            sections.push(s);

            if state.us_loan.balance > 0.0 {
                let r = crate::planner_loans::loan_report(state, rules);
                let mut s = ReportSection::new(tl!("ui.plan.tab.loans"));
                s.line(
                    tl!("ui.plan.loan.balance"),
                    amount(state.us_loan.balance, sym),
                );
                s.line(tl!("ui.plan.loan.rate"), share(r.rate_used));
                s.table = Some(ReportTable {
                    headers: vec![
                        tl!("ui.plan.loan.col.plan").to_string(),
                        tl!("ui.plan.loan.col.month").to_string(),
                        tl!("ui.plan.loan.col.years").to_string(),
                        tl!("ui.plan.loan.col.total").to_string(),
                        tl!("ui.plan.loan.col.interest").to_string(),
                        tl!("ui.plan.loan.col.forgiven").to_string(),
                    ],
                    rows: r
                        .plans
                        .iter()
                        .filter(|cost| cost.available)
                        .map(|cost| {
                            vec![
                                Cell::text(crate::planner_loans::plan_name(
                                    cost.plan,
                                    r.tiered_years,
                                )),
                                exact(cost.monthly_first, sym),
                                count(f64::from(cost.months) / 12.0, 1),
                                amount(cost.total_paid, sym),
                                amount(cost.total_interest, sym),
                                amount(cost.forgiven, sym),
                            ]
                        })
                        .collect(),
                });
                s.note(tl!("ui.plan.loan.scope"));
                sections.push(s);
            }
        }
    }

    sections.push(crate::planner_housing::report_section(state));

    // Net worth: what is owned, then what is owed as negative amounts.
    let mut s = ReportSection::new(tl!("ui.plan.tab.net_worth"));
    s.line(tl!("ui.plan.worth.assets"), amount(n.assets_total, sym));
    s.line(tl!("ui.plan.worth.debts"), amount(n.debts_total, sym));
    s.line(tl!("ui.plan.worth.result"), amount(n.total, sym));
    let mut rows: Vec<Vec<Cell>> = Vec::new();
    for item in &plan.net_worth.assets {
        rows.push(vec![
            Cell::text(item.kind.clone()),
            amount(item.amount, sym),
        ]);
    }
    for item in &plan.net_worth.debts {
        rows.push(vec![
            Cell::text(item.kind.clone()),
            amount(-item.amount, sym),
        ]);
    }
    if !rows.is_empty() {
        s.table = Some(ReportTable {
            headers: vec![
                tl!("ui.plan.report.item").to_string(),
                tl!("ui.plan.report.value").to_string(),
            ],
            rows,
        });
    }
    sections.push(s);

    // Goal.
    let g = goal(&plan.goal);
    let mut s = ReportSection::new(tl!("ui.plan.goal.inputs"));
    s.line(
        tl!("ui.plan.goal.target"),
        amount(plan.goal.target_today, sym),
    );
    s.line(
        tl!("ui.plan.goal.months"),
        count(f64::from(plan.goal.months), 0),
    );
    s.line(
        tl!("ui.plan.goal.start"),
        amount(plan.goal.start_amount, sym),
    );
    s.line(tl!("ui.plan.goal.nominal"), amount(g.target_nominal, sym));
    s.line(tl!("ui.plan.goal.monthly"), amount(g.monthly_needed, sym));
    sections.push(s);

    // Long-term saving, with the year-by-year table.
    let sv = savings(&plan.savings);
    let mut s = ReportSection::new(tl!("ui.plan.savings.inputs"));
    s.line(
        tl!("ui.plan.savings.start"),
        amount(plan.savings.start_amount, sym),
    );
    s.line(
        tl!("ui.plan.savings.monthly"),
        amount(plan.savings.monthly, sym),
    );
    s.line(
        tl!("ui.plan.years"),
        count(f64::from(plan.savings.years), 0),
    );
    s.line(tl!("ui.plan.return"), share(plan.savings.annual_return));
    s.line(
        tl!("ui.plan.inflation"),
        share(plan.savings.annual_inflation),
    );
    s.line(tl!("ui.plan.savings.tax"), share(plan.savings.tax_on_gains));
    s.line(
        tl!("ui.plan.savings.real"),
        amount(sv.end_balance_real, sym),
    );
    s.line(tl!("ui.plan.savings.nominal"), amount(sv.end_balance, sym));
    s.line(tl!("ui.plan.savings.paid_in"), amount(sv.paid_in, sym));
    s.line(tl!("ui.plan.savings.gains"), amount(sv.gains, sym));
    s.line(tl!("ui.plan.savings.tax_paid"), amount(sv.tax_paid, sym));
    s.table = Some(ReportTable {
        headers: vec![
            tl!("ui.plan.report.year").to_string(),
            tl!("ui.plan.savings.paid_in").to_string(),
            tl!("ui.plan.savings.nominal").to_string(),
            tl!("ui.plan.savings.real").to_string(),
        ],
        rows: sv
            .years
            .iter()
            .map(|year| {
                vec![
                    Cell::number(year.year.to_string(), f64::from(year.year)),
                    amount(year.paid_in, sym),
                    amount(year.balance, sym),
                    amount(year.balance_real, sym),
                ]
            })
            .collect(),
    });
    s.note(tl!("ui.plan.savings.caveat"));
    sections.push(s);

    // Retirement.
    let mut s = ReportSection::new(tl!("ui.plan.tab.retirement"));
    if us {
        if let Some(rules) = us_rules(plan.year) {
            let r = us_retirement(&state.us_retirement, rules);
            s.line(
                tl!("ui.plan.retire.age"),
                count(f64::from(state.us_retirement.retire_age), 0),
            );
            s.line(
                tl!("ui.plan.retire.years_to_go"),
                count(f64::from(r.years_to_go), 0),
            );
            s.line(
                tl!("ui.plan.retire.us.income"),
                amount(r.social_security_monthly + r.savings_income_monthly, sym),
            );
            s.line(
                tl!("ui.plan.retire.us.social_security"),
                amount(r.social_security_monthly, sym),
            );
            s.line(
                tl!("ui.plan.retire.us.from_savings"),
                amount(r.savings_income_monthly, sym),
            );
            s.line(
                tl!("ui.plan.retire.us.balance_real"),
                amount(r.balance_real, sym),
            );
            s.line(
                tl!("ui.plan.retire.us.balance_nominal"),
                amount(r.balance_at_retirement, sym),
            );
            s.note(tl!("ui.plan.retire.us.assumptions"));
        }
    } else if country == Country::Uk {
        crate::planner_uk::retirement_lines(state, &mut s, sym);
    } else if let Some(rules) = at_rules(plan.year) {
        let r = at_retirement(&state.at_retirement, rules);
        s.line(
            tl!("ui.plan.retire.years_to_go"),
            count(f64::from(r.years_to_go), 0),
        );
        s.line(
            tl!("ui.plan.retire.at.pension"),
            amount(r.gross_pension_monthly, sym),
        );
        s.line(
            tl!("ui.plan.retire.at.yearly"),
            amount(r.gross_pension_yearly, sym),
        );
        s.line(
            tl!("ui.plan.retire.at.replacement"),
            share(r.replacement_rate),
        );
        s.line(
            tl!("ui.plan.retire.at.bv_then"),
            amount(r.bv_balance_at_retirement, sym),
        );
        s.line(
            tl!("ui.plan.retire.at.bv_net"),
            amount(r.bv_lump_sum_net, sym),
        );
        s.note(tl!("ui.plan.retire.at.gross_note"));
    }
    if !s.lines.is_empty() {
        s.note(tl!("ui.plan.retire.today_money"));
        sections.push(s);
    }

    if let Some(section) = crate::planner_pension_extras::report_section(state, sym) {
        sections.push(section);
    }
    // Losing a job: only once the person has changed the answers of the card.
    if let Some(section) = crate::planner_job_loss::report_section(state, sym) {
        sections.push(section);
    }
    if let Some(section) = crate::planner_sickness::report_section(state, sym) {
        sections.push(section);
    }
    if let Some(section) = crate::planner_work::report_section(state, sym) {
        sections.push(section);
    }

    // Support: only once the person has answered the questions of the tab.
    {
        if let Some(section) = crate::planner_support::report_section(state, sym) {
            sections.push(section);
        }
    }

    let date = today().unwrap_or_else(|| "UNKNOWN-DATE".to_string());
    PlanReport {
        title: tlf!(
            "ui.plan.report.title",
            year = plan.year,
            country = country_name
        ),
        subtitle: tlf!("ui.plan.report.subtitle", date = date),
        language: crate::i18n::active_code().to_string(),
        letter_paper: us,
        accent: "#1f4fd8".to_string(),
        line_heads: (
            tl!("ui.plan.report.item").to_string(),
            tl!("ui.plan.report.value").to_string(),
        ),
        sections,
        footer: vec![
            tlf!("ui.plan.estimate_note", year = plan.year),
            tl!("ui.plan.sources_file").to_string(),
        ],
        flows: crate::planner_flows::flows(state),
        book: crate::planner_flows::book_labels(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_right_at_the_edges() {
        assert_eq!(date_of_day(0), "1970-01-01");
        assert_eq!(date_of_day(59), "1970-03-01");
        // 2024 is a leap year: 29 February exists.
        assert_eq!(date_of_day(19_782), "2024-02-29");
        assert_eq!(date_of_day(20_817), "2026-12-30");
    }

    #[test]
    fn both_countries_give_a_full_report() {
        for (country, wanted, absent) in [
            (Country::At, "ui.plan.income.at.gross", "ui.plan.tab.loans"),
            (Country::Us, "ui.plan.tab.loans", "ui.plan.income.at.gross"),
        ] {
            let state = PlannerState {
                country,
                ..PlannerState::default()
            };
            let report = build(&state);
            assert!(report.sections.len() >= 8, "{country:?}");
            assert_eq!(report.letter_paper, country == Country::Us);
            let html = report.to_html(true);
            assert!(html.contains(crate::i18n::tl(wanted)), "{country:?}");
            assert!(!html.contains(crate::i18n::tl(absent)), "{country:?}");
            // No text is left as a bare id or an unfilled placeholder.
            assert!(!html.contains("ui.plan."), "{country:?}");
            assert!(
                !html.contains('{') || html.contains("body {"),
                "{country:?}"
            );
            for section in &report.sections {
                for (label, cell) in &section.lines {
                    assert!(!label.contains('{'), "{label}");
                    assert!(!cell.text.contains('{'), "{label}");
                }
            }
        }
    }

    #[test]
    fn the_report_shows_the_planners_own_numbers() {
        let state = PlannerState {
            country: Country::Us,
            ..PlannerState::default()
        };
        let report = build(&state);
        let net = crate::ws_planner::net_pay_monthly(&state).unwrap_or(f64::NAN);
        let overview = &report.sections[0];
        assert_eq!(overview.lines[0].1.value, Some(net.round()));
        // A workbook gets one sheet per section, each with a distinct name.
        let sheets = report.sheets();
        assert_eq!(sheets.len(), report.sections.len());
        let mut names: Vec<&String> = sheets.iter().map(|sheet| &sheet.0).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), sheets.len());
    }
}
