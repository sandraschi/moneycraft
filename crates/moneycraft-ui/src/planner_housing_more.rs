//! Housing tab, the parts after the monthly cost: "Moving out and sharing"
//! (slice H2) and "Energy offers" (slice H3). Sums come from
//! `moneycraft_core::planner::housing::{moving, energy}`; the only country
//! rules are the usual Austrian deposit and the English deposit cap.

use crate::i18n::{money, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, hint, line, line_in, rows, warning, whole};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::housing::energy::MAX_OFFERS;
use moneycraft_core::planner::housing::{
    energy, energy_link, moving, DepositBasis, EnergyOffer, EnergyReport, MovingInput, MovingReport,
};
use moneycraft_core::planner::job_loss::Step;
use moneycraft_core::planner::{Cell, ReportSection};

/// Catalog id of a note. `None` for a note the catalog does not know yet:
/// its English text from the core is shown.
fn step_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "at_deposit" => "ui.move.step.at_deposit",
        "at_agent" => "ui.move.step.at_agent",
        "at_support" => "ui.move.step.at_support",
        "uk_deposit" => "ui.move.step.uk_deposit",
        "uk_scheme" => "ui.move.step.uk_scheme",
        "uk_nations" => "ui.move.step.uk_nations",
        "us_deposit" => "ui.move.step.us_deposit",
        _ => return None,
    })
}

fn step_text(step: &Step) -> &'static str {
    step_id(step.key).map_or(step.text, tl)
}

/// The answers of the card with today's housing cost from the top of the
/// tab.
pub(crate) fn moving_input(state: &PlannerState) -> MovingInput {
    MovingInput {
        cost_today_monthly: crate::planner_housing::cost_report(state).monthly,
        ..state.housing.of(state.country).moving.clone()
    }
}

pub(crate) fn moving_report(state: &PlannerState) -> MovingReport {
    moving(&moving_input(state), state.country)
}

pub(crate) fn energy_report(state: &PlannerState) -> EnergyReport {
    energy(&state.housing.of(state.country).energy)
}

fn deposit_label(basis: DepositBasis) -> &'static str {
    match basis {
        DepositBasis::Own | DepositBasis::None => tl!("ui.move.deposit_used"),
        DepositBasis::AtUsual => tl!("ui.move.deposit_usual_at"),
        DepositBasis::UkCap => tl!("ui.move.deposit_cap_uk"),
    }
}

fn months_text(found: &MovingReport) -> String {
    match found.months_to_save {
        Some(months) => tlf!("ui.move.months_value", months = format!("{months:.1}")),
        None if found.still_missing > 0.0 => tl!("ui.move.no_saving").to_string(),
        None => tl!("ui.move.ready").to_string(),
    }
}

/// A number input without a currency sign.
fn number(ui: &mut Ui, label: &str, value: &mut f64, speed: f64, max: f64, decimals: usize) {
    ui.label(label);
    ui.add(
        egui::DragValue::new(value)
            .speed(speed)
            .range(0.0..=max)
            .max_decimals(decimals),
    );
    ui.end_row();
}

pub(crate) fn more_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    moving_card(ui, state, pal);
    energy_card(ui, state, pal);
}

