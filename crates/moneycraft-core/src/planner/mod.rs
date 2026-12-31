//! Personal finance planner: pure functions over plain inputs.
//!
//! Every tool takes an input struct and returns a report struct; none reads a
//! clock, a file or the network. Amounts are in the currency of the chosen
//! country and are rounded only when shown. Inputs that are negative or not a
//! number count as zero, so a report never holds NaN or infinity.
//!
//! The results are estimates for planning. They are not tax or investment
//! advice, and the tax rules they use are simplified (see `docs/TAX_SOURCES_*.md`).

pub mod api;
pub mod budget;
pub mod debt;
pub mod emergency;
#[cfg(not(target_arch = "wasm32"))]
pub mod export;
pub mod goals;
pub mod health_us;
pub mod housing;
pub mod networth;
pub mod report;
pub mod retirement;
pub mod rules;
pub mod rules_at;
pub mod rules_us;
pub mod salary_at;
pub mod savings;
pub mod student_loan_us;
pub mod tax_us;
pub mod workbook;

pub use rules::{bracket_tax, marginal_rate, Bracket, Source};
pub use rules_at::{at_rules, AtRules, AT_YEARS};
pub use rules_us::{us_rules, FilingStatus, UsRules, US_YEARS};
pub use salary_at::{at_net_salary, AtSalaryInput, AtSalaryReport, Payslip};
pub use tax_us::{us_long_term_gain_tax, us_take_home, UsTakeHomeInput, UsTakeHomeReport};

pub use retirement::{
    at_corridor_age_months, at_regular_age_for_woman, at_retirement, us_claim_factor,
    us_primary_insurance_amount, us_retirement, AtRetirementInput, AtRetirementReport,
    UsRetirementInput, UsRetirementReport,
};
pub use savings::{savings, SavingsInput, SavingsReport, SavingsYear};

pub use budget::{budget, BudgetInput, BudgetReport};
pub use debt::{debt_payoff, Debt, DebtInput, DebtReport, Strategy};
pub use emergency::{emergency_fund, EmergencyInput, EmergencyReport};
pub use goals::{goal, GoalInput, GoalReport};
pub use health_us::{us_health, Coverage, UsHealthInput, UsHealthReport};
pub use networth::{net_worth, Item, NetWorthInput, NetWorthReport};
pub use report::{BookLabels, Cell, Flow, PlanReport, ReportSection, ReportTable};
pub use student_loan_us::{
    rap_monthly, student_interest_deduction, tiered_years, us_student_loan, FederalLoanRates,
    PlanCost, RepaymentPlan, UsStudentLoanInput, UsStudentLoanReport, FEDERAL_RATES,
};

use serde::{Deserialize, Serialize};

/// The country whose currency, products and tax rules a plan uses. The two
/// are separate modes; a plan never mixes them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Country {
    At,
    Us,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Currency {
    Eur,
    Usd,
}

impl Country {
    pub fn currency(self) -> Currency {
        match self {
            Country::At => Currency::Eur,
            Country::Us => Currency::Usd,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Country::At => "AT",
            Country::Us => "US",
        }
    }
}

impl Currency {
    pub fn symbol(self) -> &'static str {
        match self {
            Currency::Eur => "\u{20ac}",
            Currency::Usd => "$",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Currency::Eur => "EUR",
            Currency::Usd => "USD",
        }
    }
}

/// A non-negative, finite amount: anything else counts as zero.
pub(crate) fn clean(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

/// A finite rate (may be negative, for example deflation): NaN and infinity
/// count as zero, and the rate is held between -99 % and +1000 % a year.
pub(crate) fn clean_rate(value: f64) -> f64 {
    if value.is_finite() {
        value.clamp(-0.99, 10.0)
    } else {
        0.0
    }
}
