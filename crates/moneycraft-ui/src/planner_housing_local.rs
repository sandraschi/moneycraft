//! Housing tab, the parts tied to one place: Vienna's public housing
//! checklist and cooperative flats (slice H7) and the costs of a home in
//! the United Kingdom, London first (H10). Sums and rules come from
//! `moneycraft_core::planner::housing::{vienna, uk_home}`.

use crate::i18n::{money, tl};
use crate::planner_state::PlannerState;
use crate::planner_ui::{amount, card, hint, line, line_in, rate, rows, whole};
use crate::skin::Palette;
use crate::ws_planner::{symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::housing::vienna::Verdict;
use moneycraft_core::planner::housing::{
    coop_flat, uk_home, wohn_ticket, CoopReport, UkHomeReport, WohnTicketReport,
};
use moneycraft_core::planner::job_loss::Step;
use moneycraft_core::planner::{Cell, Country, ReportSection, Source};

fn step_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "no_promise" => "ui.vie.step.no_promise",
        "points" => "ui.vie.step.points",
        "together" => "ui.vie.step.together",
        "confirm" => "ui.vie.step.confirm",
        "vienna_only" => "ui.vie.step.vienna_only",
        "refund" => "ui.coop.step.refund",
        "buy_option" => "ui.coop.step.buy_option",
        "city_loan" => "ui.coop.step.city_loan",
        "plain_sums" => "ui.coop.step.plain_sums",
        "council_tax" => "ui.ukh.step.council_tax",
        "cap" => "ui.ukh.step.cap",
        "leasehold" => "ui.ukh.step.leasehold",
        "lisa" => "ui.ukh.step.lisa",
        "shared" => "ui.ukh.step.shared",
        "social" => "ui.ukh.step.social",
        _ => return None,
    })
}

fn condition_id(key: &str) -> Option<&'static str> {
    Some(match key {
        "age" => "ui.vie.cond.age",
        "residence" => "ui.vie.cond.residence",
        "status" => "ui.vie.cond.status",
        "income" => "ui.vie.cond.income",
        "tenancy" => "ui.vie.cond.tenancy",
        _ => return None,
    })
}

fn verdict_text(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Met => tl!("ui.vie.met"),
        Verdict::NotMet => tl!("ui.vie.not_met"),
        Verdict::CannotTell => tl!("ui.vie.cannot_tell"),
    }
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

/// A question with three answers: not said, yes, no.
fn yes_no(ui: &mut Ui, label: &str, value: &mut Option<bool>) {
    ui.add(egui::Label::new(label).wrap());
    ui.horizontal(|ui| {
        for (answer, text) in [
            (None, tl!("ui.vie.not_said")),
            (Some(true), tl!("ui.vie.yes")),
            (Some(false), tl!("ui.vie.no")),
        ] {
            if ui.selectable_label(*value == answer, text).clicked() {
                *value = answer;
            }
        }
    });
}

pub(crate) fn ticket_report(state: &PlannerState) -> Option<WohnTicketReport> {
    wohn_ticket(&state.housing.at.ticket, state.plan_ref().year)
}

pub(crate) fn coop_report(state: &PlannerState) -> CoopReport {
    coop_flat(&state.housing.at.coop)
}

pub(crate) fn uk_report(state: &PlannerState) -> Option<UkHomeReport> {
    uk_home(&state.housing.uk.uk_home, state.plan_ref().year)
}