fn moving_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let found = moving_report(state);
    let answers = &mut state.housing.of_mut(country).moving;
    ui.add_space(10.0);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.move.title"), |ui| {
                hint(ui, tl!("ui.move.intro"));
                rows(ui, "plan_move_in", |ui| {
                    amount(ui, tl!("ui.move.rent"), &mut answers.rent_monthly, sym);
                    amount(ui, tl!("ui.move.bills"), &mut answers.bills_monthly, sym);
                    whole(ui, tl!("ui.move.people"), &mut answers.people, 1..=8);
                });
                if answers.people > 1 {
                    answers.room_sizes.resize(answers.people as usize, 0.0);
                    ui.label(RichText::new(tl!("ui.move.rooms")).strong());
                    ui.horizontal_wrapped(|ui| {
                        for size in &mut answers.room_sizes {
                            ui.add(
                                egui::DragValue::new(size)
                                    .speed(0.5)
                                    .range(0.0..=500.0)
                                    .max_decimals(1)
                                    .suffix(" m²"),
                            );
                        }
                    });
                    hint(ui, tl!("ui.move.rooms_hint"));
                } else {
                    answers.room_sizes.clear();
                }
                rows(ui, "plan_move_once", |ui| {
                    amount(ui, tl!("ui.move.deposit"), &mut answers.deposit, sym);
                    amount(ui, tl!("ui.move.agent_fee"), &mut answers.agent_fee, sym);
                    amount(ui, tl!("ui.move.furnishing"), &mut answers.furnishing, sym);
                    amount(ui, tl!("ui.move.moving"), &mut answers.moving_costs, sym);
                    number(
                        ui,
                        tl!("ui.move.overlap"),
                        &mut answers.overlap_months,
                        0.1,
                        12.0,
                        1,
                    );
                    amount(ui, tl!("ui.move.saved"), &mut answers.saved, sym);
                    amount(ui, tl!("ui.move.saving"), &mut answers.saving_monthly, sym);
                });
            });
        },
        |ui| {
            card(ui, tl!("ui.move.result"), |ui| {
                rows(ui, "plan_move_out", |ui| {
                    line(
                        ui,
                        tl!("ui.move.my_monthly"),
                        money(found.my_monthly, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.move.change"),
                        money(found.change_monthly, sym, 0),
                        if found.change_monthly > 0.0 {
                            pal.warn
                        } else {
                            pal.good
                        },
                    );
                    line(
                        ui,
                        deposit_label(found.deposit_basis),
                        money(found.deposit_used, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.move.overlap_cost"),
                        money(found.overlap_cost, sym, 0),
                    );
                    line(ui, tl!("ui.move.cash"), money(found.cash_day_one, sym, 0));
                    line_in(
                        ui,
                        tl!("ui.move.missing"),
                        money(found.still_missing, sym, 0),
                        if found.still_missing > 0.0 {
                            pal.warn
                        } else {
                            pal.good
                        },
                    );
                    line(ui, tl!("ui.move.months"), months_text(&found));
                });
                if found.shares.len() > 1 {
                    ui.add_space(4.0);
                    ui.label(RichText::new(tl!("ui.move.split")).strong());
                    rows(ui, "plan_move_split", |ui| {
                        for share in &found.shares {
                            line(
                                ui,
                                &if share.person == 1 {
                                    tl!("ui.move.you").to_string()
                                } else {
                                    tlf!("ui.move.person", number = share.person)
                                },
                                tlf!(
                                    "ui.move.share_value",
                                    total = money(share.total, sym, 0),
                                    rent = money(share.rent, sym, 0),
                                    bills = money(share.bills, sym, 0)
                                ),
                            );
                        }
                    });
                }
                if found.deposit_above_cap {
                    warning(ui, pal, tl!("ui.move.above_cap"));
                }
                if found.agent_fee_to_check {
                    warning(ui, pal, tl!("ui.move.fee_check"));
                }
                ui.add_space(4.0);
                for step in &found.steps {
                    ui.label(step_text(step));
                    ui.add_space(4.0);
                }
                for source in &found.sources {
                    ui.hyperlink_to(RichText::new(source.label).small(), source.url);
                }
            });
        },
    );
}

