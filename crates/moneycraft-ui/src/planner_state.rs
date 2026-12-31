//! What the Planner remembers: the country, the open tab and the numbers
//! entered, one set per country. Saved in
//! `%LOCALAPPDATA%\moneycraft\planner.json` on the desktop.

use crate::tl;
use moneycraft_core::planner::{
    AtRetirementInput, AtSalaryInput, BudgetInput, Country, Debt, DebtInput, EmergencyInput,
    FilingStatus, GoalInput, Item, NetWorthInput, SavingsInput, Strategy, UkRetirementInput,
    UkSalaryInput, UsHealthInput, UsRetirementInput, UsStudentLoanInput, UsTakeHomeInput, AT_YEARS,
    UK_YEARS, US_YEARS,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanTab {
    #[default]
    Overview,
    Income,
    Budget,
    Safety,
    /// Where the person lives and what the home costs.
    Housing,
    /// Health insurance costs. USA only: see [`PlanTab::shown_for`].
    Health,
    /// Federal student loans. USA only.
    Loans,
    NetWorth,
    Goals,
    Savings,
    Retirement,
    /// Public support the household could claim.
    Support,
}

impl PlanTab {
    pub const ALL: [Self; 12] = [
        Self::Overview,
        Self::Income,
        Self::Budget,
        Self::Safety,
        Self::Housing,
        Self::Health,
        Self::Loans,
        Self::NetWorth,
        Self::Goals,
        Self::Savings,
        Self::Retirement,
        Self::Support,
    ];

    /// Command-line names, in the order of [`PlanTab::ALL`].
    pub const KEYS: [&'static str; 12] = [
        "overview",
        "income",
        "budget",
        "safety",
        "housing",
        "health",
        "loans",
        "networth",
        "goals",
        "savings",
        "retirement",
        "support",
    ];

    /// The tab for a command-line name such as `budget`.
    pub fn from_key(key: &str) -> Option<Self> {
        let index = Self::KEYS.iter().position(|name| *name == key)?;
        Some(Self::ALL[index])
    }

    /// Whether the tab exists for a country. In Austria health insurance is
    /// part of the social insurance on the Income tab.
    pub fn shown_for(self, country: Country) -> bool {
        match self {
            Self::Health | Self::Loans => country == Country::Us,

            _ => true,
        }
    }

    /// Catalog id of the tab's name.
    pub fn label_id(self) -> &'static str {
        match self {
            Self::Health => "ui.plan.tab.health",
            Self::Loans => "ui.plan.tab.loans",
            Self::Overview => "ui.plan.tab.overview",
            Self::Income => "ui.plan.tab.income",
            Self::Budget => "ui.plan.tab.budget",
            Self::Safety => "ui.plan.tab.safety",
            Self::Housing => "ui.plan.tab.housing",
            Self::NetWorth => "ui.plan.tab.net_worth",
            Self::Goals => "ui.plan.tab.goals",
            Self::Savings => "ui.plan.tab.savings",
            Self::Retirement => "ui.plan.tab.retirement",
            Self::Support => "ui.plan.tab.support",
        }
    }
}

/// The numbers that mean the same in both countries, kept per country so a
/// plan in euro and a plan in dollars never mix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CountryPlan {
    pub year: u16,
    pub budget: BudgetInput,
    pub emergency: EmergencyInput,
    pub net_worth: NetWorthInput,
    pub goal: GoalInput,
    pub debt: DebtInput,
    pub savings: SavingsInput,
}

