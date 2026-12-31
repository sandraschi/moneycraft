//! Retirement tab, "More pension rules": what can raise a state pension,
//! start it earlier or top up a low one, for Austria and the United
//! Kingdom. Options come from `moneycraft_core::planner::pension_extras`;
//! age and the expected pension are taken from the estimate above the card.

use crate::i18n::{money, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, hint, whole};
use crate::skin::Palette;
use crate::ws_planner::symbol;
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::pension_extras::{
    at_pension_extras, uk_pension_extras, PensionExtrasInput, PensionExtrasReport, PensionOption,
};
use moneycraft_core::planner::support::Fit;
use moneycraft_core::planner::{at_retirement, at_rules, uk_rules, Cell, Country, ReportSection};

/// Catalog ids of an option: name and text. `None` for an option the
/// catalog does not know yet: its English texts from the core are shown.
fn ids(key: &str) -> Option<(&'static str, &'static str)> {
    macro_rules! pair {
        ($key:literal) => {
            (
                concat!("ui.pext.", $key, ".name"),
                concat!("ui.pext.", $key, ".text"),
            )
        };
    }
    Some(match key {
        "at_ausgleichszulage" => pair!("at_ausgleichszulage"),
        "at_schwerarbeit" => pair!("at_schwerarbeit"),
        "at_langzeit" => pair!("at_langzeit"),
        "at_fruehstarter" => pair!("at_fruehstarter"),
        "at_kindererziehung" => pair!("at_kindererziehung"),
        "at_splitting" => pair!("at_splitting"),
        "at_teilpension" => pair!("at_teilpension"),
        "uk_pension_credit" => pair!("uk_pension_credit"),
        "uk_voluntary" => pair!("uk_voluntary"),
        "uk_credits" => pair!("uk_credits"),
        "uk_defer" => pair!("uk_defer"),
        _ => return None,
    })
}

fn name(option: &PensionOption) -> &'static str {
    ids(option.key).map_or(option.name, |(name, _)| tl(name))
}

fn text(option: &PensionOption) -> &'static str {
    ids(option.key).map_or(option.text, |(_, text)| tl(text))
}

/// The answers of the card with age, the expected pension and the
/// qualifying years filled in from the estimate of the tab.
pub(crate) fn input(state: &PlannerState) -> PensionExtrasInput {
    let mut input = state.pension_extras.clone();
    match state.country {
        Country::At => {
            input.age = state.at_retirement.age;
            if let Some(rules) = at_rules(state.at.year) {
                input.pension_monthly =
                    at_retirement(&state.at_retirement, rules).gross_pension_monthly;
            }
        }
        Country::Uk => {
            input.age = state.uk_retirement.age;
            if let Some(rules) = uk_rules(state.uk.year) {
                let found = crate::planner_uk::retirement(state, rules);
                input.pension_monthly = found.state_pension_weekly_base * 52.0 / 12.0;
                input.qualifying_years = found.years_counted;
            }
        }
        Country::Us => {}
    }
    input
}

/// The options for the answers. `None` for the USA and without figures
/// for the year.
pub(crate) fn report(state: &PlannerState) -> Option<PensionExtrasReport> {
    let input = input(state);
    match state.country {
        Country::At => at_pension_extras(&input, state.at.year),
        Country::Uk => uk_pension_extras(&input, state.uk.year),
        Country::Us => None,
    }
}

fn order(fit: Fit) -> u8 {
    match fit {
        Fit::Likely => 0,
        Fit::Check => 1,
        Fit::No => 2,
    }
}

fn fit_label(fit: Fit) -> &'static str {
    match fit {
        Fit::Likely => tl!("ui.support.fit.likely"),
        Fit::Check => tl!("ui.support.fit.check"),
        Fit::No => tl!("ui.pext.fit.no"),
    }
}

/// The figures of an option in one line, empty without any.
fn figures(option: &PensionOption, sym: &str) -> String {
    let mut parts = Vec::new();
    if let Some(value) = option.amount_monthly {
        parts.push(tlf!("ui.pext.adds", amount = money(value, sym, 0)));
    }
    if let Some(value) = option.cost {
        parts.push(tlf!("ui.pext.costs", amount = money(value, sym, 0)));
    }
    if let Some(years) = option.payback_years {
        parts.push(tlf!("ui.pext.payback", years = format!("{years:.1}")));
    }
    parts.join(", ")
}

