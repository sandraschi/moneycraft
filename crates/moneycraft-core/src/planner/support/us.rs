//! Support in the United States: federal programs and the federal frame of
//! programs the states run. State rules, amounts and names differ and are
//! not worked out here; an entry run by the states says so.
//!
//! Every figure is in `docs/SOCIAL_SOURCES_US.md` with its page and quote.
//! The figures are those read for 2026 and are used for 2027 too
//! (`figures_year`). No entry carries the "little known" mark: the pages
//! read give no take-up figures.

use super::{Fit, Group, SupportEntry, SupportInput, SupportReport};
use crate::planner::clean;
use crate::planner::rules::Source;

pub const US_SUPPORT_YEARS: [u16; 2] = [2026, 2027];
const FIGURES: u16 = 2026;

/// SSI federal payment per month: individual, couple.
const SSI: (f64, f64) = (994.0, 1_491.0);
/// SSI resource limit: individual, couple.
const SSI_RESOURCES: (f64, f64) = (2_000.0, 3_000.0);
/// Medicare Savings Programs, monthly income limit for an individual and a
/// married couple: QMB, SLMB, QI.
const QMB: (f64, f64) = (1_350.0, 1_824.0);
const SLMB: (f64, f64) = (1_616.0, 2_184.0);
const QI: (f64, f64) = (1_816.0, 2_455.0);
const MSP_RESOURCES: (f64, f64) = (9_950.0, 14_910.0);
/// Medicare Part B standard premium per month.
const PART_B: f64 = 202.90;
/// Extra Help: yearly income limit and resource limit, individual, couple.
const EXTRA_HELP: (f64, f64) = (23_940.0, 32_460.0);
const EXTRA_HELP_RESOURCES: (f64, f64) = (18_090.0, 36_100.0);
/// 135 percent of the federal poverty guideline for one person in the 48
/// contiguous states, per year (the Lifeline limit).
const FPL_135_ONE: f64 = 21_546.0;
const LIFELINE: f64 = 9.25;
/// Earned Income Tax Credit by number of children (0, 1, 2, 3 or more):
/// income limit single, income limit joint, largest credit.
const EITC: [(f64, f64, f64); 4] = [
    (19_540.0, 26_820.0, 664.0),
    (51_593.0, 58_863.0, 4_427.0),
    (58_629.0, 65_899.0, 7_316.0),
    (62_974.0, 70_244.0, 8_231.0),
];
/// Deduction for people aged 65 or over, and where it starts to shrink:
/// single, joint.
const SENIOR_DEDUCTION: f64 = 6_000.0;
const SENIOR_PHASE_OUT: (f64, f64) = (75_000.0, 150_000.0);
/// Credit for the elderly or the disabled: income limit single, joint
/// (2023 edition of Publication 524).
const ELDERLY_CREDIT: (f64, f64) = (17_500.0, 25_000.0);