impl CountryPlan {
    /// A worked example to start from: typical figures, not advice.
    pub fn example(country: Country) -> Self {
        if country == Country::Uk {
            return Self::uk_example();
        }
        let us = country == Country::Us;
        let pick = |at: f64, usd: f64| if us { usd } else { at };
        let loan = tl!("ui.plan.seed.car_loan").to_string();
        Self {
            year: default_year(country),
            budget: BudgetInput {
                net_income: pick(2600.0, 5200.0),
                needs: pick(1400.0, 2900.0),
                wants: pick(500.0, 1100.0),
                saving: pick(400.0, 900.0),
            },
            emergency: EmergencyInput {
                monthly_costs: pick(1400.0, 2900.0),
                months_wanted: 6.0,
                cash_now: pick(3000.0, 6000.0),
                monthly_saving: pick(200.0, 400.0),
            },
            net_worth: NetWorthInput {
                assets: vec![
                    Item {
                        kind: tl!("ui.plan.seed.cash").to_string(),
                        amount: pick(3000.0, 6000.0),
                    },
                    Item {
                        kind: tl!("ui.plan.seed.investments").to_string(),
                        amount: pick(12_000.0, 40_000.0),
                    },
                ],
                debts: vec![Item {
                    kind: loan.clone(),
                    amount: pick(6000.0, 14_000.0),
                }],
                previous_total: None,
            },
            goal: GoalInput {
                target_today: pick(15_000.0, 30_000.0),
                months: 48,
                start_amount: pick(2000.0, 4000.0),
                annual_return: 0.03,
                annual_inflation: 0.025,
            },
            debt: DebtInput {
                debts: vec![Debt {
                    name: loan,
                    balance: pick(6000.0, 14_000.0),
                    apr: pick(0.059, 0.079),
                    minimum: pick(180.0, 320.0),
                }],
                extra_monthly: 100.0,
                strategy: Strategy::Avalanche,
            },
            savings: SavingsInput {
                start_amount: pick(12_000.0, 40_000.0),
                monthly: pick(300.0, 600.0),
                years: 20,
                annual_return: 0.05,
                annual_inflation: 0.025,
                // Austria: KESt on securities. USA: the 15 % long-term rate
                // most savers pay.
                tax_on_gains: pick(0.275, 0.15),
            },
        }
    }
}

impl CountryPlan {
    /// The worked example in pounds: pay of 42,000 a year.
    fn uk_example() -> Self {
        let loan = tl!("ui.plan.seed.car_loan").to_string();
        Self {
            year: default_year(Country::Uk),
            budget: BudgetInput {
                net_income: 2700.0,
                needs: 1500.0,
                wants: 500.0,
                saving: 400.0,
            },
            emergency: EmergencyInput {
                monthly_costs: 1500.0,
                months_wanted: 6.0,
                cash_now: 3000.0,
                monthly_saving: 200.0,
            },
            net_worth: NetWorthInput {
                assets: vec![
                    Item {
                        kind: tl!("ui.plan.seed.cash").to_string(),
                        amount: 3000.0,
                    },
                    Item {
                        kind: tl!("ui.plan.seed.investments").to_string(),
                        amount: 10_000.0,
                    },
                ],
                debts: vec![Item {
                    kind: loan.clone(),
                    amount: 5000.0,
                }],
                previous_total: None,
            },
            goal: GoalInput {
                target_today: 12_000.0,
                months: 48,
                start_amount: 2000.0,
                annual_return: 0.03,
                annual_inflation: 0.025,
            },
            debt: DebtInput {
                debts: vec![Debt {
                    name: loan,
                    balance: 5000.0,
                    apr: 0.069,
                    minimum: 160.0,
                }],
                extra_monthly: 100.0,
                strategy: Strategy::Avalanche,
            },
            savings: SavingsInput {
                start_amount: 10_000.0,
                monthly: 300.0,
                years: 20,
                annual_return: 0.05,
                annual_inflation: 0.025,
                // No UK rate on investment gains was read from an official
                // page; the person enters their own.
                tax_on_gains: 0.0,
            },
        }
    }
}

impl PlannerState {
    /// The plan of the selected country, for reading.
    pub fn plan_ref(&self) -> &CountryPlan {
        match self.country {
            Country::At => &self.at,
            Country::Us => &self.us,
            Country::Uk => &self.uk,
        }
    }
}

