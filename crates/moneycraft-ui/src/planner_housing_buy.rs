//! Housing tab, "Buying a home": the side costs of a purchase (slice H5)
//! and the loan with its affordability (slice H4). Sums and reference
//! points come from `moneycraft_core::planner::housing::{purchase,
//! mortgage}`; the take-home pay comes from the Income tab.

use crate::i18n::{money, percent, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, hint, line, line_in, rate, rows, warning, whole};
use crate::skin::Palette;
use crate::ws_planner::{net_pay_monthly, symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::housing::purchase::us_closing_source;
use moneycraft_core::planner::housing::{
    mortgage, purchase, Check, CostLine, MortgageInput, MortgageReport, PurchaseInput,
    PurchaseReport,
};
use moneycraft_core::planner::job_loss::Step;
use moneycraft_core::planner::{Cell, Country, ReportSection};
use serde::{Deserialize, Serialize};

/// The answers of "Buying a home", kept per country.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BuyAnswers {
    pub price: f64,
    pub own_funds: f64,
    pub agent: bool,
    pub first_time_buyer: bool,
    pub additional_home: bool,
    pub contract_costs: f64,
    pub other_costs: f64,
    pub rate: f64,
    pub years: u32,
    pub extra_monthly: f64,
    pub rate_rise: f64,
    pub other_debts_monthly: f64,
    pub accepted_share: f64,
}

impl Default for BuyAnswers {
    fn default() -> Self {
        let loan = MortgageInput::default();
        Self {
            price: 0.0,
            own_funds: 0.0,
            agent: false,
            first_time_buyer: false,
            additional_home: false,
            contract_costs: 0.0,
            other_costs: 0.0,
            rate: loan.rate,
            years: loan.years,
            extra_monthly: 0.0,
            rate_rise: loan.rate_rise,
            other_debts_monthly: 0.0,
            accepted_share: loan.accepted_share,
        }
    }
}

fn cost_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "at_transfer_tax" => "ui.buy.cost.at_transfer_tax",
        "at_register_ownership" => "ui.buy.cost.at_register_ownership",
        "at_register_mortgage" => "ui.buy.cost.at_register_mortgage",
        "at_filing_fee" => "ui.buy.cost.at_filing_fee",
        "at_agent" => "ui.buy.cost.at_agent",
        "uk_sdlt" => "ui.buy.cost.uk_sdlt",
        "contract" => "ui.buy.cost.contract",
        "other" => "ui.buy.cost.other",
        _ => return None,
    })
}

fn check_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "at_ltv" => "ui.buy.check.at_ltv",
        "at_burden" => "ui.buy.check.at_burden",
        "at_term" => "ui.buy.check.at_term",
        "us_pmi" => "ui.buy.check.us_pmi",
        "us_term" => "ui.buy.check.us_term",
        "us_conforming" => "ui.buy.check.us_conforming",
        _ => return None,
    })
}

fn step_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "at_tax" => "ui.buy.step.at_tax",
        "at_register" => "ui.buy.step.at_register",
        "at_agent" => "ui.buy.step.at_agent",
        "uk_sdlt" => "ui.buy.step.uk_sdlt",
        "uk_nations" => "ui.buy.step.uk_nations",
        "us_closing" => "ui.buy.step.us_closing",
        "us_taxes" => "ui.buy.step.us_taxes",
        "at_guidance" => "ui.buy.step.at_guidance",
        "at_income" => "ui.buy.step.at_income",
        "uk_lti" => "ui.buy.step.uk_lti",
        "us_atr" => "ui.buy.step.us_atr",
        "us_pmi" => "ui.buy.step.us_pmi",
        "us_fha" => "ui.buy.step.us_fha",
        _ => return None,
    })
}

fn cost_label(cost: &CostLine) -> &'static str {
    cost_id(cost.key).map_or(cost.label, tl)
}

fn check_label(check: &Check) -> &'static str {
    check_id(check.key).map_or(check.label, tl)
}

fn step_text(step: &Step) -> &'static str {
    step_id(step.key).map_or(step.text, tl)
}

fn answers(state: &PlannerState) -> &BuyAnswers {
    &state.housing.of(state.country).buy
}

/// The side costs for the answers.
pub(crate) fn purchase_report(state: &PlannerState) -> PurchaseReport {
    let a = answers(state);
    purchase(
        &PurchaseInput {
            price: a.price,
            own_funds: a.own_funds,
            loan: 0.0,
            agent: a.agent,
            first_time_buyer: a.first_time_buyer,
            additional_home: a.additional_home,
            contract_costs: a.contract_costs,
            other_costs: a.other_costs,
        },
        state.country,
    )
}

