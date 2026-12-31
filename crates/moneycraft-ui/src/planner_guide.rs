//! The Planner's first-run guide: four steps that turn the worked example
//! into the user's own plan. A step is ticked when its numbers differ from
//! the example, so the ticks report what was entered, not what was clicked.

use crate::i18n::tl;
use crate::planner_state::{CountryPlan, PlanTab, PlannerState};
use crate::skin::{self, Palette};
use crate::welcome_art::{main_button, step_marker};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::Country;

/// Which of the four steps are done for the selected country: pay, monthly
/// budget, savings and debts, housing.
pub(crate) fn steps_done(state: &PlannerState) -> [bool; 4] {
    let start = PlannerState::default();
    let example = CountryPlan::example(state.country);
    let (plan, pay_changed) = match state.country {
        Country::At => (&state.at, state.at_salary != start.at_salary),
        Country::Us => (&state.us, state.us_salary != start.us_salary),
        Country::Uk => (&state.uk, state.uk_salary != start.uk_salary),
    };
    // Names in the example are translated, so only the numbers are compared.
    let balances =
        |p: &CountryPlan| -> Vec<f64> { p.debt.debts.iter().map(|d| d.balance).collect() };
    let amounts = |p: &CountryPlan| -> Vec<f64> {
        p.net_worth
            .assets
            .iter()
            .chain(p.net_worth.debts.iter())
            .map(|item| item.amount)
            .collect()
    };
    [
        pay_changed,
        plan.budget != example.budget,
        plan.emergency != example.emergency
            || balances(plan) != balances(&example)
            || amounts(plan) != amounts(&example),
        crate::housing_state::is_own(state),
    ]
}

/// The guide card on the Overview. Draws nothing once it was hidden.
pub(crate) fn guide(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    if state.guide_hidden {
        return;
    }
    let done = steps_done(state);
    let count = done.iter().filter(|d| **d).count();
    let steps = [
        (
            tl!("ui.plan.guide.pay.title"),
            tl!("ui.plan.guide.pay.text"),
            PlanTab::Income,
        ),
        (
            tl!("ui.plan.guide.budget.title"),
            tl!("ui.plan.guide.budget.text"),
            PlanTab::Budget,
        ),
        (
            tl!("ui.plan.guide.safety.title"),
            tl!("ui.plan.guide.safety.text"),
            PlanTab::Safety,
        ),
        (
            tl!("ui.plan.guide.home.title"),
            tl!("ui.plan.guide.home.text"),
            PlanTab::Housing,
        ),
    ];
    // The first step that is still open gets the filled button.
    let next = done.iter().position(|d| !*d);
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(1.4, skin::alpha(pal.accent, 150)))
        .corner_radius(8)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(tl!("ui.plan.guide.title"))
                        .color(pal.accent)
                        .strong()
                        .size(17.0),
                );
                ui.label(
                    RichText::new(tlf!(
                        "ui.plan.guide.progress",
                        done = count,
                        total = done.len()
                    ))
                    .weak(),
                );
            });
            ui.label(if count == done.len() {
                tl!("ui.plan.guide.finished")
            } else {
                tl!("ui.plan.guide.intro")
            });
            ui.add_space(8.0);
            let mut go = None;
            let mut draw_step = |ui: &mut Ui, index: usize| {
                let (title, text, tab) = steps[index];
                ui.horizontal(|ui| {
                    step_marker(ui, pal, index + 1, done[index]);
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).strong().size(14.5));
                        ui.label(RichText::new(text).weak());
                        ui.add_space(4.0);
                        let label = tl(tab.label_id());
                        let clicked = if next == Some(index) {
                            main_button(ui, &tlf!("ui.plan.guide.open", tab = label), pal.accent)
                                .clicked()
                        } else {
                            ui.button(tlf!("ui.plan.guide.open", tab = label)).clicked()
                        };
                        if clicked {
                            go = Some(tab);
                        }
                    });
                });
            };
            if ui.available_width() > 980.0 {
                ui.columns(4, |cols| {
                    for (index, col) in cols.iter_mut().enumerate() {
                        draw_step(col, index);
                    }
                });
            } else {
                for index in 0..done.len() {
                    draw_step(ui, index);
                    ui.add_space(6.0);
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.small_button(tl!("ui.plan.guide.hide")).clicked() {
                    state.guide_hidden = true;
                }
                ui.label(RichText::new(tl!("ui.plan.guide.private")).weak());
            });
            if let Some(tab) = go {
                state.tab = tab;
            }
        });
    ui.add_space(10.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_worked_example_has_no_step_done() {
        for country in [Country::At, Country::Us] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            assert_eq!(steps_done(&state), [false, false, false, false]);
        }
    }

    #[test]
    fn each_step_is_ticked_by_its_own_numbers_only() {
        let mut state = PlannerState {
            country: Country::Us,
            ..Default::default()
        };
        state.us_salary.gross_annual = 61_000.0;
        assert_eq!(steps_done(&state), [true, false, false, false]);
        state.us.budget.needs = 2_000.0;
        assert_eq!(steps_done(&state), [true, true, false, false]);
        state.us.emergency.cash_now = 500.0;
        assert_eq!(steps_done(&state), [true, true, true, false]);
        // The other country's plan is still the example.
        state.country = Country::At;
        assert_eq!(steps_done(&state), [false, false, false, false]);
    }

    #[test]
    fn a_changed_debt_or_asset_ticks_the_third_step() {
        let mut state = PlannerState::default();
        state.at.debt.debts.clear();
        assert_eq!(steps_done(&state), [false, false, true, false]);
        let mut state = PlannerState::default();
        if let Some(asset) = state.at.net_worth.assets.first_mut() {
            asset.amount += 1.0;
        }
        assert_eq!(steps_done(&state), [false, false, true, false]);
    }
}
