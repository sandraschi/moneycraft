//! Inherited home (slice H9 of `docs/HOUSING_PLAN.md`): live in it, let it
//! or sell it, side by side, as money per month and wealth after the
//! chosen years, with the cash needed first.
//!
//! Worked out for Austria: the Grunderwerbsteuer on an inheritance or a
//! transfer within the family (stepped rate on the Grundstueckswert) and
//! the upper end of the land register fee. Not worked out anywhere: income
//! tax on the rent, tax on a later sale, estate and inheritance taxes. No
//! valuation, no division among heirs. Sources:
//! `docs/HOUSING_SOURCES_AT_BUY.md` sections 1, 2, 5 and 8,
//! `docs/HOUSING_SOURCES_US.md` section 7.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, clean_rate, Country, Source};

/// Stepped Grunderwerbsteuer on the Grundstueckswert: up to, rate.
const AT_STEPPED: [(f64, f64); 3] = [
    (250_000.0, 0.005),
    (400_000.0, 0.02),
    (f64::INFINITY, 0.035),
];
const AT_REGISTER_FEE: f64 = 0.011;
/// Family transfers: the fee base is at most this share of the value.
const AT_REGISTER_FAMILY_BASE: f64 = 0.30;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InheritedInput {
    /// Market value of the whole home, typed.
    pub value: f64,
    /// Austria: the Grundstueckswert of the whole home. 0: the value is used.
    pub tax_value: f64,
    /// Your share of the home (1.0 is all of it).
    pub share: f64,
    /// Heir is in the family group (spouse, partner, children, siblings ...).
    pub family: bool,
    /// Loan left on your share.
    pub loan_left: f64,
    /// Costs of keeping your share per month, loan payments included.
    pub keeping_costs_monthly: f64,
    pub renovation: f64,
    /// Rent your share could earn per month.
    pub rent_monthly: f64,
    /// What you pay for housing today and would save by moving in.
    pub current_housing_monthly: f64,
    pub years: u32,
    pub value_growth: f64,
    pub selling_cost_share: f64,
}

