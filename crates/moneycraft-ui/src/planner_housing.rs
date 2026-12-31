//! Planner tab for housing: how the person lives, what they plan, and what
//! the home costs per month. Slice 1 of `docs/HOUSING_PLAN.md`: sums only,
//! no tax or housing rule.

use crate::housing_state::{cost_input, plan_id, situation_id, topic_id, HousingSection};
use crate::i18n::{money, percent, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, bar, card, headline, hint, line, line_in, rate, rows, warning};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::housing::{
    housing_cost, topics_for, HousingCostReport, HousingPlan, LivingSituation,
};
use moneycraft_core::planner::{Cell, Country, ReportSection};

/// The monthly housing cost of the selected country.
pub(crate) fn cost_report(state: &PlannerState) -> HousingCostReport {
    housing_cost(&cost_input(state))
}

pub(crate) fn housing_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let country = state.country;
    if !state.housing.section.shown(country) {
        state.housing.section = HousingSection::Home;
    }
    ui.horizontal_wrapped(|ui| {
        for section in HousingSection::ALL {
            if !section.shown(country) {
                continue;
            }
            let on = state.housing.section == section;
            let name = match (section, country) {
                (HousingSection::Local, Country::Uk) => tl!("ui.plan.house.sec.local_uk"),
                _ => tl(section_id(section)),
            };
            if ui.selectable_label(on, name).clicked() {
                state.housing.section = section;
            }
        }
    });
    ui.add_space(6.0);
    match state.housing.section {
        HousingSection::Home => home_cards(ui, state, pal),
        HousingSection::Moving => crate::planner_housing_more::more_cards(ui, state, pal),
        HousingSection::Buying => crate::planner_housing_buy::buy_cards(ui, state, pal),
        HousingSection::RentOrBuy => crate::planner_housing_time::rent_buy_cards(ui, state, pal),
        HousingSection::Local if country == Country::Uk => {
            crate::planner_housing_local::uk_cards(ui, state, pal);
        }
        HousingSection::Local => crate::planner_housing_local::vienna_cards(ui, state, pal),
        HousingSection::Building => crate::planner_housing_time::project_cards(ui, state, pal),
        HousingSection::Inherited => crate::planner_housing_time::inherited_cards(ui, state, pal),
    }
}

fn section_id(section: HousingSection) -> &'static str {
    match section {
        HousingSection::Home => "ui.plan.house.sec.home",
        HousingSection::Moving => "ui.plan.house.sec.moving",
        HousingSection::Buying => "ui.plan.house.sec.buying",
        HousingSection::RentOrBuy => "ui.plan.house.sec.rent_or_buy",
        HousingSection::Local => "ui.plan.house.sec.local_at",
        HousingSection::Building => "ui.plan.house.sec.building",
        HousingSection::Inherited => "ui.plan.house.sec.inherited",
    }
}

/// The two questions, the monthly costs and their sum.
fn home_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let filled = cost_input(state);
    let report = housing_cost(&filled);
    situation_card(ui, state, pal);
    let inputs = state.housing.of_mut(country);
    let owner = inputs.situation.owns();
    let cost = &mut inputs.cost;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.house.inputs"), |ui| {
                rows(ui, "plan_house_in", |ui| {
                    amount(ui, tl!("ui.plan.house.rent"), &mut cost.rent_or_loan, sym);
                    amount(
                        ui,
                        tl!("ui.plan.house.running"),
                        &mut cost.running_costs,
                        sym,
                    );
                    amount(ui, tl!("ui.plan.house.heating"), &mut cost.heating, sym);
                    amount(
                        ui,
                        tl!("ui.plan.house.electricity"),
                        &mut cost.electricity,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.house.internet"),
                        &mut cost.internet_phone,
                        sym,
                    );
                    amount(ui, tl!("ui.plan.house.insurance"), &mut cost.insurance, sym);
                    // Tenants do not pay for repairs of the building.
                    if owner || cost.repair_reserve > 0.0 {
                        amount(
                            ui,
                            tl!("ui.plan.house.reserve"),
                            &mut cost.repair_reserve,
                            sym,
                        );
                    }
                    amount(ui, tl!("ui.plan.house.other"), &mut cost.other, sym);
                    rate(ui, tl!("ui.plan.house.level"), &mut cost.warn_share, 1.0);
                    line(
                        ui,
                        tl!("ui.plan.house.income_line"),
                        money(filled.net_income, sym, 0),
                    );
                });
                hint(ui, tl!("ui.plan.house.inputs_hint"));
                hint(
                    ui,
                    match country {
                        Country::At => tl!("ui.plan.house.running_hint_at"),
                        Country::Us => tl!("ui.plan.house.running_hint_us"),
                        Country::Uk => tl!("ui.plan.house.running_hint_uk"),
                    },
                );
            });
        },
        |ui| result_card(ui, pal, &report, filled.warn_share, sym),
    );
    ui.label(RichText::new(tl!("ui.plan.house.scope")).color(pal.warn));
}