impl Default for CountryPlan {
    fn default() -> Self {
        Self::example(Country::At)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlannerState {
    pub country: Country,
    pub tab: PlanTab,
    pub at: CountryPlan,
    pub us: CountryPlan,
    pub uk: CountryPlan,
    pub at_salary: AtSalaryInput,
    pub us_salary: UsTakeHomeInput,
    pub at_retirement: AtRetirementInput,
    pub us_retirement: UsRetirementInput,
    pub uk_salary: UkSalaryInput,
    /// Yearly pay and the contribution rates are taken from `uk_salary`.
    pub uk_retirement: UkRetirementInput,
    /// Wages, filing status, 401(k) and age are taken from `us_salary`.
    pub us_health: UsHealthInput,
    /// The Income tab takes the health premium and the HSA contribution
    /// from the Health tab off the take-home pay.
    pub us_health_in_pay: bool,
    /// Income and filing status are taken from the Income tab.
    pub us_loan: UsStudentLoanInput,
    /// The first-run guide on the Overview was hidden by the user.
    pub guide_hidden: bool,
    /// The Housing tab: living situation, plans and monthly cost.
    pub housing: crate::housing_state::HousingState,
    /// Answers of the Support tab.
    pub support: moneycraft_core::planner::support::SupportInput,
    /// Answers of "If you lose your job" on the Safety tab.
    pub job_loss: moneycraft_core::planner::job_loss::JobLossInput,
    /// Answers of "If you fall ill for a long time" on the Safety tab.
    pub sickness: moneycraft_core::planner::sickness::SicknessInput,
    /// Answers of "Work in change" on the Safety tab.
    pub work_change: moneycraft_core::planner::work_change::WorkChangeInput,
    /// Answers of "More pension rules" on the Retirement tab.
    pub pension_extras: moneycraft_core::planner::pension_extras::PensionExtrasInput,
    /// Answers of the Support tab for the USA.
    pub us_support: moneycraft_core::planner::support::SupportInput,
    /// Answers of the Support tab for the United Kingdom.
    pub uk_support: moneycraft_core::planner::support::SupportInput,
}

impl Default for PlannerState {
    fn default() -> Self {
        Self {
            country: Country::At,
            tab: PlanTab::Overview,
            at: CountryPlan::example(Country::At),
            us: CountryPlan::example(Country::Us),
            uk: CountryPlan::example(Country::Uk),
            uk_salary: UkSalaryInput {
                gross_annual: 42_000.0,
                ..Default::default()
            },
            uk_retirement: UkRetirementInput {
                birth_year: 1991,
                birth_month: 6,
                birth_day: 15,
                age: 35,
                qualifying_years: 12,
                pot_now: 25_000.0,
                retire_age: 68,
                ..Default::default()
            },
            at_salary: AtSalaryInput {
                gross_monthly: 3500.0,
                ..Default::default()
            },
            us_salary: UsTakeHomeInput {
                gross_annual: 85_000.0,
                filing_status: FilingStatus::Single,
                k401_traditional: 6000.0,
                age: 35,
                ..Default::default()
            },
            at_retirement: AtRetirementInput {
                age: 35,
                retire_age: 65,
                gross_monthly: 3500.0,
                pension_credit_now: 4500.0,
                bv_balance_now: 5000.0,
                bv_return: 0.01,
                regular_age: 0.0,
                ..Default::default()
            },
            us_retirement: UsRetirementInput {
                age: 35,
                retire_age: 67,
                salary: 85_000.0,
                balance_now: 40_000.0,
                employee_contribution: 6000.0,
                employer_match: 2500.0,
                annual_return: 0.06,
                annual_inflation: 0.025,
                claim_age: 67,
            },
            // An employer plan that qualifies for an HSA: example figures.
            us_health: UsHealthInput {
                premium_monthly: 150.0,
                premium_pretax: true,
                deductible: 2000.0,
                coinsurance: 0.2,
                out_of_pocket_max: 6000.0,
                expected_care: 3000.0,
                hsa_own: 1500.0,
                hsa_employer: 500.0,
                hsa_via_payroll: true,
                ..Default::default()
            },
            us_health_in_pay: true,
            guide_hidden: false,
            housing: crate::housing_state::HousingState::default(),
            support: moneycraft_core::planner::support::SupportInput {
                net_income: CountryPlan::example(Country::At).budget.net_income,
                ..Default::default()
            },
            job_loss: moneycraft_core::planner::job_loss::JobLossInput::default(),
            sickness: moneycraft_core::planner::sickness::SicknessInput::default(),
            work_change: moneycraft_core::planner::work_change::WorkChangeInput::default(),
            pension_extras: moneycraft_core::planner::pension_extras::PensionExtrasInput::default(),
            us_support: moneycraft_core::planner::support::SupportInput {
                net_income: CountryPlan::example(Country::Us).budget.net_income,
                ..Default::default()
            },
            uk_support: moneycraft_core::planner::support::SupportInput {
                net_income: CountryPlan::example(Country::Uk).budget.net_income,
                ..Default::default()
            },
            us_loan: UsStudentLoanInput {
                balance: 30_000.0,
                rate: 0.0652,
                ..Default::default()
            },
        }
    }
}

/// The newest tax year with a rule table for `country`.
pub fn newest_year(country: Country) -> u16 {
    years(country).iter().copied().max().unwrap_or_default()
}

/// The calendar year from the computer's clock (UTC), or `None` where there
/// is no clock to read (the browser build).
pub fn clock_year() -> Option<u16> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_secs();
        year_of_day(seconds / 86_400)
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// The calendar year of a day counted from 1970-01-01.
fn year_of_day(mut days: u64) -> Option<u16> {
    let mut year: u16 = 1970;
    loop {
        let leap =
            year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let length = if leap { 366 } else { 365 };
        if days < length {
            return Some(year);
        }
        days -= length;
        year = year.checked_add(1)?;
    }
}

/// The tax year a new plan starts with: this calendar year when its rule
/// table exists, otherwise the newest table.
pub fn default_year(country: Country) -> u16 {
    clock_year()
        .filter(|year| years(country).contains(year))
        .unwrap_or_else(|| newest_year(country))
}

/// Tax years with a rule table for `country`.
pub fn years(country: Country) -> &'static [u16] {
    match country {
        Country::At => &AT_YEARS,
        Country::Us => &US_YEARS,
        Country::Uk => &UK_YEARS,
    }
}

impl PlannerState {
    /// The plan of the selected country.
    pub fn plan(&mut self) -> &mut CountryPlan {
        match self.country {
            Country::At => &mut self.at,
            Country::Us => &mut self.us,
            Country::Uk => &mut self.uk,
        }
    }