/// Vienna: the Wohn-Ticket checklist and the cooperative flat.
pub(crate) fn vienna_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let ticket = ticket_report(state);
    let coop = coop_report(state);
    let year = state.plan_ref().year;
    let a = &mut state.housing.at.ticket;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.vie.title"), |ui| {
                hint(ui, tl!("ui.vie.intro"));
                rows(ui, "plan_vie_in", |ui| {
                    whole(ui, tl!("ui.vie.age"), &mut a.age, 0..=120);
                    ui.label(tl!("ui.vie.years"));
                    ui.add(
                        egui::DragValue::new(&mut a.years_in_vienna)
                            .speed(0.5)
                            .range(0.0..=100.0),
                    );
                    ui.end_row();
                    whole(ui, tl!("ui.vie.household"), &mut a.household, 1..=12);
                    amount(ui, tl!("ui.vie.income"), &mut a.net_income_year, sym);
                });
                hint(ui, tl!("ui.vie.income_hint"));
                yes_no(ui, tl!("ui.vie.status"), &mut a.status_ok);
                yes_no(ui, tl!("ui.vie.trouble"), &mut a.tenancy_trouble);
            });
        },
        |ui| {
            card(ui, tl!("ui.vie.result_title"), |ui| {
                let Some(report) = &ticket else {
                    hint(ui, tlf!("ui.vie.no_table", year = year));
                    return;
                };
                for condition in &report.conditions {
                    let color = match condition.verdict {
                        Verdict::Met => pal.good,
                        Verdict::NotMet => pal.bad,
                        Verdict::CannotTell => pal.text_dim,
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(verdict_text(condition.verdict))
                                .strong()
                                .color(color),
                        );
                        ui.label(condition_id(condition.key).map_or(condition.label, tl));
                    });
                }
                hint(
                    ui,
                    tlf!(
                        "ui.vie.limit",
                        limit = money(report.income_limit, sym, 0),
                        year = report.tax_year
                    ),
                );
                steps_and_sources(ui, &report.steps, &report.sources);
            });
        },
    );
    ui.add_space(10.0);
    let c = &mut state.housing.at.coop;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.coop.title"), |ui| {
                hint(ui, tl!("ui.coop.intro"));
                rows(ui, "plan_coop_in", |ui| {
                    amount(ui, tl!("ui.coop.contribution"), &mut c.contribution, sym);
                    amount(ui, tl!("ui.coop.charge"), &mut c.charge_monthly, sym);
                    rate(ui, tl!("ui.coop.charge_rise"), &mut c.charge_rise, 0.20);
                    whole(ui, tl!("ui.coop.years"), &mut c.years, 1..=60);
                    whole(
                        ui,
                        tl!("ui.coop.building_age"),
                        &mut c.building_age,
                        0..=100,
                    );
                    amount(ui, tl!("ui.coop.city_loan"), &mut c.city_loan, sym);
                    whole(
                        ui,
                        tl!("ui.coop.city_loan_years"),
                        &mut c.city_loan_years,
                        10..=25,
                    );
                    amount(
                        ui,
                        tl!("ui.coop.private_rent"),
                        &mut c.private_rent_monthly,
                        sym,
                    );
                    rate(ui, tl!("ui.rb.rent_rise"), &mut c.private_rent_rise, 0.20);
                });
            });
        },
        |ui| {
            card(ui, tl!("ui.coop.result_title"), |ui| {
                rows(ui, "plan_coop_out", |ui| {
                    line(
                        ui,
                        tl!("ui.coop.cash_first"),
                        money(coop.cash_first, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.coop.charges_total"),
                        money(coop.charges_total, sym, 0),
                    );
                    line(ui, tl!("ui.coop.refund"), money(coop.refund, sym, 0));
                    line(
                        ui,
                        tl!("ui.coop.written_down"),
                        money(coop.written_down, sym, 0),
                    );
                    if coop.city_loan_payment > 0.0 {
                        line(
                            ui,
                            tl!("ui.coop.loan_payment"),
                            money(coop.city_loan_payment, sym, 0),
                        );
                        line(
                            ui,
                            tl!("ui.coop.loan_interest"),
                            money(coop.city_loan_interest, sym, 0),
                        );
                        line(
                            ui,
                            tl!("ui.coop.loan_open"),
                            money(coop.city_loan_open, sym, 0),
                        );
                    }
                    line(
                        ui,
                        tl!("ui.coop.cost_total"),
                        money(coop.cost_total, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.coop.cost_monthly"),
                        money(coop.cost_monthly, sym, 0),
                    );
                    if coop.private_total > 0.0 {
                        line(
                            ui,
                            tl!("ui.coop.private_total"),
                            money(coop.private_total, sym, 0),
                        );
                        line_in(
                            ui,
                            if coop.saved >= 0.0 {
                                tl!("ui.coop.saved")
                            } else {
                                tl!("ui.coop.dearer")
                            },
                            money(coop.saved.abs(), sym, 0),
                            if coop.saved >= 0.0 {
                                pal.good
                            } else {
                                pal.warn
                            },
                        );
                    }
                });
                steps_and_sources(ui, &coop.steps, &coop.sources);
            });
        },
    );
}