fn energy_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let found = energy_report(state);
    let answers = &mut state.housing.of_mut(country).energy;
    answers.offers.resize(MAX_OFFERS, EnergyOffer::default());
    ui.add_space(10.0);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.energy.title"), |ui| {
                hint(ui, tl!("ui.energy.intro"));
                rows(ui, "plan_energy_use", |ui| {
                    number(
                        ui,
                        tl!("ui.energy.use"),
                        &mut answers.use_kwh_year,
                        50.0,
                        200_000.0,
                        0,
                    );
                });
                for (index, offer) in answers.offers.iter_mut().enumerate() {
                    ui.label(
                        RichText::new(if index == 0 {
                            tl!("ui.energy.today").to_string()
                        } else {
                            tlf!("ui.energy.offer", number = index + 1)
                        })
                        .strong(),
                    );
                    rows(ui, &format!("plan_energy_offer_{index}"), |ui| {
                        amount(ui, tl!("ui.energy.base"), &mut offer.base_fee_year, sym);
                        number(
                            ui,
                            &tlf!("ui.energy.price", currency = sym),
                            &mut offer.price_kwh,
                            0.001,
                            10.0,
                            4,
                        );
                        if index > 0 {
                            amount(ui, tl!("ui.energy.bonus"), &mut offer.bonus_first_year, sym);
                        }
                    });
                }
            });
        },
        |ui| {
            card(ui, tl!("ui.energy.result"), |ui| {
                if found.offers.is_empty() {
                    hint(ui, tl!("ui.energy.empty"));
                }
                for cost in &found.offers {
                    let best = found.cheapest_later == Some(cost.offer);
                    ui.label(
                        RichText::new(if cost.offer == 1 {
                            tl!("ui.energy.today").to_string()
                        } else {
                            tlf!("ui.energy.offer", number = cost.offer)
                        })
                        .strong()
                        .color(if best { pal.good } else { pal.text }),
                    );
                    rows(ui, &format!("plan_energy_cost_{}", cost.offer), |ui| {
                        line(
                            ui,
                            tl!("ui.energy.first_year"),
                            money(cost.first_year, sym, 0),
                        );
                        line(
                            ui,
                            tl!("ui.energy.later_year"),
                            tlf!(
                                "ui.energy.later_value",
                                year = money(cost.later_year, sym, 0),
                                month = money(cost.later_monthly, sym, 0)
                            ),
                        );
                        if cost.offer > 1 && found.offers.first().is_some_and(|c| c.offer == 1) {
                            line_in(
                                ui,
                                tl!("ui.energy.saving"),
                                money(cost.saving_later_year, sym, 0),
                                if cost.saving_later_year >= 0.0 {
                                    pal.good
                                } else {
                                    pal.bad
                                },
                            );
                        }
                    });
                }
                if found.bonus_hides_price {
                    warning(ui, pal, tl!("ui.energy.bonus_hides"));
                }
                hint(ui, tl!("ui.energy.note"));
                let link = energy_link(country);
                ui.hyperlink_to(RichText::new(link.label).small(), link.url);
            });
        },
    );
}

/// Lines for the Housing section of the plan report: the move once a rent
/// is typed, the energy offers once one is filled in.
pub(crate) fn report_lines(state: &PlannerState, section: &mut ReportSection, sym: &str) {
    let cash = |value: f64| Cell::number(money(value, sym, 0), value.round());
    let inputs = state.housing.of(state.country);
    if inputs.moving.rent_monthly > 0.0 {
        let found = moving_report(state);
        section.line(tl!("ui.move.my_monthly"), cash(found.my_monthly));
        section.line(deposit_label(found.deposit_basis), cash(found.deposit_used));
        section.line(tl!("ui.move.cash"), cash(found.cash_day_one));
        section.line(tl!("ui.move.missing"), cash(found.still_missing));
        section.line(tl!("ui.move.months"), Cell::text(months_text(&found)));
    }
    let found = energy_report(state);
    for cost in &found.offers {
        section.line(
            if cost.offer == 1 {
                tl!("ui.energy.report_today").to_string()
            } else {
                tlf!("ui.energy.report_offer", number = cost.offer)
            },
            cash(cost.later_year),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use moneycraft_core::planner::housing::EnergyInput;
    use moneycraft_core::planner::Country;

    fn untouched(state: &PlannerState) -> bool {
        let inputs = state.housing.of(state.country);
        inputs.moving == MovingInput::default() && inputs.energy == EnergyInput::default()
    }

    #[test]
    fn every_note_has_a_catalog_text() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            assert!(untouched(&state));
            let found = moving_report(&state);
            assert!(!found.steps.is_empty(), "{country:?} has no notes");
            for step in &found.steps {
                let id = step_id(step.key);
                assert!(id.is_some(), "{} has no catalog id", step.key);
                if let Some(id) = id {
                    assert_ne!(tl(id), id, "{id} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_report_gets_lines_only_for_what_was_filled_in() {
        let mut state = PlannerState::default();
        let mut section = ReportSection::new("x");
        report_lines(&state, &mut section, "x");
        let empty = format!("{section:?}");
        state.housing.of_mut(state.country).moving.rent_monthly = 900.0;
        state.housing.of_mut(state.country).energy = EnergyInput {
            use_kwh_year: 3_000.0,
            offers: vec![EnergyOffer {
                base_fee_year: 60.0,
                price_kwh: 0.3,
                bonus_first_year: 0.0,
            }],
        };
        let mut section = ReportSection::new("x");
        report_lines(&state, &mut section, "x");
        assert_ne!(format!("{section:?}"), empty);
    }
}
