//! Debt payoff: month by month, with the freed minimum payments rolled onto
//! the next debt (avalanche: highest rate first; snowball: smallest balance first).

use super::{clean, clean_rate};
use serde::{Deserialize, Serialize};

/// The simulation stops here (100 years) and reports the debt as never paid.
pub const MAX_MONTHS: u32 = 1200;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Debt {
    pub name: String,
    pub balance: f64,
    /// Yearly interest rate (0.12 is 12 %).
    pub apr: f64,
    /// Minimum monthly payment.
    pub minimum: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Strategy {
    /// Highest interest rate first: least interest paid.
    #[default]
    Avalanche,
    /// Smallest balance first: first debt gone soonest.
    Snowball,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DebtInput {
    pub debts: Vec<Debt>,
    /// Paid on top of the minimums every month.
    pub extra_monthly: f64,
    pub strategy: Strategy,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DebtReport {
    /// Months until every debt is paid; `None` when that never happens.
    pub months: Option<u32>,
    pub total_interest: f64,
    /// Debt names in the order the extra money is aimed at them.
    pub order: Vec<String>,
    /// Set when the payments do not cover the interest: the amount missing
    /// each month at the start. Zero when the 100-year limit was hit instead.
    pub never: Option<f64>,
    /// Total balance at the end of each month, for a chart.
    pub balances: Vec<f64>,
    /// Minimums plus the extra payment: the fixed monthly budget.
    pub monthly_payment: f64,
}

pub fn debt_payoff(input: &DebtInput) -> DebtReport {
    let mut debts: Vec<Debt> = input
        .debts
        .iter()
        .map(|d| Debt {
            name: d.name.clone(),
            balance: clean(d.balance),
            apr: clean_rate(d.apr).max(0.0),
            minimum: clean(d.minimum),
        })
        .filter(|d| d.balance > 0.0)
        .collect();
    match input.strategy {
        Strategy::Avalanche => debts.sort_by(|a, b| {
            b.apr
                .total_cmp(&a.apr)
                .then_with(|| a.balance.total_cmp(&b.balance))
        }),
        Strategy::Snowball => debts.sort_by(|a, b| {
            a.balance
                .total_cmp(&b.balance)
                .then_with(|| b.apr.total_cmp(&a.apr))
        }),
    }
    let order: Vec<String> = debts.iter().map(|d| d.name.clone()).collect();
    let budget: f64 = debts.iter().map(|d| d.minimum).sum::<f64>() + clean(input.extra_monthly);
    let mut report = DebtReport {
        order,
        monthly_payment: budget,
        ..DebtReport::default()
    };
    if debts.is_empty() {
        report.months = Some(0);
        return report;
    }
    let first_interest: f64 = debts.iter().map(|d| d.balance * d.apr / 12.0).sum();
    if budget <= first_interest {
        report.never = Some(first_interest - budget);
        return report;
    }

    for month in 1..=MAX_MONTHS {
        let mut left = budget;
        for d in debts.iter_mut().filter(|d| d.balance > 0.0) {
            let interest = d.balance * d.apr / 12.0;
            report.total_interest += interest;
            d.balance += interest;
        }
        // Minimums first, then everything left to the debts in strategy order.
        for d in debts.iter_mut().filter(|d| d.balance > 0.0) {
            let pay = d.minimum.min(d.balance).min(left);
            d.balance -= pay;
            left -= pay;
        }
        for d in debts.iter_mut().filter(|d| d.balance > 0.0) {
            if left <= 0.0 {
                break;
            }
            let pay = left.min(d.balance);
            d.balance -= pay;
            left -= pay;
        }
        let total: f64 = debts
            .iter()
            .map(|d| if d.balance < 0.005 { 0.0 } else { d.balance })
            .sum();
        report.balances.push(total);
        if total <= 0.0 {
            report.months = Some(month);
            return report;
        }
    }
    report.never = Some(0.0);
    report
}