/// United Kingdom: council tax, leasehold, energy cap, Lifetime ISA, shared ownership.
pub(crate) fn uk_cards(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let report = uk_report(state);
    let year = state.plan_ref().year;
    let a = &mut state.housing.uk.uk_home;
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.ukh.title"), |ui| {
                hint(ui, tl!("ui.ukh.intro"));
                rows(ui, "plan_ukh_in", |ui| {
                    amount(ui, tl!("ui.ukh.council_tax"), &mut a.council_tax_year, sym);
                    ui.label(tl!("ui.ukh.band"));
                    ui.horizontal(|ui| {
                        for band in ["A", "B", "C", "D", "E", "F", "G", "H"] {
                            let on = a.band.eq_ignore_ascii_case(band);
                            if ui.selectable_label(on, band).clicked() {
                                a.band = if on { String::new() } else { band.to_string() };
                            }
                        }
                    });
                    ui.end_row();
                    amount(ui, tl!("ui.ukh.service"), &mut a.service_charge_year, sym);
                    amount(ui, tl!("ui.ukh.ground_rent"), &mut a.ground_rent_year, sym);
                    amount(ui, tl!("ui.ukh.electricity"), &mut a.electricity_kwh, "kWh");
                    amount(ui, tl!("ui.ukh.gas"), &mut a.gas_kwh, "kWh");
                    amount(ui, tl!("ui.ukh.lisa"), &mut a.lisa_saving_year, sym);
                });
                ui.checkbox(&mut a.single_adult, tl!("ui.ukh.single"));
                ui.add_space(6.0);
                ui.label(RichText::new(tl!("ui.ukh.shared_title")).strong());
                rows(ui, "plan_ukh_shared_in", |ui| {
                    amount(ui, tl!("ui.ukh.full_price"), &mut a.shared_full_price, sym);
                    rate(ui, tl!("ui.ukh.share"), &mut a.shared_share, 1.0);
                    rate(
                        ui,
                        tl!("ui.ukh.deposit_share"),
                        &mut a.shared_deposit_share,
                        1.0,
                    );
                    amount(
                        ui,
                        tl!("ui.ukh.shared_rent"),
                        &mut a.shared_rent_monthly,
                        sym,
                    );
                    rate(ui, tl!("ui.buy.rate"), &mut a.rate, 0.25);
                    whole(ui, tl!("ui.buy.years"), &mut a.loan_years, 1..=50);
                });
            });
        },
        |ui| {
            card(ui, tl!("ui.ukh.result_title"), |ui| {
                let Some(report) = &report else {
                    hint(ui, tlf!("ui.vie.no_table", year = year));
                    return;
                };
                rows(ui, "plan_ukh_out", |ui| {
                    line(
                        ui,
                        match report.council_tax_basis {
                            "wandsworth" => tl!("ui.ukh.council_wandsworth"),
                            _ => tl!("ui.ukh.council_year"),
                        },
                        money(report.council_tax_year, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.ukh.leasehold_year"),
                        money(report.leasehold_year, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.ukh.electricity_year"),
                        money(report.electricity_year, sym, 0),
                    );
                    line(ui, tl!("ui.ukh.gas_year"), money(report.gas_year, sym, 0));
                    line(ui, tl!("ui.ukh.monthly"), money(report.monthly, sym, 0));
                    if report.lisa_bonus_year > 0.0 {
                        line_in(
                            ui,
                            tl!("ui.ukh.lisa_bonus"),
                            money(report.lisa_bonus_year, sym, 0),
                            pal.good,
                        );
                    }
                });
                hint(
                    ui,
                    tlf!(
                        "ui.ukh.cap_period",
                        period = match report.tax_year {
                            2026 => tl!("ui.ukh.period.2026"),
                            _ => tl!("ui.ukh.period.2027"),
                        }
                    ),
                );
                if report.lisa_price_too_high {
                    crate::planner_ui::warning(ui, pal, tl!("ui.ukh.lisa_too_high"));
                }
                if let Some(shared) = &report.shared {
                    ui.add_space(6.0);
                    ui.label(RichText::new(tl!("ui.ukh.shared_title")).strong());
                    rows(ui, "plan_ukh_shared_out", |ui| {
                        line(
                            ui,
                            tl!("ui.ukh.share_price"),
                            money(shared.share_price, sym, 0),
                        );
                        line(ui, tl!("ui.ukh.deposit"), money(shared.deposit, sym, 0));
                        line(ui, tl!("ui.buy.loan"), money(shared.loan, sym, 0));
                        line(
                            ui,
                            tl!("ui.buy.payment"),
                            money(shared.payment_monthly, sym, 0),
                        );
                        line(
                            ui,
                            tl!("ui.ukh.shared_monthly"),
                            money(shared.monthly, sym, 0),
                        );
                    });
                    if !shared.usual_share {
                        hint(ui, tl!("ui.ukh.unusual_share"));
                    }
                }
                steps_and_sources(ui, &report.steps, &report.sources);
            });
        },
    );
}

