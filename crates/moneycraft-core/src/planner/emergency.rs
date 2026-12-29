//! Emergency fund: how much cash covers the chosen number of months, and how
//! long it takes to get there.

use super::clean;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EmergencyInput {
    pub monthly_costs: f64,
    pub months_wanted: f64,
    pub cash_now: f64,
    pub monthly_saving: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EmergencyReport {
    pub target: f64,
    pub gap: f64,
    /// Months the cash on hand covers today.
    pub months_covered: f64,
    /// `Some(0)` when the target is already met; `None` when nothing is saved
    /// each month, so the target is never reached.
    pub months_to_target: Option<u32>,
}

pub fn emergency_fund(input: &EmergencyInput) -> EmergencyReport {
    let costs = clean(input.monthly_costs);
    let cash = clean(input.cash_now);
    let saving = clean(input.monthly_saving);
    let target = costs * clean(input.months_wanted);
    let gap = (target - cash).max(0.0);
    let months_to_target = if gap <= 0.0 {
        Some(0)
    } else if saving > 0.0 {
        let months = (gap / saving).ceil();
        (months <= f64::from(u32::MAX)).then_some(months as u32)
    } else {
        None
    };
    EmergencyReport {
        target,
        gap,
        months_covered: if costs > 0.0 { cash / costs } else { 0.0 },
        months_to_target,
    }
}