/// The loan the purchase needs, with the reference points of the country.
/// `None` without a table for the year.
pub(crate) fn mortgage_report(state: &PlannerState, loan: f64) -> Option<MortgageReport> {
    let a = answers(state);
    mortgage(
        &MortgageInput {
            price: a.price,
            loan,
            rate: a.rate,
            years: a.years,
            extra_monthly: a.extra_monthly,
            rate_rise: a.rate_rise,
            net_income_monthly: net_pay_monthly(state).unwrap_or(0.0),
            other_debts_monthly: a.other_debts_monthly,
            accepted_share: a.accepted_share,
        },
        state.country,
        state.plan_ref().year,
    )
}

fn payoff_text(months: u32) -> String {
    tlf!(
        "ui.buy.payoff_value",
        years = months / 12,
        months = months % 12
    )
}

pub(crate) fn buy_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let costs = purchase_report(state);
    let loan = mortgage_report(state, costs.loan);
    let a = &mut state.housing.of_mut(country).buy;
    ui.add_space(10.0);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.buy.title"), |ui| {
                hint(ui, tl!("ui.buy.intro"));
                rows(ui, "plan_buy_in", |ui| {
                    amount(ui, tl!("ui.buy.price"), &mut a.price, sym);
                    amount(ui, tl!("ui.buy.own_funds"), &mut a.own_funds, sym);
                    amount(ui, tl!("ui.buy.contract"), &mut a.contract_costs, sym);
                    amount(
                        ui,
                        if country == Country::Us {
                            tl!("ui.buy.closing")
                        } else {
                            tl!("ui.buy.other")
                        },
                        &mut a.other_costs,
                        sym,
                    );
                });
                match country {
                    Country::At => {
                        ui.checkbox(&mut a.agent, tl!("ui.buy.agent"));
                    }
                    Country::Uk => {
                        ui.checkbox(&mut a.first_time_buyer, tl!("ui.buy.first_time"));
                        ui.checkbox(&mut a.additional_home, tl!("ui.buy.additional"));
                    }
                    Country::Us => {}
                }
                ui.add_space(6.0);
                ui.label(RichText::new(tl!("ui.buy.loan_terms")).strong());
                rows(ui, "plan_buy_loan_in", |ui| {
                    rate(ui, tl!("ui.buy.rate"), &mut a.rate, 0.25);
                    whole(ui, tl!("ui.buy.years"), &mut a.years, 1..=50);
                    amount(ui, tl!("ui.buy.extra"), &mut a.extra_monthly, sym);
                    rate(ui, tl!("ui.buy.rise"), &mut a.rate_rise, 0.10);
                    amount(
                        ui,
                        tl!("ui.buy.other_debts"),
                        &mut a.other_debts_monthly,
                        sym,
                    );
                    rate(ui, tl!("ui.buy.accepted"), &mut a.accepted_share, 1.0);
                });
                hint(ui, tl!("ui.buy.income_hint"));
            });
        },
        |ui| {
            card(ui, tl!("ui.buy.costs_title"), |ui| {
                rows(ui, "plan_buy_costs", |ui| {
                    for cost in &costs.lines {
                        line(ui, cost_label(cost), money(cost.amount, sym, 0));
                    }
                    line(
                        ui,
                        tl!("ui.buy.costs_total"),
                        tlf!(
                            "ui.buy.costs_total_value",
                            total = money(costs.total, sym, 0),
                            share = percent(costs.share_of_price, 1)
                        ),
                    );
                    line(ui, tl!("ui.buy.loan"), money(costs.loan, sym, 0));
                    line(
                        ui,
                        tl!("ui.buy.own_needed"),
                        money(costs.own_funds_needed, sym, 0),
                    );
                });
                if let (Some(low), Some(high)) = (costs.typical_low, costs.typical_high) {
                    hint(
                        ui,
                        tlf!(
                            "ui.buy.us_range",
                            low = money(low, sym, 0),
                            high = money(high, sym, 0)
                        ),
                    );
                    let source = us_closing_source();
                    ui.hyperlink_to(RichText::new(source.label).small(), source.url);
                }
                if costs.first_time_relief {
                    hint(ui, tl!("ui.buy.relief"));
                }
                ui.add_space(4.0);
                for step in &costs.steps {
                    ui.label(step_text(step));
                    ui.add_space(4.0);
                }
                for source in costs.lines.iter().filter_map(|cost| cost.source) {
                    ui.hyperlink_to(RichText::new(source.label).small(), source.url);
                }
            });
        },
    );
    let Some(loan) = loan else {
        return;
    };
    let accepted = state.housing.of(country).buy.accepted_share;
    ui.add_space(10.0);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.buy.loan_title"), |ui| {
                rows(ui, "plan_buy_loan_out", |ui| {
                    line(
                        ui,
                        tl!("ui.buy.payment"),
                        money(loan.payment_monthly, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.buy.payment_rise"),
                        money(loan.payment_after_rise, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.buy.interest"),
                        money(loan.total_interest, sym, 0),
                    );
                    line(ui, tl!("ui.buy.payoff"), payoff_text(loan.months_to_payoff));
                    if loan.interest_saved > 0.0 {
                        line_in(
                            ui,
                            tl!("ui.buy.interest_saved"),
                            money(loan.interest_saved, sym, 0),
                            pal.good,
                        );
                    }
                    for years in [5_usize, 10, 20] {
                        if let Some(balance) = loan.balance_by_year.get(years - 1) {
                            line(
                                ui,
                                &tlf!("ui.buy.balance_after", years = years),
                                money(*balance, sym, 0),
                            );
                        }
                    }
                    if let Some(share) = loan.burden_share {
                        line_in(
                            ui,
                            tl!("ui.buy.burden"),
                            percent(share, 1),
                            if share > accepted { pal.warn } else { pal.good },
                        );
                    }
                    line(ui, tl!("ui.buy.largest"), money(loan.largest_loan, sym, 0));
                });
                if costs.loan > loan.largest_loan && loan.burden_share.is_some() {
                    warning(ui, pal, tl!("ui.buy.too_large"));
                }
            });
        },
        |ui| {
            card(ui, tl!("ui.buy.checks_title"), |ui| {
                for check in &loan.checks {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(if check.ok {
                                tl!("ui.buy.inside")
                            } else {
                                tl!("ui.buy.outside")
                            })
                            .strong()
                            .color(if check.ok {
                                pal.good
                            } else {
                                pal.warn
                            }),
                        );
                        ui.label(check_label(check));
                    });
                }
                if !loan.checks.is_empty() {
                    ui.add_space(4.0);
                }
                for step in &loan.steps {
                    ui.label(step_text(step));
                    ui.add_space(4.0);
                }
                for source in &loan.sources {
                    ui.hyperlink_to(RichText::new(source.label).small(), source.url);
                }
                hint(ui, tl!("ui.buy.note"));
            });
        },
    );
}

