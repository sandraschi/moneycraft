//! What the Housing tab remembers, one set per country. All housing inputs
//! live in this one struct, so the topic can be lifted out later.

use crate::planner_state::PlannerState;
use moneycraft_core::planner::housing::{
    HousingCostInput, HousingPlan, HousingTopic, LivingSituation,
};
use moneycraft_core::planner::Country;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HousingInputs {
    pub situation: LivingSituation,
    pub plans: Vec<HousingPlan>,
    /// `net_income` is not kept here: it is read from the Budget tab.
    pub cost: HousingCostInput,
    /// Answers of "Moving out and sharing".
    pub moving: moneycraft_core::planner::housing::MovingInput,
    /// Answers of "Energy offers".
    pub energy: moneycraft_core::planner::housing::EnergyInput,
    /// Answers of "Buying a home".
    pub buy: crate::planner_housing_buy::BuyAnswers,
    /// Answers of "Rent or buy"; price, own funds and rate come from `buy`.
    pub rent_buy: moneycraft_core::planner::housing::RentBuyInput,
    pub project: moneycraft_core::planner::housing::ProjectInput,
    pub inherited: moneycraft_core::planner::housing::InheritedInput,
    /// Vienna: answers for the Wohn-Ticket checklist.
    pub ticket: moneycraft_core::planner::housing::WohnTicketInput,
    pub coop: moneycraft_core::planner::housing::CoopInput,
    pub uk_home: moneycraft_core::planner::housing::UkHomeInput,
}

impl HousingInputs {
    /// A worked example to start from: typical figures, not advice. The two
    /// questions start unanswered.
    pub fn example(country: Country) -> Self {
        if country == Country::Uk {
            // Rent, council tax and water as running costs, gas, electricity.
            return Self {
                situation: LivingSituation::NotSet,
                plans: Vec::new(),
                cost: HousingCostInput {
                    rent_or_loan: 750.0,
                    running_costs: 150.0,
                    heating: 60.0,
                    electricity: 55.0,
                    internet_phone: 35.0,
                    insurance: 10.0,
                    warn_share: 0.40,
                    ..Default::default()
                },
                moving: Default::default(),
                energy: Default::default(),
                buy: Default::default(),
                rent_buy: Default::default(),
                project: Default::default(),
                inherited: Default::default(),
                ticket: Default::default(),
                coop: Default::default(),
                uk_home: Default::default(),
            };
        }
        let us = country == Country::Us;
        let pick = |at: f64, usd: f64| if us { usd } else { at };
        Self {
            situation: LivingSituation::NotSet,
            plans: Vec::new(),
            cost: HousingCostInput {
                net_income: 0.0,
                rent_or_loan: pick(620.0, 1500.0),
                // Many US rents have no separate building charge.
                running_costs: pick(180.0, 0.0),
                heating: pick(70.0, 90.0),
                electricity: pick(55.0, 110.0),
                internet_phone: pick(45.0, 120.0),
                insurance: pick(15.0, 20.0),
                repair_reserve: 0.0,
                other: 0.0,
                warn_share: 0.40,
            },
            moving: Default::default(),
            energy: Default::default(),
            buy: Default::default(),
            rent_buy: Default::default(),
            project: Default::default(),
            inherited: Default::default(),
            ticket: Default::default(),
            coop: Default::default(),
            uk_home: Default::default(),
        }
    }
}

impl Default for HousingInputs {
    fn default() -> Self {
        Self::example(Country::At)
    }
}

/// The part of the Housing tab on screen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HousingSection {
    #[default]
    Home,
    Moving,
    Buying,
    RentOrBuy,
    /// Vienna in Austria, London and England in the United Kingdom.
    Local,
    Building,
    Inherited,
}

impl HousingSection {
    pub const ALL: [Self; 7] = [
        Self::Home,
        Self::Moving,
        Self::Buying,
        Self::RentOrBuy,
        Self::Local,
        Self::Building,
        Self::Inherited,
    ];

