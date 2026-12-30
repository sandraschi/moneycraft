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
    /// Yearly health insurance premium the worker pays.
    pub health_premium: f64,
    /// The premium is taken from pay before tax (a cafeteria plan): it is
    /// free of income tax, Social Security and Medicare tax.
    pub health_premium_pretax: bool,
    /// Yearly HSA contribution of the worker, already within the legal
    /// limit (the health topic works that out). Free of income tax.
    pub hsa_contribution: f64,
    /// The HSA contribution goes through payroll, which also frees it of
    /// Social Security and Medicare tax.
    pub hsa_via_payroll: bool,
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
    /// The health premium and the HSA contribution taken off the pay.
    pub health_premium: f64,
    pub hsa_contribution: f64,
    /// Wages minus 401(k), federal income tax, Social Security, Medicare,
    /// the health premium and the HSA contribution.
    pub net_annual: f64,
    pub net_monthly: f64,
    /// Income tax plus FICA as a share of gross wages.
    pub effective_rate: f64,
    /// Federal income tax rate on the next dollar of wages.
    pub marginal_rate: f64,
}

/// Federal income tax and FICA on one year's wages.
pub(crate) struct WageTaxes {
    pub taxable: f64,
    pub income_tax: f64,
    pub social_security: f64,
    pub medicare: f64,
}

impl WageTaxes {
    pub fn total(&self) -> f64 {
        self.income_tax + self.social_security + self.medicare
    }
}

/// Taxes on `gross` wages after a 401(k) deferral of `k401`. `income_cut` is
/// further pay that is free of income tax (a pre-tax health premium, an HSA
/// contribution); `fica_cut` is the part of it that is also free of Social
/// Security and Medicare tax.
pub(crate) fn wage_taxes(
    gross: f64,
    k401: f64,
    income_cut: f64,
    fica_cut: f64,
    status: FilingStatus,
    rules: &UsRules,
) -> WageTaxes {
    let taxable = (gross - k401 - income_cut - rules.standard_deduction(status)).max(0.0);
    // FICA is due on wages before the 401(k) deferral.
    let fica_wages = (gross - fica_cut).max(0.0);
    WageTaxes {
        taxable,
        income_tax: bracket_tax(rules.brackets(status), taxable),
        social_security: fica_wages.min(rules.social_security_wage_base)
            * rules.social_security_rate,
        medicare: fica_wages * rules.medicare_rate
            + (fica_wages - rules.additional_medicare_threshold(status)).max(0.0)
                * rules.additional_medicare_rate,
    }
}

pub fn us_take_home(input: &UsTakeHomeInput, rules: &UsRules) -> UsTakeHomeReport {
    let gross = clean(input.gross_annual);
    let status = input.filing_status;
    let planned = clean(input.k401_traditional);
    let k401 = planned.min(rules.k401_limit_at_age(input.age)).min(gross);
    let brackets = rules.brackets(status);
    // Health costs can take no more than the pay left after the 401(k).
    let premium = clean(input.health_premium).min(gross - k401);
    let hsa = clean(input.hsa_contribution).min(gross - k401 - premium);
    let pretax_premium = if input.health_premium_pretax {
        premium
    } else {
        0.0
    };
    let fica_cut = pretax_premium + if input.hsa_via_payroll { hsa } else { 0.0 };
    let WageTaxes {
        taxable,
        income_tax,
        social_security,
        medicare,
    } = wage_taxes(gross, k401, pretax_premium + hsa, fica_cut, status, rules);
    // Costs paid after tax can exceed what the taxes leave; the pay ends at zero.
    let net = (gross - k401 - income_tax - social_security - medicare - premium - hsa).max(0.0);
    UsTakeHomeReport {
        tax_year: rules.year,
        k401_counted: k401,
        k401_capped: planned > k401,
        taxable_income: taxable,
        federal_income_tax: income_tax,
        social_security,
        medicare,
        health_premium: premium,
        hsa_contribution: hsa,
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
