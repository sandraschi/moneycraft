//! US federal figures for tax years 2026 and 2027.
//!
//! Read on 2026-12-29 from the IRS and SSA documents listed in
//! `docs/TAX_SOURCES_US.md`, which holds the URL and a quote for every value.
//! Federal only: no state or local tax.

use super::rules::{Bracket, Source};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum FilingStatus {
    #[default]
    Single,
    MarriedJoint,
    HeadOfHousehold,
}

impl FilingStatus {
    pub const ALL: [Self; 3] = [Self::Single, Self::MarriedJoint, Self::HeadOfHousehold];

    fn index(self) -> usize {
        match self {
            Self::Single => 0,
            Self::MarriedJoint => 1,
            Self::HeadOfHousehold => 2,
        }
    }
}

/// One tax year. Arrays by filing status are in the order Single, Married
/// filing jointly, Head of household.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UsRules {
    pub year: u16,
    pub brackets: [[Bracket; 7]; 3],
    pub standard_deduction: [f64; 3],
    /// Taxable income up to which long-term gains are taxed at 0 %.
    pub ltcg_zero_up_to: [f64; 3],
    /// Taxable income up to which long-term gains are taxed at 15 %; 20 % above.
    pub ltcg_fifteen_up_to: [f64; 3],
    pub niit_rate: f64,
    pub niit_threshold: [f64; 3],
    pub social_security_rate: f64,
    pub social_security_wage_base: f64,
    pub medicare_rate: f64,
    pub additional_medicare_rate: f64,
    pub additional_medicare_threshold: [f64; 3],
    pub k401_limit: f64,
    /// Catch-up from age 50.
    pub k401_catch_up_50: f64,
    /// Catch-up at ages 60 to 63; replaces the age 50 amount.
    pub k401_catch_up_60_63: f64,
    pub ira_limit: f64,
    pub ira_catch_up_50: f64,
    /// Roth IRA income phase-out (start, end) by filing status; Head of
    /// household uses the Single range.
    pub roth_ira_phase_out: [(f64, f64); 3],
    /// HSA limit for self-only and family coverage.
    pub hsa_limit: (f64, f64),
    /// Extra HSA contribution from age 55. Set in the law, not indexed; read
    /// from the 2025 edition of IRS Publication 969.
    pub hsa_catch_up_55: f64,
    /// Lowest yearly deductible of a high deductible health plan, self-only
    /// and family coverage.
    pub hdhp_min_deductible: (f64, f64),
    /// Highest yearly out-of-pocket expenses of a high deductible health
    /// plan, self-only and family coverage.
    pub hdhp_max_out_of_pocket: (f64, f64),
    /// Maximum annual limitation on cost sharing under the Affordable Care
    /// Act, self-only and other coverage.
    pub aca_max_out_of_pocket: (f64, f64),
    /// Highest student loan interest deduction of a year.
    pub student_interest_max: f64,
    /// Income (start, end) over which the student loan interest deduction
    /// shrinks to nothing, by filing status.
    pub student_interest_phase_out: [(f64, f64); 3],
    /// Social Security benefit formula bend points for people turning 62 in
    /// this year.
    pub pia_bend_points: (f64, f64),
    pub sources: &'static [Source],
}

impl UsRules {
    pub fn brackets(&self, status: FilingStatus) -> &[Bracket] {
        &self.brackets[status.index()]
    }

    pub fn standard_deduction(&self, status: FilingStatus) -> f64 {
        self.standard_deduction[status.index()]
    }

    pub fn ltcg_thresholds(&self, status: FilingStatus) -> (f64, f64) {
        (
            self.ltcg_zero_up_to[status.index()],
            self.ltcg_fifteen_up_to[status.index()],
        )
    }

    pub fn niit_threshold(&self, status: FilingStatus) -> f64 {
        self.niit_threshold[status.index()]
    }

    pub fn additional_medicare_threshold(&self, status: FilingStatus) -> f64 {
        self.additional_medicare_threshold[status.index()]
    }

