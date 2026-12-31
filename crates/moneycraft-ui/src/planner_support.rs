//! Planner tab "Support": public support a household could claim, from a
//! few answers. Austria with Vienna, and the United Kingdom. The list and its
//! figures come from
//! `moneycraft_core::planner::support`; the texts shown are its entries
//! translated through the catalog.

use crate::i18n::{money, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, headline, hint, rows, warning, whole};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::support::{
    at_support, uk_support, us_support, Fit, Group, SupportEntry, SupportInput, SupportReport,
};
use moneycraft_core::planner::{Cell, Country, ReportSection};

/// Catalog ids of an entry's name, what it gives, and who gets it and how.
/// `None` for an entry the catalog does not know yet: its English text from
/// the core is shown.
fn text_ids(key: &str) -> Option<[&'static str; 3]> {
    macro_rules! ids {
        ($key:literal) => {
            [
                concat!("ui.support.", $key, ".name"),
                concat!("ui.support.", $key, ".gives"),
                concat!("ui.support.", $key, ".how"),
            ]
        };
    }
    Some(match key {
        "ausgleichszulage" => ids!("ausgleichszulage"),
        "pension_bonus" => ids!("pension_bonus"),
        "vienna_minimum" => ids!("vienna_minimum"),
        "prescription_exempt" => ids!("prescription_exempt"),
        "prescription_cap" => ids!("prescription_cap"),
        "orf_exempt" => ids!("orf_exempt"),
        "kulturpass" => ids!("kulturpass"),
        "mobilpass" => ids!("mobilpass"),
        "care_allowance" => ids!("care_allowance"),
        "disability_pass" => ids!("disability_pass"),
        "tax_refund" => ids!("tax_refund"),
        "vienna_senior_ticket" => ids!("vienna_senior_ticket"),
        "rail_senior" => ids!("rail_senior"),
        "klimaticket_senior" => ids!("klimaticket_senior"),
        "museums_young" => ids!("museums_young"),
        "pension_credit" => ids!("pension_credit"),
        "universal_credit" => ids!("universal_credit"),
        "new_style_jsa" => ids!("new_style_jsa"),
        "uk_council_single" => ids!("uk_council_single"),
        "uk_council_reduction" => ids!("uk_council_reduction"),
        "warm_home_discount" => ids!("warm_home_discount"),
        "winter_fuel" => ids!("winter_fuel"),
        "cold_weather" => ids!("cold_weather"),
        "uk_tv_licence" => ids!("uk_tv_licence"),
        "uk_prescriptions" => ids!("uk_prescriptions"),
        "uk_prepay" => ids!("uk_prepay"),
        "nhs_low_income" => ids!("nhs_low_income"),
        "uk_bus_pass" => ids!("uk_bus_pass"),
        "attendance_allowance" => ids!("attendance_allowance"),
        "pip" => ids!("pip"),
        "carers_allowance" => ids!("carers_allowance"),
        "marriage_allowance" => ids!("marriage_allowance"),
        "healthy_start" => ids!("healthy_start"),
        "blue_badge" => ids!("blue_badge"),
        "crisis_fund" => ids!("crisis_fund"),
        "ssi" => ids!("ssi"),
        "medicare_savings" => ids!("medicare_savings"),
        "extra_help" => ids!("extra_help"),
        "snap" => ids!("snap"),
        "liheap" => ids!("liheap"),
        "weatherization" => ids!("weatherization"),
        "lifeline" => ids!("lifeline"),
        "eitc" => ids!("eitc"),
        "senior_deduction" => ids!("senior_deduction"),
        "elderly_credit" => ids!("elderly_credit"),
        "unemployment_insurance" => ids!("unemployment_insurance"),
        "marketplace_job_loss" => ids!("marketplace_job_loss"),
        "cobra" => ids!("cobra"),
        "ssdi" => ids!("ssdi"),
        "medicaid_long_term_care" => ids!("medicaid_long_term_care"),
        "senior_food" => ids!("senior_food"),
        "eldercare_locator" => ids!("eldercare_locator"),
        _ => return None,
    })
}

/// Name, what it gives, and how to get it, in the active language.
fn texts(entry: &SupportEntry) -> [&'static str; 3] {
    match text_ids(entry.key) {
        Some([name, gives, how]) => [tl(name), tl(gives), tl(how)],
        None => [entry.name, entry.gives, entry.how],
    }
}

fn group_id(group: Group) -> &'static str {
    match group {
        Group::Income => "ui.support.group.income",
        Group::Health => "ui.support.group.health",
        Group::Energy => "ui.support.group.energy",
        Group::Transport => "ui.support.group.transport",
        Group::Culture => "ui.support.group.culture",
        Group::Care => "ui.support.group.care",
    }
}

