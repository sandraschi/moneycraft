//! Safety tab, "Work in change": what a pay cut does to the plan, what a
//! retraining costs against the cash at hand, what a basic income would
//! change, and links to the published occupation outlooks. Sums and links
//! come from `moneycraft_core::planner::work_change`. The app gives no
//! forecast and no verdict on a job.

use crate::i18n::{money, percent, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, hint, line, line_in, rate, rows, whole};
use crate::skin::Palette;
use crate::ws_planner::{net_pay_monthly, symbol, two, UBICRAFT_URL};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::job_loss::Step;
use moneycraft_core::planner::work_change::{work_change, Link, WorkChangeInput, WorkChangeReport};
use moneycraft_core::planner::{Cell, ReportSection};

/// Catalog id of a step. `None` for a step the catalog does not know yet:
/// its English text from the core is shown.
fn step_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "at_wbz_what" => "ui.work.step.at_wbz_what",
        "at_wbz_who" => "ui.work.step.at_wbz_who",
        "at_wbz_amount" => "ui.work.step.at_wbz_amount",
        "at_wbz_apply" => "ui.work.step.at_wbz_apply",
        "training_links" => "ui.work.step.training_links",
        _ => return None,
    })
}

fn step_text(step: &Step) -> &'static str {
    step_id(step.key).map_or(step.text, tl)
}

/// The answers of the card with pay, costs and cash filled in from the
/// other tabs.
pub(crate) fn input(state: &PlannerState) -> WorkChangeInput {
    let plan = state.plan_ref();
    WorkChangeInput {
        net_monthly: net_pay_monthly(state).unwrap_or(0.0),
        monthly_costs: plan.emergency.monthly_costs,
        cash: plan.emergency.cash_now,
        ..state.work_change.clone()
    }
}

/// The sums for the answers. `None` without a table for the year.
pub(crate) fn report(state: &PlannerState) -> Option<WorkChangeReport> {
    work_change(&input(state), state.country, state.plan_ref().year)
}

fn covered_text(found: &WorkChangeReport) -> String {
    match found.months_covered {
        Some(months) => tlf!("ui.jobloss.covered_value", months = format!("{months:.1}")),
        None => tl!("ui.work.no_gap").to_string(),
    }
}

fn link_row(ui: &mut Ui, link: &Link) {
    ui.horizontal_wrapped(|ui| {
        ui.hyperlink_to(link.title, link.url);
        ui.label(RichText::new(format!("{}, {}", link.publisher, link.date)).weak());
    });
}

