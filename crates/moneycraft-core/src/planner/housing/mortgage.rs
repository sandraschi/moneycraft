//! Mortgage and affordability (slice H4 of `docs/HOUSING_PLAN.md`): the
//! monthly payment, the interest in all, the balance year by year, the
//! payment after a rate rise, and the largest loan the income carries.
//!
//! The sums are the same in every country. The reference points differ:
//! Austria has supervisory guidance (not binding since 1 July 2025), the
//! USA has the conforming loan limit and the 20 % mark for private mortgage
//! insurance. For the United Kingdom no figure is checked. Sources:
//! `docs/HOUSING_SOURCES_AT_BUY.md` section 4, `docs/HOUSING_SOURCES_US.md`
//! sections 1 to 4, `docs/HOUSING_SOURCES_UK.md` section 4.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, clean_rate, Country, Source};

pub const MORTGAGE_YEARS: [u16; 2] = [2026, 2027];

/// Austria, FMA guidance: loan to value, loan burden to net income, term.
const AT_MAX_LTV: f64 = 0.90;
const AT_MAX_BURDEN: f64 = 0.40;
const AT_MAX_YEARS: u32 = 35;
/// USA: longest term of a qualified mortgage.
const US_QM_YEARS: u32 = 30;
/// USA: below this down payment private mortgage insurance may be required.
const US_PMI_DOWN: f64 = 0.20;

