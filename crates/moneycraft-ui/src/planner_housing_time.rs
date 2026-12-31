//! Housing tab, the parts that look years ahead: rent or buy (slice H6),
//! a new-build flat or house project (H8) and an inherited home (H9). Sums
//! come from `moneycraft_core::planner::housing`; price, own funds, rate
//! and side costs of "rent or buy" are those of "Buying a home".

use crate::i18n::{money, percent, tl};
use crate::planner_housing_buy::purchase_report;
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, hint, line, line_in, rate, rows, whole};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::housing::{
    inherited, project, rent_or_buy, InheritedReport, ProjectReport, RentBuyInput, RentBuyReport,
};
use moneycraft_core::planner::job_loss::Step;
use moneycraft_core::planner::{Cell, Country, ReportSection, Source};

fn step_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "method" => "ui.rb.step.method",
        "at_rent_rise" => "ui.rb.step.at_rent_rise",
        "at_sale_tax" => "ui.rb.step.at_sale_tax",
        "us_sale" => "ui.rb.step.us_sale",
        "uk_sale" => "ui.rb.step.uk_sale",
        "at_plan" => "ui.proj.step.at_plan",
        "typed" => "ui.proj.step.typed",
        "house" => "ui.proj.step.house",
        "plain" => "ui.inh.step.plain",
        "at_transfer" => "ui.inh.step.at_transfer",
        "at_rent_tax" => "ui.inh.step.at_rent_tax",
        "at_sale" => "ui.inh.step.at_sale",
        "us_basis" => "ui.inh.step.us_basis",
        "us_estate" => "ui.inh.step.us_estate",
        "uk_unread" => "ui.inh.step.uk_unread",
        _ => return None,
    })
}

fn lever_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "rent_rise" => "ui.rb.rent_rise",
        "value_growth" => "ui.rb.value_growth",
        "return_rate" => "ui.rb.return",
        "rate" => "ui.buy.rate",
        _ => return None,
    })
}

fn case_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "lower" => "ui.rb.case.lower",
        "typed" => "ui.rb.case.typed",
        "higher" => "ui.rb.case.higher",
        _ => return None,
    })
}

fn stage_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "start" => "ui.proj.stage.start",
        "shell" => "ui.proj.stage.shell",
        "installations" => "ui.proj.stage.installations",
        "facade" => "ui.proj.stage.facade",
        "ready" => "ui.proj.stage.ready",
        "complete" => "ui.proj.stage.complete",
        "rest" => "ui.proj.stage.rest",
        _ => return None,
    })
}

fn path_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "live" => "ui.inh.path.live",
        "let" => "ui.inh.path.let",
        "sell" => "ui.inh.path.sell",
        _ => return None,
    })
}

fn steps_and_sources(ui: &mut Ui, steps: &[Step], sources: &[Source]) {
    ui.add_space(4.0);
    for step in steps {
        ui.label(step_id(step.key).map_or(step.text, tl));
        ui.add_space(4.0);
    }
    for source in sources {
        ui.hyperlink_to(RichText::new(source.label).small(), source.url);
    }
}

/// Rent or buy with the price, own funds, rate and side costs of "Buying a home".
pub(crate) fn rent_buy_report(state: &PlannerState) -> RentBuyReport {
    let inputs = state.housing.of(state.country);
    let buy = &inputs.buy;
    rent_or_buy(
        &RentBuyInput {
            price: buy.price,
            own_funds: buy.own_funds,
            side_costs: purchase_report(state).total,
            rate: buy.rate,
            loan_years: buy.years,
            ..inputs.rent_buy.clone()
        },
        state.country,
    )
}

pub(crate) fn project_report(state: &PlannerState) -> ProjectReport {
    project(&state.housing.of(state.country).project, state.country)
}

pub(crate) fn inherited_report(state: &PlannerState) -> InheritedReport {
    inherited(&state.housing.of(state.country).inherited, state.country)
}

fn overtake_text(year: Option<u32>) -> String {
    match year {
        Some(year) => tlf!("ui.rb.overtake_year", year = year),
        None => tl!("ui.rb.overtake_never").to_string(),
    }
}

