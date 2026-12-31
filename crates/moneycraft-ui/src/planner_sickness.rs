//! Safety tab, "If you fall ill for a long time": who pays in which order,
//! for how long and about how much, what follows, and the steps to take.
//! Stages and steps come from `moneycraft_core::planner::sickness`; pay is
//! taken from the Income tab, costs and cash from the emergency fund.

use crate::i18n::{money, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{card, hint, line, line_in, warning, whole};
use crate::skin::Palette;
use crate::ws_planner::{net_pay_monthly, symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::job_loss::Step;
use moneycraft_core::planner::sickness::{
    at_sickness, uk_sickness, us_sickness, SicknessInput, SicknessReport, Stage,
};
use moneycraft_core::planner::{Cell, Country, ReportSection};

/// Catalog id of a stage label. `None` for a stage the catalog does not
/// know yet: its English label from the core is shown.
fn stage_id(key: &str) -> Option<&'static str> {
    macro_rules! id {
        ($key:literal) => {
            concat!("ui.sick.stage.", $key)
        };
    }
    Some(match key {
        "at_full_pay" => id!("at_full_pay"),
        "at_half_pay" => id!("at_half_pay"),
        "at_krankengeld" => id!("at_krankengeld"),
        "at_after" => id!("at_after"),
        "uk_ssp" => id!("uk_ssp"),
        "uk_assessment" => id!("uk_assessment"),
        "uk_after" => id!("uk_after"),
        "us_employer" => id!("us_employer"),
        "us_ssdi" => id!("us_ssdi"),
        "us_ssi" => id!("us_ssi"),
        _ => return None,
    })
}

/// Catalog id of a step, as for the stages.
fn step_id(key: &str) -> Option<&'static str> {
    macro_rules! id {
        ($key:literal) => {
            concat!("ui.sick.step.", $key)
        };
    }
    Some(match key {
        "at_sick_note" => id!("at_sick_note"),
        "at_krankengeld_start" => id!("at_krankengeld_start"),
        "at_krankengeld_papers" => id!("at_krankengeld_papers"),
        "at_krankengeld_length" => id!("at_krankengeld_length"),
        "at_before_end" => id!("at_before_end"),
        "at_pension_application" => id!("at_pension_application"),
        "at_waiting" => id!("at_waiting"),
        "at_temporary" => id!("at_temporary"),
        "at_pension_amount" => id!("at_pension_amount"),
        "at_care" => id!("at_care"),
        "uk_tell" => id!("uk_tell"),
        "uk_ssp" => id!("uk_ssp"),
        "uk_before_end" => id!("uk_before_end"),
        "uk_esa" => id!("uk_esa"),
        "uk_uc" => id!("uk_uc"),
        "uk_pip" => id!("uk_pip"),
        "us_employer" => id!("us_employer"),
        "us_ssdi" => id!("us_ssdi"),
        "us_ssdi_work" => id!("us_ssdi_work"),
        "us_medicare" => id!("us_medicare"),
        "us_ssi" => id!("us_ssi"),
        "us_support" => id!("us_support"),
        _ => return None,
    })
}

fn stage_label(stage: &Stage) -> &'static str {
    stage_id(stage.key).map_or(stage.label, tl)
}

fn step_text(step: &Step) -> &'static str {
    step_id(step.key).map_or(step.text, tl)
}

/// The answers of the card with pay, costs and cash filled in from the
/// other tabs.
pub(crate) fn input(state: &PlannerState) -> SicknessInput {
    let plan = state.plan_ref();
    let gross_monthly = match state.country {
        Country::At => state.at_salary.gross_monthly,
        Country::Us => state.us_salary.gross_annual / 12.0,
        Country::Uk => state.uk_salary.gross_annual / 12.0,
    };
    SicknessInput {
        gross_monthly,
        net_monthly: net_pay_monthly(state).unwrap_or(0.0),
        monthly_costs: plan.emergency.monthly_costs,
        cash: plan.emergency.cash_now,
        ..state.sickness.clone()
    }
}

/// The sequence for the answers. `None` without a table for the year.
pub(crate) fn report(state: &PlannerState) -> Option<SicknessReport> {
    let year = state.plan_ref().year;
    let input = input(state);
    match state.country {
        Country::At => at_sickness(&input, year),
        Country::Us => us_sickness(&input, year),
        Country::Uk => uk_sickness(&input, year),
    }
}

fn lasts(stage: &Stage) -> String {
    match stage.weeks {
        Some(weeks) => tlf!("ui.jobloss.weeks_value", weeks = format!("{weeks:.0}")),
        None => tl!("ui.sick.open").to_string(),
    }
}

fn amount(stage: &Stage, sym: &str) -> String {
    match stage.monthly {
        Some(value) => money(value, sym, 0),
        None => tl!("ui.sick.no_amount").to_string(),
    }
}

fn covered_text(found: &SicknessReport) -> String {
    match found.months_covered {
        Some(months) => tlf!("ui.jobloss.covered_value", months = format!("{months:.1}")),
        None => tl!("ui.jobloss.covered_all").to_string(),
    }
}

fn waiting_text(found: &SicknessReport) -> Option<(String, bool)> {
    let months = found.waiting_months_needed?;
    let met = found.waiting_met?;
    let text = if met {
        tlf!("ui.sick.waiting_met", months = months)
    } else {
        tlf!("ui.sick.waiting_short", months = months)
    };
    Some((text, met))
}

fn note(country: Country) -> &'static str {
    match country {
        Country::At => tl!("ui.sick.note_at"),
        Country::Us => tl!("ui.sick.note_us"),
        Country::Uk => tl!("ui.sick.note_uk"),
    }
}