fn sorted(found: &PensionExtrasReport) -> Vec<&PensionOption> {
    let mut options: Vec<&PensionOption> = found.options.iter().collect();
    options.sort_by_key(|option| order(option.fit));
    options
}

pub(crate) fn pension_extras_card(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let Some(found) = report(state) else {
        return;
    };
    let sym = symbol(state);
    let country = state.country;
    let answers = &mut state.pension_extras;
    ui.add_space(10.0);
    card(ui, tl!("ui.pext.title"), |ui| {
        hint(ui, tl!("ui.pext.intro"));
        ui.horizontal_wrapped(|ui| {
            egui::Grid::new("plan_pext_in")
                .num_columns(2)
                .spacing([18.0, 7.0])
                .show(ui, |ui| {
                    amount(
                        ui,
                        tl!("ui.pext.other_income"),
                        &mut answers.other_income_monthly,
                        sym,
                    );
                    if country == Country::At {
                        years(ui, tl!("ui.jobloss.years"), &mut answers.insured_years);
                        years(ui, tl!("ui.pext.heavy"), &mut answers.heavy_work_years);
                        whole(
                            ui,
                            tl!("ui.pext.before_20"),
                            &mut answers.months_before_20,
                            0..=72,
                        );
                        whole(ui, tl!("ui.pext.children"), &mut answers.children, 0..=12);
                    } else {
                        amount(ui, tl!("ui.support.uk.savings"), &mut answers.savings, sym);
                        years(ui, tl!("ui.pext.defer"), &mut answers.defer_years);
                    }
                });
            ui.checkbox(&mut answers.couple, tl!("ui.pext.couple"));
        });
        ui.add_space(6.0);
        for option in sorted(&found) {
            let color = match option.fit {
                Fit::Likely => pal.good,
                Fit::Check => pal.warn,
                Fit::No => ui.visuals().weak_text_color(),
            };
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(name(option)).strong());
                ui.label(RichText::new(fit_label(option.fit)).color(color).strong());
                let figures = figures(option, sym);
                if !figures.is_empty() {
                    ui.label(RichText::new(figures).strong());
                }
            });
            ui.label(text(option));
            ui.hyperlink_to(
                RichText::new(option.source.label).small(),
                option.source.url,
            );
            ui.add_space(8.0);
        }
        hint(ui, tl!("ui.pext.note"));
    });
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

/// The section of the plan report: the options that fit or are worth a
/// check. Left out until the person has changed an answer of the card.
pub(crate) fn report_section(state: &PlannerState, sym: &str) -> Option<ReportSection> {
    let found = report(state)?;
    if state.pension_extras == PensionExtrasInput::default() {
        return None;
    }
    let mut section = ReportSection::new(tl!("ui.pext.title"));
    for option in sorted(&found) {
        if option.fit == Fit::No {
            continue;
        }
        let figures = figures(option, sym);
        let value = if figures.is_empty() {
            fit_label(option.fit).to_string()
        } else {
            format!("{}: {}", fit_label(option.fit), figures)
        };
        section.line(name(option), Cell::text(value));
        section.note(text(option));
    }
    section.note(tl!("ui.pext.note"));
    Some(section)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_option_of_the_core_has_catalog_texts() {
        for country in [Country::At, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let found = report(&state);
            assert!(found.is_some(), "{country:?} has no options");
            for option in found.iter().flat_map(|found| found.options.iter()) {
                let pair = ids(option.key);
                assert!(pair.is_some(), "{} has no catalog ids", option.key);
                if let Some((name, text)) = pair {
                    // A missing row comes back as the id itself.
                    assert_ne!(tl(name), name, "{name} is not in the catalog");
                    assert_ne!(tl(text), text, "{text} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_card_takes_the_pension_from_the_estimate_and_the_usa_has_none() {
        for country in [Country::At, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            assert!(input(&state).pension_monthly > 0.0, "{country:?}");
            assert!(report_section(&state, "x").is_none(), "{country:?}");
            let mut changed = state;
            changed.pension_extras.children = 1;
            assert!(report_section(&changed, "x").is_some(), "{country:?}");
        }
        let usa = PlannerState {
            country: Country::Us,
            ..Default::default()
        };
        assert!(report(&usa).is_none());
    }
}