    /// A saved year without a rule table is replaced by the newest one, so a
    /// calculation never runs on figures of a year that is not there.
    pub fn repair(&mut self) {
        for (country, plan) in [
            (Country::At, &mut self.at),
            (Country::Us, &mut self.us),
            (Country::Uk, &mut self.uk),
        ] {
            if !years(country).contains(&plan.year) {
                plan.year = newest_year(country);
            }
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn path() -> std::path::PathBuf {
        std::env::var("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| std::path::PathBuf::from("."))
            .join("moneycraft")
            .join("planner.json")
    }

    /// Whether a plan file exists on this computer.
    pub fn is_saved() -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::path().exists()
        }
        #[cfg(target_arch = "wasm32")]
        {
            false
        }
    }

    /// The saved plan, or the worked example when nothing usable is saved.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Self {
        let mut state: Self = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        state.repair();
        state
    }

    /// Writes the plan. A failure is reported to the caller, who shows it.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }

    /// The browser build keeps the plan for the session only.
    #[cfg(target_arch = "wasm32")]
    pub fn load() -> Self {
        Self::default()
    }

    #[cfg(target_arch = "wasm32")]
    pub fn save(&self) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_plan_reads_back_the_same() {
        let mut state = PlannerState {
            country: Country::Us,
            tab: PlanTab::Retirement,
            ..Default::default()
        };
        state.us.budget.net_income = 4321.0;
        let text = serde_json::to_string(&state).unwrap_or_default();
        let back: PlannerState = serde_json::from_str(&text).unwrap_or_default();
        assert_eq!(back, state);
    }

    #[test]
    fn an_old_or_partial_file_still_loads() {
        let back: PlannerState =
            serde_json::from_str(r#"{"country":"Us","us":{"year":1999}}"#).unwrap_or_default();
        assert_eq!(back.country, Country::Us);
        let mut back = back;
        back.repair();
        assert_eq!(back.us.year, newest_year(Country::Us));
        assert_eq!(back.at, CountryPlan::example(Country::At));
    }

    #[test]
    fn the_year_of_a_day_is_right_at_the_edges() {
        assert_eq!(year_of_day(0), Some(1970));
        assert_eq!(year_of_day(364), Some(1970));
        assert_eq!(year_of_day(365), Some(1971));
        // 2026-12-29 is day 20816; 2027-01-01 is day 20819.
        assert_eq!(year_of_day(20_816), Some(2026));
        assert_eq!(year_of_day(20_818), Some(2026));
        assert_eq!(year_of_day(20_819), Some(2027));
    }

    #[test]
    fn the_two_countries_keep_separate_numbers() {
        let mut state = PlannerState {
            country: Country::At,
            ..Default::default()
        };
        state.plan().budget.net_income = 1.0;
        state.country = Country::Us;
        assert_ne!(state.plan().budget.net_income, 1.0);
    }
}
