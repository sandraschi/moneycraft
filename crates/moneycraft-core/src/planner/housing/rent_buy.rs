//! Rent or buy over time (slice H6 of `docs/HOUSING_PLAN.md`): the wealth
//! of a renter and of a buyer year by year, in today's money.
//!
//! Both start with the same money. Each month the one who pays less puts
//! the difference aside at the typed return. No forecast: growth, return
//! and inflation are typed, and three cases of value growth stand side by
//! side. No tax on a sale is counted; the rules are named in the notes.
//! Sources: `docs/HOUSING_SOURCES_AT_RENT.md` section 4c,
//! `docs/HOUSING_SOURCES_AT_BUY.md` section 5, `docs/HOUSING_SOURCES_US.md`
//! section 6, `docs/HOUSING_SOURCES_UK.md` section 10.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, clean_rate, Country, Source};
use super::mortgage::payment;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RentBuyInput {
    pub rent_monthly: f64,
    /// Yearly rise of the rent (0.03 is 3 %).
    pub rent_rise: f64,
    pub price: f64,
    pub own_funds: f64,
    /// Side costs of the purchase (topic `purchase`).
    pub side_costs: f64,
    /// Yearly interest rate of the loan.
    pub rate: f64,
    pub loan_years: u32,
    /// Running costs and repair reserve of the owner per month, today.
    pub owner_costs_monthly: f64,
    /// Yearly growth of the home's value.
    pub value_growth: f64,
    /// Yearly return on money put aside, before tax.
    pub return_rate: f64,
    /// Share of the return taken as tax (0.275 is 27.5 %).
    pub tax_on_gains: f64,
    pub inflation: f64,
    pub years: u32,
    /// Share of the value lost when selling (agent, contract).
    pub selling_cost_share: f64,
}

impl Default for RentBuyInput {
    fn default() -> Self {
        Self {
            rent_monthly: 0.0,
            rent_rise: 0.03,
            price: 0.0,
            own_funds: 0.0,
            side_costs: 0.0,
            rate: 0.035,
            loan_years: 25,
            owner_costs_monthly: 0.0,
            value_growth: 0.02,
            return_rate: 0.04,
            tax_on_gains: 0.0,
            inflation: 0.025,
            years: 20,
            selling_cost_share: 0.03,
        }
    }
}

/// Wealth at the end of a year, in today's money.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WealthYear {
    pub year: u32,
    pub renter: f64,
    pub buyer: f64,
}

/// One case of value growth.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GrowthCase {
    /// `lower` (one point less), `typed`, `higher` (one point more).
    pub key: &'static str,
    pub value_growth: f64,
    /// Buyer minus renter at the end, in today's money.
    pub difference_end: f64,
    pub overtake_year: Option<u32>,
}