/// The two questions and the parts of the planner they lead to.
fn situation_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let country = state.country;
    let inputs = state.housing.of_mut(country);
    card(ui, tl!("ui.plan.house.situation.title"), |ui| {
        ui.label(RichText::new(tl!("ui.plan.house.q1")).strong());
        ui.horizontal_wrapped(|ui| {
            for choice in LivingSituation::CHOICES {
                let on = inputs.situation == choice;
                if ui.selectable_label(on, tl(situation_id(choice))).clicked() {
                    // A second click takes the answer back.
                    inputs.situation = if on { LivingSituation::NotSet } else { choice };
                }
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(tl!("ui.plan.house.q2")).strong());
        ui.horizontal_wrapped(|ui| {
            for plan in HousingPlan::ALL {
                let mut on = inputs.plans.contains(&plan);
                if ui.checkbox(&mut on, tl(plan_id(plan))).changed() {
                    if on {
                        inputs.plans.push(plan);
                    } else {
                        inputs.plans.retain(|kept| *kept != plan);
                    }
                }
            }
        });
        ui.add_space(8.0);
        ui.label(RichText::new(tl!("ui.plan.house.topics.title")).strong());
        ui.horizontal_wrapped(|ui| {
            for topic in topics_for(inputs.situation, &inputs.plans) {
                let (mark, color) = if topic.built() {
                    (tl!("ui.plan.house.topic.ready"), pal.good)
                } else {
                    (tl!("ui.plan.house.topic.planned"), pal.text_dim)
                };
                egui::Frame::new()
                    .stroke(egui::Stroke::new(1.0, color))
                    .corner_radius(10)
                    .inner_margin(egui::Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.label(RichText::new(tl(topic_id(topic))).strong());
                        ui.label(RichText::new(mark).color(color).small());
                    });
            }
        });
        hint(ui, tl!("ui.plan.house.topics.hint"));
    });
}

fn result_card(ui: &mut Ui, pal: &Palette, report: &HousingCostReport, level: f64, sym: &str) {
    card(ui, tl!("ui.plan.house.result"), |ui| {
        let color = if report.above_level {
            pal.warn
        } else {
            pal.accent
        };
        headline(
            ui,
            tl!("ui.plan.house.monthly"),
            money(report.monthly, sym, 0),
            color,
        );
        if let Some(share) = report.share_of_income {
            bar(ui, share, color);
        }
        rows(ui, "plan_house_out", |ui| {
            line(
                ui,
                tl!("ui.plan.house.yearly"),
                money(report.yearly, sym, 0),
            );
            if let Some(share) = report.share_of_income {
                line_in(ui, tl!("ui.plan.house.share"), percent(share, 1), color);
            }
            line(ui, tl!("ui.plan.house.fixed"), money(report.fixed, sym, 0));
            line(
                ui,
                tl!("ui.plan.house.by_use"),
                money(report.by_use, sym, 0),
            );
            if report.share_of_income.is_some() {
                line_in(
                    ui,
                    tl!("ui.plan.house.left"),
                    money(report.left_after, sym, 0),
                    if report.left_after < 0.0 {
                        pal.bad
                    } else {
                        pal.text
                    },
                );
            }
        });
        match report.share_of_income {
            Some(share) if report.above_level => warning(ui, pal, above_text(share, level)),
            Some(_) => {}
            None => warning(ui, pal, tl!("ui.plan.house.no_income")),
        }
        hint(ui, tl!("ui.plan.house.no_rule"));
    });
}