impl Default for InheritedInput {
    fn default() -> Self {
        Self {
            value: 0.0,
            tax_value: 0.0,
            share: 1.0,
            family: true,
            loan_left: 0.0,
            keeping_costs_monthly: 0.0,
            renovation: 0.0,
            rent_monthly: 0.0,
            current_housing_monthly: 0.0,
            years: 10,
            value_growth: 0.02,
            selling_cost_share: 0.03,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Path {
    /// `live`, `let` or `sell`.
    pub key: &'static str,
    pub cash_first: f64,
    /// Money per month against today: plus is better off.
    pub monthly: f64,
    /// Home value less loan, plus the monthly money, less the cash first.
    pub wealth_after: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct InheritedReport {
    /// Austria: Grunderwerbsteuer on your share. `None`: not calculated.
    pub transfer_tax: Option<f64>,
    /// Austria: the land register fee, or its upper end for the family.
    pub register_fee: Option<f64>,
    /// The register fee is an upper end, not the amount.
    pub register_fee_at_most: bool,
    pub transfer_costs: f64,
    pub paths: Vec<Path>,
    /// The path with the most wealth after the years.
    pub best: Option<&'static str>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

/// Austria: the stepped tax on a Grundstueckswert.
pub fn at_stepped_tax(tax_value: f64) -> f64 {
    let mut from = 0.0;
    let mut tax = 0.0;
    for (to, rate) in AT_STEPPED {
        if tax_value > from {
            tax += (tax_value.min(to) - from) * rate;
        }
        from = to;
    }
    (tax * 100.0).round() / 100.0
}

const COMMON: Step = Step {
    key: "plain",
    text: "The three paths use your figures. Income tax on the rent, tax on a later sale and the cost of a valuation are not worked out. Sold money is counted as cash without a return. No division among heirs.",
};

const AT_STEPS: [Step; 3] = [
    Step {
        key: "at_transfer",
        text: "An inheritance or a transfer within the family is taxed in steps on the Grundstueckswert, not on the market value: 0.5 % on the first 250,000, 2 % on the next 150,000, 3.5 % above. Acquisitions from the same person in the last five years are added up. Without a typed Grundstueckswert the market value is used, which is too high.",
    },
    Step {
        key: "at_rent_tax",
        text: "Rent is income under income tax. For a let building the heir carries on the depreciation of the person before (1.5 % a year as a rule). The tax depends on your other income and is not worked out here.",
    },
    Step {
        key: "at_sale",
        text: "A sale is taxed at 30 % of the gain. The main-residence exemption of the person who died does not pass to the heir; the heir can use the rule of five years of main residence within the last ten.",
    },
];

const US_STEPS: [Step; 2] = [
    Step {
        key: "us_basis",
        text: "The basis of inherited property is as a rule its fair market value on the date of death, so a sale soon after shows little gain. A let home is depreciated straight-line over 27.5 years; land is not depreciated.",
    },
    Step {
        key: "us_estate",
        text: "Estate and inheritance taxes are partly state law and are not worked out. Transfer costs are not worked out for the USA.",
    },
];

const UK_STEPS: [Step; 1] = [Step {
    key: "uk_unread",
    text: "Inheritance Tax and the tax rules for an inherited home in the United Kingdom have not been read for this app. Only your typed figures are used.",
}];

const AT_SOURCES: [Source; 3] = [
    Source {
        label: "BMF: Grunderwerbsteuer, Steuersatz",
        url: "https://www.bmf.gv.at/themen/steuern/immobilien-grundstuecke/grunderwerbsteuer/steuersatz.html",
    },
    Source {
        label: "oesterreich.gv.at: Ausnahmen von der Immobilienertragsteuer",
        url: "https://www.oesterreich.gv.at/de/themen/steuern_und_finanzen/immobilienertragsteuer/Seite.2420007",
    },
    Source {
        label: "BMF: Vermietung und Verpachtung",
        url: "https://www.bmf.gv.at/themen/steuern/immobilien-grundstuecke/vermietung-verpachtung/vermietung-verpachtung-einleitung.html",
    },
];
const US_SOURCES: [Source; 2] = [
    Source {
        label: "IRS Publication 551: Basis of Assets",
        url: "https://www.irs.gov/publications/p551",
    },
    Source {
        label: "IRS Publication 527: Residential Rental Property",
        url: "https://www.irs.gov/publications/p527",
    },
];

pub fn inherited(input: &InheritedInput, country: Country) -> InheritedReport {
    let share = clean(input.share).clamp(0.0, 1.0);
    let mine = clean(input.value) * share;
    let loan = clean(input.loan_left);
    let years = input.years.clamp(1, 60);
    let span = f64::from(years) * 12.0;
    let round = |v: f64| v.round();

    let (transfer_tax, register_fee, at_most) = if country == Country::At {
        let tax_value = if input.tax_value > 0.0 {
            clean(input.tax_value)
        } else {
            clean(input.value)
        } * share;
        let fee = if input.family {
            mine * AT_REGISTER_FAMILY_BASE * AT_REGISTER_FEE
        } else {
            mine * AT_REGISTER_FEE
        };
        (
            Some(at_stepped_tax(tax_value)),
            Some((fee * 100.0).round() / 100.0),
            input.family,
        )
    } else {
        (None, None, false)
    };
    let transfer = transfer_tax.unwrap_or(0.0) + register_fee.unwrap_or(0.0);
    let renovation = clean(input.renovation);
    let keeping = clean(input.keeping_costs_monthly);
    let later = mine * (1.0 + clean_rate(input.value_growth)).powf(f64::from(years)) - loan;

    let live = clean(input.current_housing_monthly) - keeping;
    let rent = clean(input.rent_monthly) - keeping;
    let sold = mine * (1.0 - clean(input.selling_cost_share).min(1.0)) - loan;
    let paths = vec![
        Path {
            key: "live",
            cash_first: round(transfer + renovation),
            monthly: round(live),
            wealth_after: round(later + live * span - transfer - renovation),
        },
        Path {
            key: "let",
            cash_first: round(transfer + renovation),
            monthly: round(rent),
            wealth_after: round(later + rent * span - transfer - renovation),
        },
        Path {
            key: "sell",
            cash_first: round(transfer),
            monthly: 0.0,
            wealth_after: round(sold - transfer),
        },
    ];
    let best = (mine > 0.0)
        .then(|| {
            paths
                .iter()
                .max_by(|a, b| a.wealth_after.total_cmp(&b.wealth_after))
                .map(|path| path.key)
        })
        .flatten();
    let (country_steps, sources): (&[Step], &[Source]) = match country {
        Country::At => (&AT_STEPS, &AT_SOURCES),
        Country::Us => (&US_STEPS, &US_SOURCES),
        Country::Uk => (&UK_STEPS, &[]),
    };
    let mut steps = vec![COMMON];
    steps.extend_from_slice(country_steps);
    InheritedReport {
        transfer_tax,
        register_fee,
        register_fee_at_most: at_most,
        transfer_costs: (transfer * 100.0).round() / 100.0,
        paths,
        best,
        steps,
        sources: sources.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stepped_tax_follows_the_three_steps() {
        assert_eq!(at_stepped_tax(200_000.0), 1_000.0);
        assert_eq!(at_stepped_tax(250_000.0), 1_250.0);
        assert_eq!(at_stepped_tax(400_000.0), 4_250.0);
        assert_eq!(at_stepped_tax(500_000.0), 7_750.0);
        assert_eq!(at_stepped_tax(0.0), 0.0);
    }

    fn home() -> InheritedInput {
        InheritedInput {
            value: 400_000.0,
            tax_value: 300_000.0,
            keeping_costs_monthly: 300.0,
            renovation: 20_000.0,
            rent_monthly: 1_100.0,
            current_housing_monthly: 900.0,
            years: 10,
            value_growth: 0.0,
            ..Default::default()
        }
    }

    #[test]
    fn austria_taxes_the_grundstueckswert_and_caps_the_family_fee() {
        let report = inherited(&home(), Country::At);
        // 250,000 at 0.5 % and 50,000 at 2 %.
        assert_eq!(report.transfer_tax, Some(2_250.0));
        // 1.1 % of 30 % of 400,000.
        assert_eq!(report.register_fee, Some(1_320.0));
        assert!(report.register_fee_at_most);
        assert_eq!(report.transfer_costs, 3_570.0);
        let other = inherited(
            &InheritedInput {
                family: false,
                ..home()
            },
            Country::At,
        );
        assert_eq!(other.register_fee, Some(4_400.0));
        assert!(!other.register_fee_at_most);
    }

    #[test]
    fn the_three_paths_stand_side_by_side() {
        let report = inherited(&home(), Country::At);
        let path = |key: &str| report.paths.iter().find(|p| p.key == key).cloned();
        let live = path("live");
        let rent = path("let");
        let sell = path("sell");
        assert_eq!(live.as_ref().map(|p| p.monthly), Some(600.0));
        assert_eq!(rent.as_ref().map(|p| p.monthly), Some(800.0));
        assert_eq!(live.as_ref().map(|p| p.cash_first), Some(23_570.0));
        assert_eq!(sell.as_ref().map(|p| p.cash_first), Some(3_570.0));
        // 400,000 + 600 x 120 - 23,570.
        assert_eq!(live.map(|p| p.wealth_after), Some(448_430.0));
        assert_eq!(rent.map(|p| p.wealth_after), Some(472_430.0));
        // 400,000 less 3 % selling costs, less the transfer costs.
        assert_eq!(sell.map(|p| p.wealth_after), Some(384_430.0));
        assert_eq!(report.best, Some("let"));
    }

    #[test]
    fn a_half_share_halves_the_base_and_other_countries_get_no_tax() {
        let half = inherited(
            &InheritedInput {
                share: 0.5,
                ..home()
            },
            Country::At,
        );
        assert_eq!(half.transfer_tax, Some(750.0));
        let us = inherited(&home(), Country::Us);
        assert_eq!(us.transfer_tax, None);
        assert_eq!(us.transfer_costs, 0.0);
        assert_eq!(
            inherited(&InheritedInput::default(), Country::Uk).best,
            None
        );
    }
}