pub(crate) fn sickness_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    ui.add_space(10.0);
    let Some(found) = report(state) else {
        card(ui, tl!("ui.sick.title"), |ui| {
            warning(
                ui,
                pal,
                tlf!("ui.plan.no_rules", year = state.plan_ref().year),
            );
        });
        return;
    };
    let costs_known = state.plan_ref().emergency.monthly_costs > 0.0;
    let answers = &mut state.sickness;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.sick.title"), |ui| {
                egui::Grid::new("plan_sick_in")
                    .num_columns(2)
                    .spacing([18.0, 7.0])
                    .show(ui, |ui| {
                        whole(ui, tl!("ui.plan.age"), &mut answers.age, 16..=75);
                        if country == Country::At {
                            years(
                                ui,
                                tl!("ui.jobloss.years_uk"),
                                &mut answers.years_with_employer,
                            );
                        }
                        if country != Country::Us {
                            years(ui, tl!("ui.jobloss.years"), &mut answers.years_insured);
                        }
                        if country != Country::At {
                            whole(ui, tl!("ui.support.adults"), &mut answers.adults, 1..=10);
                        }
                    });
                hint(ui, tl!("ui.jobloss.from_tabs"));
                ui.add_space(6.0);
                egui::Grid::new("plan_sick_stages")
                    .num_columns(3)
                    .spacing([18.0, 7.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(tl!("ui.sick.col_stage")).weak());
                        ui.label(RichText::new(tl!("ui.sick.col_lasts")).weak());
                        ui.label(RichText::new(tl!("ui.sick.col_month")).weak());
                        ui.end_row();
                        for (number, stage) in found.stages.iter().enumerate() {
                            ui.label(format!("{}. {}", number + 1, stage_label(stage)));
                            ui.label(lasts(stage));
                            ui.label(RichText::new(amount(stage, sym)).strong());
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
                egui::Grid::new("plan_sick_out")
                    .num_columns(2)
                    .spacing([18.0, 7.0])
                    .show(ui, |ui| {
                        if let Some(value) = found.net_before_monthly {
                            line(ui, tl!("ui.sick.before"), money(value, sym, 0));
                        }
                        if let Some((text, met)) = waiting_text(&found) {
                            line_in(
                                ui,
                                tl!("ui.sick.waiting"),
                                text,
                                if met { pal.good } else { pal.warn },
                            );
                        }
                        if costs_known {
                            line(ui, tl!("ui.jobloss.covered"), covered_text(&found));
                        }
                    });
                hint(ui, note(country));
            });
        },
        |ui| {
            card(ui, tl!("ui.jobloss.steps"), |ui| {
                for (number, step) in found.steps.iter().enumerate() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(format!("{}.", number + 1)).strong());
                        ui.label(step_text(step));
                    });
                    ui.add_space(4.0);
                }
                ui.horizontal_wrapped(|ui| {
                    for source in &found.sources {
                        ui.hyperlink_to(RichText::new(source.label).small(), source.url);
                    }
                });
            });
        },
    );
}

fn years(ui: &mut Ui, label: &str, value: &mut f64) {
    ui.label(label);
    ui.add(
        egui::DragValue::new(value)
            .speed(0.1)
            .range(0.0..=50.0)
            .max_decimals(1),
    );
    ui.end_row();
}

/// The section of the plan report: the stages and the steps. Left out until
/// the person has changed an answer of the card, and while no pay is
/// entered on the Income tab.
pub(crate) fn report_section(state: &PlannerState, sym: &str) -> Option<ReportSection> {
    let found = report(state)?;
    if state.sickness == SicknessInput::default() || input(state).gross_monthly <= 0.0 {
        return None;
    }
    let mut section = ReportSection::new(tl!("ui.sick.title"));
    for stage in &found.stages {
        let label = format!("{} ({})", stage_label(stage), lasts(stage));
        match stage.monthly {
            Some(value) => section.line(label, Cell::number(money(value, sym, 0), value.round())),
            None => section.line(label, Cell::text(tl!("ui.sick.no_amount"))),
        }
    }
    if let Some((text, _)) = waiting_text(&found) {
        section.line(tl!("ui.sick.waiting"), Cell::text(text));
    }
    if state.plan_ref().emergency.monthly_costs > 0.0 {
        section.line(tl!("ui.jobloss.covered"), Cell::text(covered_text(&found)));
    }
    for step in &found.steps {
        section.note(step_text(step));
    }
    section.note(note(state.country));
    Some(section)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_and_step_of_the_core_has_a_catalog_text() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let found = report(&state);
            assert!(found.is_some(), "{country:?} has no sequence");
            let ids = found.iter().flat_map(|found| {
                let stages = found
                    .stages
                    .iter()
                    .map(|stage| (stage.key, stage_id(stage.key)));
                let steps = found.steps.iter().map(|step| (step.key, step_id(step.key)));
                stages.chain(steps)
            });
            for (key, id) in ids {
                assert!(id.is_some(), "{key} has no catalog id");
                if let Some(id) = id {
                    // A missing row comes back as the id itself.
                    assert_ne!(tl(id), id, "{id} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_example_plans_give_amounts_and_the_report_waits_for_an_answer() {
        for country in [Country::At, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let first = report(&state).and_then(|found| found.stages.first().copied());
            assert!(
                first.is_some_and(|stage| stage.monthly.is_some_and(|value| value > 0.0)),
                "{country:?}"
            );
            assert!(report_section(&state, "x").is_none(), "{country:?}");
            let mut changed = state;
            changed.sickness.age = 41;
            assert!(report_section(&changed, "x").is_some(), "{country:?}");
        }
    }
}
