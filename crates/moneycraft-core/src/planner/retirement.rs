//! Retirement estimates for Austria and the USA.
//!
//! Both work in today's money: pay is assumed to keep its present buying
//! power, and the public systems revalue past contributions with wages. The
//! results are estimates for planning, not a pension statement.

use serde::{Deserialize, Serialize};

use super::rules_us::social_security as ss;
use super::{clean, clean_rate, savings, AtRules, SavingsInput, UsRules};

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

// ----------------------------------------------------------------- Austria

/// Earliest and latest ages the Austrian estimate covers: the Korridorpension
/// starts at 62, the bonus for working longer ends after three years.
pub const AT_EARLIEST_AGE: u32 = 62;
pub const AT_LATEST_AGE: u32 = 68;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AtRetirementInput {
    pub age: u32,
    pub retire_age: u32,
    /// Gross monthly pay, paid 14 times a year.
    pub gross_monthly: f64,
    /// "Gesamtgutschrift" from the Pensionskonto statement: the yearly gross
    /// pension earned so far. 0 when unknown.
    pub pension_credit_now: f64,
    /// Balance of the Abfertigung neu (Betriebliche Vorsorgekasse).
    pub bv_balance_now: f64,
    /// Yearly return of the Vorsorgekasse above inflation.
    pub bv_return: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AtRetirementReport {
    pub tax_year: u16,
    /// The retirement age used, after limiting it to 62 to 68.
    pub retire_age: u32,
    pub years_to_go: u32,
    /// Pension credit earned per year of work at this pay (Teilgutschrift).
    pub yearly_credit: f64,
    pub credit_at_retirement: f64,
    /// Deduction (negative) or bonus (positive) for retiring before or after
    /// the regular age, as a fraction.
    pub adjustment: f64,
    /// Gross pension per payment; there are 14 payments a year.
    pub gross_pension_monthly: f64,
    pub gross_pension_yearly: f64,
    /// Gross pension as a share of today's gross pay.
    pub replacement_rate: f64,
    pub bv_balance_at_retirement: f64,
    /// The Abfertigung paid out at once, after its flat tax.
    pub bv_lump_sum_net: f64,
}

/// Public pension from the Pensionskonto and the Abfertigung neu balance.
pub fn at_retirement(input: &AtRetirementInput, rules: &AtRules) -> AtRetirementReport {
    let gross = clean(input.gross_monthly);
    let retire_age = input
        .retire_age
        .clamp(AT_EARLIEST_AGE, AT_LATEST_AGE)
        .max(input.age.min(AT_LATEST_AGE));
    let years_to_go = retire_age.saturating_sub(input.age);
    let payments = f64::from(rules.pension_payments_per_year);

    let base = gross.min(rules.hoechstbeitragsgrundlage) * payments;
    let yearly_credit = base * rules.kontoprozentsatz;
    let credit_at_retirement =
        clean(input.pension_credit_now) + yearly_credit * f64::from(years_to_go);

    let regular = rules.regelpensionsalter;
    let adjustment = if retire_age < regular {
        -rules.pension_per_year_early_or_late * f64::from(regular - retire_age)
    } else {
        rules.pension_per_year_early_or_late * f64::from(retire_age - regular)
    };
    let gross_pension_yearly = cents(credit_at_retirement * (1.0 + adjustment));
    let gross_pension_monthly = cents(gross_pension_yearly / payments);

    let bv_return = clean_rate(input.bv_return);
    let bv_yearly = gross * payments * rules.bv_rate;
    let mut bv = clean(input.bv_balance_now);
    for _ in 0..years_to_go {
        bv = bv * (1.0 + bv_return) + bv_yearly;
    }

    AtRetirementReport {
        tax_year: rules.year,
        retire_age,
        years_to_go,
        yearly_credit: cents(yearly_credit),
        credit_at_retirement: cents(credit_at_retirement),
        adjustment,
        gross_pension_monthly,
        gross_pension_yearly,
        replacement_rate: if gross > 0.0 {
            gross_pension_monthly / gross
        } else {
            0.0
        },
        bv_balance_at_retirement: cents(bv),
        bv_lump_sum_net: cents(bv * (1.0 - rules.bv_payout_tax)),
    }
}

// --------------------------------------------------------------------- USA

/// The yearly share of savings the "4 percent rule" of thumb withdraws.
pub const US_WITHDRAWAL_RATE: f64 = 0.04;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UsRetirementInput {
    pub age: u32,
    pub retire_age: u32,
    /// Yearly pay before tax.
    pub salary: f64,
    /// 401(k) and IRA balances today.
    pub balance_now: f64,
    /// Own 401(k) contribution per year; limited to the legal maximum.
    pub employee_contribution: f64,
    /// Employer match per year.
    pub employer_match: f64,
    pub annual_return: f64,
    pub annual_inflation: f64,
    /// Age at which Social Security is claimed, 62 to 70.
    pub claim_age: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsRetirementReport {
    pub tax_year: u16,
    pub years_to_go: u32,
    /// Own contribution after applying the limit for the current age.
    pub contribution_used: f64,
    pub contribution_capped: bool,
    pub balance_at_retirement: f64,
    /// The same balance in today's dollars.
    pub balance_real: f64,
    /// Monthly income from savings at 4 percent a year, in today's dollars,
    /// before tax.
    pub savings_income_monthly: f64,
    /// Social Security at full retirement age (the "primary insurance amount").
    pub pia_monthly: f64,
    /// The claim age used, after limiting it to 62 to 70.
    pub claim_age: u32,
    /// Factor applied to the full amount for the claim age (0.70 to 1.24).
    pub claim_factor: f64,
    pub social_security_monthly: f64,
}

/// Factor on the full Social Security amount for claiming at `claim_age`.
pub fn us_claim_factor(claim_age: u32) -> f64 {
    let age = claim_age.clamp(ss::EARLIEST_AGE, ss::LATEST_AGE);
    if age < ss::FULL_RETIREMENT_AGE {
        let months = f64::from((ss::FULL_RETIREMENT_AGE - age) * 12);
        1.0 - months.min(36.0) * ss::EARLY_FIRST_36 - (months - 36.0).max(0.0) * ss::EARLY_BEYOND_36
    } else {
        1.0 + f64::from((age - ss::FULL_RETIREMENT_AGE) * 12) * ss::DELAY_PER_MONTH
    }
}

/// Monthly Social Security at full retirement age for someone whose 35 best
/// years average `yearly_earnings` in today's dollars.
pub fn us_primary_insurance_amount(yearly_earnings: f64, rules: &UsRules) -> f64 {
    let aime = (clean(yearly_earnings).min(rules.social_security_wage_base) / 12.0).floor();
    let (first, second) = rules.pia_bend_points;
    let (f1, f2, f3) = ss::PIA_FACTORS;
    let pia = f1 * aime.min(first)
        + f2 * (aime.min(second) - first).max(0.0)
        + f3 * (aime - second).max(0.0);
    // The administration rounds down to the next lower ten cents.
    (pia * 10.0).floor() / 10.0
}

/// Savings at retirement and Social Security.
pub fn us_retirement(input: &UsRetirementInput, rules: &UsRules) -> UsRetirementReport {
    let years_to_go = input.retire_age.saturating_sub(input.age);
    let limit = rules.k401_limit_at_age(input.age);
    let wanted = clean(input.employee_contribution);
    let contribution_used = wanted.min(limit);

    let grown = savings(&SavingsInput {
        start_amount: clean(input.balance_now),
        monthly: (contribution_used + clean(input.employer_match)) / 12.0,
        years: years_to_go,
        annual_return: input.annual_return,
        annual_inflation: input.annual_inflation,
        // Growth inside a 401(k) or IRA is not taxed year by year.
        tax_on_gains: 0.0,
    });

    let pia_monthly = us_primary_insurance_amount(input.salary, rules);
    let claim_age = input.claim_age.clamp(ss::EARLIEST_AGE, ss::LATEST_AGE);
    let claim_factor = us_claim_factor(claim_age);

    UsRetirementReport {
        tax_year: rules.year,
        years_to_go,
        contribution_used,
        contribution_capped: wanted > limit,
        balance_at_retirement: cents(grown.end_balance),
        balance_real: cents(grown.end_balance_real),
        savings_income_monthly: cents(grown.end_balance_real * US_WITHDRAWAL_RATE / 12.0),
        pia_monthly,
        claim_age,
        claim_factor,
        social_security_monthly: (pia_monthly * claim_factor).floor(),
    }
}
