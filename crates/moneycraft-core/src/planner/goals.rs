//! Savings goal: the monthly amount that reaches a target by a date.

use super::{clean, clean_rate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GoalInput {
    /// What the goal costs in today's money.
    pub target_today: f64,
    /// Months until the money is needed. Zero or less means it is due now.
    pub months: i32,
    pub start_amount: f64,
    /// Expected yearly return on the savings (0.04 is 4 %).
    pub annual_return: f64,
    /// Expected yearly price rise of the goal (0.02 is 2 %).
    pub annual_inflation: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GoalReport {
    /// Paid in at the end of each month. Zero when the start amount is enough.
    pub monthly_needed: f64,
    /// The target at the goal date, after inflation.
    pub target_nominal: f64,
    /// What the start amount alone grows to by the goal date.
    pub start_grows_to: f64,
    /// The goal date is now or in the past: `monthly_needed` is the whole
    /// amount still missing.
    pub already_due: bool,
}

pub fn goal(input: &GoalInput) -> GoalReport {
    let target = clean(input.target_today);
    let start = clean(input.start_amount);
    if input.months <= 0 {
        return GoalReport {
            monthly_needed: (target - start).max(0.0),
            target_nominal: target,
            start_grows_to: start,
            already_due: true,
        };
    }
    let n = f64::from(input.months);
    let monthly_return = clean_rate(input.annual_return) / 12.0;
    let target_nominal = target * (1.0 + clean_rate(input.annual_inflation)).powf(n / 12.0);
    let growth = (1.0 + monthly_return).powf(n);
    let start_grows_to = start * growth;
    let missing = (target_nominal - start_grows_to).max(0.0);
    // Future value of an end-of-month annuity: payment * (growth - 1) / rate.
    let monthly_needed = if monthly_return.abs() < 1e-12 {
        missing / n
    } else {
        missing * monthly_return / (growth - 1.0)
    };
    GoalReport {
        monthly_needed: if monthly_needed.is_finite() {
            monthly_needed
        } else {
            missing / n
        },
        target_nominal,
        start_grows_to,
        already_due: false,
    }
}