/// What one point more of an input does to the end difference.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Lever {
    /// `rent_rise`, `value_growth`, `return_rate` or `rate`.
    pub key: &'static str,
    pub change: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RentBuyReport {
    pub loan: f64,
    pub payment_monthly: f64,
    pub years: Vec<WealthYear>,
    /// Buyer minus renter at the end, in today's money.
    pub difference_end: f64,
    /// First year the buyer is at or ahead of the renter.
    pub overtake_year: Option<u32>,
    pub cases: Vec<GrowthCase>,
    pub levers: Vec<Lever>,
    /// The input whose extra point moves the result most.
    pub strongest: Option<&'static str>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

fn round(value: f64) -> f64 {
    value.round()
}

fn simulate(input: &RentBuyInput) -> (f64, f64, Vec<WealthYear>) {
    let price = clean(input.price);
    let own = clean(input.own_funds);
    let need = price + clean(input.side_costs);
    let loan = (need - own).max(0.0);
    let rate = clean_rate(input.rate).max(0.0);
    let months = input.loan_years.clamp(1, 50) * 12;
    let pay = payment(loan, rate, months);
    let net_return = clean_rate(input.return_rate) * (1.0 - clean(input.tax_on_gains).min(1.0));
    let grow = (1.0 + net_return).max(0.0).powf(1.0 / 12.0);
    let inflation = clean_rate(input.inflation);
    let rent_rise = clean_rate(input.rent_rise);
    let value_growth = clean_rate(input.value_growth);
    let selling = clean(input.selling_cost_share).min(1.0);

    let mut balance = loan;
    let mut renter = own;
    let mut buyer = (own - need).max(0.0);
    let mut out = Vec::new();
    for year in 1..=input.years.clamp(1, 60) {
        let past = f64::from(year - 1);
        let rent = clean(input.rent_monthly) * (1.0 + rent_rise).powf(past);
        let costs = clean(input.owner_costs_monthly) * (1.0 + inflation).powf(past);
        for _ in 0..12 {
            renter *= grow;
            buyer *= grow;
            let mut owner_out = costs;
            if balance > 0.005 {
                let interest = balance * rate / 12.0;
                let paid = pay.min(balance + interest);
                balance = (balance + interest - paid).max(0.0);
                owner_out += paid;
            }
            if owner_out > rent {
                renter += owner_out - rent;
            } else {
                buyer += rent - owner_out;
            }
        }
        let value = price * (1.0 + value_growth).powf(f64::from(year));
        let real = (1.0 + inflation).powf(f64::from(year));
        out.push(WealthYear {
            year,
            renter: round(renter / real),
            buyer: round((value * (1.0 - selling) - balance + buyer) / real),
        });
    }
    (loan, pay, out)
}

fn end_difference(years: &[WealthYear]) -> f64 {
    years.last().map_or(0.0, |y| y.buyer - y.renter)
}

fn overtake(years: &[WealthYear]) -> Option<u32> {
    // Without a home there is nothing to overtake with.
    if years.iter().all(|y| y.buyer == 0.0) {
        return None;
    }
    years.iter().find(|y| y.buyer >= y.renter).map(|y| y.year)
}

const METHOD: Step = Step {
    key: "method",
    text: "Both start with the same money. Each month the one who pays less puts the difference aside at the typed return. Wealth is shown in today's money. One return and one growth rate for every year: this is no forecast.",
};

const AT_STEPS: [Step; 2] = [
    Step {
        key: "at_rent_rise",
        text: "Rents in the scope of the Mietrechtsgesetz may rise only on 1 April, by the inflation of the year before; the part above 3 % counts only half. For flats under the rent limits the rise of 1 April 2027 is capped at 2 %. Non-profit housing follows its own law.",
    },
    Step {
        key: "at_sale_tax",
        text: "The gain from selling a home is taxed at 30 % (Immobilienertragsteuer). No tax is due if it was your main residence without a break for at least two years from purchase to sale, or for five of the last ten years. No tax on a sale is counted here.",
    },
];

const US_STEPS: [Step; 1] = [Step {
    key: "us_sale",
    text: "Up to 250,000 USD of gain on a main home is free of tax (500,000 USD on a joint return) if you owned it and lived in it for at least 24 months of the last 5 years. No tax on a sale and no mortgage interest deduction is counted here.",
}];

const UK_STEPS: [Step; 1] = [Step {
    key: "uk_sale",
    text: "No Capital Gains Tax is due on a home that was your only and main home for all the time you owned it (Private Residence Relief). No tax on a sale is counted here.",
}];

const AT_SOURCES: [Source; 2] = [
    Source {
        label: "RIS: Mieten-Wertsicherungsgesetz",
        url: "https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=20013068",
    },
    Source {
        label: "oesterreich.gv.at: Ausnahmen von der Immobilienertragsteuer",
        url: "https://www.oesterreich.gv.at/de/themen/steuern_und_finanzen/immobilienertragsteuer/Seite.2420007",
    },
];
const US_SOURCES: [Source; 1] = [Source {
    label: "IRS Topic no. 701: Sale of your home",
    url: "https://www.irs.gov/taxtopics/tc701",
}];
const UK_SOURCES: [Source; 1] = [Source {
    label: "GOV.UK: Tax when you sell your home",
    url: "https://www.gov.uk/tax-sell-home",
}];

pub fn rent_or_buy(input: &RentBuyInput, country: Country) -> RentBuyReport {
    let (loan, pay, years) = simulate(input);
    let base = end_difference(&years);
    let typed = clean_rate(input.value_growth);
    let cases = [("lower", -0.01), ("typed", 0.0), ("higher", 0.01)]
        .into_iter()
        .map(|(key, shift)| {
            let (_, _, run) = simulate(&RentBuyInput {
                value_growth: typed + shift,
                ..input.clone()
            });
            GrowthCase {
                key,
                value_growth: typed + shift,
                difference_end: end_difference(&run),
                overtake_year: overtake(&run),
            }
        })
        .collect();
    let point = 0.01;
    let shifted = [
        (
            "rent_rise",
            RentBuyInput {
                rent_rise: clean_rate(input.rent_rise) + point,
                ..input.clone()
            },
        ),
        (
            "value_growth",
            RentBuyInput {
                value_growth: typed + point,
                ..input.clone()
            },
        ),
        (
            "return_rate",
            RentBuyInput {
                return_rate: clean_rate(input.return_rate) + point,
                ..input.clone()
            },
        ),
        (
            "rate",
            RentBuyInput {
                rate: clean_rate(input.rate) + point,
                ..input.clone()
            },
        ),
    ];
    let levers: Vec<Lever> = shifted
        .iter()
        .map(|(key, changed)| Lever {
            key,
            change: end_difference(&simulate(changed).2) - base,
        })
        .collect();
    let strongest = levers
        .iter()
        .filter(|lever| lever.change.abs() >= 1.0)
        .max_by(|a, b| a.change.abs().total_cmp(&b.change.abs()))
        .map(|lever| lever.key);
    let (country_steps, sources): (&[Step], &[Source]) = match country {
        Country::At => (&AT_STEPS, &AT_SOURCES),
        Country::Us => (&US_STEPS, &US_SOURCES),
        Country::Uk => (&UK_STEPS, &UK_SOURCES),
    };
    let mut steps = vec![METHOD];
    steps.extend_from_slice(country_steps);
    RentBuyReport {
        loan: round(loan),
        payment_monthly: (pay * 100.0).round() / 100.0,
        difference_end: base,
        overtake_year: overtake(&years),
        years,
        cases,
        levers,
        strongest,
        steps,
        sources: sources.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case() -> RentBuyInput {
        RentBuyInput {
            rent_monthly: 1_200.0,
            price: 350_000.0,
            own_funds: 90_000.0,
            side_costs: 30_000.0,
            owner_costs_monthly: 350.0,
            tax_on_gains: 0.275,
            ..Default::default()
        }
    }

    #[test]
    fn nothing_moves_when_nothing_grows() {
        // No interest, growth, return or inflation; the owner pays 1,000
        // for the loan (240,000 over 20 years) and the renter 1,000 rent.
        let input = RentBuyInput {
            rent_monthly: 1_000.0,
            rent_rise: 0.0,
            price: 300_000.0,
            own_funds: 60_000.0,
            side_costs: 0.0,
            rate: 0.0,
            loan_years: 20,
            owner_costs_monthly: 0.0,
            value_growth: 0.0,
            return_rate: 0.0,
            tax_on_gains: 0.0,
            inflation: 0.0,
            years: 20,
            selling_cost_share: 0.0,
        };
        let report = rent_or_buy(&input, Country::At);
        assert_eq!(report.loan, 240_000.0);
        assert_eq!(report.payment_monthly, 1_000.0);
        let last = report.years.last();
        assert_eq!(last.map(|y| y.renter), Some(60_000.0));
        assert_eq!(last.map(|y| y.buyer), Some(300_000.0));
        // After year one the buyer owns 60,000 + 12,000 of the home.
        assert_eq!(report.years.first().map(|y| y.buyer), Some(72_000.0));
        assert_eq!(report.overtake_year, Some(1));
    }

    #[test]
    fn side_costs_put_the_buyer_behind_at_first() {
        let report = rent_or_buy(&case(), Country::At);
        let first = report.years.first();
        assert!(first.is_some_and(|y| y.buyer < y.renter));
        assert_eq!(report.loan, 290_000.0);
        assert_eq!(report.years.len(), 20);
        assert_eq!(report.steps.len(), 3);
    }

    #[test]
    fn more_value_growth_helps_the_buyer() {
        let report = rent_or_buy(&case(), Country::Us);
        let diff: Vec<f64> = report.cases.iter().map(|c| c.difference_end).collect();
        assert_eq!(diff.len(), 3);
        assert!(diff[0] < diff[1] && diff[1] < diff[2], "{diff:?}");
        assert_eq!(diff[1], report.difference_end);
        let lever = |key: &str| {
            report
                .levers
                .iter()
                .find(|l| l.key == key)
                .map_or(0.0, |l| l.change)
        };
        assert!(lever("value_growth") > 0.0);
        assert!(lever("rent_rise") > 0.0);
        assert!(lever("return_rate") < 0.0);
        assert!(lever("rate") < 0.0);
        assert!(report.strongest.is_some());
    }

    #[test]
    fn empty_input_gives_no_strongest_input() {
        let report = rent_or_buy(&RentBuyInput::default(), Country::Uk);
        assert_eq!(report.difference_end, 0.0);
        assert_eq!(report.strongest, None);
        assert_eq!(report.overtake_year, None);
    }
}
