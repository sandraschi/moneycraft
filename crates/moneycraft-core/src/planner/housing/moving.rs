//! Moving out and sharing (slice H2 of `docs/HOUSING_PLAN.md`): the cash a
//! move needs on day one, how long saving for it takes, and a split of rent
//! by room size and of bills by head.
//!
//! The only country rules used are for the deposit: what is usual in
//! Austria and the legal cap in England. Sources:
//! `docs/HOUSING_SOURCES_AT_RENT.md` sections 2 and 3,
//! `docs/HOUSING_SOURCES_UK.md` section 5, `docs/HOUSING_SOURCES_US.md`
//! section 11.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, Country, Source};

/// Austria: deposit that is usual, in gross monthly rents (ministry page).
const AT_USUAL_DEPOSIT_RENTS: f64 = 3.0;
/// England: deposit cap in weeks of rent, below and from 50,000 a year.
const UK_CAP_WEEKS: f64 = 5.0;
const UK_CAP_WEEKS_HIGH: f64 = 6.0;
const UK_HIGH_RENT_YEAR: f64 = 50_000.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MovingInput {
    /// Rent of the whole new home per month.
    pub rent_monthly: f64,
    /// Bills of the whole new home per month: energy, internet, insurance.
    pub bills_monthly: f64,
    /// People who will live there, you included.
    pub people: u32,
    /// Room sizes in square metres, yours first. Empty: equal shares.
    pub room_sizes: Vec<f64>,
    /// Your part of the deposit. 0: the usual or highest amount for the
    /// country, where one was read.
    pub deposit: f64,
    pub agent_fee: f64,
    pub furnishing: f64,
    pub moving_costs: f64,
    /// Months in which the old home is still paid as well.
    pub overlap_months: f64,
    /// What you pay for housing per month today.
    pub cost_today_monthly: f64,
    /// Money already set aside for the move.
    pub saved: f64,
    /// What you can put aside per month.
    pub saving_monthly: f64,
}

impl Default for MovingInput {
    fn default() -> Self {
        Self {
            rent_monthly: 0.0,
            bills_monthly: 0.0,
            people: 1,
            room_sizes: Vec::new(),
            deposit: 0.0,
            agent_fee: 0.0,
            furnishing: 0.0,
            moving_costs: 0.0,
            overlap_months: 0.0,
            cost_today_monthly: 0.0,
            saved: 0.0,
            saving_monthly: 0.0,
        }
    }
}

/// One person's part of the monthly cost.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Share {
    /// 1 is you.
    pub person: u32,
    pub rent: f64,
    pub bills: f64,
    pub total: f64,
}

