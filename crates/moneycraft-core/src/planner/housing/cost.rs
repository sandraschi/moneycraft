//! What the home costs per month and per year, and its share of net income.
//!
//! Not calculated: any "housing should cost at most x % of income" rule.
//! There is no official limit for a household; the person sets the level
//! above which the report warns.

use crate::planner::clean;
use serde::{Deserialize, Serialize};

/// Monthly amounts. A cost billed once a year is entered as a twelfth.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct HousingCostInput {
    /// Net income per month, for the share. Zero leaves the share out.
    pub net_income: f64,
    /// Rent, the charge of a cooperative flat, the loan payment, or what is
    /// paid at home.
    pub rent_or_loan: f64,
    /// Running costs of the building (Betriebskosten, service charge, HOA
    /// fee, property tax), when they are not part of the rent above.
    pub running_costs: f64,
    pub heating: f64,
    pub electricity: f64,
    pub internet_phone: f64,
    /// Household or home insurance.
    pub insurance: f64,
    /// Money set aside for repairs. For owners.
    pub repair_reserve: f64,
    pub other: f64,
    /// The share of net income above which the report warns (0.35 is 35 %).
    /// Zero switches the warning off.
    pub warn_share: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HousingCostReport {
    pub monthly: f64,
    pub yearly: f64,
    /// Rent or loan, running costs, internet and phone, insurance, repair
    /// reserve and other: the same every month.
    pub fixed: f64,
    /// Heating and electricity: they move with use.
    pub by_use: f64,
    /// Housing cost as a share of net income. `None` without an income.
    pub share_of_income: Option<f64>,
    /// Net income left after housing. Negative when housing costs more.
    pub left_after: f64,
    /// The share is above the level the person set.
    pub above_level: bool,
}

pub fn housing_cost(input: &HousingCostInput) -> HousingCostReport {
    let income = clean(input.net_income);
    let fixed = clean(input.rent_or_loan)
        + clean(input.running_costs)
        + clean(input.internet_phone)
        + clean(input.insurance)
        + clean(input.repair_reserve)
        + clean(input.other);
    let by_use = clean(input.heating) + clean(input.electricity);
    let monthly = fixed + by_use;
    let share_of_income = (income > 0.0).then(|| monthly / income);
    let level = clean(input.warn_share);
    HousingCostReport {
        monthly,
        yearly: monthly * 12.0,
        fixed,
        by_use,
        share_of_income,
        left_after: income - monthly,
        above_level: level > 0.0 && share_of_income.is_some_and(|share| share > level),
    }
}
