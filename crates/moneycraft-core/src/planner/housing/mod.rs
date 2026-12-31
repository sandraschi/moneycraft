//! Housing: where a person lives, what they plan, and what the home costs.
//!
//! A directory of its own so the topic can grow slice by slice (see
//! `docs/HOUSING_PLAN.md`). Like the rest of the planner these are pure
//! functions over plain inputs. Housing code uses no ledger, feed or broker.
//!
//! Not calculated here yet: rent or buy,
//! public and cooperative housing. They are later
//! slices of the plan.

pub mod cost;
pub mod energy;
pub mod mortgage;
pub mod moving;
pub mod purchase;

pub use cost::{housing_cost, HousingCostInput, HousingCostReport};
pub use energy::{energy, energy_link, EnergyInput, EnergyOffer, EnergyReport, OfferCost};
pub use mortgage::{mortgage, Check, MortgageInput, MortgageReport};
pub use moving::{moving, DepositBasis, MovingInput, MovingReport, Share};
pub use purchase::{purchase, CostLine, PurchaseInput, PurchaseReport};

use serde::{Deserialize, Serialize};

/// Where a person lives now. One answer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LivingSituation {
    /// The question was skipped.
    #[default]
    NotSet,
    SharedFlat,
    WithParents,
    PrivateRental,
    /// A flat of the city or council (in Vienna: Gemeindewohnung).
    PublicHousing,
    /// A flat of a non-profit housing association (Genossenschaftswohnung).
    CoopFlat,
    OwnerWithLoan,
    OwnerNoLoan,
}

impl LivingSituation {
    /// Every answer a person can pick, in the order shown.
    pub const CHOICES: [Self; 7] = [
        Self::SharedFlat,
        Self::WithParents,
        Self::PrivateRental,
        Self::PublicHousing,
        Self::CoopFlat,
        Self::OwnerWithLoan,
        Self::OwnerNoLoan,
    ];

    /// A short fixed name for catalog ids and the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::NotSet => "not_set",
            Self::SharedFlat => "shared_flat",
            Self::WithParents => "with_parents",
            Self::PrivateRental => "private_rental",
            Self::PublicHousing => "public_housing",
            Self::CoopFlat => "coop_flat",
            Self::OwnerWithLoan => "owner_with_loan",
            Self::OwnerNoLoan => "owner_no_loan",
        }
    }

    /// Whether the person owns the home. Owners are asked for a repair
    /// reserve; tenants are not.
    pub fn owns(self) -> bool {
        matches!(self, Self::OwnerWithLoan | Self::OwnerNoLoan)
    }
}

/// What a person is thinking about. Several answers are allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HousingPlan {
    Stay,
    MoveOut,
    ApplyPublic,
    Coop,
    Rent,
    BuyFlat,
    House,
    Inherited,
}

impl HousingPlan {
    pub const ALL: [Self; 8] = [
        Self::Stay,
        Self::MoveOut,
        Self::ApplyPublic,
        Self::Coop,
        Self::Rent,
        Self::BuyFlat,
        Self::House,
        Self::Inherited,
    ];

    /// A short fixed name for catalog ids and the command line.
    pub fn key(self) -> &'static str {
        match self {
            Self::Stay => "stay",
            Self::MoveOut => "move_out",
            Self::ApplyPublic => "apply_public",
            Self::Coop => "coop",
            Self::Rent => "rent",
            Self::BuyFlat => "buy_flat",
            Self::House => "house",
            Self::Inherited => "inherited",
        }
    }
}

/// A part of the housing planner. Monthly cost, moving out, sharing and energy are
/// built; the others are named so the answers can already say what they
/// will lead to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HousingTopic {
    MonthlyCost,
    MovingOut,
    Sharing,
    Energy,
    Mortgage,
    PurchaseCosts,
    RentOrBuy,
    PublicHousing,
    CoopFlat,
    HouseProject,
    InheritedHome,
}

impl HousingTopic {
    /// A short fixed name for catalog ids.
    pub fn key(self) -> &'static str {
        match self {
            Self::MonthlyCost => "monthly_cost",
            Self::MovingOut => "moving_out",
            Self::Sharing => "sharing",
            Self::Energy => "energy",
            Self::Mortgage => "mortgage",
            Self::PurchaseCosts => "purchase_costs",
            Self::RentOrBuy => "rent_or_buy",
            Self::PublicHousing => "public_housing",
            Self::CoopFlat => "coop_flat",
            Self::HouseProject => "house_project",
            Self::InheritedHome => "inherited_home",
        }
    }

    /// Whether the app can calculate this part today.
    pub fn built(self) -> bool {
        matches!(
            self,
            Self::MonthlyCost
                | Self::MovingOut
                | Self::Sharing
                | Self::Energy
                | Self::Mortgage
                | Self::PurchaseCosts
        )
    }
}

/// The parts that matter for the answers given, most useful first and each
/// named once. The table is section 2 of `docs/HOUSING_PLAN.md`.
pub fn topics_for(situation: LivingSituation, plans: &[HousingPlan]) -> Vec<HousingTopic> {
    use HousingTopic as T;
    let mut out: Vec<HousingTopic> = Vec::new();
    let mut add = |topics: &[HousingTopic]| {
        for topic in topics {
            if !out.contains(topic) {
                out.push(*topic);
            }
        }
    };
    add(match situation {
        LivingSituation::NotSet => &[T::MonthlyCost],
        LivingSituation::SharedFlat => &[T::MonthlyCost, T::Sharing, T::MovingOut],
        LivingSituation::WithParents => &[T::MovingOut, T::MonthlyCost],
        LivingSituation::PrivateRental => &[T::MonthlyCost, T::Energy, T::RentOrBuy],
        LivingSituation::PublicHousing => &[T::MonthlyCost, T::Energy],
        LivingSituation::CoopFlat => &[T::MonthlyCost, T::Energy, T::CoopFlat],
        LivingSituation::OwnerWithLoan => &[T::MonthlyCost, T::Mortgage, T::Energy],
        LivingSituation::OwnerNoLoan => &[T::MonthlyCost, T::Energy, T::InheritedHome],
    });
    for plan in plans {
        add(match plan {
            HousingPlan::Stay => &[],
            HousingPlan::MoveOut => &[T::MovingOut],
            HousingPlan::ApplyPublic => &[T::PublicHousing],
            HousingPlan::Coop => &[T::CoopFlat],
            HousingPlan::Rent => &[T::MovingOut, T::Energy],
            HousingPlan::BuyFlat => &[T::Mortgage, T::PurchaseCosts, T::RentOrBuy],
            HousingPlan::House => &[T::HouseProject, T::Mortgage, T::PurchaseCosts],
            HousingPlan::Inherited => &[T::InheritedHome],
        });
    }
    out
}