/// Lines for the Housing section of the plan report, once a price is typed.
pub(crate) fn report_lines(state: &PlannerState, section: &mut ReportSection, sym: &str) {
    if answers(state).price <= 0.0 {
        return;
    }
    let cash = |value: f64| Cell::number(money(value, sym, 0), value.round());
    let costs = purchase_report(state);
    section.line(tl!("ui.buy.price"), cash(answers(state).price));
    section.line(tl!("ui.buy.costs_total"), cash(costs.total));
    section.line(tl!("ui.buy.loan"), cash(costs.loan));
    section.line(tl!("ui.buy.own_needed"), cash(costs.own_funds_needed));
    if let Some(loan) = mortgage_report(state, costs.loan) {
        section.line(tl!("ui.buy.payment"), cash(loan.payment_monthly));
        section.line(tl!("ui.buy.payment_rise"), cash(loan.payment_after_rise));
        section.line(tl!("ui.buy.interest"), cash(loan.total_interest));
        for check in loan.checks.iter().filter(|check| !check.ok) {
            section.note(format!("{}: {}", tl!("ui.buy.outside"), check_label(check)));
        }
    }
    section.note(tl!("ui.buy.note"));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_price(country: Country) -> PlannerState {
        let mut state = PlannerState {
            country,
            ..Default::default()
        };
        let buy = &mut state.housing.of_mut(country).buy;
        buy.price = 900_000.0;
        buy.own_funds = 20_000.0;
        buy.agent = true;
        buy.contract_costs = 5_000.0;
        buy.other_costs = 5_000.0;
        buy.years = 40;
        state
    }

    #[test]
    fn every_cost_check_and_note_has_a_catalog_text() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let state = with_price(country);
            let costs = purchase_report(&state);
            let loan = mortgage_report(&state, costs.loan);
            assert!(loan.is_some(), "{country:?} has no loan sums");
            let mut ids: Vec<(&str, Option<&'static str>)> = Vec::new();
            for cost in &costs.lines {
                ids.push((cost.key, cost_id(cost.key)));
            }
            for step in &costs.steps {
                ids.push((step.key, step_id(step.key)));
            }
            if let Some(loan) = &loan {
                for check in &loan.checks {
                    ids.push((check.key, check_id(check.key)));
                }
                for step in &loan.steps {
                    ids.push((step.key, step_id(step.key)));
                }
            }
            assert!(!ids.is_empty());
            for (key, id) in ids {
                assert!(id.is_some(), "{key} has no catalog id");
                if let Some(id) = id {
                    assert_ne!(tl(id), id, "{id} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_report_waits_for_a_price() {
        let state = PlannerState::default();
        let mut section = ReportSection::new("x");
        report_lines(&state, &mut section, "x");
        assert!(section.lines.is_empty());
        let state = with_price(Country::At);
        let mut section = ReportSection::new("x");
        report_lines(&state, &mut section, "x");
        assert!(section.lines.len() >= 6);
    }
}