/// USA: baseline conforming loan limit for a one-unit property.
fn us_conforming_limit(year: u16) -> Option<f64> {
    match year {
        2026 => Some(832_750.0),
        2027 => Some(855_400.0),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MortgageInput {
    /// Price of the home, for the loan-to-value share. 0: not checked.
    pub price: f64,
    pub loan: f64,
    /// Yearly interest rate (0.035 is 3.5 %).
    pub rate: f64,
    pub years: u32,
    /// Paid on top of the payment each month.
    pub extra_monthly: f64,
    /// A rate rise to test, in points (0.02 is two points).
    pub rate_rise: f64,
    /// Take-home pay of the household per month.
    pub net_income_monthly: f64,
    /// Other loan payments per month.
    pub other_debts_monthly: f64,
    /// Share of net income you accept for all loan payments.
    pub accepted_share: f64,
}

impl Default for MortgageInput {
    fn default() -> Self {
        Self {
            price: 0.0,
            loan: 0.0,
            rate: 0.035,
            years: 25,
            extra_monthly: 0.0,
            rate_rise: 0.02,
            net_income_monthly: 0.0,
            other_debts_monthly: 0.0,
            accepted_share: 0.35,
        }
    }
}

/// A reference point of the country and whether the plan stays inside it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Check {
    pub key: &'static str,
    pub label: &'static str,
    pub ok: bool,
    pub value: f64,
    pub limit: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MortgageReport {
    pub tax_year: u16,
    /// The payment per month without the extra payment.
    pub payment_monthly: f64,
    pub total_interest: f64,
    /// Months until the loan is repaid, the extra payments counted.
    pub months_to_payoff: u32,
    /// Interest saved by the extra payments.
    pub interest_saved: f64,
    /// Balance at the end of each year.
    pub balance_by_year: Vec<f64>,
    pub payment_after_rise: f64,
    /// Loan divided by price. `None` without a price.
    pub loan_to_value: Option<f64>,
    /// All loan payments divided by net income. `None` without income.
    pub burden_share: Option<f64>,
    /// The largest loan the accepted share of income carries.
    pub largest_loan: f64,
    pub checks: Vec<Check>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The level payment that repays `loan` in `months` at a yearly `rate`.
pub fn payment(loan: f64, rate: f64, months: u32) -> f64 {
    if months == 0 || loan <= 0.0 {
        return 0.0;
    }
    let monthly = rate / 12.0;
    if monthly.abs() < 1e-12 {
        return loan / f64::from(months);
    }
    loan * monthly / (1.0 - (1.0 + monthly).powf(-f64::from(months)))
}

/// The loan a level `payment` repays in `months` at a yearly `rate`.
fn loan_for(payment: f64, rate: f64, months: u32) -> f64 {
    if months == 0 || payment <= 0.0 {
        return 0.0;
    }
    let monthly = rate / 12.0;
    if monthly.abs() < 1e-12 {
        return payment * f64::from(months);
    }
    payment * (1.0 - (1.0 + monthly).powf(-f64::from(months))) / monthly
}

/// Month by month: (interest in all, months, balance at each year end).
fn run(loan: f64, rate: f64, months: u32, paid: f64) -> (f64, u32, Vec<f64>) {
    let monthly = rate / 12.0;
    let mut balance = loan;
    let mut interest = 0.0;
    let mut by_year = Vec::new();
    let mut month = 0;
    while balance > 0.005 && month < months {
        let due = balance * monthly;
        interest += due;
        balance = (balance + due - paid).max(0.0);
        month += 1;
        if month % 12 == 0 || balance <= 0.005 {
            by_year.push(cents(balance));
        }
    }
    (interest, month, by_year)
}

const AT_STEPS: [Step; 2] = [
    Step {
        key: "at_guidance",
        text: "The binding lending rule (KIM-Verordnung) ended on 30 June 2025. Since then the FMA and the stability board name the same three points as guidance: a loan of at most 90 % of the value, a yearly loan burden of at most 40 % of yearly net income (13th and 14th salary counted), a term of at most 35 years. Banks may deviate.",
    },
    Step {
        key: "at_income",
        text: "The income share here uses your monthly take-home pay as it stands on the Income tab. With the 13th and 14th salary counted the share is lower.",
    },
];

const UK_STEPS: [Step; 1] = [Step {
    key: "uk_lti",
    text: "No fixed limit is checked here. Lenders are limited in how many new mortgages of 4.5 times income or more they may grant (15 % of new lending, measured across lenders since 28 October 2026), so such a loan is harder to get.",
}];

const US_STEPS: [Step; 3] = [
    Step {
        key: "us_atr",
        text: "A lender must find out, consider and document your income, assets, employment, credit history and monthly expenses. A qualified mortgage has no interest-only period, no balloon payment and a term of at most 30 years. No fixed debt-to-income limit applies in general; limits vary by loan product and lender.",
    },
    Step {
        key: "us_pmi",
        text: "With a down payment below 20 % a conventional loan may require private mortgage insurance. You can ask to cancel it when the balance is scheduled to reach 80 % of the original value; it ends by itself at 78 %. Its cost is not worked out here.",
    },
    Step {
        key: "us_fha",
        text: "FHA loans allow down payments from 3.5 % and carry their own mortgage insurance premium (1.75 % up front and a yearly premium); they are not worked out here. Loans above the conforming limit are jumbo loans with terms of their own.",
    },
];

const AT_SOURCES: [Source; 1] = [Source {
    label: "FMA: Wohnimmobilienkredite",
    url: "https://www.fma.gv.at/banken/wohnimmobilienkredite/",
}];
const UK_SOURCES: [Source; 1] = [Source {
    label: "Bank of England, PRA: High loan to income (LTI) lending",
    url: "https://www.bankofengland.co.uk/prudential-regulation/key-initiatives/high-loan-to-income-lending",
}];
const US_SOURCES: [Source; 3] = [
    Source {
        label: "CFPB: What is a Qualified Mortgage?",
        url: "https://www.consumerfinance.gov/ask-cfpb/what-is-a-qualified-mortgage-en-1789/",
    },
    Source {
        label: "CFPB: When can I remove PMI from my loan?",
        url: "https://www.consumerfinance.gov/ask-cfpb/when-can-i-remove-private-mortgage-insurance-pmi-from-my-loan-en-202/",
    },
    Source {
        label: "FHFA: conforming loan limit for 2027",
        url: "https://www.fhfa.gov/news/news-release/fhfa-announces-conforming-loan-limit-for-2027",
    },
];

pub fn mortgage(input: &MortgageInput, country: Country, year: u16) -> Option<MortgageReport> {
    if !MORTGAGE_YEARS.contains(&year) {
        return None;
    }
    let price = clean(input.price);
    let loan = clean(input.loan);
    let rate = clean_rate(input.rate).max(0.0);
    let years = input.years.clamp(1, 50);
    let months = years * 12;
    let income = clean(input.net_income_monthly);
    let other = clean(input.other_debts_monthly);

    let level = payment(loan, rate, months);
    let (plain_interest, _, _) = run(loan, rate, months, level);
    let (interest, payoff, by_year) = run(loan, rate, months, level + clean(input.extra_monthly));
    let risen = payment(loan, rate + clean_rate(input.rate_rise).max(0.0), months);

    let ltv = (price > 0.0).then(|| loan / price);
    let burden = (income > 0.0).then(|| (level + other) / income);
    let budget = (income * clean_rate(input.accepted_share).clamp(0.0, 1.0) - other).max(0.0);
    let share = |value: f64| (value * 1000.0).round() / 1000.0;

    let mut checks = Vec::new();
    match country {
        Country::At => {
            if let Some(ltv) = ltv {
                checks.push(Check {
                    key: "at_ltv",
                    label: "Loan to value, guidance 90 %",
                    ok: ltv <= AT_MAX_LTV + 1e-9,
                    value: share(ltv),
                    limit: AT_MAX_LTV,
                });
            }
            if let Some(burden) = burden {
                checks.push(Check {
                    key: "at_burden",
                    label: "Loan burden to net income, guidance 40 %",
                    ok: burden <= AT_MAX_BURDEN + 1e-9,
                    value: share(burden),
                    limit: AT_MAX_BURDEN,
                });
            }
            checks.push(Check {
                key: "at_term",
                label: "Term, guidance 35 years",
                ok: years <= AT_MAX_YEARS,
                value: f64::from(years),
                limit: f64::from(AT_MAX_YEARS),
            });
        }
        Country::Us => {
            if let Some(ltv) = ltv {
                checks.push(Check {
                    key: "us_pmi",
                    label: "Down payment of 20 % or more (no private mortgage insurance)",
                    ok: 1.0 - ltv >= US_PMI_DOWN - 1e-9,
                    value: share(1.0 - ltv),
                    limit: US_PMI_DOWN,
                });
            }
            checks.push(Check {
                key: "us_term",
                label: "Term, qualified mortgage 30 years",
                ok: years <= US_QM_YEARS,
                value: f64::from(years),
                limit: f64::from(US_QM_YEARS),
            });
            if let Some(limit) = us_conforming_limit(year) {
                checks.push(Check {
                    key: "us_conforming",
                    label: "Loan within the conforming limit (one unit, baseline)",
                    ok: loan <= limit,
                    value: cents(loan),
                    limit,
                });
            }
        }
        Country::Uk => {}
    }

    let (steps, sources): (&[Step], &[Source]) = match country {
        Country::At => (&AT_STEPS, &AT_SOURCES),
        Country::Uk => (&UK_STEPS, &UK_SOURCES),
        Country::Us => (&US_STEPS, &US_SOURCES),
    };
    Some(MortgageReport {
        tax_year: year,
        payment_monthly: cents(level),
        total_interest: cents(interest),
        months_to_payoff: payoff,
        interest_saved: cents((plain_interest - interest).max(0.0)),
        balance_by_year: by_year,
        payment_after_rise: cents(risen),
        loan_to_value: ltv.map(share),
        burden_share: burden.map(share),
        largest_loan: cents(loan_for(budget, rate, months)),
        checks,
        steps: steps.to_vec(),
        sources: sources.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loan() -> MortgageInput {
        MortgageInput {
            price: 400_000.0,
            loan: 300_000.0,
            rate: 0.04,
            years: 30,
            net_income_monthly: 4_500.0,
            ..Default::default()
        }
    }

    fn check(report: &MortgageReport, key: &str) -> Option<bool> {
        report
            .checks
            .iter()
            .find(|check| check.key == key)
            .map(|check| check.ok)
    }

    #[test]
    fn the_payment_matches_the_textbook_figure() {
        // 300,000 at 4 % over 30 years: 1,432.25 a month.
        let report = mortgage(&loan(), Country::Us, 2026);
        let report = report.as_ref();
        assert_eq!(report.map(|r| r.payment_monthly), Some(1_432.25));
        assert_eq!(report.map(|r| r.months_to_payoff), Some(360));
        assert_eq!(report.map(|r| r.balance_by_year.len()), Some(30));
        assert_eq!(
            report.and_then(|r| r.balance_by_year.last().copied()),
            Some(0.0)
        );
        // 360 payments minus the loan, to the cent of the payment.
        let interest = report.map_or(0.0, |r| r.total_interest);
        assert!((interest - 215_608.52).abs() < 2.0, "{interest}");
        // At 6 %: 1,798.65.
        assert_eq!(report.map(|r| r.payment_after_rise), Some(1_798.65));
        assert!(mortgage(&loan(), Country::Us, 2025).is_none());
    }

    #[test]
    fn extra_payments_shorten_the_loan_and_save_interest() {
        let input = MortgageInput {
            extra_monthly: 300.0,
            ..loan()
        };
        let report = mortgage(&input, Country::Us, 2026);
        let months = report.as_ref().map_or(0, |r| r.months_to_payoff);
        assert!(months < 360 && months > 200, "{months}");
        assert!(report.as_ref().is_some_and(|r| r.interest_saved > 40_000.0));
    }

    #[test]
    fn a_loan_without_interest_is_split_evenly() {
        let input = MortgageInput {
            rate: 0.0,
            loan: 120_000.0,
            years: 10,
            ..loan()
        };
        let report = mortgage(&input, Country::Uk, 2026);
        assert_eq!(report.as_ref().map(|r| r.payment_monthly), Some(1_000.0));
        assert_eq!(report.as_ref().map(|r| r.total_interest), Some(0.0));
        assert_eq!(report.as_ref().map(|r| r.checks.len()), Some(0));
    }

    #[test]
    fn austria_checks_the_three_points_of_the_guidance() {
        // 75 % of the value, 1,432.25 of 4,500 = 31.8 %, 30 years.
        let report = mortgage(&loan(), Country::At, 2026);
        let report = report.as_ref();
        assert_eq!(report.and_then(|r| check(r, "at_ltv")), Some(true));
        assert_eq!(report.and_then(|r| check(r, "at_burden")), Some(true));
        assert_eq!(report.and_then(|r| check(r, "at_term")), Some(true));
        assert_eq!(
            report.and_then(|r| r.burden_share),
            Some((1_432.25_f64 / 4_500.0 * 1000.0).round() / 1000.0)
        );
        let tight = MortgageInput {
            loan: 380_000.0,
            years: 40,
            net_income_monthly: 3_000.0,
            ..loan()
        };
        let report = mortgage(&tight, Country::At, 2026);
        let report = report.as_ref();
        assert_eq!(report.and_then(|r| check(r, "at_ltv")), Some(false));
        assert_eq!(report.and_then(|r| check(r, "at_burden")), Some(false));
        assert_eq!(report.and_then(|r| check(r, "at_term")), Some(false));
    }

    #[test]
    fn the_usa_checks_down_payment_term_and_the_limit_of_the_year() {
        let report = mortgage(&loan(), Country::Us, 2026);
        let report = report.as_ref();
        assert_eq!(report.and_then(|r| check(r, "us_pmi")), Some(true));
        assert_eq!(report.and_then(|r| check(r, "us_conforming")), Some(true));
        let big = MortgageInput {
            price: 900_000.0,
            loan: 840_000.0,
            ..loan()
        };
        let y26 = mortgage(&big, Country::Us, 2026);
        let y27 = mortgage(&big, Country::Us, 2027);
        assert_eq!(y26.as_ref().and_then(|r| check(r, "us_pmi")), Some(false));
        assert_eq!(
            y26.as_ref().and_then(|r| check(r, "us_conforming")),
            Some(false)
        );
        assert_eq!(
            y27.as_ref().and_then(|r| check(r, "us_conforming")),
            Some(true)
        );
    }

    #[test]
    fn the_largest_loan_follows_the_accepted_share_of_income() {
        // 35 % of 4,500 is 1,575 a month, less 200 of other debts.
        let input = MortgageInput {
            other_debts_monthly: 200.0,
            ..loan()
        };
        let report = mortgage(&input, Country::Us, 2026);
        let largest = report.as_ref().map_or(0.0, |r| r.largest_loan);
        // 1,375 a month at 4 % over 30 years carries about 288,000.
        assert!((largest - 288_009.0).abs() < 5.0, "{largest}");
        assert_eq!(payment(largest, 0.04, 360).round(), 1_375.0);
    }
}