pub(crate) fn work_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let Some(found) = report(state) else {
        return;
    };
    let sym = symbol(state);
    let answers = &mut state.work_change;
    ui.add_space(10.0);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.work.title"), |ui| {
                rows(ui, "plan_work_in", |ui| {
                    rate(ui, tl!("ui.work.pay_drop"), &mut answers.pay_drop, 1.0);
                    amount(
                        ui,
                        tl!("ui.work.basic_income"),
                        &mut answers.basic_income_monthly,
                        sym,
                    );
                });
                rows(ui, "plan_work_cut", |ui| {
                    line(
                        ui,
                        tl!("ui.work.income_after"),
                        money(found.income_after_cut, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.work.shortfall"),
                        money(found.shortfall_after_cut, sym, 0),
                        if found.shortfall_after_cut > 0.0 {
                            pal.bad
                        } else {
                            pal.good
                        },
                    );
                    line(ui, tl!("ui.jobloss.covered"), covered_text(&found));
                    line(
                        ui,
                        tl!("ui.work.cut_without_gap"),
                        percent(found.cut_without_gap, 0),
                    );
                });
                ui.add_space(8.0);
                ui.label(RichText::new(tl!("ui.work.training")).strong());
                rows(ui, "plan_work_training_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.work.course_cost"),
                        &mut answers.course_cost,
                        sym,
                    );
                    whole(
                        ui,
                        tl!("ui.work.months"),
                        &mut answers.months_training,
                        0..=48,
                    );
                    amount(
                        ui,
                        tl!("ui.work.support"),
                        &mut answers.training_support_monthly,
                        sym,
                    );
                });
                rows(ui, "plan_work_training_out", |ui| {
                    line(
                        ui,
                        if found.support_is_minimum {
                            tl!("ui.work.support_minimum")
                        } else {
                            tl!("ui.work.support_used")
                        },
                        money(found.training_support_used, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.work.cash_needed"),
                        money(found.training_cash_needed, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.work.cash_left"),
                        money(found.training_cash_left, sym, 0),
                        if found.training_cash_left < 0.0 {
                            pal.bad
                        } else {
                            pal.good
                        },
                    );
                });
                hint(ui, tl!("ui.jobloss.from_tabs"));
                hint(ui, tl!("ui.work.note"));
            });
        },
        |ui| {
            card(ui, tl!("ui.work.read_on"), |ui| {
                for step in &found.steps {
                    ui.label(step_text(step));
                    ui.add_space(4.0);
                }
                if !found.training.is_empty() {
                    ui.label(RichText::new(tl!("ui.work.training_links")).strong());
                    for link in &found.training {
                        link_row(ui, link);
                    }
                    ui.add_space(6.0);
                }
                ui.label(RichText::new(tl!("ui.work.outlook")).strong());
                hint(ui, tl!("ui.work.outlook_note"));
                for link in &found.outlook {
                    link_row(ui, link);
                }
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(tl!("ui.work.ubicraft"));
                    ui.hyperlink_to("UbiCraft", UBICRAFT_URL);
                });
            });
        },
    );
}

/// The section of the plan report. Left out until the person has changed
/// an answer of the card.
pub(crate) fn report_section(state: &PlannerState, sym: &str) -> Option<ReportSection> {
    let found = report(state)?;
    if state.work_change == WorkChangeInput::default() {
        return None;
    }
    let number = |value: f64| Cell::number(money(value, sym, 0), value.round());
    let mut section = ReportSection::new(tl!("ui.work.title"));
    section.line(
        tl!("ui.work.pay_drop"),
        Cell::text(percent(state.work_change.pay_drop, 0)),
    );
    section.line(tl!("ui.work.income_after"), number(found.income_after_cut));
    section.line(tl!("ui.work.shortfall"), number(found.shortfall_after_cut));
    section.line(tl!("ui.jobloss.covered"), Cell::text(covered_text(&found)));
    if state.work_change.course_cost > 0.0 || state.work_change.training_support_monthly > 0.0 {
        section.line(
            tl!("ui.work.cash_needed"),
            number(found.training_cash_needed),
        );
        section.line(tl!("ui.work.cash_left"), number(found.training_cash_left));
    }
    for link in &found.outlook {
        section.note(format!(
            "{} ({}, {}): {}",
            link.title, link.publisher, link.date, link.url
        ));
    }
    section.note(tl!("ui.work.note"));
    Some(section)
}

#[cfg(test)]
mod tests {
    use super::*;
    use moneycraft_core::planner::Country;

    #[test]
    fn every_step_has_a_catalog_text_and_every_country_has_outlook_links() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let found = report(&state);
            assert!(found.is_some(), "{country:?} has no sums");
            if let Some(found) = &found {
                assert!(
                    !found.outlook.is_empty(),
                    "{country:?} has no outlook links"
                );
                for step in &found.steps {
                    let id = step_id(step.key);
                    assert!(id.is_some(), "{} has no catalog id", step.key);
                    if let Some(id) = id {
                        assert_ne!(tl(id), id, "{id} is not in the catalog");
                    }
                }
            }
        }
    }

    #[test]
    fn the_report_waits_for_an_answer() {
        let state = PlannerState::default();
        assert!(report_section(&state, "x").is_none());
        let mut changed = state;
        changed.work_change.pay_drop = 0.5;
        assert!(report_section(&changed, "x").is_some());
    }
}
