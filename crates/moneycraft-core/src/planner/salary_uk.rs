//! Take-home pay of an employee in the United Kingdom: income tax of
//! England, Wales and Northern Ireland, or Scottish income tax.
//!
//! Simplified: one job, National Insurance category A worked out on the
//! year (employers work it out per pay period, which differs when pay is
//! uneven), a workplace pension taken from pay before income tax (a "net
//! pay arrangement") and not before National Insurance. No student loan
//! repayments, no Marriage Allowance, no benefits in kind.

use serde::{Deserialize, Serialize};

use super::clean;
use super::rules_uk::UkRules;

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UkSalaryInput {
    /// Yearly pay before tax.
    pub gross_annual: f64,
    /// Own workplace pension contribution as a share of qualifying earnings.
    pub pension_rate: f64,
    /// The employer's contribution as a share of qualifying earnings.
    pub employer_pension_rate: f64,
    /// Lives in Scotland: Scottish income tax bands apply to the pay.
    pub scotland: bool,
}

impl Default for UkSalaryInput {
    fn default() -> Self {
        Self {
            gross_annual: 0.0,
            pension_rate: 0.05,
            employer_pension_rate: 0.03,
            scotland: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UkSalaryReport {
    pub tax_year: u16,
    pub gross_annual: f64,
    /// The part of the pay pension contributions are worked out on.
    pub qualifying_earnings: f64,
    pub pension_own: f64,
    pub pension_employer: f64,
    /// Personal Allowance after the taper for high incomes.
    pub personal_allowance: f64,
    pub taxable_income: f64,
    pub income_tax: f64,
    pub national_insurance: f64,
    pub net_annual: f64,
    pub net_monthly: f64,
    /// Tax and National Insurance as a share of gross pay.
    pub deduction_rate: f64,
    /// Income tax and National Insurance on one more pound of pay.
    pub marginal_rate: f64,
    /// What the job costs the employer: pay, employer National Insurance
    /// and the employer's pension contribution.
    pub employer_ni: f64,
    pub employer_cost: f64,
    /// Whether the pay reaches the level from which an employer must enrol
    /// the worker in a pension.
    pub auto_enrolled: bool,
}

/// The part of yearly pay inside the qualifying earnings band.
pub fn uk_qualifying_earnings(gross_annual: f64, rules: &UkRules) -> f64 {
    let (lower, upper) = rules.qualifying_earnings;
    (clean(gross_annual).min(upper) - lower).max(0.0)
}

/// Personal Allowance for an income, after the taper.
pub fn uk_personal_allowance(income: f64, rules: &UkRules) -> f64 {
    let over = (clean(income) - rules.allowance_taper_from).max(0.0);
    (rules.personal_allowance - (over / 2.0).floor()).max(0.0)
}

/// Income tax on a year's income before the allowance.
pub fn uk_income_tax(income: f64, rules: &UkRules) -> f64 {
    let taxable = (clean(income) - uk_personal_allowance(income, rules)).max(0.0);
    let (basic, higher, additional) = rules.rates;
    taxable.min(rules.basic_band) * basic
        + (taxable.min(rules.additional_from) - rules.basic_band).max(0.0) * higher
        + (taxable - rules.additional_from).max(0.0) * additional
}

/// Scottish income tax on a year's income before the allowance. The
/// Personal Allowance and its taper are the same as in the rest of the UK.
pub fn uk_income_tax_scotland(income: f64, rules: &UkRules) -> f64 {
    let taxable = (clean(income) - uk_personal_allowance(income, rules)).max(0.0);
    let bands = rules.scottish_bands;
    bands
        .iter()
        .enumerate()
        .map(|(index, (from, rate))| {
            let to = bands.get(index + 1).map_or(f64::INFINITY, |next| next.0);
            (taxable.min(to) - from).max(0.0) * rate
        })
        .sum()
}

/// Employee National Insurance on a year's pay.
pub fn uk_national_insurance(gross_annual: f64, rules: &UkRules) -> f64 {
    let pay = clean(gross_annual);
    let (main, upper) = rules.ni_rates;
    (pay.min(rules.ni_upper_limit) - rules.ni_primary_threshold).max(0.0) * main
        + (pay - rules.ni_upper_limit).max(0.0) * upper
}

fn deductions(gross: f64, pension_rate: f64, scotland: bool, rules: &UkRules) -> (f64, f64, f64) {
    let pension = uk_qualifying_earnings(gross, rules) * pension_rate;
    let tax = if scotland {
        uk_income_tax_scotland(gross - pension, rules)
    } else {
        uk_income_tax(gross - pension, rules)
    };
    (pension, tax, uk_national_insurance(gross, rules))
}

pub fn uk_net_salary(input: &UkSalaryInput, rules: &UkRules) -> UkSalaryReport {
    let gross = clean(input.gross_annual);
    let own_rate = clean(input.pension_rate).min(1.0);
    let employer_rate = clean(input.employer_pension_rate).min(1.0);
    let qualifying = uk_qualifying_earnings(gross, rules);
    let (pension_own, income_tax, national_insurance) =
        deductions(gross, own_rate, input.scotland, rules);
    let income = gross - pension_own;
    let allowance = uk_personal_allowance(income, rules);
    let net = gross - pension_own - income_tax - national_insurance;

    // The rate on the next pound, measured over the next hundred.
    let (_, tax_more, ni_more) = deductions(gross + 100.0, own_rate, input.scotland, rules);
    let marginal = ((tax_more - income_tax) + (ni_more - national_insurance)) / 100.0;

    let pension_employer = qualifying * employer_rate;
    let employer_ni = (gross - rules.ni_employer_threshold).max(0.0) * rules.ni_employer_rate;

    UkSalaryReport {
        tax_year: rules.year,
        gross_annual: gross,
        qualifying_earnings: qualifying,
        pension_own: cents(pension_own),
        pension_employer: cents(pension_employer),
        personal_allowance: allowance,
        taxable_income: (income - allowance).max(0.0),
        income_tax: cents(income_tax),
        national_insurance: cents(national_insurance),
        net_annual: cents(net),
        net_monthly: cents(net / 12.0),
        deduction_rate: if gross > 0.0 {
            (income_tax + national_insurance) / gross
        } else {
            0.0
        },
        marginal_rate: if gross > 0.0 { marginal } else { 0.0 },
        employer_ni: cents(employer_ni),
        employer_cost: cents(gross + employer_ni + pension_employer),
        auto_enrolled: gross >= rules.auto_enrol_trigger,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planner::rules_uk::uk_rules;

    #[allow(clippy::expect_used)]
    fn rules() -> &'static UkRules {
        uk_rules(2026).expect("table")
    }

    fn no_pension(gross: f64) -> UkSalaryReport {
        uk_net_salary(
            &UkSalaryInput {
                gross_annual: gross,
                pension_rate: 0.0,
                employer_pension_rate: 0.0,
                scotland: false,
            },
            rules(),
        )
    }

    #[test]
    fn basic_rate_pay_by_hand() {
        // 35,000: tax 20 % of 22,430 = 4,486; NI 8 % of 22,430 = 1,794.40.
        let report = no_pension(35_000.0);
        assert_eq!(report.income_tax, 4_486.0);
        assert_eq!(report.national_insurance, 1_794.4);
        assert_eq!(report.net_annual, 28_719.6);
        assert!((report.marginal_rate - 0.28).abs() < 1e-9);
    }

    #[test]
    fn higher_rate_pay_by_hand() {
        // 80,000: tax 7,540 + 40 % of 29,730 = 19,432;
        // NI 8 % of 37,700 + 2 % of 29,730 = 3,016 + 594.60.
        let report = no_pension(80_000.0);
        assert_eq!(report.income_tax, 19_432.0);
        assert_eq!(report.national_insurance, 3_610.6);
        assert!((report.marginal_rate - 0.42).abs() < 1e-9);
    }

    #[test]
    fn the_allowance_shrinks_above_100_000_and_is_gone_at_125_140() {
        assert_eq!(uk_personal_allowance(100_000.0, rules()), 12_570.0);
        assert_eq!(uk_personal_allowance(110_000.0, rules()), 7_570.0);
        assert_eq!(uk_personal_allowance(125_140.0, rules()), 0.0);
        // In the taper every pound costs 40 % tax on itself and on half a
        // pound of lost allowance, plus 2 % National Insurance.
        assert!((no_pension(110_000.0).marginal_rate - 0.62).abs() < 1e-9);
        // 150,000: 7,540 + 40 % of 87,440 + 45 % of 24,860.
        assert_eq!(no_pension(150_000.0).income_tax, 53_703.0);
    }

    #[test]
    fn pay_under_the_thresholds_keeps_everything() {
        let report = no_pension(12_000.0);
        assert_eq!(report.net_annual, 12_000.0);
        assert_eq!(report.employer_ni, 1_050.0);
        assert!(report.auto_enrolled);
        assert!(!no_pension(9_999.0).auto_enrolled);
    }

    #[test]
    fn the_pension_is_on_qualifying_earnings_and_lowers_the_tax_only() {
        let report = uk_net_salary(
            &UkSalaryInput {
                gross_annual: 35_000.0,
                ..Default::default()
            },
            rules(),
        );
        assert_eq!(report.qualifying_earnings, 28_760.0);
        assert_eq!(report.pension_own, 1_438.0);
        assert_eq!(report.pension_employer, 862.8);
        // Tax on 33,562: 20 % of 20,992.
        assert_eq!(report.income_tax, 4_198.4);
        assert_eq!(report.national_insurance, 1_794.4);
        // Above the band the contribution stops growing.
        assert_eq!(uk_qualifying_earnings(90_000.0, rules()), 44_030.0);
        assert_eq!(uk_qualifying_earnings(5_000.0, rules()), 0.0);
    }

    #[test]
    fn scotland_has_six_bands_and_the_same_national_insurance() {
        let scot = |gross: f64, pension_rate: f64| {
            uk_net_salary(
                &UkSalaryInput {
                    gross_annual: gross,
                    pension_rate,
                    scotland: true,
                    ..Default::default()
                },
                rules(),
            )
        };
        // Taxable 27,642: 3,967 at 19 %, 12,989 at 20 %, 10,686 at 21 %.
        let report = scot(42_000.0, 0.05);
        assert_eq!(report.income_tax, 5_595.59);
        assert_eq!(report.national_insurance, 2_354.4);
        // Taxable 67,430: the three lower bands in full (753.73, 2,597.80,
        // 2,968.56), 31,338 at 42 % and 5,000 at 45 %.
        let report = scot(80_000.0, 0.0);
        assert_eq!(report.income_tax, 21_732.05);
        // Above 125,140 there is no allowance and the top rate is 48 %.
        let high = uk_income_tax_scotland(135_140.0, rules());
        let edge = uk_income_tax_scotland(125_140.0, rules());
        assert!((high - edge - 4_800.0).abs() < 1e-6);
        // At 20,000 a Scot pays a little less than the rest of the UK.
        assert!(uk_income_tax_scotland(20_000.0, rules()) < uk_income_tax(20_000.0, rules()));
    }

    #[test]
    fn nonsense_in_gives_zero_out() {
        let report = no_pension(f64::NAN);
        assert_eq!(report.net_annual, 0.0);
        assert_eq!(report.deduction_rate, 0.0);
    }
}