pub(crate) fn rent_buy_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let report = rent_buy_report(state);
    let price = state.housing.of(country).buy.price;
    let own = state.housing.of(country).buy.own_funds;
    let side = purchase_report(state).total;
    let a = &mut state.housing.of_mut(country).rent_buy;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.rb.title"), |ui| {
                hint(ui, tl!("ui.rb.intro"));
                rows(ui, "plan_rb_in", |ui| {
                    amount(ui, tl!("ui.rb.rent"), &mut a.rent_monthly, sym);
                    rate(ui, tl!("ui.rb.rent_rise"), &mut a.rent_rise, 0.20);
                    amount(
                        ui,
                        tl!("ui.rb.owner_costs"),
                        &mut a.owner_costs_monthly,
                        sym,
                    );
                    rate(ui, tl!("ui.rb.value_growth"), &mut a.value_growth, 0.20);
                    rate(ui, tl!("ui.rb.return"), &mut a.return_rate, 0.20);
                    rate(ui, tl!("ui.rb.tax"), &mut a.tax_on_gains, 1.0);
                    rate(ui, tl!("ui.rb.inflation"), &mut a.inflation, 0.20);
                    whole(ui, tl!("ui.rb.years"), &mut a.years, 1..=60);
                    rate(ui, tl!("ui.rb.selling"), &mut a.selling_cost_share, 0.20);
                    line(ui, tl!("ui.buy.price"), money(price, sym, 0));
                    line(ui, tl!("ui.buy.own_funds"), money(own, sym, 0));
                    line(ui, tl!("ui.buy.costs_total"), money(side, sym, 0));
                });
                hint(ui, tl!("ui.rb.from_buy"));
            });
        },
        |ui| {
            card(ui, tl!("ui.rb.result_title"), |ui| {
                if price <= 0.0 {
                    hint(ui, tl!("ui.rb.need_price"));
                    return;
                }
                let ahead = report.difference_end >= 0.0;
                rows(ui, "plan_rb_out", |ui| {
                    line(
                        ui,
                        tl!("ui.rb.overtake"),
                        overtake_text(report.overtake_year),
                    );
                    line_in(
                        ui,
                        if ahead {
                            tl!("ui.rb.buyer_ahead")
                        } else {
                            tl!("ui.rb.renter_ahead")
                        },
                        money(report.difference_end.abs(), sym, 0),
                        if ahead { pal.good } else { pal.warn },
                    );
                    for mark in [5_usize, 10, 20, 30] {
                        if let Some(year) = report.years.get(mark - 1) {
                            line(
                                ui,
                                &tlf!("ui.rb.after", years = mark),
                                tlf!(
                                    "ui.rb.pair",
                                    renter = money(year.renter, sym, 0),
                                    buyer = money(year.buyer, sym, 0)
                                ),
                            );
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(RichText::new(tl!("ui.rb.cases")).strong());
                rows(ui, "plan_rb_cases", |ui| {
                    for case in &report.cases {
                        line(
                            ui,
                            &format!(
                                "{} ({})",
                                case_id(case.key).map_or(case.key, tl),
                                percent(case.value_growth, 1)
                            ),
                            format!(
                                "{}, {}",
                                money(case.difference_end, sym, 0),
                                overtake_text(case.overtake_year)
                            ),
                        );
                    }
                });
                if let Some(key) = report.strongest {
                    hint(
                        ui,
                        tlf!("ui.rb.strongest", input = lever_id(key).map_or(key, tl)),
                    );
                }
                steps_and_sources(ui, &report.steps, &report.sources);
            });
        },
    );
}

pub(crate) fn project_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let report = project_report(state);
    let a = &mut state.housing.of_mut(country).project;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.proj.title"), |ui| {
                hint(ui, tl!("ui.proj.intro"));
                rows(ui, "plan_proj_in", |ui| {
                    amount(ui, tl!("ui.proj.flat_price"), &mut a.flat_price, sym);
                    amount(ui, tl!("ui.proj.land"), &mut a.land_price, sym);
                    amount(ui, tl!("ui.proj.budget"), &mut a.building_budget, sym);
                    rate(ui, tl!("ui.proj.reserve"), &mut a.reserve_share, 1.0);
                    amount(ui, tl!("ui.proj.side"), &mut a.side_costs, sym);
                    amount(ui, tl!("ui.buy.own_funds"), &mut a.own_funds, sym);
                    whole(
                        ui,
                        tl!("ui.proj.months"),
                        &mut a.months_until_move_in,
                        0..=120,
                    );
                    amount(ui, tl!("ui.proj.rent"), &mut a.rent_monthly, sym);
                    rate(ui, tl!("ui.buy.rate"), &mut a.rate, 0.25);
                    whole(ui, tl!("ui.buy.years"), &mut a.loan_years, 1..=50);
                    amount(
                        ui,
                        tl!("ui.proj.running"),
                        &mut a.running_costs_monthly,
                        sym,
                    );
                    amount(ui, tl!("ui.proj.commute"), &mut a.commute_monthly, sym);
                });
                if country == Country::At && a.flat_price > 0.0 {
                    ui.horizontal(|ui| {
                        ui.label(tl!("ui.proj.plan"));
                        for (key, name) in [("a", "A"), ("b", "B")] {
                            let on = a.payment_plan.eq_ignore_ascii_case(key);
                            if ui.selectable_label(on, name).clicked() {
                                a.payment_plan = key.to_string();
                            }
                        }
                    });
                }
            });
        },
        |ui| {
            card(ui, tl!("ui.proj.result_title"), |ui| {
                if report.total <= 0.0 {
                    hint(ui, tl!("ui.proj.need"));
                    return;
                }
                rows(ui, "plan_proj_out", |ui| {
                    if report.reserve > 0.0 {
                        line(
                            ui,
                            tl!("ui.proj.reserve_sum"),
                            money(report.reserve, sym, 0),
                        );
                    }
                    line(ui, tl!("ui.proj.total"), money(report.total, sym, 0));
                    line(
                        ui,
                        tl!("ui.buy.own_needed"),
                        money(report.own_funds_used, sym, 0),
                    );
                    line(ui, tl!("ui.buy.loan"), money(report.loan, sym, 0));
                    line(
                        ui,
                        tl!("ui.proj.rent_until"),
                        money(report.rent_until_move_in, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.proj.interest_building"),
                        money(report.interest_while_building, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.proj.double"),
                        money(report.double_cost, sym, 0),
                        pal.warn,
                    );
                    line(
                        ui,
                        tl!("ui.buy.payment"),
                        money(report.payment_monthly, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.proj.monthly_after"),
                        money(report.monthly_after, sym, 0),
                    );
                });
                if !report.stages.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(tl!("ui.proj.stages")).strong());
                    rows(ui, "plan_proj_stages", |ui| {
                        for stage in &report.stages {
                            line(
                                ui,
                                &format!(
                                    "{} ({})",
                                    stage_id(stage.key).map_or(stage.label, tl),
                                    percent(stage.share, 0)
                                ),
                                money(stage.amount, sym, 0),
                            );
                        }
                    });
                }
                steps_and_sources(ui, &report.steps, &report.sources);
            });
        },
    );
}