    pub fn student_interest_phase_out(&self, status: FilingStatus) -> (f64, f64) {
        self.student_interest_phase_out[status.index()]
    }

    pub fn roth_ira_phase_out(&self, status: FilingStatus) -> (f64, f64) {
        self.roth_ira_phase_out[status.index()]
    }

    /// The most a worker of this age may defer into a 401(k) in this year.
    pub fn k401_limit_at_age(&self, age: u32) -> f64 {
        self.k401_limit
            + match age {
                60..=63 => self.k401_catch_up_60_63,
                50.. => self.k401_catch_up_50,
                _ => 0.0,
            }
    }

    /// The most a person of this age may pay into IRAs in this year.
    pub fn ira_limit_at_age(&self, age: u32) -> f64 {
        self.ira_limit + if age >= 50 { self.ira_catch_up_50 } else { 0.0 }
    }
}

/// Social Security retirement rules that do not change from year to year.
pub mod social_security {
    /// Share of average indexed monthly earnings counted up to the first bend
    /// point, between the bend points, and above the second.
    pub const PIA_FACTORS: (f64, f64, f64) = (0.90, 0.32, 0.15);
    /// Full retirement age for people born in 1960 or later.
    pub const FULL_RETIREMENT_AGE: u32 = 67;
    pub const EARLIEST_AGE: u32 = 62;
    /// Delayed retirement credits stop here.
    pub const LATEST_AGE: u32 = 70;
    /// Reduction per month early, for the first 36 months: 5/9 of 1 %.
    pub const EARLY_FIRST_36: f64 = 5.0 / 900.0;
    /// Reduction for each further month early: 5/12 of 1 %.
    pub const EARLY_BEYOND_36: f64 = 5.0 / 1200.0;
    /// Credit per month of delay after full retirement age: 2/3 of 1 %.
    pub const DELAY_PER_MONTH: f64 = 2.0 / 300.0;
    /// Years of earnings that count toward the average.
    pub const YEARS_COUNTED: u32 = 35;
}

/// Age at which required minimum distributions start, as stated by the IRS on
/// the read date. The law text for later birth years was not checked.
pub const RMD_START_AGE: u32 = 73;

const fn b(over: f64, rate: f64) -> Bracket {
    Bracket { over, rate }
}

const STUDENT_AID_RATES: Source = Source {
    label: "Federal Student Aid: interest rates and fees for Direct Loans first disbursed July 1, 2026 to June 30, 2027",
    url: "https://studentaid.gov/understand-aid/types/loans/interest-rates",
};
const STUDENT_AID_PLANS: Source = Source {
    label: "Federal Student Aid: Repayment Assistance Plan, Tiered Standard Plan, Income-Based Repayment (page updated Oct. 30, 2026)",
    url: "https://studentaid.gov/announcements-events/big-updates/definitions",
};
const POVERTY_GUIDELINES: Source = Source {
    label: "HHS poverty guidelines for 2026 (used for Income-Based Repayment)",
    url: "https://aspe.hhs.gov/topics/poverty-economic-mobility/poverty-guidelines",
};

const SOURCES_2026: &[Source] = &[
    Source {
        label: "IRS Rev. Proc. 2025-32 (Internal Revenue Bulletin 2025-45): 2026 brackets, standard deduction, capital gains",
        url: "https://www.irs.gov/irb/2025-45_IRB",
    },
    Source {
        label: "IRS Notice 2025-67: 2026 retirement plan limits",
        url: "https://www.irs.gov/pub/irs-drop/n-25-67.pdf",
    },
    Source {
        label: "IRS Rev. Proc. 2025-19: 2026 HSA limits and high deductible health plan",
        url: "https://www.irs.gov/pub/irs-drop/rp-25-19.pdf",
    },
    Source {
        label: "CMS guidance of January 29, 2026: maximum annual limitation on cost sharing, 2026 and 2027",
        url: "https://www.cms.gov/files/document/2027-papi-parameters-guidance-2026-01-29.pdf",
    },
    Source {
        label: "IRS Rev. Proc. 2025-32, section 4.29: 2026 student loan interest deduction phase-out",
        url: "https://www.irs.gov/irb/2025-45_IRB",
    },
    STUDENT_AID_RATES,
    STUDENT_AID_PLANS,
    POVERTY_GUIDELINES,
    Source {
        label: "SSA 2027 COLA fact sheet (2026 column): wage base and rates",
        url: "https://www.ssa.gov/news/en/cola/factsheets/2027.html",
    },
    Source {
        label: "SSA benefit formula bend points",
        url: "https://www.ssa.gov/oact/cola/bendpoints.html",
    },
    Source {
        label: "IRS Topic 559 (net investment income tax) and Topic 560 (Additional Medicare tax)",
        url: "https://www.irs.gov/taxtopics/tc559",
    },
];