/// "Housing takes 42 % of your net income, above the 40 % you set."
pub(crate) fn above_text(share: f64, level: f64) -> String {
    tlf!(
        "ui.plan.house.above",
        share = percent(share, 0),
        level = percent(level, 0)
    )
}

/// The Housing section of the plan report.
pub(crate) fn report_section(state: &PlannerState) -> ReportSection {
    let sym = state.country.currency().symbol();
    let inputs = state.housing.of(state.country);
    let filled = cost_input(state);
    let report = housing_cost(&filled);
    let cash = |value: f64| Cell::number(money(value, sym, 0), value.round());
    let mut s = ReportSection::new(tl!("ui.plan.tab.housing"));
    s.line(
        tl!("ui.plan.house.q1"),
        Cell::text(tl(situation_id(inputs.situation))),
    );
    if !inputs.plans.is_empty() {
        let names: Vec<&str> = inputs.plans.iter().map(|p| tl(plan_id(*p))).collect();
        s.line(tl!("ui.plan.house.q2"), Cell::text(names.join(", ")));
    }
    for (label, value) in [
        (tl!("ui.plan.house.rent"), filled.rent_or_loan),
        (tl!("ui.plan.house.running"), filled.running_costs),
        (tl!("ui.plan.house.heating"), filled.heating),
        (tl!("ui.plan.house.electricity"), filled.electricity),
        (tl!("ui.plan.house.internet"), filled.internet_phone),
        (tl!("ui.plan.house.insurance"), filled.insurance),
        (tl!("ui.plan.house.reserve"), filled.repair_reserve),
        (tl!("ui.plan.house.other"), filled.other),
    ] {
        if value > 0.0 {
            s.line(label, cash(value));
        }
    }
    s.line(tl!("ui.plan.house.monthly"), cash(report.monthly));
    s.line(tl!("ui.plan.house.yearly"), cash(report.yearly));
    if let Some(share) = report.share_of_income {
        s.line(
            tl!("ui.plan.house.share"),
            Cell::number(percent(share, 1), share),
        );
        s.line(tl!("ui.plan.house.left"), cash(report.left_after));
        if report.above_level {
            s.note(above_text(share, filled.warn_share));
        }
    }
    crate::planner_housing_more::report_lines(state, &mut s, sym);
    crate::planner_housing_buy::report_lines(state, &mut s, sym);
    crate::planner_housing_time::report_lines(state, &mut s, sym);
    crate::planner_housing_local::report_lines(state, &mut s, sym);
    s.note(tl!("ui.plan.house.no_rule"));
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_report_section_ends_with_the_monthly_and_yearly_sums() {
        let state = PlannerState::default();
        let section = report_section(&state);
        let values: Vec<f64> = section
            .lines
            .iter()
            .filter_map(|(_, cell)| cell.value)
            .collect();
        // Austria's example: 620 + 180 + 70 + 55 + 45 + 15 = 985 a month.
        assert!(values.contains(&985.0), "{values:?}");
        assert!(values.contains(&11_820.0), "{values:?}");
        assert_eq!(cost_report(&state).monthly, 985.0);
    }

    #[test]
    fn a_cost_of_zero_gets_no_line() {
        let state = PlannerState::default();
        let section = report_section(&state);
        let labels: Vec<&str> = section
            .lines
            .iter()
            .map(|(label, _)| label.as_str())
            .collect();
        assert!(!labels.contains(&tl!("ui.plan.house.reserve")));
        assert!(labels.contains(&tl!("ui.plan.house.heating")));
    }
}
