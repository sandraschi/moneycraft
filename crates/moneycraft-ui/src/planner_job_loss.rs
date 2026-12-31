//! Safety tab, "If you lose your job": what the unemployment insurance of
//! the country pays, for how long, what follows, how long the cash lasts,
//! and the steps to take. Figures and steps come from
//! `moneycraft_core::planner::job_loss`; pay is taken from the Income tab,
//! costs and cash from the emergency fund on the same tab.

use crate::i18n::{money, percent, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{card, hint, line, line_in, rows, warning, whole};
use crate::skin::Palette;
use crate::ws_planner::{net_pay_monthly, symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::job_loss::{
    at_job_loss, uk_job_loss, us_job_loss, JobLossInput, JobLossReport, Step,
};
use moneycraft_core::planner::{Cell, Country, ReportSection};

/// Catalog id of a step. `None` for a step the catalog does not know yet:
/// its English text from the core is shown.
fn step_id(key: &str) -> Option<&'static str> {
    macro_rules! id {
        ($key:literal) => {
            concat!("ui.jobloss.step.", $key)
        };
    }
    Some(match key {
        "at_day_one" => id!("at_day_one"),
        "at_quit" => id!("at_quit"),
        "at_application" => id!("at_application"),
        "at_agreement" => id!("at_agreement"),
        "at_offers" => id!("at_offers"),
        "at_changes" => id!("at_changes"),
        "at_side_job" => id!("at_side_job"),
        "at_notice" => id!("at_notice"),
        "at_after" => id!("at_after"),
        "uk_redundancy" => id!("uk_redundancy"),
        "uk_jsa" => id!("uk_jsa"),
        "uk_uc" => id!("uk_uc"),
        "uk_wait" => id!("uk_wait"),
        "uk_interview" => id!("uk_interview"),
        "uk_council" => id!("uk_council"),
        "us_file" => id!("us_file"),
        "us_fault" => id!("us_fault"),
        "us_certify" => id!("us_certify"),
        "us_tax" => id!("us_tax"),
        "us_health" => id!("us_health"),
        "us_support" => id!("us_support"),
        _ => return None,
    })
}

fn step_text(step: &Step) -> &'static str {
    step_id(step.key).map_or(step.text, tl)
}

/// The answers of the card with pay, costs and cash filled in from the
/// other tabs.
pub(crate) fn input(state: &PlannerState) -> JobLossInput {
    let plan = state.plan_ref();
    let gross_monthly = match state.country {
        Country::At => state.at_salary.gross_monthly,
        Country::Us => state.us_salary.gross_annual / 12.0,
        Country::Uk => state.uk_salary.gross_annual / 12.0,
    };
    JobLossInput {
        gross_monthly,
        net_monthly: net_pay_monthly(state).unwrap_or(0.0),
        monthly_costs: plan.emergency.monthly_costs,
        cash: plan.emergency.cash_now,
        ..state.job_loss.clone()
    }
}

/// The estimate for the answers. `None` without a table for the year.
pub(crate) fn report(state: &PlannerState) -> Option<JobLossReport> {
    let year = state.plan_ref().year;
    let input = input(state);
    match state.country {
        Country::At => at_job_loss(&input, year),
        Country::Us => us_job_loss(&input, year),
        Country::Uk => uk_job_loss(&input, year),
    }
}

fn weeks_text(weeks: (u32, u32)) -> String {
    if weeks.0 == weeks.1 {
        tlf!("ui.jobloss.weeks_value", weeks = weeks.1)
    } else {
        tlf!("ui.jobloss.weeks_range", low = weeks.0, high = weeks.1)
    }
}

fn covered_text(found: &JobLossReport) -> String {
    match found.months_covered {
        Some(months) => tlf!("ui.jobloss.covered_value", months = format!("{months:.1}")),
        None => tl!("ui.jobloss.covered_all").to_string(),
    }
}

fn after_label(country: Country) -> &'static str {
    match country {
        Country::Uk => tl!("ui.jobloss.after_uk"),
        _ => tl!("ui.jobloss.after_at"),
    }
}

fn note(country: Country) -> &'static str {
    match country {
        Country::At => tl!("ui.jobloss.note_at"),
        Country::Us => tl!("ui.jobloss.note_us"),
        Country::Uk => tl!("ui.jobloss.note_uk"),
    }
}

