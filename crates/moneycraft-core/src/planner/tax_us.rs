//! US take-home pay: federal income tax and FICA on wages.
//!
//! A simplified estimate: wages only, standard deduction, no credits, no
//! state or local tax, no other income. It is not tax advice.

use super::clean;
use super::rules::{bracket_tax, marginal_rate};
use super::rules_us::{FilingStatus, UsRules};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UsTakeHomeInput {
    /// Yearly wages before anything is taken off.
    pub gross_annual: f64,
    pub filing_status: FilingStatus,
    /// Yearly traditional (pre-tax) 401(k) contribution the user plans.
    pub k401_traditional: f64,
    /// Age at the end of the year, for the 401(k) catch-up.
    pub age: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsTakeHomeReport {
    pub tax_year: u16,
    /// The 401(k) contribution that counts: the plan, capped at the legal
    /// limit for the age and at the wages.
    pub k401_counted: f64,
    /// The planned contribution was above the limit and was cut.
    pub k401_capped: bool,
    pub taxable_income: f64,
    pub federal_income_tax: f64,
    pub social_security: f64,
    /// Medicare including the additional 0.9 % on high wages.
    pub medicare: f64,
    /// Wages minus 401(k), federal income tax, Social Security and Medicare.
    pub net_annual: f64,
    pub net_monthly: f64,
    /// Income tax plus FICA as a share of gross wages.
    pub effective_rate: f64,
    /// Federal income tax rate on the next dollar of wages.
    pub marginal_rate: f64,
}

pub fn us_take_home(input: &UsTakeHomeInput, rules: &UsRules) -> UsTakeHomeReport {
    let gross = clean(input.gross_annual);
    let status = input.filing_status;
    let planned = clean(input.k401_traditional);
    let k401 = planned.min(rules.k401_limit_at_age(input.age)).min(gross);
    let taxable = (gross - k401 - rules.standard_deduction(status)).max(0.0);
    let brackets = rules.brackets(status);
    let income_tax = bracket_tax(brackets, taxable);
    // FICA is due on wages before the 401(k) deferral.
    let social_security = gross.min(rules.social_security_wage_base) * rules.social_security_rate;
    let medicare = gross * rules.medicare_rate
        + (gross - rules.additional_medicare_threshold(status)).max(0.0)
            * rules.additional_medicare_rate;
    let net = gross - k401 - income_tax - social_security - medicare;
    UsTakeHomeReport {
        tax_year: rules.year,
        k401_counted: k401,
        k401_capped: planned > k401,
        taxable_income: taxable,
        federal_income_tax: income_tax,
        social_security,
        medicare,
        net_annual: net,
        net_monthly: net / 12.0,
        effective_rate: if gross > 0.0 {
            (income_tax + social_security + medicare) / gross
        } else {
            0.0
        },
        marginal_rate: marginal_rate(brackets, taxable),
    }
}

/// Federal tax on a long-term capital gain stacked on top of other taxable
/// income, including the 3.8 % net investment income tax where it applies.
/// `magi` is the modified adjusted gross income including the gain.
pub fn us_long_term_gain_tax(
    gain: f64,
    other_taxable_income: f64,
    magi: f64,
    status: FilingStatus,
    rules: &UsRules,
) -> f64 {
    let gain = clean(gain);
    let base = clean(other_taxable_income);
    let (zero_to, fifteen_to) = rules.ltcg_thresholds(status);
    let top = base + gain;
    let at_fifteen = (top.min(fifteen_to) - base.max(zero_to)).max(0.0);
    let at_twenty = (top - base.max(fifteen_to)).max(0.0);
    let niit_base = gain.min((clean(magi) - rules.niit_threshold(status)).max(0.0));
    at_fifteen * 0.15 + at_twenty * 0.20 + niit_base * rules.niit_rate
}