pub(crate) fn inherited_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let report = inherited_report(state);
    let a = &mut state.housing.of_mut(country).inherited;
    let has_value = a.value > 0.0;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.inh.title"), |ui| {
                hint(ui, tl!("ui.inh.intro"));
                rows(ui, "plan_inh_in", |ui| {
                    amount(ui, tl!("ui.inh.value"), &mut a.value, sym);
                    if country == Country::At {
                        amount(ui, tl!("ui.inh.tax_value"), &mut a.tax_value, sym);
                    }
                    rate(ui, tl!("ui.inh.share"), &mut a.share, 1.0);
                    amount(ui, tl!("ui.inh.loan"), &mut a.loan_left, sym);
                    amount(ui, tl!("ui.inh.keeping"), &mut a.keeping_costs_monthly, sym);
                    amount(ui, tl!("ui.inh.renovation"), &mut a.renovation, sym);
                    amount(ui, tl!("ui.inh.rent"), &mut a.rent_monthly, sym);
                    amount(
                        ui,
                        tl!("ui.inh.current"),
                        &mut a.current_housing_monthly,
                        sym,
                    );
                    whole(ui, tl!("ui.rb.years"), &mut a.years, 1..=60);
                    rate(ui, tl!("ui.rb.value_growth"), &mut a.value_growth, 0.20);
                    rate(ui, tl!("ui.rb.selling"), &mut a.selling_cost_share, 0.20);
                });
                if country == Country::At {
                    ui.checkbox(&mut a.family, tl!("ui.inh.family"));
                }
            });
        },
        |ui| {
            card(ui, tl!("ui.inh.result_title"), |ui| {
                if !has_value {
                    hint(ui, tl!("ui.inh.need"));
                    return;
                }
                rows(ui, "plan_inh_costs", |ui| {
                    match report.transfer_tax {
                        Some(tax) => line(ui, tl!("ui.inh.transfer_tax"), money(tax, sym, 0)),
                        None => line(ui, tl!("ui.inh.transfer_tax"), tl!("ui.inh.not_calculated")),
                    }
                    if let Some(fee) = report.register_fee {
                        line(
                            ui,
                            if report.register_fee_at_most {
                                tl!("ui.inh.register_at_most")
                            } else {
                                tl!("ui.inh.register")
                            },
                            money(fee, sym, 0),
                        );
                    }
                });
                for path in &report.paths {
                    let best = report.best == Some(path.key);
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(path_id(path.key).map_or(path.key, tl))
                            .strong()
                            .color(if best { pal.good } else { pal.text }),
                    );
                    rows(ui, &format!("plan_inh_{}", path.key), |ui| {
                        line(ui, tl!("ui.inh.cash_first"), money(path.cash_first, sym, 0));
                        line(ui, tl!("ui.inh.monthly"), money(path.monthly, sym, 0));
                        line(ui, tl!("ui.inh.wealth"), money(path.wealth_after, sym, 0));
                    });
                }
                steps_and_sources(ui, &report.steps, &report.sources);
            });
        },
    );
}

