//! Retirement estimate for the United Kingdom: the new State Pension from
//! qualifying years, and a workplace pension pot.
//!
//! In today's money, like the other countries. Not covered: the "starting
//! amount" of people with a National Insurance record from before 6 April
//! 2016, the deduction for contracted-out years, and the old basic State
//! Pension. Someone with such a record enters the weekly amount of the
//! official forecast instead (`forecast_weekly`).

use serde::{Deserialize, Serialize};

use super::rules_uk::{uk_state_pension_age, UkRules};
use super::salary_uk::uk_qualifying_earnings;
use super::{clean, savings, SavingsInput};

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The yearly share of a pension pot the "4 percent rule" of thumb withdraws.
pub const UK_WITHDRAWAL_RATE: f64 = 0.04;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UkRetirementInput {
    pub birth_year: u32,
    /// 1 to 12.
    pub birth_month: u32,
    /// 1 to 31; the timetable's periods change on the 6th.
    pub birth_day: u32,
    /// Age today in whole years.
    pub age: u32,
    /// Qualifying years on the National Insurance record so far.
    pub qualifying_years: u32,
    /// Whether the years until State Pension age will count (work above the
    /// lower earnings limit, credits or voluntary contributions).
    pub keep_building: bool,
    /// Weeks the State Pension is put off after pension age.
    pub defer_weeks: u32,
    /// Weekly amount from the official forecast; used in place of the
    /// estimate when above zero.
    pub forecast_weekly: f64,
    /// Yearly pay before tax, for the workplace pension.
    pub gross_annual: f64,
    /// Workplace and private pension pots today.
    pub pot_now: f64,
    /// Own and employer contribution as shares of qualifying earnings.
    pub pension_rate: f64,
    pub employer_pension_rate: f64,
    /// Age at which contributions stop and the pot is used.
    pub retire_age: u32,
    pub annual_return: f64,
    pub annual_inflation: f64,
}

