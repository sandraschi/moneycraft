//! Pension rules beside the main estimate: what can raise a state pension,
//! start it earlier, or top up a low one. Austria and the United Kingdom.
//!
//! Each option says how well the answers fit the published conditions and
//! gives an amount only where the office publishes a rule for one. Figures
//! and quotes: `docs/SOCIAL_SOURCES_AT_SUPPORT.md` (section 1),
//! `docs/SOCIAL_SOURCES_AT_WORK.md` (section 7) and
//! `docs/PENSION_SOURCES_UK.md` (sections 1, 3, 4 and 5).

use serde::{Deserialize, Serialize};

use super::clean;
use super::rules::Source;
use super::support::Fit;

pub const AT_PENSION_EXTRAS_YEARS: [u16; 2] = [2026, 2027];
pub const UK_PENSION_EXTRAS_YEARS: [u16; 1] = [2026];

const WEEKS_PER_MONTH: f64 = 52.0 / 12.0;

// Austria, 2026 and 2027.
/// Ausgleichszulage standard per month: single, couple in one household.
const AT_STANDARD: [(f64, f64); 2] = [(1_308.39, 2_064.12), (1_351.57, 2_132.24)];
/// Fruehstarterbonus per month worked before age 20.
const AT_EARLY_STARTER: [f64; 2] = [1.22, 1.28];
const AT_EARLY_STARTER_MONTHS: u32 = 60;
/// Yearly pension credit for one year of child-raising (value of 2026).
const AT_CHILD_CREDIT_YEARLY: f64 = 527.17;
const AT_CHILD_YEARS: f64 = 4.0;
const AT_PAYMENTS: f64 = 14.0;
/// Insurance years for the heavy-work and the long-insurance pension.
const AT_LONG_YEARS: f64 = 45.0;
const AT_HEAVY_YEARS: f64 = 10.0;

// United Kingdom, 2026 to 2027.
/// Pension Credit, Guarantee Credit a week: single, couple.
const UK_GUARANTEE: (f64, f64) = (238.0, 363.25);
/// Savings ignored, and the step that counts as 1 a week of income.
const UK_SAVINGS: (f64, f64) = (10_000.0, 500.0);
const UK_FULL_WEEKLY: f64 = 241.30;
const UK_FULL_YEARS: u32 = 35;
/// Class 3 voluntary contributions a week.
const UK_CLASS3_WEEKLY: f64 = 18.40;
/// Years back that can still be paid for.
const UK_YEARS_BACK: u32 = 6;
/// 1 % more for every 9 weeks of deferral.
const UK_DEFER_WEEKS: f64 = 9.0;

