//! United Kingdom, London first (slice H10 of `docs/HOUSING_PLAN.md`): the
//! costs a home there carries that the other countries do not have.
//!
//! Council Tax (typed, or the 2026/27 charge of one London borough,
//! Wandsworth, by band), leasehold service charge and ground rent, energy
//! at the Ofgem price cap, the Lifetime ISA bonus and a shared ownership
//! home. Stamp Duty Land Tax is in `purchase`. Social housing rules are set
//! by each council: links only. Scotland, Wales and Northern Ireland are
//! not built. Source: `docs/HOUSING_SOURCES_UK.md` sections 2, 3, 7 and 8.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, clean_rate, Source};
use super::mortgage::payment;

pub const UK_HOME_YEARS: [u16; 2] = [2026, 2027];

/// Wandsworth, annual charge for 2026/27, bands A to H.
const WANDSWORTH_2026_27: [f64; 8] = [
    680.23, 793.60, 906.98, 1_020.35, 1_247.10, 1_473.84, 1_700.58, 2_040.70,
];
const SINGLE_ADULT_DISCOUNT: f64 = 0.25;
const LISA_LIMIT: f64 = 4_000.0;
const LISA_BONUS: f64 = 0.25;
const LISA_PRICE_CAP: f64 = 450_000.0;

/// The Ofgem cap, Direct Debit, average for Great Britain.
struct Cap {
    period: &'static str,
    electricity_pence: f64,
    electricity_standing: f64,
    gas_pence: f64,
    gas_standing: f64,
}

