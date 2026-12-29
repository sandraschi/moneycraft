//! Austrian gross to net for an employee with 14 equal salaries.
//!
//! The same model as the Finance Ministry's Brutto-Netto-Rechner with its
//! default settings: no children, no commuter allowance, no benefits in kind.
//! It covers the monthly payroll; the yearly tax assessment (which can refund
//! more to low earners) is not included. An estimate, not tax advice.

use super::clean;
use super::rules::bracket_tax;
use super::rules_at::AtRules;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AtSalaryInput {
    /// Monthly gross salary, paid 14 times a year.
    pub gross_monthly: f64,
    /// The job is in Vienna (higher Wohnbaufoerderungsbeitrag).
    pub vienna: bool,
    /// The job already existed on 2026-12-31. Matters only for low pay from
    /// 2027 on (unemployment insurance rate).
    pub job_existed_2026: bool,
}

impl Default for AtSalaryInput {
    fn default() -> Self {
        Self {
            gross_monthly: 0.0,
            vienna: false,
            job_existed_2026: true,
        }
    }
}

/// One payslip: a regular month, the 13th or the 14th salary.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Payslip {
    pub gross: f64,
    pub social_insurance: f64,
    pub wage_tax: f64,
    pub net: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AtSalaryReport {
    pub tax_year: u16,
    pub month: Payslip,
    pub thirteenth: Payslip,
    pub fourteenth: Payslip,
    pub gross_annual: f64,
    pub net_annual: f64,
    pub social_insurance_annual: f64,
    pub wage_tax_annual: f64,
    /// Net per month when the 13th and 14th are spread over twelve months.
    pub net_monthly_average: f64,
    /// Social insurance plus wage tax as a share of gross pay.
    pub effective_rate: f64,
    /// What the employer pays into the severance fund (Abfertigung neu) on
    /// top of the salary, per year.
    pub employer_bv_annual: f64,
    /// Pay is at or below the Geringfuegigkeitsgrenze: no employee
    /// contributions, and no pension or health cover from this job alone.
    pub marginal_employment: bool,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Fixed-rate tax on the part `from..to` of the year's 13th and 14th salary
/// (after social insurance), counted from the first euro of the year.
fn sonderzahlung_tax(rules: &AtRules, from: f64, to: f64) -> f64 {
    let mut lower = rules.sonderzahlung_free;
    let mut tax = 0.0;
    for (width, rate) in rules.sonderzahlung_bands {
        let upper = lower + width;
        tax += (to.min(upper) - from.max(lower)).max(0.0) * rate;
        lower = upper;
    }
    // Above the last band the top tariff rate of regular pay applies; the
    // exact amount depends on the yearly assessment. The 50 % step is used.
    tax + (to - from.max(lower)).max(0.0) * 0.50
}

pub fn at_net_salary(input: &AtSalaryInput, rules: &AtRules) -> AtSalaryReport {
    let gross = clean(input.gross_monthly);
    let marginal = gross > 0.0 && gross <= rules.geringfuegigkeitsgrenze;
    let av = rules.av_rate(gross, input.job_existed_2026);
    let core_rate = if marginal {
        0.0
    } else {
        rules.kv + rules.pv + av
    };
    let extras = if marginal {
        0.0
    } else {
        rules.ak
            + if input.vienna {
                rules.wf_vienna
            } else {
                rules.wf
            }
    };

    // Regular month.
    // The tax base uses the unrounded contribution, as the Ministry's
    // calculator does; the payslip shows it rounded to cents.
    let month_si_exact = gross.min(rules.hoechstbeitragsgrundlage) * (core_rate + extras);
    let month_si = cents(month_si_exact);
    let yearly_base = ((gross - month_si_exact) * 12.0 - rules.werbungskostenpauschale).max(0.0);
    let yearly_tax =
        (bracket_tax(&rules.brackets, yearly_base) - rules.verkehrsabsetzbetrag).max(0.0);
    let month_tax = cents(yearly_tax / 12.0);
    let month = Payslip {
        gross,
        social_insurance: month_si,
        wage_tax: month_tax,
        net: cents(gross - month_si - month_tax),
    };

    // 13th and 14th salary share one yearly contribution ceiling and one
    // tax-free amount; the 13th uses them first.
    let ceiling = rules.hoechstbeitragsgrundlage_sonderzahlung;
    let si_13 = cents(gross.min(ceiling) * core_rate);
    let si_14 = cents(gross.min((ceiling - gross).max(0.0)) * core_rate);
    let taxed = gross * 12.0 / 6.0 > rules.sonderzahlung_freigrenze;
    let base_13 = gross - si_13;
    let base_14 = gross - si_14;
    let (tax_13, tax_14) = if taxed {
        (
            cents(sonderzahlung_tax(rules, 0.0, base_13)),
            cents(sonderzahlung_tax(rules, base_13, base_13 + base_14)),
        )
    } else {
        (0.0, 0.0)
    };
    let thirteenth = Payslip {
        gross,
        social_insurance: si_13,
        wage_tax: tax_13,
        net: cents(gross - si_13 - tax_13),
    };
    let fourteenth = Payslip {
        gross,
        social_insurance: si_14,
        wage_tax: tax_14,
        net: cents(gross - si_14 - tax_14),
    };

    let gross_annual = gross * 14.0;
    let net_annual = cents(month.net * 12.0 + thirteenth.net + fourteenth.net);
    let social_insurance_annual = cents(month_si * 12.0 + si_13 + si_14);
    let wage_tax_annual = cents(month_tax * 12.0 + tax_13 + tax_14);
    AtSalaryReport {
        tax_year: rules.year,
        month,
        thirteenth,
        fourteenth,
        gross_annual,
        net_annual,
        social_insurance_annual,
        wage_tax_annual,
        net_monthly_average: cents(net_annual / 12.0),
        effective_rate: if gross_annual > 0.0 {
            (social_insurance_annual + wage_tax_annual) / gross_annual
        } else {
            0.0
        },
        employer_bv_annual: cents(gross_annual * rules.bv_rate),
        marginal_employment: marginal,
    }
}