/// Lines for the Housing section of the plan report; each part only once
/// something is typed.
pub(crate) fn report_lines(state: &PlannerState, section: &mut ReportSection, sym: &str) {
    let cash = |value: f64| Cell::number(money(value, sym, 0), value.round());
    match state.country {
        Country::At => {
            let ticket = &state.housing.at.ticket;
            if ticket.age > 0 || ticket.net_income_year > 0.0 {
                if let Some(report) = ticket_report(state) {
                    section.line(
                        tl!("ui.vie.title"),
                        Cell::text(tlf!(
                            "ui.vie.summary",
                            met = report.met,
                            not_met = report.not_met,
                            open = report.cannot_tell
                        )),
                    );
                    section.note(tl!("ui.vie.step.no_promise"));
                }
            }
            if state.housing.at.coop.contribution > 0.0 {
                let coop = coop_report(state);
                section.line(tl!("ui.coop.cost_total"), cash(coop.cost_total));
                section.line(tl!("ui.coop.refund"), cash(coop.refund));
            }
        }
        Country::Uk => {
            if let Some(report) = uk_report(state) {
                if report.monthly > 0.0 {
                    section.line(tl!("ui.ukh.monthly"), cash(report.monthly));
                }
                if let Some(shared) = &report.shared {
                    section.line(tl!("ui.ukh.shared_monthly"), cash(shared.monthly));
                }
            }
        }
        Country::Us => {}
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
        state.housing.at.ticket.age = 30;
        state.housing.at.coop.contribution = 20_000.0;
        state.housing.uk.uk_home.band = "D".to_string();
        state.housing.uk.uk_home.shared_full_price = 400_000.0;
        state
    }

    #[test]
    fn every_step_and_condition_has_a_catalog_text() {
        let state = filled(Country::At);
        let mut ids: Vec<(&str, Option<&'static str>)> = Vec::new();
        let ticket = ticket_report(&state);
        assert!(ticket.is_some());
        if let Some(ticket) = &ticket {
            ids.extend(ticket.steps.iter().map(|s| (s.key, step_id(s.key))));
            ids.extend(
                ticket
                    .conditions
                    .iter()
                    .map(|c| (c.key, condition_id(c.key))),
            );
        }
        let coop = coop_report(&state);
        ids.extend(coop.steps.iter().map(|s| (s.key, step_id(s.key))));
        let uk = uk_report(&state);
        assert!(uk.is_some());
        if let Some(uk) = &uk {
            ids.extend(uk.steps.iter().map(|s| (s.key, step_id(s.key))));
        }
        assert_eq!(ids.len(), 20);
        for (key, id) in ids {
            assert!(id.is_some(), "{key} has no catalog id");
            if let Some(id) = id {
                assert_ne!(tl(id), id, "{id} is not in the catalog");
            }
        }
    }

    #[test]
    fn the_report_follows_the_country() {
        let lines = |country: Country| {
            let mut section = ReportSection::new("x");
            report_lines(&filled(country), &mut section, "x");
            section.lines.len()
        };
        assert_eq!(lines(Country::At), 3);
        assert_eq!(lines(Country::Uk), 2);
        assert_eq!(lines(Country::Us), 0);
        let mut section = ReportSection::new("x");
        report_lines(&PlannerState::default(), &mut section, "x");
        assert!(section.lines.is_empty());
    }
}
