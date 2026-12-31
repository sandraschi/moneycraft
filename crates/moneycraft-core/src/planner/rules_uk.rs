//! United Kingdom figures for the tax year 2026 to 2027 (6 April 2026 to
//! 5 April 2027), entered as year 2026: income tax for England, Wales and
//! Northern Ireland, employee National Insurance, workplace pensions and the
//! new State Pension.
//!
//! Read on 2026-12-30 and 2026-12-31 from GOV.UK and legislation.gov.uk;
//! `docs/HOUSING_SOURCES_UK.md` (section 11) and `docs/PENSION_SOURCES_UK.md`
//! hold the URL and a quote for every value. Scottish income tax was read on
//! 2026-12-31 (`docs/TAX_SOURCES_UK_SCOTLAND.md`). No figure for 2027 to 2028
//! is used.

use super::rules::Source;
use serde::Serialize;

/// One tax year.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UkRules {
    /// The calendar year the tax year starts in.
    pub year: u16,
    /// Personal Allowance: income free of income tax.
    pub personal_allowance: f64,
    /// Income above which the allowance shrinks by 1 for every 2.
    pub allowance_taper_from: f64,
    /// Width of the basic rate band, counted in taxable income.
    pub basic_band: f64,
    /// Taxable income above which the additional rate applies.
    pub additional_from: f64,
    /// Basic, higher and additional rate.
    pub rates: (f64, f64, f64),
    /// Scottish income tax: (taxable income from, rate) for the starter,
    /// basic, intermediate, higher, advanced and top rate.
    pub scottish_bands: &'static [(f64, f64)],
    /// Employee National Insurance, category A: yearly primary threshold.
    pub ni_primary_threshold: f64,
    /// Yearly upper earnings limit.
    pub ni_upper_limit: f64,
    /// Employee rate between the threshold and the limit, and above it.
    pub ni_rates: (f64, f64),
    /// Employer National Insurance: yearly secondary threshold and rate.
    pub ni_employer_threshold: f64,
    pub ni_employer_rate: f64,
    /// Workplace pension: qualifying earnings band, lower and upper limit.
    pub qualifying_earnings: (f64, f64),
    /// Yearly pay from which an employer must enrol a worker.
    pub auto_enrol_trigger: f64,
    /// Minimum contributions on qualifying earnings: employee, employer.
    pub min_contribution: (f64, f64),
    /// Most that can go into pensions with tax relief in a year.
    pub annual_allowance: f64,
    /// Share of a pension pot that can be taken tax-free, and its cap.
    pub tax_free_share: f64,
    pub lump_sum_allowance: f64,
    /// Full new State Pension per week.
    pub state_pension_weekly: f64,
    /// Qualifying years for any State Pension, and for the full rate.
    pub state_pension_years: (u32, u32),
    /// Weeks of deferral that add `defer_step` to the State Pension.
    pub defer_weeks: u32,
    pub defer_step: f64,
    pub sources: &'static [Source],
}

const SOURCES_2026: &[Source] = &[
    Source {
        label: "GOV.UK: Income Tax rates and Personal Allowances",
        url: "https://www.gov.uk/income-tax-rates",
    },
    Source {
        label: "GOV.UK: Income Tax in Scotland, current rates",
        url: "https://www.gov.uk/scottish-income-tax",
    },
    Source {
        label: "GOV.UK: Rates and thresholds for employers 2026 to 2027",
        url: "https://www.gov.uk/guidance/rates-and-thresholds-for-employers-2026-to-2027",
    },
    Source {
        label: "GOV.UK: The new State Pension, what you'll get",
        url: "https://www.gov.uk/new-state-pension/what-youll-get",
    },
    Source {
        label: "GOV.UK: State Pension age timetable",
        url: "https://www.gov.uk/government/publications/state-pension-age-timetable/state-pension-age-timetable",
    },
    Source {
        label: "GOV.UK: Delay (defer) your State Pension",
        url: "https://www.gov.uk/deferring-state-pension",
    },
    Source {
        label: "GOV.UK: Workplace pensions, what you, your employer and the government pay",
        url: "https://www.gov.uk/workplace-pensions/what-you-your-employer-and-the-government-pay",
    },
    Source {
        label: "GOV.UK: Tax when you get a pension, what's tax-free",
        url: "https://www.gov.uk/tax-on-pension/tax-free",
    },
];

