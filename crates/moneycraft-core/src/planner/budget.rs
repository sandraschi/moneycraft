//! Monthly budget: where the income goes and how it compares with 50/30/20.

use super::clean;
use serde::{Deserialize, Serialize};

/// Monthly amounts after tax.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BudgetInput {
    pub net_income: f64,
    /// Rent, utilities, food, insurance, transport, minimum debt payments.
    pub needs: f64,
    /// Everything chosen, not required.
    pub wants: f64,
    /// Savings, investments and extra debt payments.
    pub saving: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BudgetReport {
    /// Saving as a share of income (0.2 is 20 %). Zero when there is no income.
    pub savings_rate: f64,
    /// Income not assigned to needs, wants or saving. Negative when overspent.
    pub leftover: f64,
    /// Needs, wants and saving as shares of income.
    pub split: [f64; 3],
    /// What 50/30/20 would assign to needs, wants and saving, in money.
    pub reference_50_30_20: [f64; 3],
    pub overspent: bool,
}

pub fn budget(input: &BudgetInput) -> BudgetReport {
    let income = clean(input.net_income);
    let needs = clean(input.needs);
    let wants = clean(input.wants);
    let saving = clean(input.saving);
    let share = |part: f64| if income > 0.0 { part / income } else { 0.0 };
    let leftover = income - needs - wants - saving;
    BudgetReport {
        savings_rate: share(saving),
        leftover,
        split: [share(needs), share(wants), share(saving)],
        reference_50_30_20: [income * 0.5, income * 0.3, income * 0.2],
        overspent: leftover < 0.0,
    }
}
