//! Energy offers (slice H3 of `docs/HOUSING_PLAN.md`): what each offer
//! costs in the first year and from the second, so a welcome bonus does not
//! hide the lasting price, and what a switch saves against today's
//! contract.
//!
//! All prices are typed by the person. The app holds no tariffs: E-Control's
//! tariff data is available on request under its own terms, not as open
//! data (`docs/HOUSING_SOURCES_AT_VIENNA.md` section 7). The one thing taken
//! from the sources is the page to look offers up on.

use serde::{Deserialize, Serialize};

use super::super::{clean, Country, Source};

/// At most this many offers are compared; the first is today's contract.
pub const MAX_OFFERS: usize = 3;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EnergyOffer {
    /// Fixed fee per year (base fee, standing charge, meter fee).
    pub base_fee_year: f64,
    /// Price per kWh, taxes and grid fees included.
    pub price_kwh: f64,
    /// One-off bonus or discount in the first year.
    pub bonus_first_year: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EnergyInput {
    /// Use per year in kWh, from the last bill.
    pub use_kwh_year: f64,
    /// The first offer is today's contract; up to two more are compared.
    pub offers: Vec<EnergyOffer>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OfferCost {
    /// 1 is today's contract.
    pub offer: u32,
    pub first_year: f64,
    pub later_year: f64,
    pub later_monthly: f64,
    /// What it saves against today's contract; negative: it costs more.
    pub saving_first_year: f64,
    pub saving_later_year: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EnergyReport {
    pub offers: Vec<OfferCost>,
    /// The offer that costs least from the second year. `None` without use
    /// or offers.
    pub cheapest_later: Option<u32>,
    pub cheapest_first_year: Option<u32>,
    /// The offer that looks cheapest in year one is not the cheapest after.
    pub bonus_hides_price: bool,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// An offer without any price counts as not filled in.
fn filled(offer: &EnergyOffer) -> bool {
    clean(offer.base_fee_year) > 0.0 || clean(offer.price_kwh) > 0.0
}

fn cheapest(costs: &[OfferCost], by: impl Fn(&OfferCost) -> f64) -> Option<u32> {
    costs
        .iter()
        .min_by(|a, b| by(a).total_cmp(&by(b)))
        .map(|cost| cost.offer)
}

pub fn energy(input: &EnergyInput) -> EnergyReport {
    let kwh = clean(input.use_kwh_year);
    let mut offers: Vec<OfferCost> = Vec::new();
    for (index, offer) in input.offers.iter().take(MAX_OFFERS).enumerate() {
        if !filled(offer) {
            continue;
        }
        let later = clean(offer.base_fee_year) + kwh * clean(offer.price_kwh);
        let first = (later - clean(offer.bonus_first_year)).max(0.0);
        offers.push(OfferCost {
            offer: index as u32 + 1,
            first_year: cents(first),
            later_year: cents(later),
            later_monthly: cents(later / 12.0),
            saving_first_year: 0.0,
            saving_later_year: 0.0,
        });
    }
    // Savings only when today's contract, the first offer, is filled in.
    if let Some(today) = offers.first().filter(|cost| cost.offer == 1).cloned() {
        for cost in &mut offers {
            cost.saving_first_year = cents(today.later_year - cost.first_year);
            cost.saving_later_year = cents(today.later_year - cost.later_year);
        }
        if let Some(first) = offers.first_mut() {
            first.saving_first_year = 0.0;
        }
    }
    let known = kwh > 0.0 && !offers.is_empty();
    let cheapest_later = known
        .then(|| cheapest(&offers, |cost| cost.later_year))
        .flatten();
    let cheapest_first_year = known
        .then(|| cheapest(&offers, |cost| cost.first_year))
        .flatten();
    EnergyReport {
        bonus_hides_price: cheapest_later != cheapest_first_year,
        offers,
        cheapest_later,
        cheapest_first_year,
    }
}

/// Where to look offers or prices up, per country.
pub fn energy_link(country: Country) -> Source {
    match country {
        Country::At => Source {
            label: "E-Control: Tarifkalkulator",
            url:
                "https://www.e-control.at/konsumenten/service-und-beratung/toolbox/tarifkalkulator",
        },
        Country::Uk => Source {
            label: "Ofgem: Energy price cap explained",
            url: "https://www.ofgem.gov.uk/energy-price-cap",
        },
        Country::Us => Source {
            label: "EIA: Electric Power Monthly, Table 5.6.A, by state",
            url: "https://www.eia.gov/electricity/monthly/epm_table_grapher.php?t=epmt_5_6_a",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn offer(base: f64, price: f64, bonus: f64) -> EnergyOffer {
        EnergyOffer {
            base_fee_year: base,
            price_kwh: price,
            bonus_first_year: bonus,
        }
    }

    #[test]
    fn a_bonus_lowers_the_first_year_only() {
        let input = EnergyInput {
            use_kwh_year: 3_000.0,
            offers: vec![offer(60.0, 0.30, 0.0), offer(48.0, 0.25, 100.0)],
        };
        let report = energy(&input);
        // Today: 60 + 900 = 960. Offer 2: 48 + 750 = 798, 698 in year one.
        assert_eq!(report.offers[0].later_year, 960.0);
        assert_eq!(report.offers[0].later_monthly, 80.0);
        assert_eq!(report.offers[1].first_year, 698.0);
        assert_eq!(report.offers[1].later_year, 798.0);
        assert_eq!(report.offers[1].saving_first_year, 262.0);
        assert_eq!(report.offers[1].saving_later_year, 162.0);
        assert_eq!(report.cheapest_later, Some(2));
        assert!(!report.bonus_hides_price);
    }

    #[test]
    fn a_large_bonus_can_hide_the_dearer_price() {
        let input = EnergyInput {
            use_kwh_year: 3_000.0,
            offers: vec![
                offer(60.0, 0.30, 0.0),
                offer(48.0, 0.25, 0.0),
                offer(60.0, 0.32, 300.0),
            ],
        };
        let report = energy(&input);
        // Offer 3: 1,020 a year, 720 in year one; offer 2: 798 in both.
        assert_eq!(report.cheapest_first_year, Some(3));
        assert_eq!(report.cheapest_later, Some(2));
        assert!(report.bonus_hides_price);
        assert_eq!(report.offers[2].saving_later_year, -60.0);
    }

    #[test]
    fn empty_offers_are_left_out_and_nothing_is_named_without_use() {
        let input = EnergyInput {
            use_kwh_year: 0.0,
            offers: vec![EnergyOffer::default(), offer(48.0, 0.25, 0.0)],
        };
        let report = energy(&input);
        assert_eq!(report.offers.len(), 1);
        assert_eq!(report.offers[0].offer, 2);
        // Without today's contract there is nothing to save against.
        assert_eq!(report.offers[0].saving_later_year, 0.0);
        assert_eq!(report.cheapest_later, None);
        assert!(!report.bonus_hides_price);
    }
}