static UK_2026: UkRules = UkRules {
    year: 2026,
    personal_allowance: 12_570.0,
    allowance_taper_from: 100_000.0,
    basic_band: 37_700.0,
    additional_from: 125_140.0,
    rates: (0.20, 0.40, 0.45),
    // Printed as total income with the standard allowance of 12,570:
    // 12,571 to 16,537, to 29,526, to 43,662, to 75,000, to 125,140, above.
    scottish_bands: &[
        (0.0, 0.19),
        (3_967.0, 0.20),
        (16_956.0, 0.21),
        (31_092.0, 0.42),
        (62_430.0, 0.45),
        (125_140.0, 0.48),
    ],
    ni_primary_threshold: 12_570.0,
    ni_upper_limit: 50_270.0,
    ni_rates: (0.08, 0.02),
    ni_employer_threshold: 5_000.0,
    ni_employer_rate: 0.15,
    qualifying_earnings: (6_240.0, 50_270.0),
    auto_enrol_trigger: 10_000.0,
    min_contribution: (0.05, 0.03),
    annual_allowance: 60_000.0,
    tax_free_share: 0.25,
    lump_sum_allowance: 268_275.0,
    state_pension_weekly: 241.30,
    state_pension_years: (10, 35),
    defer_weeks: 9,
    defer_step: 0.01,
    sources: SOURCES_2026,
};

/// Tax years with a table, by the year they start in.
pub const UK_YEARS: [u16; 1] = [2026];

/// The rule table of a tax year, or `None` when no official figures for that
/// year are built in. Callers never fall back silently to another year.
pub fn uk_rules(year: u16) -> Option<&'static UkRules> {
    match year {
        2026 => Some(&UK_2026),
        _ => None,
    }
}

/// When someone reaches State Pension age.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct UkPensionAge {
    /// Age in whole months on that day.
    pub age_months: u32,
    pub year: u32,
    /// 1 to 12.
    pub month: u32,
}

/// State Pension age by date of birth, from the official timetable: 66 for
/// those born before 6 April 1960, one month more for each month of birth
/// until 67 for those born from 6 March 1961, fixed dates two months apart
/// for those born from 6 April 1977, and 68 from 6 April 1978. The steps to
/// 68 are the law as it stands and are under review.
pub fn uk_state_pension_age(birth_year: u32, birth_month: u32, birth_day: u32) -> UkPensionAge {
    let month = birth_month.clamp(1, 12);
    let born = i64::from(birth_year) * 12 + i64::from(month) - 1;
    // The timetable's periods run from the 6th of a month to the 5th of the next.
    let period = born - (1960 * 12 + 3) - i64::from(birth_day < 6);
    let at_age = |age_months: i64| {
        let reached = born + age_months;
        UkPensionAge {
            age_months: age_months as u32,
            year: (reached / 12) as u32,
            month: (reached % 12) as u32 + 1,
        }
    };
    match period {
        p if p < 0 => at_age(66 * 12),
        p if p < 11 => at_age(66 * 12 + p + 1),
        p if p < 204 => at_age(67 * 12),
        p if p < 216 => {
            // 6 May 2044 for the first period, then two months later each time.
            let reached = 2044 * 12 + 4 + 2 * (p - 204);
            let age_months = reached - born - i64::from(birth_day > 6);
            UkPensionAge {
                age_months: age_months as u32,
                year: (reached / 12) as u32,
                month: (reached % 12) as u32 + 1,
            }
        }
        _ => at_age(68 * 12),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn age(year: u32, month: u32, day: u32) -> (u32, u32) {
        let at = uk_state_pension_age(year, month, day);
        (at.age_months / 12, at.age_months % 12)
    }

    #[test]
    fn pension_age_follows_the_official_timetable() {
        // Rows of the timetable (docs/PENSION_SOURCES_UK.md, section 2).
        assert_eq!(age(1958, 7, 15), (66, 0));
        assert_eq!(age(1960, 4, 5), (66, 0));
        assert_eq!(age(1960, 4, 6), (66, 1));
        assert_eq!(age(1960, 5, 5), (66, 1));
        assert_eq!(age(1960, 9, 20), (66, 6));
        assert_eq!(age(1961, 2, 6), (66, 11));
        assert_eq!(age(1961, 3, 5), (66, 11));
        assert_eq!(age(1961, 3, 6), (67, 0));
        assert_eq!(age(1977, 4, 5), (67, 0));
        assert_eq!(age(1978, 4, 6), (68, 0));
        assert_eq!(age(1990, 1, 1), (68, 0));
    }

    #[test]
    fn the_steps_to_68_are_fixed_dates_two_months_apart() {
        let first = uk_state_pension_age(1977, 4, 6);
        assert_eq!((first.year, first.month), (2044, 5));
        assert_eq!(first.age_months, 67 * 12 + 1);
        let last = uk_state_pension_age(1978, 4, 5);
        assert_eq!((last.year, last.month), (2046, 3));
        // Born 5 April 1978, pension on 6 March 2046: 67 years and 11 months.
        assert_eq!(last.age_months, 67 * 12 + 11);
    }

    #[test]
    fn the_date_is_the_birth_month_plus_the_age() {
        let at = uk_state_pension_age(1970, 8, 15);
        assert_eq!((at.year, at.month), (2037, 8));
    }

    #[test]
    fn only_the_year_that_was_read_has_a_table() {
        assert!(uk_rules(2026).is_some());
        assert!(uk_rules(2027).is_none());
    }
}