impl Default for UkRetirementInput {
    fn default() -> Self {
        Self {
            birth_year: 1986,
            birth_month: 6,
            birth_day: 15,
            age: 40,
            qualifying_years: 0,
            keep_building: true,
            defer_weeks: 0,
            forecast_weekly: 0.0,
            gross_annual: 0.0,
            pot_now: 0.0,
            pension_rate: 0.05,
            employer_pension_rate: 0.03,
            retire_age: 67,
            annual_return: 0.05,
            annual_inflation: 0.025,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UkRetirementReport {
    pub tax_year: u16,
    /// State Pension age in whole months, and the month it is reached.
    pub pension_age_months: u32,
    pub pension_year: u32,
    pub pension_month: u32,
    /// Whole years from today's age to State Pension age.
    pub years_to_pension_age: u32,
    /// Qualifying years expected at State Pension age, before the cap.
    pub years_at_pension_age: u32,
    /// The years that count: at most the number for the full rate.
    pub years_counted: u32,
    /// Years still missing for the full rate.
    pub years_missing: u32,
    /// False when the record stays under the minimum: no State Pension.
    pub qualifies: bool,
    /// True when `forecast_weekly` replaced the estimate.
    pub from_forecast: bool,
    /// Weekly State Pension at pension age, before deferral.
    pub state_pension_weekly_base: f64,
    /// Factor for the weeks deferred (1.0 with none).
    pub defer_factor: f64,
    pub state_pension_weekly: f64,
    pub state_pension_monthly: f64,
    pub state_pension_yearly: f64,
    /// Share of the full rate.
    pub share_of_full: f64,
    /// What one more qualifying year adds per week, while under the full rate.
    pub weekly_per_year: f64,
    pub years_contributing: u32,
    pub contribution_yearly: f64,
    pub pot_at_retirement: f64,
    /// The same pot in today's pounds.
    pub pot_real: f64,
    /// The part that can be taken tax-free, in today's pounds.
    pub tax_free_lump_sum: f64,
    /// Monthly income from the whole pot at 4 percent a year, in today's
    /// pounds, before tax.
    pub pot_income_monthly: f64,
}

/// Factor on the State Pension for putting it off: one step for every block
/// of weeks, in proportion ("just under 5.8 %" for 52 weeks). Fewer weeks
/// than one block add nothing.
pub fn uk_defer_factor(weeks: u32, rules: &UkRules) -> f64 {
    let block = rules.defer_weeks.max(1);
    if weeks < block {
        1.0
    } else {
        1.0 + f64::from(weeks) / f64::from(block) * rules.defer_step
    }
}

/// Weekly new State Pension for a number of qualifying years.
pub fn uk_state_pension_weekly(years: u32, rules: &UkRules) -> f64 {
    let (minimum, full) = rules.state_pension_years;
    if years < minimum {
        return 0.0;
    }
    cents(rules.state_pension_weekly * f64::from(years.min(full)) / f64::from(full.max(1)))
}

pub fn uk_retirement(input: &UkRetirementInput, rules: &UkRules) -> UkRetirementReport {
    let at = uk_state_pension_age(input.birth_year, input.birth_month, input.birth_day);
    let years_to_pension_age = (at.age_months / 12).saturating_sub(input.age);
    let (minimum, full) = rules.state_pension_years;
    let years_at_pension_age = input.qualifying_years
        + if input.keep_building {
            years_to_pension_age
        } else {
            0
        };
    let years_counted = years_at_pension_age.min(full);

    let forecast = clean(input.forecast_weekly);
    let from_forecast = forecast > 0.0;
    let base = if from_forecast {
        cents(forecast)
    } else {
        uk_state_pension_weekly(years_at_pension_age, rules)
    };
    let defer_factor = uk_defer_factor(input.defer_weeks, rules);
    let weekly = cents(base * defer_factor);

    let years_contributing = input.retire_age.saturating_sub(input.age);
    let qualifying = uk_qualifying_earnings(input.gross_annual, rules);
    let contribution_yearly = qualifying
        * (clean(input.pension_rate).min(1.0) + clean(input.employer_pension_rate).min(1.0));
    let grown = savings(&SavingsInput {
        start_amount: clean(input.pot_now),
        monthly: contribution_yearly / 12.0,
        years: years_contributing,
        annual_return: input.annual_return,
        annual_inflation: input.annual_inflation,
        // Growth inside a pension is not taxed year by year.
        tax_on_gains: 0.0,
    });

    UkRetirementReport {
        tax_year: rules.year,
        pension_age_months: at.age_months,
        pension_year: at.year,
        pension_month: at.month,
        years_to_pension_age,
        years_at_pension_age,
        years_counted,
        years_missing: full.saturating_sub(years_at_pension_age),
        qualifies: from_forecast || years_at_pension_age >= minimum,
        from_forecast,
        state_pension_weekly_base: base,
        defer_factor,
        state_pension_weekly: weekly,
        state_pension_monthly: cents(weekly * 52.0 / 12.0),
        state_pension_yearly: cents(weekly * 52.0),
        share_of_full: if rules.state_pension_weekly > 0.0 {
            base / rules.state_pension_weekly
        } else {
            0.0
        },
        weekly_per_year: cents(rules.state_pension_weekly / f64::from(full.max(1))),
        years_contributing,
        contribution_yearly: cents(contribution_yearly),
        pot_at_retirement: cents(grown.end_balance),
        pot_real: cents(grown.end_balance_real),
        tax_free_lump_sum: cents(
            (grown.end_balance_real * rules.tax_free_share).min(rules.lump_sum_allowance),
        ),
        pot_income_monthly: cents(grown.end_balance_real * UK_WITHDRAWAL_RATE / 12.0),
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

    #[test]
    fn the_state_pension_grows_by_a_35th_per_year_from_ten_years_on() {
        assert_eq!(uk_state_pension_weekly(9, rules()), 0.0);
        // 241.30 x 10 / 35.
        assert_eq!(uk_state_pension_weekly(10, rules()), 68.94);
        assert_eq!(uk_state_pension_weekly(35, rules()), 241.3);
        assert_eq!(uk_state_pension_weekly(48, rules()), 241.3);
    }

    #[test]
    fn deferring_adds_one_percent_per_nine_weeks_from_nine_weeks_on() {
        assert_eq!(uk_defer_factor(0, rules()), 1.0);
        assert_eq!(uk_defer_factor(8, rules()), 1.0);
        assert!((uk_defer_factor(9, rules()) - 1.01).abs() < 1e-12);
        // The official page: "just under 5.8% for every 52 weeks".
        let year = uk_defer_factor(52, rules());
        assert!(year > 1.0577 && year < 1.058);
    }

    #[test]
    fn years_until_pension_age_count_when_the_record_keeps_building() {
        let input = UkRetirementInput {
            birth_year: 1986,
            birth_month: 6,
            birth_day: 15,
            age: 40,
            qualifying_years: 12,
            ..Default::default()
        };
        let report = uk_retirement(&input, rules());
        assert_eq!(report.pension_age_months, 68 * 12);
        assert_eq!((report.pension_year, report.pension_month), (2054, 6));
        assert_eq!(report.years_to_pension_age, 28);
        assert_eq!(report.years_at_pension_age, 40);
        assert_eq!(report.years_counted, 35);
        assert_eq!(report.years_missing, 0);
        assert_eq!(report.state_pension_weekly, 241.3);
        assert_eq!(report.state_pension_yearly, 12_547.6);
        assert_eq!(report.weekly_per_year, 6.89);

        let stopped = uk_retirement(
            &UkRetirementInput {
                keep_building: false,
                ..input
            },
            rules(),
        );
        assert_eq!(stopped.years_at_pension_age, 12);
        assert_eq!(stopped.years_missing, 23);
        // 241.30 x 12 / 35.
        assert_eq!(stopped.state_pension_weekly, 82.73);
        assert!(stopped.qualifies);
    }

    #[test]
    fn under_ten_years_there_is_no_state_pension() {
        let report = uk_retirement(
            &UkRetirementInput {
                qualifying_years: 6,
                keep_building: false,
                ..Default::default()
            },
            rules(),
        );
        assert!(!report.qualifies);
        assert_eq!(report.state_pension_weekly, 0.0);
    }

    #[test]
    fn a_forecast_replaces_the_estimate() {
        let report = uk_retirement(
            &UkRetirementInput {
                qualifying_years: 3,
                keep_building: false,
                forecast_weekly: 203.5,
                defer_weeks: 18,
                ..Default::default()
            },
            rules(),
        );
        assert!(report.from_forecast && report.qualifies);
        assert_eq!(report.state_pension_weekly_base, 203.5);
        // Two blocks of nine weeks: 2 % more.
        assert_eq!(report.state_pension_weekly, 207.57);
    }

    #[test]
    fn the_pot_grows_from_contributions_on_qualifying_earnings() {
        let report = uk_retirement(
            &UkRetirementInput {
                age: 40,
                retire_age: 67,
                gross_annual: 35_000.0,
                pot_now: 20_000.0,
                annual_return: 0.0,
                annual_inflation: 0.0,
                ..Default::default()
            },
            rules(),
        );
        // 8 % of 28,760 a year for 27 years, on top of 20,000.
        assert_eq!(report.contribution_yearly, 2_300.8);
        assert_eq!(report.years_contributing, 27);
        assert!((report.pot_at_retirement - 82_121.6).abs() < 0.01);
        assert!((report.tax_free_lump_sum - 20_530.4).abs() < 0.01);
    }

    #[test]
    fn the_tax_free_part_stops_at_the_allowance() {
        let report = uk_retirement(
            &UkRetirementInput {
                pot_now: 2_000_000.0,
                retire_age: 40,
                age: 40,
                ..Default::default()
            },
            rules(),
        );
        assert_eq!(report.tax_free_lump_sum, 268_275.0);
    }
}