/// The cap period used for a plan year: the last of 2026, the first of 2027.
fn cap(year: u16) -> Option<Cap> {
    match year {
        2026 => Some(Cap {
            period: "1 October to 31 December 2026",
            electricity_pence: 26.32,
            electricity_standing: 54.83,
            gas_pence: 7.97,
            gas_standing: 29.68,
        }),
        2027 => Some(Cap {
            period: "1 January to 31 March 2027",
            electricity_pence: 32.69,
            electricity_standing: 54.77,
            gas_pence: 10.96,
            gas_standing: 29.65,
        }),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UkHomeInput {
    /// Council Tax of your home per year, from the council's page. 0: use `band`.
    pub council_tax_year: f64,
    /// Band A to H, for the Wandsworth worked case.
    pub band: String,
    /// One adult in the home: 25 % off.
    pub single_adult: bool,
    pub service_charge_year: f64,
    pub ground_rent_year: f64,
    pub electricity_kwh: f64,
    pub gas_kwh: f64,
    /// Paid into a Lifetime ISA per year.
    pub lisa_saving_year: f64,
    /// Shared ownership: full price of the home. 0: not looked at.
    pub shared_full_price: f64,
    /// Share you buy (0.25 to 0.75 as a rule).
    pub shared_share: f64,
    /// Deposit as a share of the part you buy.
    pub shared_deposit_share: f64,
    /// Rent on the part you do not own, per month.
    pub shared_rent_monthly: f64,
    pub rate: f64,
    pub loan_years: u32,
}

impl Default for UkHomeInput {
    fn default() -> Self {
        Self {
            council_tax_year: 0.0,
            band: String::new(),
            single_adult: false,
            service_charge_year: 0.0,
            ground_rent_year: 0.0,
            electricity_kwh: 0.0,
            gas_kwh: 0.0,
            lisa_saving_year: 0.0,
            shared_full_price: 0.0,
            shared_share: 0.25,
            shared_deposit_share: 0.10,
            shared_rent_monthly: 0.0,
            rate: 0.045,
            loan_years: 25,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SharedOwnership {
    pub share_price: f64,
    pub deposit: f64,
    pub loan: f64,
    pub payment_monthly: f64,
    /// Loan payment, rent on the rest and service charge.
    pub monthly: f64,
    /// The share is in the usual range of 25 % to 75 %.
    pub usual_share: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UkHomeReport {
    pub tax_year: u16,
    /// After the single adult discount.
    pub council_tax_year: f64,
    /// `typed`, `wandsworth` (from the band) or `none`.
    pub council_tax_basis: &'static str,
    pub leasehold_year: f64,
    pub cap_period: &'static str,
    pub electricity_year: f64,
    pub gas_year: f64,
    pub energy_year: f64,
    /// Council Tax, leasehold costs and energy.
    pub monthly: f64,
    pub lisa_bonus_year: f64,
    /// A Lifetime ISA cannot be used for this price.
    pub lisa_price_too_high: bool,
    pub shared: Option<SharedOwnership>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

const STEPS: [Step; 6] = [
    Step {
        key: "council_tax",
        text: "Council Tax is set by each council for each band; the band comes from the home's value on 1 April 1991. Type the yearly figure from your council's page. Without one, the 2026/27 charge of Wandsworth for the band is used as a worked case; it is the lowest in England, so most bills are higher. One adult in the home gets 25 % off.",
    },
    Step {
        key: "cap",
        text: "Energy is worked out at the Ofgem price cap for Direct Debit, the average for England, Scotland and Wales: unit rate times your use plus the daily standing charge. Ofgem sets the cap every 3 months, so a year at one period's prices is an estimate. A fixed tariff can be cheaper.",
    },
    Step {
        key: "leasehold",
        text: "A leasehold flat carries a service charge and often a ground rent. Both are in the lease and the yearly budget of the building; type them. Ask for the last three years of service charge accounts before you buy.",
    },
    Step {
        key: "lisa",
        text: "A Lifetime ISA takes up to 4,000 GBP a year until you are 50 and adds 25 %, at most 1,000 GBP a year. You must open it before you are 40. For a first home it can be used from 12 months after the first payment and only up to a price of 450,000 GBP; other withdrawals cost 25 %.",
    },
    Step {
        key: "shared",
        text: "With shared ownership you buy a share, usually between 25 % and 75 %, and pay rent on the rest. The deposit is usually 5 % to 10 % of the share. Buying more shares later lowers the rent.",
    },
    Step {
        key: "social",
        text: "Council housing: you apply through your local council, each council has its own rules and a points or banding system, and a waiting list is usual with no guarantee of a home. No checklist is built here. Scotland, Wales and Northern Ireland are not built.",
    },
];

const SOURCES: [Source; 6] = [
    Source {
        label: "GOV.UK: Council Tax, who has to pay",
        url: "https://www.gov.uk/council-tax/who-has-to-pay",
    },
    Source {
        label: "Wandsworth Council: Council Tax bands and charges",
        url: "https://www.wandsworth.gov.uk/council-tax/council-tax-bands-and-charges/",
    },
    Source {
        label: "Ofgem: Energy price cap unit rates and standing charges",
        url: "https://www.ofgem.gov.uk/information-consumers/energy-advice-households/get-energy-price-cap-standing-charges-and-unit-rates-region",
    },
    Source {
        label: "GOV.UK: Lifetime ISA",
        url: "https://www.gov.uk/lifetime-isa",
    },
    Source {
        label: "GOV.UK: Shared ownership homes",
        url: "https://www.gov.uk/shared-ownership-scheme",
    },
    Source {
        label: "GOV.UK: Council housing",
        url: "https://www.gov.uk/council-housing",
    },
];

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// The Wandsworth charge for a band letter, A to H.
pub fn wandsworth_charge(band: &str) -> Option<f64> {
    let letter = band.trim().chars().next()?.to_ascii_uppercase();
    let index = (letter as u32).checked_sub('A' as u32)? as usize;
    WANDSWORTH_2026_27.get(index).copied()
}

pub fn uk_home(input: &UkHomeInput, year: u16) -> Option<UkHomeReport> {
    let cap = cap(year)?;
    let typed = clean(input.council_tax_year);
    let (full, basis) = if typed > 0.0 {
        (typed, "typed")
    } else if let Some(charge) = wandsworth_charge(&input.band) {
        (charge, "wandsworth")
    } else {
        (0.0, "none")
    };
    let council = if input.single_adult {
        full * (1.0 - SINGLE_ADULT_DISCOUNT)
    } else {
        full
    };
    let leasehold = clean(input.service_charge_year) + clean(input.ground_rent_year);
    let fuel = |kwh: f64, pence: f64, standing: f64| {
        if kwh > 0.0 {
            (kwh * pence + standing * 365.0) / 100.0
        } else {
            0.0
        }
    };
    let electricity = fuel(
        clean(input.electricity_kwh),
        cap.electricity_pence,
        cap.electricity_standing,
    );
    let gas = fuel(clean(input.gas_kwh), cap.gas_pence, cap.gas_standing);

    let price = clean(input.shared_full_price);
    let shared = (price > 0.0).then(|| {
        let share = clean(input.shared_share).clamp(0.0, 1.0);
        let share_price = price * share;
        let deposit = share_price * clean(input.shared_deposit_share).min(1.0);
        let loan = share_price - deposit;
        let pay = payment(
            loan,
            clean_rate(input.rate).max(0.0),
            input.loan_years.clamp(1, 50) * 12,
        );
        SharedOwnership {
            share_price: cents(share_price),
            deposit: cents(deposit),
            loan: cents(loan),
            payment_monthly: cents(pay),
            monthly: cents(
                pay + clean(input.shared_rent_monthly) + clean(input.service_charge_year) / 12.0,
            ),
            usual_share: (0.25..=0.75).contains(&share),
        }
    });
    Some(UkHomeReport {
        tax_year: year,
        council_tax_year: cents(council),
        council_tax_basis: basis,
        leasehold_year: cents(leasehold),
        cap_period: cap.period,
        electricity_year: cents(electricity),
        gas_year: cents(gas),
        energy_year: cents(electricity + gas),
        monthly: cents((council + leasehold + electricity + gas) / 12.0),
        lisa_bonus_year: cents(clean(input.lisa_saving_year).min(LISA_LIMIT) * LISA_BONUS),
        lisa_price_too_high: price > LISA_PRICE_CAP,
        shared,
        steps: STEPS.to_vec(),
        sources: SOURCES.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typical_use_at_the_cap_matches_the_published_yearly_figure() {
        // Ofgem: 2,500 kWh electricity and 9,500 kWh gas come to 1,723 GBP
        // (October to December 2026) and 2,166 GBP (January to March 2027).
        let input = UkHomeInput {
            electricity_kwh: 2_500.0,
            gas_kwh: 9_500.0,
            ..Default::default()
        };
        let y26 = uk_home(&input, 2026).map_or(0.0, |r| r.energy_year);
        let y27 = uk_home(&input, 2027).map_or(0.0, |r| r.energy_year);
        assert!((y26 - 1_723.0).abs() < 2.0, "{y26}");
        assert!((y27 - 2_166.0).abs() < 2.0, "{y27}");
        assert!(uk_home(&input, 2025).is_none());
    }

    #[test]
    fn council_tax_is_typed_or_the_wandsworth_band() {
        assert_eq!(wandsworth_charge("d"), Some(1_020.35));
        assert_eq!(wandsworth_charge(" H"), Some(2_040.70));
        assert_eq!(wandsworth_charge("K"), None);
        assert_eq!(wandsworth_charge(""), None);
        let band = UkHomeInput {
            band: "D".to_string(),
            single_adult: true,
            ..Default::default()
        };
        let report = uk_home(&band, 2026);
        assert_eq!(
            report.as_ref().map(|r| r.council_tax_basis),
            Some("wandsworth")
        );
        assert_eq!(report.as_ref().map(|r| r.council_tax_year), Some(765.26));
        let typed = UkHomeInput {
            council_tax_year: 2_068.0,
            ..band
        };
        let report = uk_home(&typed, 2026);
        assert_eq!(report.as_ref().map(|r| r.council_tax_basis), Some("typed"));
        assert_eq!(report.as_ref().map(|r| r.council_tax_year), Some(1_551.0));
        let none = uk_home(&UkHomeInput::default(), 2026);
        assert_eq!(none.as_ref().map(|r| r.council_tax_basis), Some("none"));
        assert_eq!(none.as_ref().map(|r| r.monthly), Some(0.0));
    }

    #[test]
    fn the_lifetime_isa_bonus_stops_at_a_thousand() {
        let input = UkHomeInput {
            lisa_saving_year: 6_000.0,
            shared_full_price: 500_000.0,
            ..Default::default()
        };
        let report = uk_home(&input, 2027);
        assert_eq!(report.as_ref().map(|r| r.lisa_bonus_year), Some(1_000.0));
        assert_eq!(report.as_ref().map(|r| r.lisa_price_too_high), Some(true));
        let small = UkHomeInput {
            lisa_saving_year: 2_000.0,
            ..Default::default()
        };
        assert_eq!(
            uk_home(&small, 2027).map(|r| r.lisa_bonus_year),
            Some(500.0)
        );
    }

    #[test]
    fn shared_ownership_adds_loan_rent_and_service_charge() {
        let input = UkHomeInput {
            shared_full_price: 400_000.0,
            shared_share: 0.40,
            shared_deposit_share: 0.10,
            shared_rent_monthly: 550.0,
            service_charge_year: 1_800.0,
            rate: 0.0,
            loan_years: 25,
            ..Default::default()
        };
        let shared = uk_home(&input, 2026).and_then(|r| r.shared);
        assert_eq!(shared.as_ref().map(|s| s.share_price), Some(160_000.0));
        assert_eq!(shared.as_ref().map(|s| s.deposit), Some(16_000.0));
        assert_eq!(shared.as_ref().map(|s| s.loan), Some(144_000.0));
        assert_eq!(shared.as_ref().map(|s| s.payment_monthly), Some(480.0));
        assert_eq!(shared.as_ref().map(|s| s.monthly), Some(1_180.0));
        assert_eq!(shared.map(|s| s.usual_share), Some(true));
    }
}
