//! New-build flat and house project (slice H8 of `docs/HOUSING_PLAN.md`):
//! the cash due at each stage, the months with two housing costs, the
//! total with a reserve and the monthly cost after moving in.
//!
//! For a flat bought before completion in Austria the stages follow the
//! payment plans of the Bautraegervertragsgesetz (section 10). Everything
//! else is typed: no building cost per square metre, no subsidies. Source:
//! `docs/HOUSING_SOURCES_AT_BUY.md` section 6.

use serde::{Deserialize, Serialize};

use super::super::job_loss::Step;
use super::super::{clean, clean_rate, Country, Source};
use super::mortgage::payment;

/// The most that may fall due at each stage: Ratenplan A and Ratenplan B.
const STAGES: [(&str, &str, f64, f64); 7] = [
    ("start", "Start of building", 0.15, 0.10),
    ("shell", "Shell and roof finished", 0.35, 0.30),
    ("installations", "Rough installations finished", 0.20, 0.20),
    ("facade", "Facade and windows finished", 0.12, 0.12),
    ("ready", "Ready to move in", 0.12, 0.17),
    ("complete", "Whole complex finished", 0.04, 0.09),
    ("rest", "Three years after handover", 0.02, 0.02),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ProjectInput {
    /// Price of a flat bought before completion. 0: a house is built.
    pub flat_price: f64,
    /// Payment plan of the contract: "a" or "b".
    pub payment_plan: String,
    pub land_price: f64,
    pub building_budget: f64,
    /// Reserve for overrun as a share of the building budget.
    pub reserve_share: f64,
    /// Purchase side costs, connection and development charges.
    pub side_costs: f64,
    pub own_funds: f64,
    pub months_until_move_in: u32,
    /// Rent paid until moving in, per month.
    pub rent_monthly: f64,
    pub rate: f64,
    pub loan_years: u32,
    /// Running costs after moving in, per month.
    pub running_costs_monthly: f64,
    /// Extra commute after moving in, per month.
    pub commute_monthly: f64,
}

impl Default for ProjectInput {
    fn default() -> Self {
        Self {
            flat_price: 0.0,
            payment_plan: "b".to_string(),
            land_price: 0.0,
            building_budget: 0.0,
            reserve_share: 0.10,
            side_costs: 0.0,
            own_funds: 0.0,
            months_until_move_in: 18,
            rent_monthly: 0.0,
            rate: 0.035,
            loan_years: 25,
            running_costs_monthly: 0.0,
            commute_monthly: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Stage {
    pub key: &'static str,
    pub label: &'static str,
    pub share: f64,
    /// The most that may fall due at this stage.
    pub amount: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProjectReport {
    /// `flat` or `house`.
    pub kind: &'static str,
    /// Legal payment stages; empty for a house and outside Austria.
    pub stages: Vec<Stage>,
    pub reserve: f64,
    /// Price or land and building, with reserve and side costs.
    pub total: f64,
    pub loan: f64,
    pub own_funds_used: f64,
    /// Rent paid while the home is built.
    pub rent_until_move_in: f64,
    /// Interest while building, the loan drawn evenly over the months.
    pub interest_while_building: f64,
    pub double_cost: f64,
    pub payment_monthly: f64,
    /// Loan payment, running costs and commute.
    pub monthly_after: f64,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

const PLAN_STEP: Step = Step {
    key: "at_plan",
    text: "For a flat bought before completion the law names the most that may fall due at each building stage (Ratenplan A or B, set in the contract). At least 2 % is kept back for three years after handover unless the developer gives a guarantee. Payments are due only when the stage is reached.",
};
const TYPED_STEP: Step = Step {
    key: "typed",
    text: "Budget, reserve, side costs and charges are your figures; no building cost per square metre and no subsidy is worked out. Interest while building assumes the loan is drawn evenly over the months until you move in.",
};
const HOUSE_STEP: Step = Step {
    key: "house",
    text: "Connection and development charges are set by the municipality: ask for them before you buy the plot and type them into the side costs. Housing subsidies of the provinces are not built here.",
};

const AT_SOURCES: [Source; 1] = [Source {
    label: "RIS: Bautraegervertragsgesetz",
    url:
        "https://www.ris.bka.gv.at/GeltendeFassung.wxe?Abfrage=Bundesnormen&Gesetzesnummer=10003474",
}];

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

pub fn project(input: &ProjectInput, country: Country) -> ProjectReport {
    let flat = clean(input.flat_price);
    let is_flat = flat > 0.0;
    let reserve = if is_flat {
        0.0
    } else {
        clean(input.building_budget) * clean(input.reserve_share).min(1.0)
    };
    let base = if is_flat {
        flat
    } else {
        clean(input.land_price) + clean(input.building_budget) + reserve
    };
    let total = base + clean(input.side_costs);
    let own = clean(input.own_funds).min(total);
    let loan = total - own;
    let rate = clean_rate(input.rate).max(0.0);
    let months = input.months_until_move_in.min(120);
    let rent = clean(input.rent_monthly) * f64::from(months);
    let interest = loan * rate * f64::from(months) / 12.0 / 2.0;
    let pay = payment(loan, rate, input.loan_years.clamp(1, 50) * 12);

    let plan_b = !input.payment_plan.trim().eq_ignore_ascii_case("a");
    let stages = if is_flat && country == Country::At {
        STAGES
            .iter()
            .map(|(key, label, a, b)| {
                let share = if plan_b { *b } else { *a };
                Stage {
                    key,
                    label,
                    share,
                    amount: cents(flat * share),
                }
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut steps = Vec::new();
    if is_flat && country == Country::At {
        steps.push(PLAN_STEP);
    }
    if !is_flat {
        steps.push(HOUSE_STEP);
    }
    steps.push(TYPED_STEP);
    ProjectReport {
        kind: if is_flat { "flat" } else { "house" },
        stages,
        reserve: cents(reserve),
        total: cents(total),
        loan: cents(loan),
        own_funds_used: cents(own),
        rent_until_move_in: cents(rent),
        interest_while_building: cents(interest),
        double_cost: cents(rent + interest),
        payment_monthly: cents(pay),
        monthly_after: cents(
            pay + clean(input.running_costs_monthly) + clean(input.commute_monthly),
        ),
        steps,
        sources: if country == Country::At && is_flat {
            AT_SOURCES.to_vec()
        } else {
            Vec::new()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_payment_plans_add_up_to_the_price() {
        for plan in ["a", "b"] {
            let input = ProjectInput {
                flat_price: 300_000.0,
                payment_plan: plan.to_string(),
                ..Default::default()
            };
            let report = project(&input, Country::At);
            assert_eq!(report.kind, "flat");
            assert_eq!(report.stages.len(), 7);
            let sum: f64 = report.stages.iter().map(|s| s.amount).sum();
            assert_eq!(sum, 300_000.0, "plan {plan}");
        }
        let a = project(
            &ProjectInput {
                flat_price: 300_000.0,
                payment_plan: "A".to_string(),
                ..Default::default()
            },
            Country::At,
        );
        assert_eq!(a.stages.first().map(|s| s.amount), Some(45_000.0));
    }

    #[test]
    fn the_stages_are_austrian_law_only() {
        let input = ProjectInput {
            flat_price: 300_000.0,
            ..Default::default()
        };
        assert!(project(&input, Country::Us).stages.is_empty());
        assert!(project(&input, Country::Us).sources.is_empty());
    }

    #[test]
    fn a_house_gets_a_reserve_and_two_housing_costs() {
        let input = ProjectInput {
            land_price: 150_000.0,
            building_budget: 400_000.0,
            reserve_share: 0.10,
            side_costs: 30_000.0,
            own_funds: 180_000.0,
            months_until_move_in: 12,
            rent_monthly: 1_000.0,
            rate: 0.04,
            loan_years: 30,
            running_costs_monthly: 400.0,
            commute_monthly: 150.0,
            ..Default::default()
        };
        let report = project(&input, Country::At);
        assert_eq!(report.kind, "house");
        assert_eq!(report.reserve, 40_000.0);
        assert_eq!(report.total, 620_000.0);
        assert_eq!(report.loan, 440_000.0);
        assert_eq!(report.rent_until_move_in, 12_000.0);
        // 440,000 at 4 %, half drawn on average over one year.
        assert_eq!(report.interest_while_building, 8_800.0);
        assert_eq!(report.double_cost, 20_800.0);
        assert_eq!(report.payment_monthly, 2_100.63);
        assert_eq!(report.monthly_after, 2_650.63);
        assert!(report.stages.is_empty());
    }
}