    /// A short fixed name for catalog ids and the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Moving => "moving",
            Self::Buying => "buying",
            Self::RentOrBuy => "rent_or_buy",
            Self::Local => "local",
            Self::Building => "building",
            Self::Inherited => "inherited",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|section| section.key() == key)
    }

    /// The United States have no local part.
    pub fn shown(self, country: Country) -> bool {
        self != Self::Local || country != Country::Us
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HousingState {
    pub at: HousingInputs,
    pub us: HousingInputs,
    pub uk: HousingInputs,
    pub section: HousingSection,
}

impl Default for HousingState {
    fn default() -> Self {
        Self {
            at: HousingInputs::example(Country::At),
            us: HousingInputs::example(Country::Us),
            uk: HousingInputs::example(Country::Uk),
            section: HousingSection::default(),
        }
    }
}

impl HousingState {
    pub fn of(&self, country: Country) -> &HousingInputs {
        match country {
            Country::At => &self.at,
            Country::Us => &self.us,
            Country::Uk => &self.uk,
        }
    }

    pub fn of_mut(&mut self, country: Country) -> &mut HousingInputs {
        match country {
            Country::At => &mut self.at,
            Country::Us => &mut self.us,
            Country::Uk => &mut self.uk,
        }
    }
}

/// The cost input of the selected country with the net income of the
/// Budget tab, so the income is typed once.
pub(crate) fn cost_input(state: &PlannerState) -> HousingCostInput {
    let net_income = state.plan_ref().budget.net_income;
    HousingCostInput {
        net_income,
        ..state.housing.of(state.country).cost.clone()
    }
}

/// Whether the person has made the Housing tab their own: a question
/// answered or a cost changed.
pub(crate) fn is_own(state: &PlannerState) -> bool {
    *state.housing.of(state.country) != HousingInputs::example(state.country)
}

pub(crate) fn situation_id(situation: LivingSituation) -> &'static str {
    match situation {
        LivingSituation::NotSet => "ui.plan.house.sit.not_set",
        LivingSituation::SharedFlat => "ui.plan.house.sit.shared_flat",
        LivingSituation::WithParents => "ui.plan.house.sit.with_parents",
        LivingSituation::PrivateRental => "ui.plan.house.sit.private_rental",
        LivingSituation::PublicHousing => "ui.plan.house.sit.public_housing",
        LivingSituation::CoopFlat => "ui.plan.house.sit.coop_flat",
        LivingSituation::OwnerWithLoan => "ui.plan.house.sit.owner_with_loan",
        LivingSituation::OwnerNoLoan => "ui.plan.house.sit.owner_no_loan",
    }
}

pub(crate) fn plan_id(plan: HousingPlan) -> &'static str {
    match plan {
        HousingPlan::Stay => "ui.plan.house.plan.stay",
        HousingPlan::MoveOut => "ui.plan.house.plan.move_out",
        HousingPlan::ApplyPublic => "ui.plan.house.plan.apply_public",
        HousingPlan::Coop => "ui.plan.house.plan.coop",
        HousingPlan::Rent => "ui.plan.house.plan.rent",
        HousingPlan::BuyFlat => "ui.plan.house.plan.buy_flat",
        HousingPlan::House => "ui.plan.house.plan.house",
        HousingPlan::Inherited => "ui.plan.house.plan.inherited",
    }
}

pub(crate) fn topic_id(topic: HousingTopic) -> &'static str {
    match topic {
        HousingTopic::MonthlyCost => "ui.plan.house.topic.monthly_cost",
        HousingTopic::MovingOut => "ui.plan.house.topic.moving_out",
        HousingTopic::Sharing => "ui.plan.house.topic.sharing",
        HousingTopic::Energy => "ui.plan.house.topic.energy",
        HousingTopic::Mortgage => "ui.plan.house.topic.mortgage",
        HousingTopic::PurchaseCosts => "ui.plan.house.topic.purchase_costs",
        HousingTopic::RentOrBuy => "ui.plan.house.topic.rent_or_buy",
        HousingTopic::PublicHousing => "ui.plan.house.topic.public_housing",
        HousingTopic::CoopFlat => "ui.plan.house.topic.coop_flat",
        HousingTopic::HouseProject => "ui.plan.house.topic.house_project",
        HousingTopic::InheritedHome => "ui.plan.house.topic.inherited_home",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_income_comes_from_the_budget_of_the_same_country() {
        let mut state = PlannerState {
            country: Country::Us,
            ..Default::default()
        };
        state.us.budget.net_income = 4321.0;
        state.housing.us.cost.net_income = 1.0;
        assert_eq!(cost_input(&state).net_income, 4321.0);
        assert_eq!(cost_input(&state).rent_or_loan, 1500.0);
        state.country = Country::At;
        assert_eq!(cost_input(&state).rent_or_loan, 620.0);
    }

    #[test]
    fn the_example_is_not_the_persons_own_until_something_changes() {
        let mut state = PlannerState::default();
        assert!(!is_own(&state));
        state.housing.at.situation = LivingSituation::WithParents;
        assert!(is_own(&state));
        // The other country is still the example.
        state.country = Country::Us;
        assert!(!is_own(&state));
        state.housing.us.cost.heating += 1.0;
        assert!(is_own(&state));
    }

    #[test]
    fn a_plan_file_from_before_housing_still_loads() {
        let back: PlannerState = serde_json::from_str(r#"{"country":"Us"}"#).unwrap_or_default();
        assert_eq!(back.country, Country::Us);
        assert_eq!(back.housing, HousingState::default());
    }
}