/// The answers of the Support tab for the country on screen.
fn answers(state: &PlannerState) -> &SupportInput {
    match state.country {
        Country::At => &state.support,
        Country::Us => &state.us_support,
        Country::Uk => &state.uk_support,
    }
}

fn answers_mut(state: &mut PlannerState) -> &mut SupportInput {
    match state.country {
        Country::At => &mut state.support,
        Country::Us => &mut state.us_support,
        Country::Uk => &mut state.uk_support,
    }
}

/// The list for the answers on the tab. `None` without a table for the year.
pub(crate) fn report(state: &PlannerState) -> Option<SupportReport> {
    match state.country {
        Country::Uk => uk_support(&state.uk_support, state.uk.year),
        Country::Us => us_support(&state.us_support, state.us.year),
        Country::At => at_support(&state.support, state.at.year),
    }
}

pub(crate) fn support_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let year = state.plan_ref().year;
    let Some(found) = report(state) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let mut use_budget = false;
    let budget_income = state.plan_ref().budget.net_income;
    let input = answers_mut(state);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.support.inputs"), |ui| {
                inputs(ui, input, country, sym);
                if (input.net_income - budget_income).abs() > 0.5 {
                    use_budget = ui
                        .button(tlf!(
                            "ui.support.use_budget",
                            amount = money(budget_income, sym, 0)
                        ))
                        .clicked();
                }
                let (income_hint, scope) = match country {
                    Country::At => (tl!("ui.support.income_hint"), tl!("ui.support.scope")),
                    Country::Us => (tl!("ui.support.us.income_hint"), tl!("ui.support.us.scope")),
                    Country::Uk => (tl!("ui.support.uk.income_hint"), tl!("ui.support.uk.scope")),
                };
                hint(ui, income_hint);
                hint(ui, scope);
            });
        },
        |ui| {
            card(ui, tl!("ui.support.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.support.likely"),
                    found.likely.to_string(),
                    pal.good,
                );
                hint(ui, tl!("ui.support.disclaimer"));
                list(ui, &found, Fit::Likely, year, sym, pal);
                if found.check > 0 {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(tl!("ui.support.check"))
                            .strong()
                            .size(17.0)
                            .color(pal.info),
                    );
                    list(ui, &found, Fit::Check, year, sym, pal);
                }
                ui.add_space(8.0);
                egui::CollapsingHeader::new(tl!("ui.support.none"))
                    .id_salt("support_none")
                    .show(ui, |ui| {
                        for entry in found.entries.iter().filter(|e| e.fit == Fit::No) {
                            ui.label(RichText::new(texts(entry)[0]).weak());
                        }
                    });
            });
        },
    );
    if use_budget {
        answers_mut(state).net_income = budget_income;
    }
}

fn inputs(ui: &mut Ui, input: &mut SupportInput, country: Country, sym: &str) {
    let uk = country != Country::At;
    rows(ui, "plan_support_in", |ui| {
        whole(ui, tl!("ui.plan.age"), &mut input.age, 0..=110);
        amount(ui, tl!("ui.support.income"), &mut input.net_income, sym);
        whole(ui, tl!("ui.support.adults"), &mut input.adults, 1..=10);
        if uk {
            whole(
                ui,
                tl!("ui.support.uk.children"),
                &mut input.children,
                0..=12,
            );
            amount(ui, tl!("ui.support.uk.savings"), &mut input.savings, sym);
        } else {
            whole(ui, tl!("ui.support.children"), &mut input.children, 0..=12);
        }
        if input.pensioner && !uk {
            whole(
                ui,
                tl!("ui.support.years"),
                &mut input.contribution_years,
                0..=55,
            );
        }
    });
    match country {
        Country::Uk => {
            ui.checkbox(&mut input.scotland, tl!("ui.plan.uk.income.scotland"));
            ui.checkbox(&mut input.pensioner, tl!("ui.support.uk.pensioner"));
            ui.checkbox(&mut input.jobless, tl!("ui.support.uk.jobless"));
            ui.checkbox(&mut input.care_need, tl!("ui.support.uk.care"));
            ui.checkbox(&mut input.disability, tl!("ui.support.uk.disability"));
            ui.checkbox(&mut input.carer, tl!("ui.support.uk.carer"));
        }
        Country::Us => {
            ui.checkbox(&mut input.pensioner, tl!("ui.support.us.medicare"));
            ui.checkbox(&mut input.jobless, tl!("ui.support.uk.jobless"));
            ui.checkbox(&mut input.care_need, tl!("ui.support.us.care"));
            ui.checkbox(&mut input.disability, tl!("ui.support.uk.disability"));
        }
        Country::At => {
            ui.checkbox(&mut input.vienna, tl!("ui.support.vienna"));
            ui.checkbox(&mut input.pensioner, tl!("ui.support.pensioner"));
            ui.checkbox(&mut input.jobless, tl!("ui.support.jobless"));
            ui.checkbox(&mut input.care_need, tl!("ui.support.care"));
            ui.checkbox(&mut input.disability, tl!("ui.support.disability"));
        }
    }
}

