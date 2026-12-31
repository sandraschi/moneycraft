//! Vienna: public housing and cooperative flats (slice H7 of
//! `docs/HOUSING_PLAN.md`).
//!
//! Two parts. `wohn_ticket` holds a person's answers against the published
//! access conditions of the Wiener Wohn-Ticket (allocation rules in force
//! since 22 September 2026) and promises nothing. `coop_flat` works out
//! what a flat of a non-profit housing association costs over the years,
//! with the part of the entry contribution that comes back on moving out.
//! Other Austrian provinces are not built. Sources:
//! `docs/HOUSING_SOURCES_AT_VIENNA.md` sections 1 to 5.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, clean_rate, Source};

pub const WOHN_TICKET_YEARS: [u16; 2] = [2026, 2027];

const MIN_AGE: u32 = 18;
const MIN_YEARS_IN_VIENNA: f64 = 2.0;
/// Entry contribution written down per year (WGG section 17).
const WRITE_DOWN_PER_YEAR: f64 = 0.01;
/// City loan for the entry contribution (Eigenmittelersatzdarlehen).
const CITY_LOAN_RATE: f64 = 0.01;

/// Net household income per year: one to four persons, then each further.
fn income_table(year: u16) -> Option<([f64; 4], f64)> {
    match year {
        2026 => Some(([61_280.0, 91_320.0, 103_330.0, 115_360.0], 6_730.0)),
        2027 => Some(([63_240.0, 94_250.0, 106_650.0, 119_040.0], 6_940.0)),
        _ => None,
    }
}