const SOURCES_2027: &[Source] = &[
    Source {
        label: "IRS Rev. Proc. 2026-35: 2027 brackets, standard deduction, capital gains",
        url: "https://www.irs.gov/pub/irs-drop/rp-26-35.pdf",
    },
    Source {
        label: "IRS Notice 2026-66: 2027 retirement plan limits",
        url: "https://www.irs.gov/pub/irs-drop/n-26-66.pdf",
    },
    Source {
        label: "IRS Rev. Proc. 2026-24: 2027 HSA limits and high deductible health plan",
        url: "https://www.irs.gov/pub/irs-drop/rp-26-24.pdf",
    },
    Source {
        label: "CMS guidance of January 29, 2026: maximum annual limitation on cost sharing, 2026 and 2027",
        url: "https://www.cms.gov/files/document/2027-papi-parameters-guidance-2026-01-29.pdf",
    },
    Source {
        label: "IRS Rev. Proc. 2026-35, section 4.31: 2027 student loan interest deduction phase-out",
        url: "https://www.irs.gov/pub/irs-drop/rp-26-35.pdf",
    },
    STUDENT_AID_RATES,
    STUDENT_AID_PLANS,
    POVERTY_GUIDELINES,
    Source {
        label: "SSA 2027 COLA fact sheet and contribution and benefit base",
        url: "https://www.ssa.gov/oact/cola/cbb.html",
    },
    Source {
        label: "SSA primary insurance amount formula",
        url: "https://www.ssa.gov/oact/cola/piaformula.html",
    },
    Source {
        label: "IRS Topic 559 (net investment income tax) and Topic 560 (Additional Medicare tax)",
        url: "https://www.irs.gov/taxtopics/tc559",
    },
];

pub static US_2026: UsRules = UsRules {
    year: 2026,
    brackets: [
        [
            b(0.0, 0.10),
            b(12_400.0, 0.12),
            b(50_400.0, 0.22),
            b(105_700.0, 0.24),
            b(201_775.0, 0.32),
            b(256_225.0, 0.35),
            b(640_600.0, 0.37),
        ],
        [
            b(0.0, 0.10),
            b(24_800.0, 0.12),
            b(100_800.0, 0.22),
            b(211_400.0, 0.24),
            b(403_550.0, 0.32),
            b(512_450.0, 0.35),
            b(768_700.0, 0.37),
        ],
        [
            b(0.0, 0.10),
            b(17_700.0, 0.12),
            b(67_450.0, 0.22),
            b(105_700.0, 0.24),
            b(201_750.0, 0.32),
            b(256_200.0, 0.35),
            b(640_600.0, 0.37),
        ],
    ],
    standard_deduction: [16_100.0, 32_200.0, 24_150.0],
    ltcg_zero_up_to: [49_450.0, 98_900.0, 66_200.0],
    ltcg_fifteen_up_to: [545_500.0, 613_700.0, 579_600.0],
    niit_rate: 0.038,
    niit_threshold: [200_000.0, 250_000.0, 200_000.0],
    social_security_rate: 0.062,
    social_security_wage_base: 184_500.0,
    medicare_rate: 0.0145,
    additional_medicare_rate: 0.009,
    additional_medicare_threshold: [200_000.0, 250_000.0, 200_000.0],
    k401_limit: 24_500.0,
    k401_catch_up_50: 8_000.0,
    k401_catch_up_60_63: 11_250.0,
    ira_limit: 7_500.0,
    ira_catch_up_50: 1_100.0,
    roth_ira_phase_out: [
        (153_000.0, 168_000.0),
        (242_000.0, 252_000.0),
        (153_000.0, 168_000.0),
    ],
    hsa_limit: (4_400.0, 8_750.0),
    hsa_catch_up_55: 1_000.0,
    hdhp_min_deductible: (1_700.0, 3_400.0),
    hdhp_max_out_of_pocket: (8_500.0, 17_000.0),
    aca_max_out_of_pocket: (10_600.0, 21_200.0),
    student_interest_max: 2_500.0,
    student_interest_phase_out: [
        (85_000.0, 100_000.0),
        (175_000.0, 205_000.0),
        (85_000.0, 100_000.0),
    ],
    pia_bend_points: (1_286.0, 7_749.0),
    sources: SOURCES_2026,
};