/// Lines for the Housing section of the plan report; each part only once
/// its main figure is typed.
pub(crate) fn report_lines(state: &PlannerState, section: &mut ReportSection, sym: &str) {
    let cash = |value: f64| Cell::number(money(value, sym, 0), value.round());
    let inputs = state.housing.of(state.country);
    if inputs.buy.price > 0.0 && inputs.rent_buy.rent_monthly > 0.0 {
        let report = rent_buy_report(state);
        section.line(
            tl!("ui.rb.overtake"),
            Cell::text(overtake_text(report.overtake_year)),
        );
        section.line(
            if report.difference_end >= 0.0 {
                tl!("ui.rb.buyer_ahead")
            } else {
                tl!("ui.rb.renter_ahead")
            },
            cash(report.difference_end.abs()),
        );
    }
    let build = project_report(state);
    if build.total > 0.0 {
        section.line(tl!("ui.proj.total"), cash(build.total));
        section.line(tl!("ui.proj.double"), cash(build.double_cost));
        section.line(tl!("ui.proj.monthly_after"), cash(build.monthly_after));
    }
    if inputs.inherited.value > 0.0 {
        let report = inherited_report(state);
        for path in &report.paths {
            section.line(
                format!(
                    "{}: {}",
                    tl!("ui.inh.title"),
                    path_id(path.key).map_or(path.key, tl)
                ),
                cash(path.wealth_after),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filled(country: Country) -> PlannerState {
        let mut state = PlannerState {
            country,
            ..Default::default()
        };
        let inputs = state.housing.of_mut(country);
        inputs.buy.price = 350_000.0;
        inputs.buy.own_funds = 90_000.0;
        inputs.rent_buy.rent_monthly = 1_200.0;
        inputs.project.flat_price = 300_000.0;
        inputs.inherited.value = 400_000.0;
        state
    }

    #[test]
    fn every_step_case_stage_and_path_has_a_catalog_text() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let mut state = filled(country);
            let mut ids: Vec<(&str, Option<&'static str>)> = Vec::new();
            let rb = rent_buy_report(&state);
            ids.extend(rb.steps.iter().map(|s| (s.key, step_id(s.key))));
            ids.extend(rb.cases.iter().map(|c| (c.key, case_id(c.key))));
            ids.extend(rb.levers.iter().map(|l| (l.key, lever_id(l.key))));
            let flat = project_report(&state);
            ids.extend(flat.steps.iter().map(|s| (s.key, step_id(s.key))));
            ids.extend(flat.stages.iter().map(|s| (s.key, stage_id(s.key))));
            state.housing.of_mut(country).project.flat_price = 0.0;
            let house = project_report(&state);
            ids.extend(house.steps.iter().map(|s| (s.key, step_id(s.key))));
            let home = inherited_report(&state);
            ids.extend(home.steps.iter().map(|s| (s.key, step_id(s.key))));
            ids.extend(home.paths.iter().map(|p| (p.key, path_id(p.key))));
            assert!(ids.len() > 10);
            for (key, id) in ids {
                assert!(id.is_some(), "{key} has no catalog id");
                if let Some(id) = id {
                    assert_ne!(tl(id), id, "{id} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_report_gets_lines_only_for_parts_in_use() {
        let mut section = ReportSection::new("x");
        report_lines(&PlannerState::default(), &mut section, "x");
        assert!(section.lines.is_empty());
        let mut section = ReportSection::new("x");
        report_lines(&filled(Country::At), &mut section, "x");
        assert_eq!(section.lines.len(), 8);
    }
}