pub(crate) fn job_loss_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    ui.add_space(10.0);
    let Some(found) = report(state) else {
        card(ui, tl!("ui.jobloss.title"), |ui| {
            warning(
                ui,
                pal,
                tlf!("ui.plan.no_rules", year = state.plan_ref().year),
            );
        });
        return;
    };
    let costs_known = state.plan_ref().emergency.monthly_costs > 0.0;
    let answers = &mut state.job_loss;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.jobloss.title"), |ui| {
                rows(ui, "plan_jobloss_in", |ui| {
                    whole(ui, tl!("ui.plan.age"), &mut answers.age, 16..=75);
                    ui.label(if country == Country::Uk {
                        tl!("ui.jobloss.years_uk")
                    } else {
                        tl!("ui.jobloss.years")
                    });
                    ui.add(
                        egui::DragValue::new(&mut answers.years_worked)
                            .speed(0.1)
                            .range(0.0..=50.0)
                            .max_decimals(1),
                    );
                    ui.end_row();
                    if country != Country::At {
                        whole(ui, tl!("ui.support.adults"), &mut answers.adults, 1..=10);
                    }
                    whole(
                        ui,
                        tl!("ui.support.uk.children"),
                        &mut answers.children,
                        0..=12,
                    );
                    if country == Country::Us {
                        ui.label(tl!("ui.jobloss.state"));
                        ui.add(
                            egui::TextEdit::singleline(&mut answers.us_state)
                                .char_limit(2)
                                .desired_width(48.0),
                        );
                        ui.end_row();
                        crate::planner_ui::amount(
                            ui,
                            tl!("ui.jobloss.own"),
                            &mut answers.own_weekly_benefit,
                            sym,
                        );
                    }
                });
                ui.checkbox(&mut answers.quit, tl!("ui.jobloss.quit"));
                hint(ui, tl!("ui.jobloss.from_tabs"));
                ui.add_space(6.0);
                if !found.qualifies {
                    warning(ui, pal, tl!("ui.jobloss.not_due"));
                }
                rows(ui, "plan_jobloss_out", |ui| {
                    match found.benefit_monthly {
                        Some(value) if found.qualifies => {
                            line_in(
                                ui,
                                tl!("ui.jobloss.benefit"),
                                money(value, sym, 0),
                                pal.good,
                            );
                        }
                        Some(_) => {}
                        None => line(ui, tl!("ui.jobloss.benefit"), tl!("ui.jobloss.no_estimate")),
                    }
                    if let Some((low, high)) = found.benefit_range_weekly {
                        line(
                            ui,
                            tl!("ui.jobloss.range"),
                            format!("{} - {}", money(low, sym, 0), money(high, sym, 0)),
                        );
                    }
                    if found.weeks.1 > 0 {
                        line(ui, tl!("ui.jobloss.weeks"), weeks_text(found.weeks));
                    }
                    if found.wait_weeks > 0.0 {
                        line_in(
                            ui,
                            tl!("ui.jobloss.wait"),
                            format!("{:.0}", found.wait_weeks),
                            pal.warn,
                        );
                    }
                    if let Some(rate) = found.replacement_rate.filter(|_| found.qualifies) {
                        line(ui, tl!("ui.jobloss.rate"), percent(rate, 0));
                    }
                    if let Some(value) = found.after_monthly {
                        line(ui, after_label(country), money(value, sym, 0));
                    }
                    if let Some(value) = found.lump_sum {
                        line(ui, tl!("ui.jobloss.lump"), money(value, sym, 0));
                    }
                    if costs_known {
                        line_in(
                            ui,
                            tl!("ui.jobloss.shortfall"),
                            money(found.shortfall_monthly, sym, 0),
                            if found.shortfall_monthly > 0.0 {
                                pal.bad
                            } else {
                                pal.good
                            },
                        );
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

/// The section of the plan report: the figures and the steps. Left out until
/// the person has changed an answer of the card, and
/// while no pay is entered on the Income tab.
pub(crate) fn report_section(state: &PlannerState, sym: &str) -> Option<ReportSection> {
    let found = report(state)?;
    if state.job_loss == JobLossInput::default() || input(state).gross_monthly <= 0.0 {
        return None;
    }
    let mut section = ReportSection::new(tl!("ui.jobloss.title"));
    if let Some(value) = found.benefit_monthly.filter(|_| found.qualifies) {
        section.line(
            tl!("ui.jobloss.benefit"),
            Cell::number(money(value, sym, 0), value.round()),
        );
    }
    if found.weeks.1 > 0 {
        section.line(tl!("ui.jobloss.weeks"), Cell::text(weeks_text(found.weeks)));
    }
    if let Some(value) = found.after_monthly {
        section.line(
            after_label(state.country),
            Cell::number(money(value, sym, 0), value.round()),
        );
    }
    if let Some(value) = found.lump_sum {
        section.line(
            tl!("ui.jobloss.lump"),
            Cell::number(money(value, sym, 0), value.round()),
        );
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
    fn every_step_of_the_core_has_a_catalog_text() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let mut state = PlannerState {
                country,
                ..Default::default()
            };
            state.job_loss.quit = true;
            let found = report(&state);
            assert!(found.is_some(), "{country:?} has no estimate");
            for step in found.iter().flat_map(|found| found.steps.iter()) {
                let id = step_id(step.key);
                assert!(id.is_some(), "{} has no catalog id", step.key);
                if let Some(id) = id {
                    // A missing row comes back as the id itself.
                    assert_ne!(tl(id), id, "{id} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_example_plans_give_a_benefit_and_a_report_section() {
        for country in [Country::At, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let found = report(&state);
            let benefit = found.as_ref().and_then(|found| found.benefit_monthly);
            assert!(benefit.is_some_and(|value| value > 0.0), "{country:?}");
            assert!(report_section(&state, "x").is_none(), "{country:?}");
            let mut changed = state;
            changed.job_loss.age = 41;
            assert!(report_section(&changed, "x").is_some(), "{country:?}");
        }
        // The USA needs a state for an estimate.
        let mut state = PlannerState {
            country: Country::Us,
            ..Default::default()
        };
        assert!(report(&state).is_some_and(|found| found.benefit_monthly.is_none()));
        state.job_loss.us_state = "TX".to_string();
        assert!(report(&state).is_some_and(|found| found.benefit_monthly.is_some()));
    }
}
