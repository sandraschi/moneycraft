//! US health insurance costs for one plan year: premiums, the deductible,
//! coinsurance, the out-of-pocket maximum and a health savings account.
//!
//! The plan's own numbers come from the user. The rule table supplies the
//! legal limits: the HSA contribution limit, what counts as a high deductible
//! health plan, and the highest out-of-pocket maximum a Marketplace plan may
//! have. An estimate for planning: copays, services outside the network,
//! premium tax credits, Medicare and state rules are not calculated.

use super::rules_us::{FilingStatus, UsRules};
use super::tax_us::wage_taxes;
use super::{clean, clean_rate};
use serde::{Deserialize, Serialize};

/// Who the plan covers. The legal limits differ between the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Coverage {
    #[default]
    SelfOnly,
    Family,
}

impl Coverage {
    pub const ALL: [Self; 2] = [Self::SelfOnly, Self::Family];

    fn pick(self, pair: (f64, f64)) -> f64 {
        match self {
            Self::SelfOnly => pair.0,
            Self::Family => pair.1,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UsHealthInput {
    pub coverage: Coverage,
    /// The share of the premium the household pays, per month.
    pub premium_monthly: f64,
    /// The premium is taken from pay before tax (an employer plan under a
    /// cafeteria plan). False for a plan bought with after-tax money.
    pub premium_pretax: bool,
    /// What the household pays in a year before the plan starts to pay.
    pub deductible: f64,
    /// Share of each bill the household pays after the deductible, 0 to 1.
    pub coinsurance: f64,
    /// The most the household pays for covered care in a year. Zero means
    /// not known: the legal Marketplace limit of the year is used instead.
    pub out_of_pocket_max: f64,
    /// Covered medical bills expected in a year, at the plan's prices.
    pub expected_care: f64,
    /// The plan's documents say it can be used with an HSA. Overrides the
    /// check against the deductible and out-of-pocket thresholds.
    pub hsa_eligible_stated: bool,
    /// Yearly HSA contribution the household plans.
    pub hsa_own: f64,
    /// Yearly HSA contribution of the employer; counts toward the limit.
    pub hsa_employer: f64,
    /// The household's HSA contribution goes through payroll, which also
    /// saves Social Security and Medicare tax.
    pub hsa_via_payroll: bool,
    /// Age at the end of the year, for the HSA catch-up from 55.
    pub age: u32,
    /// Yearly wages, filing status and traditional 401(k), for the tax saved.
    pub gross_annual: f64,
    pub filing_status: FilingStatus,
    pub k401_traditional: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsHealthReport {
    pub tax_year: u16,
    pub premium_annual: f64,
    /// The out-of-pocket maximum used in the sums.
    pub out_of_pocket_max: f64,
    /// No maximum was entered; the legal Marketplace limit stands in.
    pub out_of_pocket_max_assumed: bool,
    /// The entered maximum is above the legal limit for Marketplace plans.
    pub out_of_pocket_max_above_legal: bool,
    /// The legal Marketplace limit for this coverage and year.
    pub legal_out_of_pocket_max: f64,
    /// What the household pays for the expected care.
    pub expected_out_of_pocket: f64,
    /// Premiums plus the expected out-of-pocket cost.
    pub typical_year: f64,
    /// Premiums plus the out-of-pocket maximum: a year with a serious illness.
    pub worst_year: f64,
    /// `typical_year` per month, the amount to plan for in the budget.
    pub typical_monthly: f64,
    /// Lowest deductible and highest out-of-pocket maximum a plan may have
    /// to count as a high deductible health plan.
    pub hdhp_min_deductible: f64,
    pub hdhp_max_out_of_pocket: f64,
    /// The plan passes the two thresholds, or its documents say so.
    pub hsa_eligible: bool,
    /// Legal limit for household and employer together, with catch-up.
    pub hsa_limit: f64,
    /// The household's contribution that counts.
    pub hsa_counted: f64,
    /// The planned contribution was above what is allowed and was cut.
    pub hsa_capped: bool,
    /// Household and employer contributions together.
    pub hsa_total: f64,
    /// Federal income tax, Social Security and Medicare saved by the pre-tax
    /// premium and the HSA contribution.
    pub tax_saved: f64,
    /// `typical_year` minus the tax saved.
    pub typical_year_after_tax: f64,
}

pub fn us_health(input: &UsHealthInput, rules: &UsRules) -> UsHealthReport {
    let coverage = input.coverage;
    let premium_annual = clean(input.premium_monthly) * 12.0;
    let deductible = clean(input.deductible);
    let coinsurance = clean_rate(input.coinsurance).clamp(0.0, 1.0);
    let care = clean(input.expected_care);
    let legal_max = coverage.pick(rules.aca_max_out_of_pocket);
    let entered_max = clean(input.out_of_pocket_max);
    let assumed = entered_max <= 0.0;
    let max = if assumed { legal_max } else { entered_max };

    let before_cap = care.min(deductible) + (care - deductible).max(0.0) * coinsurance;
    let expected = before_cap.min(max);
    let typical = premium_annual + expected;

    let min_deductible = coverage.pick(rules.hdhp_min_deductible);
    let hdhp_max = coverage.pick(rules.hdhp_max_out_of_pocket);
    let eligible = input.hsa_eligible_stated || (deductible >= min_deductible && max <= hdhp_max);
    let limit = coverage.pick(rules.hsa_limit)
        + if input.age >= 55 {
            rules.hsa_catch_up_55
        } else {
            0.0
        };
    let planned = clean(input.hsa_own);
    let employer = if eligible {
        clean(input.hsa_employer).min(limit)
    } else {
        0.0
    };
    let counted = if eligible {
        planned.min(limit - employer)
    } else {
        0.0
    };

    let gross = clean(input.gross_annual);
    let k401 = clean(input.k401_traditional)
        .min(rules.k401_limit_at_age(input.age))
        .min(gross);
    let pretax_premium = if input.premium_pretax {
        premium_annual
    } else {
        0.0
    };
    let fica_cut = pretax_premium + if input.hsa_via_payroll { counted } else { 0.0 };
    let status = input.filing_status;
    let without = wage_taxes(gross, k401, 0.0, 0.0, status, rules);
    let with = wage_taxes(
        gross,
        k401,
        pretax_premium + counted,
        fica_cut,
        status,
        rules,
    );
    let tax_saved = (without.total() - with.total()).max(0.0);

    UsHealthReport {
        tax_year: rules.year,
        premium_annual,
        out_of_pocket_max: max,
        out_of_pocket_max_assumed: assumed,
        out_of_pocket_max_above_legal: entered_max > legal_max,
        legal_out_of_pocket_max: legal_max,
        expected_out_of_pocket: expected,
        typical_year: typical,
        worst_year: premium_annual + max,
        typical_monthly: typical / 12.0,
        hdhp_min_deductible: min_deductible,
        hdhp_max_out_of_pocket: hdhp_max,
        hsa_eligible: eligible,
        hsa_limit: limit,
        hsa_counted: counted,
        hsa_capped: planned > counted,
        hsa_total: counted + employer,
        tax_saved,
        typical_year_after_tax: typical - tax_saved,
    }
}
