//! Support finder: public support a household could claim, from a few
//! answers. A list with sources, not a decision: an entry marked "likely"
//! means the published conditions look met by the answers given. The office
//! named in the entry decides.
//!
//! Austria (with Vienna), the United Kingdom and the United States are built
//! (see `docs/UK_AND_SOCIAL_PLAN.md`).

pub mod at;
pub mod uk;
pub mod us;

pub use at::{at_support, AT_SUPPORT_YEARS};
pub use uk::{uk_support, UK_SUPPORT_YEARS};
pub use us::{us_support, US_SUPPORT_YEARS};

use crate::planner::rules::Source;
use serde::{Deserialize, Serialize};

/// The answers the list is filtered by.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SupportInput {
    pub age: u32,
    /// Net income of the household per month. For a pension: the monthly
    /// pension before tax plus other net income.
    pub net_income: f64,
    /// Adults in the household, the person included. At least 1.
    pub adults: u32,
    /// Children under 14 in the household.
    pub children: u32,
    /// Main residence in Vienna.
    pub vienna: bool,
    /// Draws a pension. USA: has Medicare.
    pub pensioner: bool,
    /// Years with contributions from work, for the pension bonus.
    pub contribution_years: u32,
    /// Out of work. Austria: draws unemployment benefit or Notstandshilfe.
    pub jobless: bool,
    /// Someone in the household needs care for more than 65 hours a month.
    pub care_need: bool,
    /// A degree of disability of at least 50 %.
    pub disability: bool,
    /// United Kingdom: lives in Scotland.
    pub scotland: bool,
    /// United Kingdom and USA: money, savings and investments of the
    /// household.
    pub savings: f64,
    /// United Kingdom: cares for someone at least 35 hours a week.
    pub carer: bool,
}

impl Default for SupportInput {
    fn default() -> Self {
        Self {
            age: 40,
            net_income: 0.0,
            adults: 1,
            children: 0,
            vienna: false,
            pensioner: false,
            contribution_years: 0,
            jobless: false,
            care_need: false,
            disability: false,
            scotland: false,
            savings: 0.0,
            carer: false,
        }
    }
}

/// How well the answers match the published conditions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    /// The conditions that can be checked from the answers look met.
    Likely,
    /// Possible, but it depends on something the answers do not show.
    Check,
    /// The answers rule it out.
    No,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Income,
    Health,
    Energy,
    Transport,
    Culture,
    Care,
}

/// One kind of support.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SupportEntry {
    /// Stable name of the entry, for translations and tests.
    pub key: &'static str,
    pub group: Group,
    pub fit: Fit,
    /// Few of the people entitled use it.
    pub little_known: bool,
    /// Only for people living in Vienna.
    pub vienna_only: bool,
    pub name: &'static str,
    /// What it gives.
    pub gives: &'static str,
    /// Who qualifies and where to apply.
    pub how: &'static str,
    /// The household's income limit per month, where the entry has one.
    pub income_limit: Option<f64>,
    /// An amount in the household's case: a top-up per month, a saving per
    /// year. `gives` says which.
    pub amount: Option<f64>,
    /// The year the figures of this entry are from.
    pub figures_year: u16,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SupportReport {
    pub likely: u32,
    pub check: u32,
    pub entries: Vec<SupportEntry>,
}