/// Where the deposit figure comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DepositBasis {
    /// The person typed it.
    Own,
    /// Austria: three gross monthly rents are usual.
    AtUsual,
    /// England: the legal cap of five or six weeks of rent.
    UkCap,
    /// No figure: the person typed none and the country has no rule read.
    None,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MovingReport {
    pub shares: Vec<Share>,
    /// Your rent and bills per month after the move.
    pub my_monthly: f64,
    /// That minus what you pay today.
    pub change_monthly: f64,
    pub deposit_used: f64,
    pub deposit_basis: DepositBasis,
    /// England: the typed deposit is above the legal cap.
    pub deposit_above_cap: bool,
    /// Austria: a fee was typed although the tenant usually owes none.
    pub agent_fee_to_check: bool,
    pub overlap_cost: f64,
    pub cash_day_one: f64,
    pub still_missing: f64,
    /// Months of saving until the cash is there. `None`: nothing missing,
    /// or no monthly saving given.
    pub months_to_save: Option<f64>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Rent by room size, bills by head. Without usable room sizes for every
/// person the rent is split by head too.
fn shares(rent: f64, bills: f64, people: u32, rooms: &[f64]) -> Vec<Share> {
    let people = people.max(1);
    let sizes: Vec<f64> = rooms.iter().map(|size| clean(*size)).collect();
    let by_size = sizes.len() == people as usize && sizes.iter().all(|size| *size > 0.0);
    let area: f64 = sizes.iter().sum();
    let head = 1.0 / f64::from(people);
    (0..people)
        .map(|index| {
            let part = if by_size {
                sizes[index as usize] / area
            } else {
                head
            };
            let rent = cents(rent * part);
            let bills = cents(bills * head);
            Share {
                person: index + 1,
                rent,
                bills,
                total: cents(rent + bills),
            }
        })
        .collect()
}

const AT_STEPS: [Step; 3] = [
    Step {
        key: "at_deposit",
        text: "The deposit (Kaution) is a matter of agreement: the law names no maximum, 3 gross monthly rents are usual and up to 6 would be allowed. The landlord must keep cash in an interest-bearing savings book and return it with the interest without delay when the lease ends, minus justified claims.",
    },
    Step {
        key: "at_agent",
        text: "Since 1 July 2023 the party who first ordered the estate agent pays the commission. If the landlord ordered the agent or the flat was advertised with the landlord's consent, you owe nothing, and an agreement that makes you pay anyway is void.",
    },
    Step {
        key: "at_support",
        text: "Studienbeihilfe and Wohnbeihilfe are not worked out here. The Support tab lists what you may be able to claim.",
    },
];

const UK_STEPS: [Step; 3] = [
    Step {
        key: "uk_deposit",
        text: "In England the deposit is capped at 5 weeks' rent, or 6 weeks when the yearly rent is 50,000 or more. A holding deposit may be at most 1 week's rent, and most letting fees are banned (tenancies from 1 June 2019).",
    },
    Step {
        key: "uk_scheme",
        text: "The landlord must put the deposit in a government-approved tenancy deposit scheme. You get it back within 10 days of both sides agreeing the amount.",
    },
    Step {
        key: "uk_nations",
        text: "Scotland, Wales and Northern Ireland have their own rules; they were not read for this card.",
    },
];

const US_STEPS: [Step; 1] = [Step {
    key: "us_deposit",
    text: "Security deposit rules are generally state law; no federal limit for private rentals was found. Type the deposit you are asked for and check your state's rule.",
}];

const AT_SOURCES: [Source; 2] = [
    Source {
        label: "oesterreich.gv.at: Kaution",
        url: "https://www.oesterreich.gv.at/de/themen/bauen_und_wohnen/wohnen/3/1/Seite.210221",
    },
    Source {
        label: "oesterreich.gv.at: Provision",
        url: "https://www.oesterreich.gv.at/de/themen/bauen_und_wohnen/wohnen/3/1/Seite.210222",
    },
];

const UK_SOURCES: [Source; 2] = [
    Source {
        label: "GOV.UK: Tenant Fees Act 2019, guidance for tenants",
        url: "https://www.gov.uk/guidance/tenant-fees-act-2019-guidance-for-tenants",
    },
    Source {
        label: "GOV.UK: Tenancy deposit protection",
        url: "https://www.gov.uk/tenancy-deposit-protection",
    },
];

const US_SOURCES: [Source; 1] = [Source {
    label: "HUD: HCV Guidebook, Housing Search and Leasing (June 2025)",
    url: "https://www.hud.gov/sites/default/files/PIH/documents/HCV-Guidebook_Housing-Search-and-Leasing-Chapter_June-2025.pdf",
}];

pub fn moving(input: &MovingInput, country: Country) -> MovingReport {
    let rent = clean(input.rent_monthly);
    let bills = clean(input.bills_monthly);
    let shares = shares(rent, bills, input.people, &input.room_sizes);
    let mine = shares.first().cloned().unwrap_or(Share {
        person: 1,
        rent: 0.0,
        bills: 0.0,
        total: 0.0,
    });

    // England: the cap follows the rent of the whole tenancy.
    let uk_weeks = if rent * 12.0 >= UK_HIGH_RENT_YEAR {
        UK_CAP_WEEKS_HIGH
    } else {
        UK_CAP_WEEKS
    };
    let uk_cap = mine.rent * 12.0 / 52.0 * uk_weeks;
    let typed = clean(input.deposit);
    let (deposit, basis) = match (typed > 0.0, country) {
        (true, _) => (typed, DepositBasis::Own),
        (false, Country::At) if mine.total > 0.0 => {
            (mine.total * AT_USUAL_DEPOSIT_RENTS, DepositBasis::AtUsual)
        }
        (false, Country::Uk) if mine.rent > 0.0 => (uk_cap, DepositBasis::UkCap),
        _ => (0.0, DepositBasis::None),
    };

    let fee = clean(input.agent_fee);
    let overlap = clean(input.overlap_months) * clean(input.cost_today_monthly);
    let cash = deposit + fee + clean(input.furnishing) + clean(input.moving_costs) + overlap;
    let missing = (cash - clean(input.saved)).max(0.0);
    let saving = clean(input.saving_monthly);
    let months = (missing > 0.0 && saving > 0.0).then(|| (missing / saving * 10.0).ceil() / 10.0);

    let (steps, sources): (&[Step], &[Source]) = match country {
        Country::At => (&AT_STEPS, &AT_SOURCES),
        Country::Uk => (&UK_STEPS, &UK_SOURCES),
        Country::Us => (&US_STEPS, &US_SOURCES),
    };
    MovingReport {
        my_monthly: mine.total,
        change_monthly: cents(mine.total - clean(input.cost_today_monthly)),
        deposit_used: cents(deposit),
        deposit_basis: basis,
        deposit_above_cap: country == Country::Uk && mine.rent > 0.0 && typed > uk_cap + 0.005,
        agent_fee_to_check: country == Country::At && fee > 0.0,
        overlap_cost: cents(overlap),
        cash_day_one: cents(cash),
        still_missing: cents(missing),
        months_to_save: months,
        shares,
        steps: steps.to_vec(),
        sources: sources.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat() -> MovingInput {
        MovingInput {
            rent_monthly: 1_200.0,
            bills_monthly: 180.0,
            people: 3,
            room_sizes: vec![20.0, 15.0, 15.0],
            furnishing: 800.0,
            moving_costs: 200.0,
            saved: 1_000.0,
            saving_monthly: 300.0,
            ..Default::default()
        }
    }

    #[test]
    fn rent_follows_room_size_and_bills_go_by_head() {
        let report = moving(&flat(), Country::Us);
        // 20 of 50 square metres: 480 rent; a third of 180: 60 bills.
        assert_eq!(report.shares.len(), 3);
        assert_eq!(report.shares[0].rent, 480.0);
        assert_eq!(report.shares[1].rent, 360.0);
        assert_eq!(report.shares[0].bills, 60.0);
        assert_eq!(report.my_monthly, 540.0);
        // The USA has no deposit rule: none is assumed.
        assert_eq!(report.deposit_basis, DepositBasis::None);
        assert_eq!(report.cash_day_one, 1_000.0);
        assert_eq!(report.months_to_save, None);
    }

    #[test]
    fn room_sizes_that_do_not_match_the_people_give_equal_shares() {
        let input = MovingInput {
            room_sizes: vec![20.0, 15.0],
            ..flat()
        };
        let report = moving(&input, Country::Us);
        assert_eq!(report.shares[0].rent, 400.0);
        assert_eq!(report.shares[2].rent, 400.0);
    }

    #[test]
    fn austria_assumes_three_gross_rents_and_flags_an_agent_fee() {
        let report = moving(&flat(), Country::At);
        // 3 x 540 = 1,620; plus 800 and 200; 1,000 saved; 300 a month.
        assert_eq!(report.deposit_basis, DepositBasis::AtUsual);
        assert_eq!(report.deposit_used, 1_620.0);
        assert_eq!(report.cash_day_one, 2_620.0);
        assert_eq!(report.still_missing, 1_620.0);
        assert_eq!(report.months_to_save, Some(5.4));
        assert!(!report.agent_fee_to_check);
        let with_fee = MovingInput {
            agent_fee: 500.0,
            ..flat()
        };
        assert!(moving(&with_fee, Country::At).agent_fee_to_check);
    }

    #[test]
    fn england_caps_the_deposit_at_five_weeks_of_rent() {
        let report = moving(&flat(), Country::Uk);
        // 480 x 12 / 52 x 5 = 553.85.
        assert_eq!(report.deposit_basis, DepositBasis::UkCap);
        assert_eq!(report.deposit_used, 553.85);
        assert!(!report.deposit_above_cap);
        let high = MovingInput {
            deposit: 900.0,
            ..flat()
        };
        assert!(moving(&high, Country::Uk).deposit_above_cap);
    }

    #[test]
    fn overlap_months_cost_the_old_home_again() {
        let input = MovingInput {
            overlap_months: 1.5,
            cost_today_monthly: 600.0,
            deposit: 1_000.0,
            ..flat()
        };
        let report = moving(&input, Country::Us);
        assert_eq!(report.overlap_cost, 900.0);
        assert_eq!(report.cash_day_one, 2_900.0);
        assert_eq!(report.change_monthly, -60.0);
    }
}
