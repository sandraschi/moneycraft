//! Savings growth: what regular saving becomes, before and after tax on the
//! gains and after inflation.

use super::{clean, clean_rate};
use serde::{Deserialize, Serialize};

/// The projection never runs longer than this (100 years).
pub const MAX_YEARS: u32 = 100;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SavingsInput {
    pub start_amount: f64,
    /// Paid in at the end of each month.
    pub monthly: f64,
    pub years: u32,
    /// Expected yearly return before tax (0.05 is 5 %).
    pub annual_return: f64,
    pub annual_inflation: f64,
    /// Share of each year's gains taken as tax (0.275 is 27.5 %). Zero for a
    /// tax-free or tax-deferred account. Losses get no refund.
    pub tax_on_gains: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavingsYear {
    pub year: u32,
    pub paid_in: f64,
    pub balance: f64,
    /// The balance in today's money.
    pub balance_real: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavingsReport {
    pub end_balance: f64,
    pub end_balance_real: f64,
    pub paid_in: f64,
    /// Growth after tax: end balance minus everything paid in.
    pub gains: f64,
    pub tax_paid: f64,
    pub years: Vec<SavingsYear>,
}

pub fn savings(input: &SavingsInput) -> SavingsReport {
    let start = clean(input.start_amount);
    let monthly = clean(input.monthly);
    let monthly_return = clean_rate(input.annual_return) / 12.0;
    let inflation = clean_rate(input.annual_inflation);
    let tax = clean(input.tax_on_gains).min(1.0);
    let mut balance = start;
    let mut paid_in = start;
    let mut tax_paid = 0.0;
    let mut years = Vec::new();
    for year in 1..=input.years.min(MAX_YEARS) {
        let mut gain = 0.0;
        for _ in 0..12 {
            let interest = balance * monthly_return;
            gain += interest;
            balance += interest + monthly;
            paid_in += monthly;
        }
        if gain > 0.0 {
            let due = gain * tax;
            balance -= due;
            tax_paid += due;
        }
        balance = balance.max(0.0);
        years.push(SavingsYear {
            year,
            paid_in,
            balance,
            balance_real: balance / (1.0 + inflation).powf(f64::from(year)),
        });
    }
    let end_balance_real = years.last().map_or(balance, |y| y.balance_real);
    SavingsReport {
        end_balance: balance,
        end_balance_real,
        paid_in,
        gains: balance - paid_in,
        tax_paid,
        years,
    }
}
