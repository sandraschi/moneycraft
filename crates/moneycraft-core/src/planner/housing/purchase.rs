//! Purchase side costs (slice H5 of `docs/HOUSING_PLAN.md`): every cost of
//! buying a home as its own line with its source, the total, and the own
//! funds the purchase needs.
//!
//! Austria: land transfer tax, land register fees, the filing fee and the
//! agent fee limit, as in force on 30 December 2026. United Kingdom: Stamp
//! Duty Land Tax for England and Northern Ireland. USA: nothing is worked
//! out (transfer and property taxes are state and county law); the typed
//! closing costs are shown against the range the CFPB names.
//! Sources: `docs/HOUSING_SOURCES_AT_BUY.md` sections 1 to 3,
//! `docs/HOUSING_SOURCES_UK.md` section 1, `docs/HOUSING_SOURCES_US.md`
//! section 5.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, Country, Source};

const AT_TRANSFER_TAX: f64 = 0.035;
const AT_REGISTER_OWNERSHIP: f64 = 0.011;
const AT_REGISTER_MORTGAGE: f64 = 0.012;
/// Filing fee as shown to citizens since 1 August 2026 (61 plus 24).
const AT_FILING_FEE: f64 = 85.0;
/// Agent fee limit: 4 % up to the first value, a fixed amount up to the
/// second, 3 % above; 20 % VAT on top.
const AT_AGENT_LOW_VALUE: f64 = 36_336.42;
const AT_AGENT_MID_VALUE: f64 = 48_448.51;
const AT_AGENT_MID_FEE: f64 = 1_453.46;
const AT_AGENT_VAT: f64 = 0.20;

/// Stamp Duty Land Tax from 1 April 2025: (upper end of the band, rate).
const SDLT_STANDARD: [(f64, f64); 5] = [
    (125_000.0, 0.0),
    (250_000.0, 0.02),
    (925_000.0, 0.05),
    (1_500_000.0, 0.10),
    (f64::INFINITY, 0.12),
];
const SDLT_FIRST_TIME: [(f64, f64); 2] = [(300_000.0, 0.0), (500_000.0, 0.05)];
const SDLT_FIRST_TIME_LIMIT: f64 = 500_000.0;
const SDLT_ADDITIONAL: f64 = 0.05;
const SDLT_ADDITIONAL_FROM: f64 = 40_000.0;