const USA_SSD: Source = Source {
    label: "USA.gov: Social Security disability, SSDI and SSI",
    url: "https://www.usa.gov/social-security-disability",
};
const MSP: Source = Source {
    label: "Medicare.gov: Medicare Savings Programs",
    url: "https://www.medicare.gov/basics/costs/help/medicare-savings-programs",
};
const LIS: Source = Source {
    label: "Medicare.gov: Help with drug costs (Extra Help)",
    url: "https://www.medicare.gov/basics/costs/help/drug-costs",
};
const SNAP: Source = Source {
    label: "USA.gov: Food stamps (SNAP)",
    url: "https://www.usa.gov/food-stamps",
};
const ENERGY: Source = Source {
    label: "USA.gov: Help with energy bills",
    url: "https://www.usa.gov/help-with-energy-bills",
};
const LIFELINE_SOURCE: Source = Source {
    label: "USAC Lifeline Support: How to qualify",
    url: "https://www.lifelinesupport.org/how-to-qualify/",
};
const EITC_SOURCE: Source = Source {
    label: "IRS: Earned Income Tax Credit tables",
    url: "https://www.irs.gov/credits-deductions/individuals/earned-income-tax-credit/earned-income-and-earned-income-tax-credit-eitc-tables",
};
const SENIOR: Source = Source {
    label: "IRS: Tax deductions for working Americans and seniors",
    url: "https://www.irs.gov/newsroom/working-families-tax-cuts-tax-deductions-for-working-americans-and-seniors",
};
const ELDERLY: Source = Source {
    label: "IRS: Credit for the elderly or the disabled",
    url:
        "https://www.irs.gov/credits-deductions/individuals/credit-for-the-elderly-or-the-disabled",
};
const UI: Source = Source {
    label: "USA.gov: Unemployment benefits",
    url: "https://www.usa.gov/unemployment-benefits",
};
const HC_JOBLOSS: Source = Source {
    label: "HealthCare.gov: If you lose job-based coverage",
    url: "https://www.healthcare.gov/have-job-based-coverage/if-you-lose-job-based-coverage/",
};
const COBRA: Source = Source {
    label: "U.S. Department of Labor: Continuation of Health Coverage (COBRA)",
    url: "https://www.dol.gov/general/topic/health-plans/cobra",
};
const LTSS: Source = Source {
    label: "Medicaid.gov: Long Term Services and Supports",
    url: "https://www.medicaid.gov/medicaid/long-term-services-supports",
};
const SENIOR_FOOD: Source = Source {
    label: "USA.gov: Food assistance programs for older adults",
    url: "https://www.usa.gov/senior-food-programs",
};
const ELDERCARE: Source = Source {
    label: "Eldercare Locator, Administration for Community Living",
    url: "https://eldercare.acl.gov/home",
};

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// `yes` when `met`, otherwise `No`.
fn when(met: bool, yes: Fit) -> Fit {
    if met {
        yes
    } else {
        Fit::No
    }
}