const OEGV_AZ: Source = Source {
    label: "oesterreich.gv.at: Ausgleichszulage",
    url: "https://www.oesterreich.gv.at/de/themen/arbeit_beruf_und_pension/pension/Seite.270224",
};
const PV_SCHWER: Source = Source {
    label: "PV: Schwerarbeitspension",
    url: "https://www.pv.at/web/pension/pensionsarten/schwerarbeitspension",
};
const PV_LANG: Source = Source {
    label: "PV: Langzeitversichertenpension",
    url: "https://www.pv.at/web/pension/pensionsarten/langzeitversichertenpension",
};
const PV_ERHOEHEN: Source = Source {
    label: "PV: Pension erhoehen",
    url: "https://www.pv.at/web/pension/pension-erhoehen",
};
const PV_KEZ: Source = Source {
    label: "PV: Kindererziehungszeiten",
    url: "https://www.pv.at/web/pension/pension-und-kinder/anrechnung-von-kindererziehungszeiten",
};
const PV_SPLIT: Source = Source {
    label: "PV: Pensionssplitting",
    url: "https://www.pv.at/web/pension/pension-und-kinder/pensionssplitting",
};
const PV_TEIL: Source = Source {
    label: "PV: Teilpension",
    url: "https://www.pv.at/web/pension/pensionsarten/teilpension",
};
const UK_PC: Source = Source {
    label: "GOV.UK: Pension Credit",
    url: "https://www.gov.uk/pension-credit/eligibility",
};
const UK_VNIC: Source = Source {
    label: "GOV.UK: Voluntary National Insurance",
    url: "https://www.gov.uk/voluntary-national-insurance-contributions",
};
const UK_CREDITS: Source = Source {
    label: "GOV.UK: National Insurance credits",
    url: "https://www.gov.uk/national-insurance-credits/eligibility",
};
const UK_DEFER: Source = Source {
    label: "GOV.UK: Delay (defer) your State Pension",
    url: "https://www.gov.uk/deferring-state-pension",
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PensionExtrasInput {
    pub age: u32,
    /// The state pension you expect per month, before tax. Austria: one of
    /// the 14 payments.
    pub pension_monthly: f64,
    /// Other net income per month in retirement.
    pub other_income_monthly: f64,
    /// Living with a spouse or registered partner.
    pub couple: bool,
    /// Children you mainly raised.
    pub children: u32,
    /// Austria: years of insured work so far.
    pub insured_years: f64,
    /// Austria: years of heavy work in the last 20 years.
    pub heavy_work_years: f64,
    /// Austria: months worked before your 20th birthday.
    pub months_before_20: u32,
    /// United Kingdom: qualifying years you will have at State Pension age.
    pub qualifying_years: u32,
    /// United Kingdom: savings and investments.
    pub savings: f64,
    /// United Kingdom: years you would put the State Pension off.
    pub defer_years: f64,
}

impl Default for PensionExtrasInput {
    fn default() -> Self {
        Self {
            age: 45,
            pension_monthly: 0.0,
            other_income_monthly: 0.0,
            couple: false,
            children: 0,
            insured_years: 20.0,
            heavy_work_years: 0.0,
            months_before_20: 0,
            qualifying_years: 35,
            savings: 0.0,
            defer_years: 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct PensionOption {
    /// Stable name, for translations and tests.
    pub key: &'static str,
    pub name: &'static str,
    pub fit: Fit,
    /// What it adds per month, where a published rule gives a figure.
    pub amount_monthly: Option<f64>,
    /// What it costs once: contributions paid, or pension given up.
    pub cost: Option<f64>,
    /// Years until the gain has paid back the cost.
    pub payback_years: Option<f64>,
    pub text: &'static str,
    pub source: Source,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PensionExtrasReport {
    pub tax_year: u16,
    /// The figures are those of this year.
    pub figures_year: u16,
    pub options: Vec<PensionOption>,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn rounded(option: PensionOption) -> PensionOption {
    PensionOption {
        amount_monthly: option.amount_monthly.map(cents),
        cost: option.cost.map(cents),
        payback_years: option
            .payback_years
            .map(|years| (years * 10.0).round() / 10.0),
        ..option
    }
}

/// Austrian options. `None` without figures for `year`.
pub fn at_pension_extras(input: &PensionExtrasInput, year: u16) -> Option<PensionExtrasReport> {
    let index = AT_PENSION_EXTRAS_YEARS.iter().position(|y| *y == year)?;
    let age = f64::from(input.age);
    let pension = clean(input.pension_monthly);
    let income = pension + clean(input.other_income_monthly);
    let standard = if input.couple {
        AT_STANDARD[index].1
    } else {
        AT_STANDARD[index].0
    };
    let insured = clean(input.insured_years);
    let insured_at = |at_age: f64| insured + (at_age - age).max(0.0);
    let heavy = clean(input.heavy_work_years);
    let early_months = input.months_before_20.min(AT_EARLY_STARTER_MONTHS);

    let options = vec![
        PensionOption {
            key: "at_ausgleichszulage",
            name: "Ausgleichszulage (top-up of a low pension)",
            fit: if pension <= 0.0 {
                Fit::Check
            } else if income < standard {
                Fit::Likely
            } else {
                Fit::No
            },
            amount_monthly: (pension > 0.0 && income < standard).then_some(standard - income),
            cost: None,
            payback_years: None,
            text: "If the gross pension plus other net income stays below the standard rate, the difference is paid on top, 14 times a year. The check is automatic only when the pension is first granted; if your income falls later, apply within one month. Savings and other assets are not counted; a partner's net income is. The Support tab shows what else it unlocks.",
            source: OEGV_AZ,
        },
        PensionOption {
            key: "at_schwerarbeit",
            name: "Schwerarbeitspension (heavy-work pension from 60)",
            fit: if heavy >= AT_HEAVY_YEARS && insured_at(60.0) >= AT_LONG_YEARS {
                Fit::Likely
            } else if heavy > 0.0 {
                Fit::Check
            } else {
                Fit::No
            },
            amount_monthly: None,
            cost: None,
            payback_years: None,
            text: "From age 60 with 45 insurance years, 10 of them heavy work within the last 20 years. The pension is cut by 1.8 % for each year before the regular age, against 5.1 % in the Korridorpension. Since 1 January 2026 nursing and care work counts, checked month by month. You can ask the PV to establish your heavy-work months from 10 years before retirement.",
            source: PV_SCHWER,
        },
        PensionOption {
            key: "at_langzeit",
            name: "Langzeitversichertenpension (long insurance, from 62)",
            fit: if insured_at(62.0) >= AT_LONG_YEARS {
                Fit::Likely
            } else {
                Fit::No
            },
            amount_monthly: None,
            cost: None,
            payback_years: None,
            text: "From age 62 with 45 contribution years from work; up to 60 months of child-raising and army or civilian service count, unemployment does not. The pension is cut by 4.2 % for each year before the regular age. For women it applies from the birth year 1966.",
            source: PV_LANG,
        },
        PensionOption {
            key: "at_fruehstarter",
            name: "Fruehstarterbonus (work before age 20)",
            fit: if input.months_before_20 >= 12 && insured_at(65.0) >= 25.0 {
                Fit::Likely
            } else {
                Fit::No
            },
            amount_monthly: (input.months_before_20 >= 12 && insured_at(65.0) >= 25.0)
                .then_some(f64::from(early_months) * AT_EARLY_STARTER[index]),
            cost: None,
            payback_years: None,
            text: "With 25 contribution years from work, at least 12 months of them before your 20th birthday, each such month adds a fixed amount to the monthly pension, for at most 60 months. It is added automatically with the pension application.",
            source: PV_ERHOEHEN,
        },
        PensionOption {
            key: "at_kindererziehung",
            name: "Kindererziehungszeiten (child-raising months)",
            fit: if input.children > 0 {
                Fit::Likely
            } else {
                Fit::No
            },
            amount_monthly: (input.children > 0).then_some(
                f64::from(input.children) * AT_CHILD_YEARS * AT_CHILD_CREDIT_YEARLY / AT_PAYMENTS,
            ),
            cost: None,
            payback_years: None,
            text: "The first 48 months after a birth are credited to the parent who mainly raised the child, on a fixed basis that comes on top of pay from work. If the next child is born within those 48 months, the first period ends there, so the amount shown is the most. The credit starts provisionally with the birth certificate; ask the PV for the final finding. The figure uses the value of 2026.",
            source: PV_KEZ,
        },
        PensionOption {
            key: "at_splitting",
            name: "Pensionssplitting (sharing pension credit between parents)",
            fit: if input.children > 0 {
                Fit::Check
            } else {
                Fit::No
            },
            amount_monthly: None,
            cost: None,
            payback_years: None,
            text: "The working parent can hand up to 50 % of the yearly pension credit to the parent who mainly raised the child, for the first 7 years from the year of birth. It is a voluntary agreement; apply in writing before the child's 10th birthday.",
            source: PV_SPLIT,
        },
        PensionOption {
            key: "at_teilpension",
            name: "Teilpension (part pension with reduced hours)",
            fit: Fit::Check,
            amount_monthly: None,
            cost: None,
            payback_years: None,
            text: "Since 1 January 2026: once you could draw a pension, you can cut working time by 25 to 75 % in agreement with your employer and draw 25, 50 or 75 % of your pension account; the rest keeps growing. It rules out a later long-insurance, heavy-work or invalidity pension, and brings no Ausgleichszulage until the full pension starts, which needs a new application.",
            source: PV_TEIL,
        },
    ];
    Some(PensionExtrasReport {
        tax_year: year,
        figures_year: year,
        options: options.into_iter().map(rounded).collect(),
    })
}

/// United Kingdom options. `None` without figures for `year`.
pub fn uk_pension_extras(input: &PensionExtrasInput, year: u16) -> Option<PensionExtrasReport> {
    if !UK_PENSION_EXTRAS_YEARS.contains(&year) {
        return None;
    }
    let pension = clean(input.pension_monthly);
    let weekly = pension / WEEKS_PER_MONTH;
    let from_savings = ((clean(input.savings) - UK_SAVINGS.0).max(0.0) / UK_SAVINGS.1).floor();
    let income_weekly = weekly + clean(input.other_income_monthly) / WEEKS_PER_MONTH + from_savings;
    let guarantee = if input.couple {
        UK_GUARANTEE.1
    } else {
        UK_GUARANTEE.0
    };
    let gap = UK_FULL_YEARS.saturating_sub(input.qualifying_years);
    let fill = gap.min(UK_YEARS_BACK);
    let fill_cost = f64::from(fill) * UK_CLASS3_WEEKLY * 52.0;
    let fill_gain_weekly = f64::from(fill) * UK_FULL_WEEKLY / f64::from(UK_FULL_YEARS);
    let defer_years = clean(input.defer_years);
    let defer_share = defer_years * 52.0 / UK_DEFER_WEEKS / 100.0;
    let defer_gain_weekly = weekly * defer_share;
    let given_up = weekly * 52.0 * defer_years;
    let deferring = weekly > 0.0 && defer_years > 0.0;

    let options = vec![
        PensionOption {
            key: "uk_pension_credit",
            name: "Pension Credit (top-up of a low income)",
            fit: if pension <= 0.0 {
                Fit::Check
            } else if income_weekly < guarantee {
                Fit::Likely
            } else {
                Fit::No
            },
            amount_monthly: (pension > 0.0 && income_weekly < guarantee)
                .then_some((guarantee - income_weekly) * WEEKS_PER_MONTH),
            cost: None,
            payback_years: None,
            text: "From State Pension age, Guarantee Credit tops your weekly income up to 238, or 363.25 for a couple where both have reached that age. The first 10,000 of savings is ignored; each 500 above counts as 1 a week of income. It has to be claimed, and it opens the door to help with Council Tax, NHS costs, heating and, from 75, a free TV licence: the Support tab lists them.",
            source: UK_PC,
        },
        PensionOption {
            key: "uk_voluntary",
            name: "Filling gaps with voluntary contributions",
            fit: if fill > 0 { Fit::Check } else { Fit::No },
            amount_monthly: (fill > 0).then_some(fill_gain_weekly * WEEKS_PER_MONTH),
            cost: (fill > 0).then_some(fill_cost),
            payback_years: (fill > 0).then_some(fill_cost / (fill_gain_weekly * 52.0)),
            text: "Each missing qualifying year below 35 costs about 6.89 a week of State Pension. You can pay Class 3 contributions of 18.40 a week for gaps in the past 6 years, by 5 April each year. The figures count the missing years, at most 6. Paying does not always raise the pension, for example after contracting out: check your forecast and your right to credits first.",
            source: UK_VNIC,
        },
        PensionOption {
            key: "uk_credits",
            name: "National Insurance credits",
            fit: if gap > 0 { Fit::Check } else { Fit::No },
            amount_monthly: None,
            cost: None,
            payback_years: None,
            text: "A year can be filled without paying: credits come automatically with Child Benefit for a child under 12, Universal Credit, Jobseeker's Allowance, Employment and Support Allowance and Carer's Allowance. Caring for 20 hours a week or more, or looking after a grandchild under 12, needs an application.",
            source: UK_CREDITS,
        },
        PensionOption {
            key: "uk_defer",
            name: "Putting the State Pension off",
            fit: if deferring { Fit::Check } else { Fit::No },
            amount_monthly: deferring.then_some(defer_gain_weekly * WEEKS_PER_MONTH),
            cost: deferring.then_some(given_up),
            payback_years: deferring.then_some(given_up / (defer_gain_weekly * 52.0)),
            text: "The State Pension is not paid until you claim it. Every 9 weeks you wait adds 1 % for life, just under 5.8 % for a full year. The cost is the pension you do not draw in that time. Nothing builds up while you get Pension Credit or certain other benefits.",
            source: UK_DEFER,
        },
    ];
    Some(PensionExtrasReport {
        tax_year: year,
        figures_year: year,
        options: options.into_iter().map(rounded).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(report: Option<PensionExtrasReport>, key: &str) -> Option<PensionOption> {
        report.and_then(|report| report.options.into_iter().find(|option| option.key == key))
    }

    #[test]
    fn the_ausgleichszulage_fills_the_gap_to_the_standard_of_the_year() {
        let input = PensionExtrasInput {
            pension_monthly: 1_100.0,
            other_income_monthly: 50.0,
            ..Default::default()
        };
        let y26 = find(at_pension_extras(&input, 2026), "at_ausgleichszulage");
        assert_eq!(
            y26.map(|o| (o.fit, o.amount_monthly)),
            Some((Fit::Likely, Some(158.39)))
        );
        let y27 = find(at_pension_extras(&input, 2027), "at_ausgleichszulage");
        assert_eq!(y27.and_then(|o| o.amount_monthly), Some(201.57));
        let couple = PensionExtrasInput {
            couple: true,
            ..input.clone()
        };
        let both = find(at_pension_extras(&couple, 2026), "at_ausgleichszulage");
        assert_eq!(both.and_then(|o| o.amount_monthly), Some(914.12));
        let enough = PensionExtrasInput {
            pension_monthly: 1_500.0,
            ..Default::default()
        };
        let none = find(at_pension_extras(&enough, 2026), "at_ausgleichszulage");
        assert_eq!(
            none.map(|o| (o.fit, o.amount_monthly)),
            Some((Fit::No, None))
        );
        assert!(at_pension_extras(&input, 2025).is_none());
    }

    #[test]
    fn austrian_early_pensions_follow_the_insurance_years_reached_by_then() {
        // 30 years at 45: 45 years at 60, with 12 heavy years.
        let heavy = PensionExtrasInput {
            insured_years: 30.0,
            heavy_work_years: 12.0,
            ..Default::default()
        };
        let fit = |input: &PensionExtrasInput, key: &str| {
            find(at_pension_extras(input, 2026), key).map(|option| option.fit)
        };
        assert_eq!(fit(&heavy, "at_schwerarbeit"), Some(Fit::Likely));
        assert_eq!(fit(&heavy, "at_langzeit"), Some(Fit::Likely));
        // 20 years at 45: 35 at 60, 37 at 62.
        let short = PensionExtrasInput {
            heavy_work_years: 12.0,
            ..Default::default()
        };
        assert_eq!(fit(&short, "at_schwerarbeit"), Some(Fit::Check));
        assert_eq!(fit(&short, "at_langzeit"), Some(Fit::No));
        assert_eq!(
            fit(&PensionExtrasInput::default(), "at_schwerarbeit"),
            Some(Fit::No)
        );
    }

    #[test]
    fn early_starter_bonus_and_child_raising_give_published_amounts() {
        let input = PensionExtrasInput {
            months_before_20: 70,
            children: 2,
            ..Default::default()
        };
        // At most 60 months at 1.22 (2026) or 1.28 (2027).
        let bonus = |year| {
            find(at_pension_extras(&input, year), "at_fruehstarter")
                .and_then(|option| option.amount_monthly)
        };
        assert_eq!(bonus(2026), Some(73.2));
        assert_eq!(bonus(2027), Some(76.8));
        // Two children, four years each, 527.17 a year, in 14 payments.
        let children = find(at_pension_extras(&input, 2026), "at_kindererziehung");
        assert_eq!(children.and_then(|o| o.amount_monthly), Some(301.24));
        let few = PensionExtrasInput {
            months_before_20: 11,
            ..Default::default()
        };
        let none = find(at_pension_extras(&few, 2026), "at_fruehstarter");
        assert_eq!(
            none.map(|o| (o.fit, o.amount_monthly)),
            Some((Fit::No, None))
        );
    }

    #[test]
    fn pension_credit_counts_savings_above_10_000() {
        // 180 a week of pension.
        let input = PensionExtrasInput {
            pension_monthly: 780.0,
            savings: 12_000.0,
            ..Default::default()
        };
        // 180 + 4 from savings: 54 a week short of 238, times 52 / 12.
        let credit = find(uk_pension_extras(&input, 2026), "uk_pension_credit");
        assert_eq!(
            credit.map(|o| (o.fit, o.amount_monthly)),
            Some((Fit::Likely, Some(234.0)))
        );
        let full = PensionExtrasInput {
            pension_monthly: 241.30 * WEEKS_PER_MONTH,
            ..Default::default()
        };
        let none = find(uk_pension_extras(&full, 2026), "uk_pension_credit");
        assert_eq!(none.map(|o| o.fit), Some(Fit::No));
        assert!(uk_pension_extras(&input, 2027).is_none());
    }

    #[test]
    fn voluntary_years_and_deferral_show_cost_gain_and_payback() {
        let input = PensionExtrasInput {
            pension_monthly: 241.30 * WEEKS_PER_MONTH,
            qualifying_years: 27,
            ..Default::default()
        };
        // 8 years missing, 6 can be paid: 6 x 956.80 for 6 x 6.894 a week.
        let fill = find(uk_pension_extras(&input, 2026), "uk_voluntary");
        assert_eq!(fill.and_then(|o| o.cost), Some(5_740.8));
        assert_eq!(fill.and_then(|o| o.amount_monthly), Some(179.25));
        assert_eq!(fill.and_then(|o| o.payback_years), Some(2.7));
        // One year: 52 / 9 percent of 241.30 a week, at the cost of a year.
        let defer = find(uk_pension_extras(&input, 2026), "uk_defer");
        assert_eq!(defer.and_then(|o| o.cost), Some(12_547.6));
        assert_eq!(defer.and_then(|o| o.amount_monthly), Some(60.41));
        assert_eq!(defer.and_then(|o| o.payback_years), Some(17.3));
        let complete = find(
            uk_pension_extras(&PensionExtrasInput::default(), 2026),
            "uk_voluntary",
        );
        assert_eq!(complete.map(|o| o.fit), Some(Fit::No));
    }
}