/// The yearly net income limit for subsidised rental and municipal flats.
pub fn income_limit(year: u16, persons: u32) -> Option<f64> {
    let (table, further) = income_table(year)?;
    let persons = persons.max(1);
    Some(match persons {
        1..=4 => table[(persons - 1) as usize],
        _ => table[3] + further * f64::from(persons - 4),
    })
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WohnTicketInput {
    /// 0: not said.
    pub age: u32,
    /// Years of main residence in Vienna without a break.
    pub years_in_vienna: f64,
    /// Austrian, EU, EEA or Swiss citizen, recognised refugee, or residence
    /// title "Daueraufenthalt EU". `null`: not said.
    pub status_ok: Option<bool>,
    /// Persons who will live in the flat.
    pub household: u32,
    /// Net household income per year, 13th and 14th salary counted. 0: not said.
    pub net_income_year: f64,
    /// A court ended a tenancy for misconduct in the last five years, or
    /// there are serious rent arrears. `null`: not said.
    pub tenancy_trouble: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Met,
    NotMet,
    CannotTell,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Condition {
    pub key: &'static str,
    pub label: &'static str,
    pub verdict: Verdict,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WohnTicketReport {
    pub tax_year: u16,
    pub conditions: Vec<Condition>,
    /// Limit for the household size, net per year.
    pub income_limit: f64,
    pub met: usize,
    pub not_met: usize,
    pub cannot_tell: usize,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

fn verdict(known: bool, ok: bool) -> Verdict {
    match (known, ok) {
        (false, _) => Verdict::CannotTell,
        (true, true) => Verdict::Met,
        (true, false) => Verdict::NotMet,
    }
}

const TICKET_STEPS: [Step; 5] = [
    Step {
        key: "no_promise",
        text: "This list holds your answers against the published conditions. It is no decision: Wohnberatung Wien checks every application with proof.",
    },
    Step {
        key: "points",
        text: "Since 22 September 2026 bonus points decide the ranking: for example for long residence in Vienna, overcrowding, being under 25 without a tenancy of your own, single parents, or a tenancy that is about to end. Every point needs proof. The points are not worked out here.",
    },
    Step {
        key: "together",
        text: "Married couples and registered partners must apply together. The rent of a flat you apply for may be at most 50 % of the household income.",
    },
    Step {
        key: "confirm",
        text: "You must confirm your data every 12 months. After you get a flat you cannot get a new ticket for 3 years.",
    },
    Step {
        key: "vienna_only",
        text: "These are the rules of the city of Vienna. The other Austrian provinces have their own rules, which are not built here.",
    },
];

const TICKET_SOURCES: [Source; 3] = [
    Source {
        label: "Wohnberatung Wien: Zugangskriterien fuer das Wiener Wohn-Ticket",
        url: "https://wohnberatung-wien.at/wohn-ticket/anmeldung-voraussetzungen",
    },
    Source {
        label: "Stadt Wien: Wohnungsvergabe NEU - Bonuspunkte-System",
        url: "https://www.wien.gv.at/wohnen/wohnungsvergabe-neu-bonuspunkte-system",
    },
    Source {
        label: "Wohnberatung Wien: Die Wohnungssuche",
        url: "https://wohnberatung-wien.at/wohnungssuche/wohnungssuche",
    },
];

pub fn wohn_ticket(input: &WohnTicketInput, year: u16) -> Option<WohnTicketReport> {
    let limit = income_limit(year, input.household)?;
    let income = clean(input.net_income_year);
    let conditions = vec![
        Condition {
            key: "age",
            label: "At least 18 years old",
            verdict: verdict(input.age > 0, input.age >= MIN_AGE),
        },
        Condition {
            key: "residence",
            label: "Main residence in Vienna for at least 2 years",
            verdict: verdict(
                input.years_in_vienna > 0.0,
                input.years_in_vienna >= MIN_YEARS_IN_VIENNA,
            ),
        },
        Condition {
            key: "status",
            label: "Austrian, EU, EEA or Swiss citizen, recognised refugee, or residence title Daueraufenthalt EU",
            verdict: verdict(input.status_ok.is_some(), input.status_ok == Some(true)),
        },
        Condition {
            key: "income",
            label: "Household income not above the limit",
            verdict: verdict(income > 0.0, income <= limit),
        },
        Condition {
            key: "tenancy",
            label: "No tenancy ended by a court for misconduct, no serious rent arrears",
            verdict: verdict(
                input.tenancy_trouble.is_some(),
                input.tenancy_trouble == Some(false),
            ),
        },
    ];
    let count = |v: Verdict| conditions.iter().filter(|c| c.verdict == v).count();
    Some(WohnTicketReport {
        tax_year: year,
        income_limit: limit,
        met: count(Verdict::Met),
        not_met: count(Verdict::NotMet),
        cannot_tell: count(Verdict::CannotTell),
        conditions,
        steps: TICKET_STEPS.to_vec(),
        sources: TICKET_SOURCES.to_vec(),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CoopInput {
    /// Entry contribution (Finanzierungsbeitrag).
    pub contribution: f64,
    /// Monthly charge today, running costs included.
    pub charge_monthly: f64,
    /// Yearly rise of the charge.
    pub charge_rise: f64,
    pub years: u32,
    /// Age of the building when you move in, in years.
    pub building_age: u32,
    /// City loan for the entry contribution (Eigenmittelersatzdarlehen).
    pub city_loan: f64,
    /// Term of the city loan: 10, 15, 20 or 25 years.
    pub city_loan_years: u32,
    /// Rent of a comparable private flat per month, running costs included.
    pub private_rent_monthly: f64,
    pub private_rent_rise: f64,
}

impl Default for CoopInput {
    fn default() -> Self {
        Self {
            contribution: 0.0,
            charge_monthly: 0.0,
            charge_rise: 0.025,
            years: 10,
            building_age: 0,
            city_loan: 0.0,
            city_loan_years: 15,
            private_rent_monthly: 0.0,
            private_rent_rise: 0.03,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CoopReport {
    /// Paid back when you move out after the years typed.
    pub refund: f64,
    pub written_down: f64,
    pub charges_total: f64,
    /// Half-yearly payment on the city loan.
    pub city_loan_payment: f64,
    pub city_loan_interest: f64,
    /// Still owed on the city loan when you move out; due then.
    pub city_loan_open: f64,
    /// Charges, write-down and loan interest.
    pub cost_total: f64,
    pub cost_monthly: f64,
    pub private_total: f64,
    /// Private rent minus cooperative flat over the years.
    pub saved: f64,
    /// Own money needed on day one.
    pub cash_first: f64,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

const COOP_STEPS: [Step; 4] = [
    Step {
        key: "refund",
        text: "When the tenancy ends the entry contribution is paid back within eight weeks, less 1 % for each year since the building was first used. It is a prepayment of rent and earns no interest.",
    },
    Step {
        key: "buy_option",
        text: "For many subsidised flats over 40 m2 the tenant may ask to buy after 5 and up to 20 years of the tenancy; the association must then offer a fixed price within three months. Whether your flat has this right is in the contract.",
    },
    Step {
        key: "city_loan",
        text: "The city of Vienna lends money for the entry contribution at 1 % interest, repaid half-yearly over 10, 15, 20 or 25 years. Income limits apply, the house may be at most 25 years old, and you must apply within 3 months of signing. What is still owed is due when you move out.",
    },
    Step {
        key: "plain_sums",
        text: "Sums are in the money of each year, without inflation and without a return on the money tied up. Vienna only: the other provinces have their own subsidies.",
    },
];

const COOP_SOURCES: [Source; 3] = [
    Source {
        label: "RIS: Wohnungsgemeinnuetzigkeitsgesetz",
        url: "https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10011509",
    },
    Source {
        label: "oesterreich.gv.at: Genossenschaftswohnungen",
        url: "https://www.oesterreich.gv.at/de/themen/bauen_und_wohnen/wohnen/Seite.210250",
    },
    Source {
        label: "Stadt Wien: Eigenmittelersatzdarlehen fuer gefoerderte Wohnungen",
        url: "https://www.wien.gv.at/wohnen/landesdarlehen-rechner-antrag",
    },
];

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The sum of `monthly` over `years`, rising by `rise` each year.
fn rising_total(monthly: f64, rise: f64, years: u32) -> f64 {
    (0..years)
        .map(|year| monthly * 12.0 * (1.0 + rise).powf(f64::from(year)))
        .sum()
}

pub fn coop_flat(input: &CoopInput) -> CoopReport {
    let contribution = clean(input.contribution);
    let years = input.years.clamp(1, 60);
    let kept = (1.0 - WRITE_DOWN_PER_YEAR * f64::from(input.building_age + years)).max(0.0);
    let start = (1.0 - WRITE_DOWN_PER_YEAR * f64::from(input.building_age)).max(0.0);
    // What is paid at move-in is itself already written down for an older building.
    let refund = if start > 0.0 {
        contribution * kept / start
    } else {
        0.0
    };
    let charges = rising_total(
        clean(input.charge_monthly),
        clean_rate(input.charge_rise),
        years,
    );

    let loan = clean(input.city_loan).min(contribution);
    let periods = input.city_loan_years.clamp(1, 25) * 2;
    let half = CITY_LOAN_RATE / 2.0;
    let pay = if loan > 0.0 {
        loan * half / (1.0 - (1.0 + half).powf(-f64::from(periods)))
    } else {
        0.0
    };
    let mut balance = loan;
    let mut interest = 0.0;
    for _ in 0..(years * 2).min(periods) {
        let due = balance * half;
        interest += due;
        balance = (balance + due - pay).max(0.0);
    }

    let written_down = contribution - refund;
    let cost = charges + written_down + interest;
    let private = rising_total(
        clean(input.private_rent_monthly),
        clean_rate(input.private_rent_rise),
        years,
    );
    CoopReport {
        refund: cents(refund),
        written_down: cents(written_down),
        charges_total: cents(charges),
        city_loan_payment: cents(pay),
        city_loan_interest: cents(interest),
        city_loan_open: cents(balance),
        cost_total: cents(cost),
        cost_monthly: cents(cost / f64::from(years * 12)),
        private_total: cents(private),
        saved: cents(private - cost),
        cash_first: cents(contribution - loan),
        steps: COOP_STEPS.to_vec(),
        sources: COOP_SOURCES.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn income_limits_follow_the_published_table() {
        assert_eq!(income_limit(2026, 1), Some(61_280.0));
        assert_eq!(income_limit(2027, 2), Some(94_250.0));
        assert_eq!(income_limit(2027, 4), Some(119_040.0));
        assert_eq!(income_limit(2027, 6), Some(132_920.0));
        assert_eq!(income_limit(2026, 5), Some(122_090.0));
        assert_eq!(income_limit(2025, 1), None);
    }

    #[test]
    fn each_condition_is_met_not_met_or_open() {
        let input = WohnTicketInput {
            age: 24,
            years_in_vienna: 1.5,
            status_ok: Some(true),
            household: 1,
            net_income_year: 30_000.0,
            tenancy_trouble: None,
        };
        let report = wohn_ticket(&input, 2027);
        let verdicts: Option<Vec<Verdict>> = report
            .as_ref()
            .map(|r| r.conditions.iter().map(|c| c.verdict).collect());
        assert_eq!(
            verdicts,
            Some(vec![
                Verdict::Met,
                Verdict::NotMet,
                Verdict::Met,
                Verdict::Met,
                Verdict::CannotTell
            ])
        );
        assert_eq!(
            report.as_ref().map(|r| (r.met, r.not_met, r.cannot_tell)),
            Some((3, 1, 1))
        );
        let rich = WohnTicketInput {
            net_income_year: 70_000.0,
            ..input
        };
        let report = wohn_ticket(&rich, 2027);
        assert_eq!(
            report.as_ref().map(|r| r.conditions[3].verdict),
            Some(Verdict::NotMet)
        );
        assert!(wohn_ticket(&rich, 2025).is_none());
    }

    #[test]
    fn nothing_said_means_nothing_can_be_told() {
        let report = wohn_ticket(&WohnTicketInput::default(), 2026);
        assert_eq!(report.as_ref().map(|r| r.cannot_tell), Some(5));
    }

    #[test]
    fn the_entry_contribution_comes_back_less_one_percent_a_year() {
        // New building, 30 years: 70 % comes back (the Wohnservice example).
        let input = CoopInput {
            contribution: 20_000.0,
            charge_monthly: 700.0,
            charge_rise: 0.0,
            years: 30,
            ..Default::default()
        };
        let report = coop_flat(&input);
        assert_eq!(report.refund, 14_000.0);
        assert_eq!(report.written_down, 6_000.0);
        assert_eq!(report.charges_total, 252_000.0);
        assert_eq!(report.cost_total, 258_000.0);
        assert_eq!(report.cash_first, 20_000.0);
    }

    #[test]
    fn the_city_loan_costs_one_percent_and_is_due_on_moving_out() {
        let input = CoopInput {
            contribution: 20_000.0,
            city_loan: 10_000.0,
            city_loan_years: 10,
            years: 5,
            ..Default::default()
        };
        let report = coop_flat(&input);
        // 20 half-yearly payments at 0.5 % per period.
        assert!(
            (report.city_loan_payment - 526.67).abs() < 0.02,
            "{}",
            report.city_loan_payment
        );
        assert!(report.city_loan_open > 5_000.0 && report.city_loan_open < 5_200.0);
        assert!(report.city_loan_interest > 350.0 && report.city_loan_interest < 420.0);
        assert_eq!(report.cash_first, 10_000.0);
        assert_eq!(report.refund, 19_000.0);
    }

    #[test]
    fn a_private_rent_that_rises_faster_costs_more() {
        let input = CoopInput {
            contribution: 15_000.0,
            charge_monthly: 800.0,
            private_rent_monthly: 800.0,
            years: 10,
            ..Default::default()
        };
        let report = coop_flat(&input);
        assert!(report.private_total > report.charges_total);
        assert!(report.saved > 0.0);
    }
}