pub static US_2027: UsRules = UsRules {
    year: 2027,
    brackets: [
        [
            b(0.0, 0.10),
            b(12_800.0, 0.12),
            b(52_025.0, 0.22),
            b(109_125.0, 0.24),
            b(208_325.0, 0.32),
            b(264_550.0, 0.35),
            b(661_375.0, 0.37),
        ],
        [
            b(0.0, 0.10),
            b(25_600.0, 0.12),
            b(104_050.0, 0.22),
            b(218_250.0, 0.24),
            b(416_650.0, 0.32),
            b(529_100.0, 0.35),
            b(793_650.0, 0.37),
        ],
        [
            b(0.0, 0.10),
            b(18_250.0, 0.12),
            b(69_650.0, 0.22),
            b(109_100.0, 0.24),
            b(208_300.0, 0.32),
            b(264_550.0, 0.35),
            b(661_350.0, 0.37),
        ],
    ],
    standard_deduction: [16_600.0, 33_200.0, 24_925.0],
    ltcg_zero_up_to: [51_050.0, 102_100.0, 68_350.0],
    ltcg_fifteen_up_to: [563_200.0, 633_600.0, 598_400.0],
    niit_rate: 0.038,
    niit_threshold: [200_000.0, 250_000.0, 200_000.0],
    social_security_rate: 0.062,
    social_security_wage_base: 192_300.0,
    medicare_rate: 0.0145,
    additional_medicare_rate: 0.009,
    additional_medicare_threshold: [200_000.0, 250_000.0, 200_000.0],
    k401_limit: 25_500.0,
    k401_catch_up_50: 8_500.0,
    k401_catch_up_60_63: 11_750.0,
    ira_limit: 7_500.0,
    ira_catch_up_50: 1_100.0,
    roth_ira_phase_out: [
        (158_000.0, 173_000.0),
        (250_000.0, 260_000.0),
        (158_000.0, 173_000.0),
    ],
    hsa_limit: (4_500.0, 9_000.0),
    hsa_catch_up_55: 1_000.0,
    hdhp_min_deductible: (1_750.0, 3_500.0),
    hdhp_max_out_of_pocket: (8_700.0, 17_400.0),
    aca_max_out_of_pocket: (12_000.0, 24_000.0),
    student_interest_max: 2_500.0,
    student_interest_phase_out: [
        (90_000.0, 105_000.0),
        (180_000.0, 210_000.0),
        (90_000.0, 105_000.0),
    ],
    pia_bend_points: (1_340.0, 8_077.0),
    sources: SOURCES_2027,
};

/// Tax years with a rule table, oldest first.
pub const US_YEARS: [u16; 2] = [2026, 2027];

/// The rule table of a tax year, or `None` when no official figures for that
/// year are built in. Callers must say so to the user; they never fall back
/// silently to another year.
pub fn us_rules(year: u16) -> Option<&'static UsRules> {
    match year {
        2026 => Some(&US_2026),
        2027 => Some(&US_2027),
        _ => None,
    }
}