/// The entries with one fit, each as a block of its own.
fn list(ui: &mut Ui, found: &SupportReport, fit: Fit, year: u16, sym: &str, pal: &Palette) {
    for entry in found.entries.iter().filter(|entry| entry.fit == fit) {
        let [name, gives, how] = texts(entry);
        ui.add_space(8.0);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(name).strong().size(16.0));
            if entry.little_known {
                ui.label(
                    RichText::new(tl!("ui.support.little_known"))
                        .small()
                        .strong()
                        .color(pal.warn),
                );
            }
            if entry.vienna_only {
                ui.label(RichText::new(tl!("ui.support.vienna_only")).small().weak());
            }
            ui.label(RichText::new(tl(group_id(entry.group))).small().weak());
        });
        ui.label(gives);
        if let Some(value) = entry.amount {
            ui.label(
                RichText::new(tlf!("ui.support.amount", amount = money(value, sym, 2)))
                    .strong()
                    .color(pal.good),
            );
        }
        if let Some(limit) = entry.income_limit {
            ui.label(tlf!("ui.support.limit", amount = money(limit, sym, 2)));
        }
        ui.label(RichText::new(how).weak());
        ui.horizontal_wrapped(|ui| {
            ui.hyperlink_to(RichText::new(entry.source.label).small(), entry.source.url);
            if entry.figures_year != year {
                ui.label(
                    RichText::new(tlf!("ui.support.figures", year = entry.figures_year))
                        .small()
                        .weak(),
                );
            }
        });
    }
}

/// The Support section of the plan report: what looks likely and what is
/// worth checking, by name.
pub(crate) fn report_section(state: &PlannerState, sym: &str) -> Option<ReportSection> {
    // The example answers are nobody's household: leave the section out
    // until the person has made the tab their own.
    let untouched = PlannerState::default();
    if answers(state)
        == answers(&PlannerState {
            country: state.country,
            ..untouched
        })
    {
        return None;
    }
    let found = report(state)?;
    let mut section = ReportSection::new(tl!("ui.plan.tab.support"));
    for entry in found.entries.iter().filter(|e| e.fit != Fit::No) {
        let fit = if entry.fit == Fit::Likely {
            tl!("ui.support.fit.likely")
        } else {
            tl!("ui.support.fit.check")
        };
        let cell = match entry.amount {
            Some(value) => Cell::number(
                format!("{fit}: {}", money(value, sym, 2)),
                (value * 100.0).round() / 100.0,
            ),
            None => Cell::text(fit),
        };
        section.line(texts(entry)[0], cell);
    }
    section.note(tl!("ui.support.disclaimer"));
    Some(section)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_entry_of_the_core_has_catalog_texts() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let found = report(&state);
            assert!(found.is_some(), "{country:?} has no list");
            for entry in found.iter().flat_map(|found| found.entries.iter()) {
                let ids = text_ids(entry.key);
                assert!(ids.is_some(), "{} has no catalog ids", entry.key);
                for id in ids.into_iter().flatten() {
                    // A missing row comes back as the id itself.
                    assert_ne!(tl(id), id, "{id} is not in the catalog");
                }
            }
        }
    }

    #[test]
    fn the_untouched_answers_of_any_country_stay_out_of_the_report() {
        for country in [Country::At, Country::Us, Country::Uk] {
            let mut state = PlannerState {
                country,
                ..Default::default()
            };
            assert!(report_section(&state, "x").is_none(), "{country:?}");
            answers_mut(&mut state).age = 71;
            assert!(report_section(&state, "x").is_some(), "{country:?}");
        }
    }

    #[test]
    fn the_report_names_what_is_likely() {
        let state = PlannerState {
            support: SupportInput {
                age: 70,
                net_income: 1100.0,
                vienna: true,
                pensioner: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let section = report_section(&state, "\u{20ac}");
        let labels: Vec<String> = section
            .iter()
            .flat_map(|section| section.lines.iter())
            .map(|line| line.0.clone())
            .collect();
        assert!(labels
            .iter()
            .any(|l| l == tl!("ui.support.kulturpass.name")));
        // Ruled out by the answers: not in the report.
        assert!(!labels
            .iter()
            .any(|l| l == tl!("ui.support.care_allowance.name")));
    }
}
