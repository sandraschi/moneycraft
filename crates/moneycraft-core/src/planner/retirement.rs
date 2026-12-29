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
#[serde(default, deny_unknown_fields)]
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
    /// Regular pension age in years when it is not the general one: women
    /// born 1964 to June 1968 have 60.5 to 64.5 (see
    /// `at_regular_age_for_woman`). 0 means the general age of the rule table.
    pub regular_age: f64,
    /// Months on top of `retire_age`, 0 to 11.
    pub retire_months: u32,
    /// Year of birth; decides the earliest age of the Korridorpension.
    /// 0 means the tax year minus `age`.
    pub birth_year: u32,
    /// Month of birth, 1 to 12. 0 means unknown and counts as December.
    pub birth_month: u32,
}

/// Earliest age of the Korridorpension in months: 62 years for those born
/// before 1964, then two months more per quarter of birth, 63 years from
/// 1 April 1965 (docs/TAX_SOURCES_AT.md, PV-KORRIDOR).
pub fn at_corridor_age_months(birth_year: u32, birth_month: u32) -> u32 {
    if birth_year < 1964 {
        return 62 * 12;
    }
    let month = if (1..=12).contains(&birth_month) {
        birth_month
    } else {
        12
    };
    let quarters = (birth_year - 1964).saturating_mul(4) + (month - 1) / 3 + 1;
    (62 * 12 + quarters.saturating_mul(2)).min(63 * 12)
}

/// Regular pension age of a woman by date of birth: 60 for those born before
/// 1964, then half a year more for every half-year of birth, 65 from 1 July
/// 1968 (docs/TAX_SOURCES_AT.md, section on the pension age).
pub fn at_regular_age_for_woman(birth_year: u32, born_second_half: bool) -> f64 {
    if birth_year < 1964 {
        return 60.0;
    }
    let half_years = (birth_year - 1964) * 2 + u32::from(born_second_half) + 1;
    (60.0 + 0.5 * f64::from(half_years)).min(65.0)
}

/// Largest bonus for working past the regular age: three years.
pub const AT_MAX_LATE_YEARS: f64 = 3.0;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AtRetirementReport {
    pub tax_year: u16,
    /// The retirement age used, after limiting it to the earliest age and 68.
    pub retire_age: u32,
    /// Months on top of `retire_age`.
    pub retire_months: u32,
    /// Earliest possible start in months of age: the Korridorpension age, or
    /// the regular age when that is lower.
    pub earliest_months: u32,
    /// Whole months from today's age to the start.
    pub months_to_go: u32,
    /// The regular pension age the adjustment is measured from.
    pub regular_age: f64,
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
    let general = f64::from(rules.regelpensionsalter);
    let regular = if input.regular_age > 0.0 {
        clean(input.regular_age).clamp(60.0, general)
    } else {
        general
    };
    // Nobody can start before the Korridorpension age of their date of
    // birth, except at a regular age that is lower than that.
    let birth_year = if input.birth_year > 0 {
        input.birth_year
    } else {
        u32::from(rules.year).saturating_sub(input.age)
    };
    let regular_months = (regular * 12.0).round() as u32;
    let earliest_months = at_corridor_age_months(birth_year, input.birth_month).min(regular_months);
    let latest_months = AT_LATEST_AGE * 12;
    let wanted = input
        .retire_age
        .saturating_mul(12)
        .saturating_add(input.retire_months.min(11));
    let today_months = input.age.saturating_mul(12).min(latest_months);
    let start_months = wanted
        .clamp(earliest_months, latest_months)
        .max(today_months);
    let retire_age = start_months / 12;
    let months_to_go = start_months - today_months;
    let years_to_go = months_to_go / 12;
    let part_year = f64::from(months_to_go % 12) / 12.0;
    let payments = f64::from(rules.pension_payments_per_year);

    let base = gross.min(rules.hoechstbeitragsgrundlage) * payments;
    let yearly_credit = base * rules.kontoprozentsatz;
    let credit_at_retirement =
        clean(input.pension_credit_now) + yearly_credit * f64::from(months_to_go) / 12.0;

    // 0.425 percent per month before the regular age off, the same per month
    // after it on top, for at most three years (APG section 5).
    let months_off =
        (f64::from(start_months) - f64::from(regular_months)).min(AT_MAX_LATE_YEARS * 12.0);
    let adjustment = rules.pension_per_year_early_or_late / 12.0 * months_off;
    let gross_pension_yearly = cents(credit_at_retirement * (1.0 + adjustment));
    let gross_pension_monthly = cents(gross_pension_yearly / payments);

    let bv_return = clean_rate(input.bv_return);
    let bv_yearly = gross * payments * rules.bv_rate;
    let mut bv = clean(input.bv_balance_now);
    for _ in 0..years_to_go {
        bv = bv * (1.0 + bv_return) + bv_yearly;
    }
    bv = bv * (1.0 + bv_return).powf(part_year) + bv_yearly * part_year;

    AtRetirementReport {
        tax_year: rules.year,
        retire_age,
        retire_months: start_months % 12,
        earliest_months,
        months_to_go,
        regular_age: regular,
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
#[serde(default, deny_unknown_fields)]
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