/// USA: closing costs the CFPB names as typical, as shares of the price.
const US_CLOSING_LOW: f64 = 0.02;
const US_CLOSING_HIGH: f64 = 0.05;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PurchaseInput {
    pub price: f64,
    /// Money of your own for the purchase.
    pub own_funds: f64,
    /// The loan. 0: what is missing after the own funds, the cost of
    /// registering the loan included.
    pub loan: f64,
    /// An estate agent is paid by the buyer (Austria: the limit is shown).
    pub agent: bool,
    /// United Kingdom: every buyer is a first-time buyer.
    pub first_time_buyer: bool,
    /// United Kingdom: the buyer owns another home afterwards.
    pub additional_home: bool,
    /// Contract, lawyer or notary and trust account: no official figure.
    pub contract_costs: f64,
    /// Anything else. USA: the closing costs from the Loan Estimate.
    pub other_costs: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct CostLine {
    /// Stable name, for the catalog.
    pub key: &'static str,
    pub label: &'static str,
    pub amount: f64,
    /// The amount is a legal maximum, not a fixed charge.
    pub at_most: bool,
    pub source: Option<Source>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PurchaseReport {
    pub lines: Vec<CostLine>,
    pub total: f64,
    /// The side costs as a share of the price.
    pub share_of_price: f64,
    pub loan: f64,
    /// Price plus side costs minus the loan.
    pub own_funds_needed: f64,
    pub own_funds_missing: f64,
    /// USA: closing costs usually fall in this range (2 to 5 % of the price).
    pub typical_low: Option<f64>,
    pub typical_high: Option<f64>,
    /// United Kingdom: the first-time buyer relief was applied.
    pub first_time_relief: bool,
    pub steps: Vec<Step>,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Tax on a price by bands: each rate applies to the part inside its band.
fn banded(price: f64, bands: &[(f64, f64)], add: f64) -> f64 {
    let mut tax = 0.0;
    let mut lower = 0.0;
    for (upper, rate) in bands {
        if price > lower {
            tax += (price.min(*upper) - lower) * (rate + add);
        }
        lower = *upper;
    }
    tax
}

/// Stamp Duty Land Tax and whether the first-time buyer relief applied.
pub fn sdlt(price: f64, first_time_buyer: bool, additional_home: bool) -> (f64, bool) {
    let price = clean(price);
    if additional_home && price >= SDLT_ADDITIONAL_FROM {
        return (cents(banded(price, &SDLT_STANDARD, SDLT_ADDITIONAL)), false);
    }
    if first_time_buyer && !additional_home && price <= SDLT_FIRST_TIME_LIMIT {
        return (cents(banded(price, &SDLT_FIRST_TIME, 0.0)), true);
    }
    (cents(banded(price, &SDLT_STANDARD, 0.0)), false)
}

/// Austria: the highest agent fee for a purchase, VAT included.
pub fn at_agent_fee_limit(value: f64) -> f64 {
    let value = clean(value);
    let net = if value <= AT_AGENT_LOW_VALUE {
        value * 0.04
    } else if value <= AT_AGENT_MID_VALUE {
        AT_AGENT_MID_FEE
    } else {
        value * 0.03
    };
    cents(net * (1.0 + AT_AGENT_VAT))
}

const BMF_RATE: Source = Source {
    label: "BMF: Grunderwerbsteuer, Steuersatz",
    url: "https://www.bmf.gv.at/themen/steuern/immobilien-grundstuecke/grunderwerbsteuer/steuersatz.html",
};
const OE_REGISTER: Source = Source {
    label: "oesterreich.gv.at: Eintragung des Eigentumsrechts ins Grundbuch",
    url: "https://www.oesterreich.gv.at/de/themen/bauen_und_wohnen/grundstueckskauf_und_grundbuch/grundstueckskauf/Seite.200060",
};
const OE_SIDE_COSTS: Source = Source {
    label: "oesterreich.gv.at: Nebenkosten beim Wohnungs- und Grundstueckskauf",
    url: "https://www.oesterreich.gv.at/de/themen/bauen_und_wohnen/wohnen/8/Seite.210150",
};
const SDLT_RATES: Source = Source {
    label: "GOV.UK: Stamp Duty Land Tax, residential property rates",
    url: "https://www.gov.uk/stamp-duty-land-tax/residential-property-rates",
};
const CFPB_DOWN: Source = Source {
    label: "CFPB: Determine your down payment",
    url: "https://www.consumerfinance.gov/owning-a-home/prepare/determine-your-down-payment/",
};

const AT_STEPS: [Step; 3] = [
    Step {
        key: "at_tax",
        text: "The Grunderwerbsteuer is 3.5 % of the price, VAT in the price included. Transfers within the family and inheritances are taxed by steps on the Grundstueckswert instead; they are not worked out here.",
    },
    Step {
        key: "at_register",
        text: "The land register takes 1.1 % of the price for entering ownership and 1.2 % of the secured amount for entering the mortgage; banks often secure more than the loan. The fee exemption for a home ended for filings from 1 July 2026.",
    },
    Step {
        key: "at_agent",
        text: "The agent fee is limited to 3 % of the price plus 20 % VAT (4 % for values up to 36,336.42); it can be negotiated. Contract, notary and trust account have no official tariff: type what you are quoted.",
    },
];

const UK_STEPS: [Step; 2] = [
    Step {
        key: "uk_sdlt",
        text: "Stamp Duty Land Tax applies in England and Northern Ireland, by bands from 1 April 2025. First-time buyers pay nothing up to 300,000 and 5 % from there to 500,000; above 500,000 there is no relief. A further home costs 5 percentage points more in every band.",
    },
    Step {
        key: "uk_nations",
        text: "Scotland and Wales have their own taxes on buying a home; they were not read for this card. Solicitor and survey fees have no official figure: type what you are quoted.",
    },
];

const US_STEPS: [Step; 2] = [
    Step {
        key: "us_closing",
        text: "Closing costs usually come to 2 to 5 % of the price, the down payment not counted. The lender must give you a Loan Estimate within three business days of your application: type its total here.",
    },
    Step {
        key: "us_taxes",
        text: "Transfer taxes and property tax are state and county law and are not worked out here.",
    },
];

/// The side costs without the cost of registering a loan.
fn base_lines(input: &PurchaseInput, country: Country) -> (Vec<CostLine>, bool) {
    let price = clean(input.price);
    let mut lines = Vec::new();
    let mut relief = false;
    match country {
        Country::At => {
            lines.push(CostLine {
                key: "at_transfer_tax",
                label: "Grunderwerbsteuer (3.5 %)",
                amount: cents(price * AT_TRANSFER_TAX),
                at_most: false,
                source: Some(BMF_RATE),
            });
            lines.push(CostLine {
                key: "at_register_ownership",
                label: "Land register, ownership (1.1 %)",
                amount: cents(price * AT_REGISTER_OWNERSHIP),
                at_most: false,
                source: Some(OE_REGISTER),
            });
            if price > 0.0 {
                lines.push(CostLine {
                    key: "at_filing_fee",
                    label: "Land register, filing fee",
                    amount: AT_FILING_FEE,
                    at_most: false,
                    source: Some(OE_REGISTER),
                });
            }
            if input.agent {
                lines.push(CostLine {
                    key: "at_agent",
                    label: "Agent fee, legal maximum with VAT",
                    amount: at_agent_fee_limit(price),
                    at_most: true,
                    source: Some(OE_SIDE_COSTS),
                });
            }
        }
        Country::Uk => {
            let (tax, applied) = sdlt(price, input.first_time_buyer, input.additional_home);
            relief = applied;
            lines.push(CostLine {
                key: "uk_sdlt",
                label: "Stamp Duty Land Tax",
                amount: tax,
                at_most: false,
                source: Some(SDLT_RATES),
            });
        }
        Country::Us => {}
    }
    for (key, label, amount) in [
        (
            "contract",
            "Contract, lawyer or notary",
            input.contract_costs,
        ),
        ("other", "Other costs", input.other_costs),
    ] {
        if clean(amount) > 0.0 {
            lines.push(CostLine {
                key,
                label,
                amount: cents(clean(amount)),
                at_most: false,
                source: None,
            });
        }
    }
    (lines, relief)
}

pub fn purchase(input: &PurchaseInput, country: Country) -> PurchaseReport {
    let price = clean(input.price);
    let own = clean(input.own_funds);
    let (mut lines, relief) = base_lines(input, country);
    let base: f64 = lines.iter().map(|line| line.amount).sum();
    let mortgage_fee = if country == Country::At {
        AT_REGISTER_MORTGAGE
    } else {
        0.0
    };
    // Without a typed loan: what is missing after the own funds. The fee
    // for registering the loan is itself financed, hence the division.
    let typed = clean(input.loan);
    let loan = if typed > 0.0 {
        typed
    } else {
        ((price + base - own) / (1.0 - mortgage_fee)).max(0.0)
    };
    if mortgage_fee > 0.0 && loan > 0.0 {
        let at = lines
            .iter()
            .position(|line| line.key == "at_filing_fee")
            .unwrap_or(lines.len());
        lines.insert(
            at,
            CostLine {
                key: "at_register_mortgage",
                label: "Land register, mortgage (1.2 % of the loan)",
                amount: cents(loan * mortgage_fee),
                at_most: false,
                source: Some(OE_REGISTER),
            },
        );
    }
    let total: f64 = lines.iter().map(|line| line.amount).sum();
    let needed = (price + total - loan).max(0.0);
    let us = country == Country::Us && price > 0.0;
    PurchaseReport {
        total: cents(total),
        share_of_price: if price > 0.0 {
            (total / price * 1000.0).round() / 1000.0
        } else {
            0.0
        },
        loan: cents(loan),
        own_funds_needed: cents(needed),
        own_funds_missing: cents((needed - own).max(0.0)),
        typical_low: us.then(|| cents(price * US_CLOSING_LOW)),
        typical_high: us.then(|| cents(price * US_CLOSING_HIGH)),
        first_time_relief: relief,
        lines,
        steps: match country {
            Country::At => AT_STEPS.to_vec(),
            Country::Uk => UK_STEPS.to_vec(),
            Country::Us => US_STEPS.to_vec(),
        },
    }
}

/// The page behind the US range, for the card.
pub fn us_closing_source() -> Source {
    CFPB_DOWN
}

#[cfg(test)]
mod tests {
    use super::*;

    fn amount(report: &PurchaseReport, key: &str) -> Option<f64> {
        report
            .lines
            .iter()
            .find(|line| line.key == key)
            .map(|line| line.amount)
    }

    #[test]
    fn austria_lists_tax_register_fees_and_the_agent_limit() {
        let input = PurchaseInput {
            price: 400_000.0,
            own_funds: 100_000.0,
            loan: 320_000.0,
            agent: true,
            contract_costs: 6_000.0,
            ..Default::default()
        };
        let report = purchase(&input, Country::At);
        assert_eq!(amount(&report, "at_transfer_tax"), Some(14_000.0));
        assert_eq!(amount(&report, "at_register_ownership"), Some(4_400.0));
        assert_eq!(amount(&report, "at_register_mortgage"), Some(3_840.0));
        assert_eq!(amount(&report, "at_filing_fee"), Some(85.0));
        // 3 % of 400,000 plus 20 % VAT.
        assert_eq!(amount(&report, "at_agent"), Some(14_400.0));
        assert_eq!(report.total, 42_725.0);
        assert_eq!(report.own_funds_needed, 122_725.0);
        assert_eq!(report.own_funds_missing, 22_725.0);
    }

    #[test]
    fn without_a_typed_loan_the_loan_covers_what_is_missing() {
        let input = PurchaseInput {
            price: 400_000.0,
            own_funds: 100_000.0,
            ..Default::default()
        };
        let report = purchase(&input, Country::At);
        // 400,000 + 18,485 - 100,000 = 318,485; divided by 0.988.
        assert_eq!(report.loan, 322_353.24);
        assert_eq!(report.own_funds_missing, 0.0);
        assert_eq!(report.own_funds_needed, 100_000.0);
    }

    #[test]
    fn the_agent_limit_has_three_bands() {
        assert_eq!(at_agent_fee_limit(30_000.0), 1_440.0);
        assert_eq!(at_agent_fee_limit(40_000.0), 1_744.15);
        assert_eq!(at_agent_fee_limit(100_000.0), 3_600.0);
    }

    #[test]
    fn stamp_duty_follows_the_bands_the_relief_and_the_surcharge() {
        // 125,000 at 0, 125,000 at 2 %, 50,000 at 5 %.
        assert_eq!(sdlt(300_000.0, false, false), (5_000.0, false));
        assert_eq!(sdlt(300_000.0, true, false), (0.0, true));
        // 100,000 above 300,000 at 5 %.
        assert_eq!(sdlt(400_000.0, true, false), (5_000.0, true));
        // Above 500,000 no relief: 2,500 + 13,750.
        assert_eq!(sdlt(525_000.0, true, false), (16_250.0, false));
        // 5 points on every band: 5,000 + 15,000.
        assert_eq!(sdlt(300_000.0, false, true), (20_000.0, false));
        assert_eq!(sdlt(30_000.0, false, true), (0.0, false));
    }

    #[test]
    fn the_usa_shows_typed_costs_against_the_named_range() {
        let input = PurchaseInput {
            price: 350_000.0,
            own_funds: 40_000.0,
            other_costs: 9_000.0,
            ..Default::default()
        };
        let report = purchase(&input, Country::Us);
        assert_eq!(report.lines.len(), 1);
        assert_eq!(report.total, 9_000.0);
        assert_eq!(report.typical_low, Some(7_000.0));
        assert_eq!(report.typical_high, Some(17_500.0));
        assert_eq!(report.loan, 319_000.0);
    }
}