/// Support a household in the United States could claim, by the answers in
/// `input`. `None` when there is no table for `year`.
pub fn us_support(input: &SupportInput, year: u16) -> Option<SupportReport> {
    if !US_SUPPORT_YEARS.contains(&year) {
        return None;
    }
    let income = clean(input.net_income);
    let yearly = income * 12.0;
    let savings = clean(input.savings);
    let couple = input.adults.max(1) >= 2;
    let pick = |pair: (f64, f64)| if couple { pair.1 } else { pair.0 };
    let age = input.age;
    let senior = age >= 65;
    // Medicare: from 65, or earlier after 24 months of disability benefits.
    let medicare = senior || input.pensioner;

    let ssi_fit = when(
        (senior || input.disability) && income < pick(SSI) && savings <= pick(SSI_RESOURCES),
        Fit::Likely,
    );
    let msp_level = if income <= pick(QMB) {
        Some(pick(QMB))
    } else if income <= pick(SLMB) {
        Some(pick(SLMB))
    } else if income <= pick(QI) {
        Some(pick(QI))
    } else {
        None
    };
    let msp = medicare && msp_level.is_some() && savings <= pick(MSP_RESOURCES);
    let extra_help =
        medicare && yearly <= pick(EXTRA_HELP) && savings <= pick(EXTRA_HELP_RESOURCES);

    let eitc = EITC[(input.children as usize).min(3)];
    let eitc_limit = if couple { eitc.1 } else { eitc.0 };
    // One person with no child: the federal poverty guideline is known.
    let one_person = input.adults.max(1) == 1 && input.children == 0;
    let below_135 = one_person && yearly <= FPL_135_ONE;
    let below_185 = one_person && yearly <= FPL_135_ONE / 1.35 * 1.85;
    // A yardstick for "low income" where the states set the limits: one of
    // the federal tests above is met, or the income is below the limit of
    // the Earned Income Tax Credit for this household.
    let low_income =
        ssi_fit == Fit::Likely || msp || extra_help || below_135 || yearly <= eitc_limit;

    let mut entries = vec![
        SupportEntry {
            key: "ssi",
            group: Group::Income,
            fit: ssi_fit,
            little_known: false,
            vienna_only: false,
            name: "Supplemental Security Income (SSI)",
            gives: "A monthly federal payment for people aged 65 or over, or with a disability, who have little or no income. No work history is needed. The limit shown is the full federal payment per month; some states add to it.",
            how: "Income and what you own both count: resources of at most 2,000 for one person and 3,000 for a couple. Apply online, by phone or in person with the Social Security Administration.",
            income_limit: (senior || input.disability).then_some(pick(SSI)),
            amount: None,
            figures_year: FIGURES,
            source: USA_SSD,
        },
        SupportEntry {
            key: "medicare_savings",
            group: Group::Health,
            fit: when(msp, Fit::Likely),
            little_known: false,
            vienna_only: false,
            name: "Medicare Savings Programs",
            gives: "Your state pays the Medicare Part B premium; at the lowest income level (QMB) also deductibles, coinsurance and copayments. The amount shown is the standard Part B premium per month. The limit shown is that of the level your income falls in.",
            how: "For people with Medicare whose monthly income is below the limit and whose resources are at most 9,950 for one person or 14,910 for a couple. Getting it also brings Extra Help with drug costs without applying. The states run it: contact your state to apply.",
            income_limit: medicare.then_some(msp_level.unwrap_or(pick(QI))),
            amount: msp.then_some(PART_B),
            figures_year: FIGURES,
            source: MSP,
        },
        SupportEntry {
            key: "extra_help",
            group: Group::Health,
            fit: when(extra_help, Fit::Likely),
            little_known: false,
            vienna_only: false,
            name: "Extra Help with Medicare drug costs",
            gives: "No premium and no deductible for the Medicare drug plan, and low fixed prices per drug. The limit shown is the income limit per month.",
            how: "For people with Medicare drug coverage whose yearly income is at most 23,940 (32,460 for a couple) and whose resources are at most 18,090 (36,100). People with full Medicaid, a Medicare Savings Program or SSI get it automatically; others apply through Social Security. A State Health Insurance Assistance Program (SHIP) helps for free.",
            income_limit: medicare.then(|| cents(pick(EXTRA_HELP) / 12.0)),
            amount: None,
            figures_year: FIGURES,
            source: LIS,
        },
        SupportEntry {
            key: "snap",
            group: Group::Income,
            fit: when(low_income || input.jobless, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "SNAP (food assistance)",
            gives: "Money for food each month on an Electronic Benefits Transfer (EBT) card.",
            how: "For households with a low income; each state sets its requirements, and income and money in the bank count. Apply with your state or local SNAP office.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: SNAP,
        },
        SupportEntry {
            key: "liheap",
            group: Group::Energy,
            fit: when(low_income || input.jobless, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "LIHEAP (help with energy bills)",
            gives: "Help with heating or cooling bills, and emergency help in an energy crisis.",
            how: "Based on income; each state and territory sets its own rules. Apply through the LIHEAP office of your state, online in some places and in person in others.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: ENERGY,
        },
        SupportEntry {
            key: "weatherization",
            group: Group::Energy,
            fit: when(low_income, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Weatherization Assistance Program",
            gives: "Energy-saving improvements to your home, which lower the bills for good.",
            how: "For households with a low income. Contact the Weatherization Assistance Program office of your state.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: ENERGY,
        },
        SupportEntry {
            key: "lifeline",
            group: Group::Energy,
            fit: if below_135 || ssi_fit == Fit::Likely {
                Fit::Likely
            } else {
                when(low_income, Fit::Check)
            },
            little_known: false,
            vienna_only: false,
            name: "Lifeline (phone or internet discount)",
            gives: "Up to 9.25 a month off phone or internet service, and up to 34.25 on Tribal lands. The amount shown is per month.",
            how: "For households with an income at or below 135 % of the federal poverty guidelines (21,546 a year for one person in the 48 contiguous states), or that take part in Medicaid, SNAP, SSI, federal public housing assistance or the Veterans Pension. Apply online, by mail, or through a phone or internet company that takes part.",
            income_limit: one_person.then(|| cents(FPL_135_ONE / 12.0)),
            amount: (low_income || ssi_fit == Fit::Likely).then_some(LIFELINE),
            figures_year: FIGURES,
            source: LIFELINE_SOURCE,
        },
        SupportEntry {
            key: "eitc",
            group: Group::Income,
            fit: when(yearly > 0.0 && yearly <= eitc_limit && !input.pensioner, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Earned Income Tax Credit (EITC)",
            gives: "A tax credit for people who work and earn a low or moderate income; it is paid out even when no tax is owed. The amount shown is the largest credit per year for your number of children. The limit shown is the yearly income limit as a monthly figure.",
            how: "Needs income from work, and investment income of at most 12,200 a year. The limits are in adjusted gross income, which differs from take-home pay. Claim it in your federal tax return.",
            income_limit: Some(cents(eitc_limit / 12.0)),
            amount: (yearly > 0.0 && yearly <= eitc_limit && !input.pensioner).then_some(eitc.2),
            figures_year: FIGURES,
            source: EITC_SOURCE,
        },
        SupportEntry {
            key: "senior_deduction",
            group: Group::Income,
            fit: if senior && yearly <= pick(SENIOR_PHASE_OUT) {
                Fit::Likely
            } else {
                when(senior, Fit::Check)
            },
            little_known: false,
            vienna_only: false,
            name: "Deduction for people aged 65 or over",
            gives: "An extra deduction of 6,000 per person aged 65 or over in the tax years 2025 to 2028. The amount shown is the deduction per person, not the tax it saves.",
            how: "For people who are 65 by the end of the tax year, whether they itemize or not; married people must file jointly. It shrinks above a modified adjusted gross income of 75,000 (150,000 for joint filers). Claim it in your federal tax return.",
            income_limit: senior.then(|| cents(pick(SENIOR_PHASE_OUT) / 12.0)),
            amount: senior.then_some(SENIOR_DEDUCTION),
            figures_year: FIGURES,
            source: SENIOR,
        },
        SupportEntry {
            key: "elderly_credit",
            group: Group::Income,
            fit: when(
                (senior || input.disability) && yearly < pick(ELDERLY_CREDIT),
                Fit::Check,
            ),
            little_known: false,
            vienna_only: false,
            name: "Credit for the elderly or the disabled",
            gives: "A federal tax credit of 15 % of a base amount, limited to the tax you owe.",
            how: "For people aged 65 or over, or retired on permanent and total disability, with an adjusted gross income under 17,500 (25,000 for a couple where both qualify) and low nontaxable Social Security. The income limits are from the 2023 edition of IRS Publication 524. Claim it with Schedule R of Form 1040.",
            income_limit: (senior || input.disability).then(|| cents(pick(ELDERLY_CREDIT) / 12.0)),
            amount: None,
            figures_year: 2023,
            source: ELDERLY,
        },
        SupportEntry {
            key: "unemployment_insurance",
            group: Group::Income,
            fit: when(input.jobless && !senior, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Unemployment insurance",
            gives: "A weekly payment after losing a job through no fault of your own, in most states for up to 26 weeks. Amounts and weeks differ widely between the states. It is taxable income.",
            how: "File with the program of the state where you worked, as soon as possible after the job ends, online or by phone. Have the addresses and dates of your former jobs ready. States ask you to look for work and to confirm that regularly.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: UI,
        },
        SupportEntry {
            key: "marketplace_job_loss",
            group: Group::Health,
            fit: when(input.jobless && !medicare, Fit::Likely),
            little_known: false,
            vienna_only: false,
            name: "Marketplace health plan after a job loss",
            gives: "Losing health cover from a job opens a Special Enrollment Period: you can buy a Marketplace plan outside the yearly enrollment time. Cover starts on the first day of the month after the job-based cover ends.",
            how: "Apply at HealthCare.gov or your state's Marketplace within 60 days of losing the cover. The end of COBRA cover counts too; dropping COBRA by choice does not.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: HC_JOBLOSS,
        },
        SupportEntry {
            key: "cobra",
            group: Group::Health,
            fit: when(input.jobless && !medicare, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "COBRA (keeping the employer's health plan)",
            gives: "The right to stay in the former employer's group health plan for 18 months after a job loss. You pay the whole premium, up to 102 % of the cost to the plan.",
            how: "For plans of employers with 20 or more employees. You have 60 days to choose it and 45 days after that for the first payment. Compare it with a Marketplace plan before you decide.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: COBRA,
        },
        SupportEntry {
            key: "ssdi",
            group: Group::Income,
            fit: when(input.disability && !senior, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Social Security Disability Insurance (SSDI)",
            gives: "A monthly payment for people who can no longer work because of a disability and who worked long enough with Social Security tax paid. Medicare follows after 24 months of benefits.",
            how: "It depends on your age, the disability and how long you worked. Payments start after a waiting period of five months. Apply online, by phone or in person with the Social Security Administration.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: USA_SSD,
        },
        SupportEntry {
            key: "medicaid_long_term_care",
            group: Group::Care,
            fit: when(input.care_need, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Medicaid for long-term care",
            gives: "Medicaid is the main payer of long-term care in the country: care in a nursing facility and care at home or in the community. Medicare does not pay for long stays.",
            how: "The state Medicaid programs decide, with limits on income and on what you own; part of a couple's income and resources is protected for the spouse at home. States must seek repayment from the estate of people aged 55 or over, though not while a spouse, a child under 21 or a blind or disabled child survives. Apply with your state Medicaid agency.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: LTSS,
        },
        SupportEntry {
            key: "senior_food",
            group: Group::Income,
            fit: if age >= 60 && below_185 {
                Fit::Likely
            } else {
                when(age >= 60 && (low_income || !one_person), Fit::Check)
            },
            little_known: false,
            vienna_only: false,
            name: "Food programs for people aged 60 or over",
            gives: "Coupons for fresh fruit, vegetables, honey and herbs at farmers markets (Senior Farmers Market Nutrition Program), and a monthly package of food (Commodity Supplemental Food Program).",
            how: "For people aged 60 or over with an income at or below 185 % of the federal poverty guidelines, in the states that take part. Apply through your state's program.",
            income_limit: (age >= 60 && one_person)
                .then(|| cents(FPL_135_ONE / 1.35 * 1.85 / 12.0)),
            amount: None,
            figures_year: FIGURES,
            source: SENIOR_FOOD,
        },
        SupportEntry {
            key: "eldercare_locator",
            group: Group::Care,
            fit: when(age >= 60 || input.care_need, Fit::Likely),
            little_known: false,
            vienna_only: false,
            name: "Eldercare Locator",
            gives: "A free public service that points you to local help for older people: meals, transport, care at home, support for carers.",
            how: "Phone or text 1-800-677-1116, or search on the website. It is run by the Administration for Community Living.",
            income_limit: None,
            amount: None,
            figures_year: FIGURES,
            source: ELDERCARE,
        },
    ];

    entries.sort_by_key(|entry| match entry.fit {
        Fit::Likely => 0,
        Fit::Check => 1,
        Fit::No => 2,
    });
    let count = |fit: Fit| entries.iter().filter(|entry| entry.fit == fit).count() as u32;
    Some(SupportReport {
        likely: count(Fit::Likely),
        check: count(Fit::Check),
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::expect_used)]
    fn report(input: &SupportInput) -> SupportReport {
        us_support(input, 2026).expect("2026 has a table")
    }

    fn entry<'a>(report: &'a SupportReport, key: &str) -> Option<&'a SupportEntry> {
        report.entries.iter().find(|entry| entry.key == key)
    }

    fn fit(report: &SupportReport, key: &str) -> Fit {
        entry(report, key).map_or(Fit::No, |entry| entry.fit)
    }

    #[test]
    fn a_low_income_at_70_brings_ssi_and_the_medicare_help() {
        let input = SupportInput {
            age: 70,
            net_income: 900.0,
            savings: 1_500.0,
            ..Default::default()
        };
        let r = report(&input);
        assert_eq!(fit(&r, "ssi"), Fit::Likely);
        assert_eq!(fit(&r, "medicare_savings"), Fit::Likely);
        // 900 is within the lowest level, QMB.
        let msp = entry(&r, "medicare_savings");
        assert_eq!(msp.and_then(|e| e.income_limit), Some(1_350.0));
        assert_eq!(msp.and_then(|e| e.amount), Some(202.9));
        assert_eq!(fit(&r, "extra_help"), Fit::Likely);
        assert_eq!(fit(&r, "lifeline"), Fit::Likely);
        assert_eq!(fit(&r, "senior_food"), Fit::Likely);
        assert_eq!(fit(&r, "senior_deduction"), Fit::Likely);
        assert_eq!(fit(&r, "eldercare_locator"), Fit::Likely);
        assert_eq!(fit(&r, "snap"), Fit::Check);
        assert_eq!(fit(&r, "unemployment_insurance"), Fit::No);
    }

    #[test]
    fn the_medicare_levels_follow_the_income_and_the_resources() {
        let mut input = SupportInput {
            age: 68,
            net_income: 1_700.0,
            ..Default::default()
        };
        // Between SLMB (1,616) and QI (1,816).
        let r = report(&input);
        assert_eq!(fit(&r, "medicare_savings"), Fit::Likely);
        assert_eq!(
            entry(&r, "medicare_savings").and_then(|e| e.income_limit),
            Some(1_816.0)
        );
        assert_eq!(fit(&r, "ssi"), Fit::No);
        input.savings = 10_000.0;
        assert_eq!(fit(&report(&input), "medicare_savings"), Fit::No);
        // Extra Help allows 18,090 and 23,940 a year (1,995 a month).
        assert_eq!(fit(&report(&input), "extra_help"), Fit::Likely);
        input.net_income = 2_000.0;
        assert_eq!(fit(&report(&input), "extra_help"), Fit::No);
    }

    #[test]
    fn a_job_loss_brings_unemployment_insurance_and_health_cover() {
        let input = SupportInput {
            age: 40,
            net_income: 0.0,
            jobless: true,
            children: 2,
            adults: 2,
            ..Default::default()
        };
        let r = report(&input);
        assert_eq!(fit(&r, "unemployment_insurance"), Fit::Check);
        assert_eq!(fit(&r, "marketplace_job_loss"), Fit::Likely);
        assert_eq!(fit(&r, "cobra"), Fit::Check);
        assert_eq!(fit(&r, "snap"), Fit::Check);
        // No income from work: no Earned Income Tax Credit.
        assert_eq!(fit(&r, "eitc"), Fit::No);
        let working = SupportInput {
            net_income: 3_000.0,
            jobless: false,
            ..input
        };
        let r = report(&working);
        assert_eq!(fit(&r, "eitc"), Fit::Check);
        // Two children, joint: 65,899 a year, largest credit 7,316.
        assert_eq!(entry(&r, "eitc").and_then(|e| e.amount), Some(7_316.0));
        assert_eq!(
            entry(&r, "eitc").and_then(|e| e.income_limit),
            Some(5_491.58)
        );
    }

    #[test]
    fn every_entry_has_its_texts_and_a_source_and_2027_uses_the_same_figures() {
        let r = report(&SupportInput::default());
        assert_eq!(r.entries.len(), 17);
        for e in &r.entries {
            assert!(!e.name.is_empty() && !e.gives.is_empty() && !e.how.is_empty());
            assert!(e.source.url.starts_with("https://"), "{}", e.key);
        }
        assert!(us_support(&SupportInput::default(), 2027).is_some());
        assert!(us_support(&SupportInput::default(), 2025).is_none());
    }
}
