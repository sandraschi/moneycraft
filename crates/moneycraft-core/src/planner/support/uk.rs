//! Support in the United Kingdom, tax year 2026 to 2027 (entered as 2026).
//!
//! The rules are those of England unless an entry says otherwise; with
//! `scotland` set, the Scottish replacements are named. Wales and Northern
//! Ireland differ in places that are not worked out here. Every figure is in
//! `docs/SOCIAL_SOURCES_UK.md` or `docs/PENSION_SOURCES_UK.md` with its page
//! and quote. No entry carries the "little known" mark: the pages read give
//! no take-up figures.

use super::{Fit, Group, SupportEntry, SupportInput, SupportReport};
use crate::planner::clean;
use crate::planner::rules::Source;

pub const UK_SUPPORT_YEARS: [u16; 1] = [2026];

/// Weekly amounts are shown per month.
const WEEKS_PER_MONTH: f64 = 52.0 / 12.0;

/// Pension Credit, Guarantee Credit per week: single, couple.
const GUARANTEE: (f64, f64) = (238.0, 363.25);
/// Pension Credit: savings ignored, and the savings that count as 1 a week.
const PC_SAVINGS: (f64, f64) = (10_000.0, 500.0);
/// Universal Credit standard allowance per month: single under 25, single
/// from 25, couple both under 25, couple with one from 25.
pub(crate) const UC_STANDARD: (f64, f64, f64, f64) = (338.58, 424.90, 528.34, 666.97);
pub(crate) const UC_CHILD: f64 = 303.94;
const UC_TAPER: f64 = 0.55;
/// Work allowance without help with housing costs.
const UC_WORK_ALLOWANCE: f64 = 710.0;
/// Universal Credit capital: lower and upper limit, and the monthly income
/// assumed for each 250 between them.
pub(crate) const UC_CAPITAL: (f64, f64) = (6_000.0, 16_000.0);
const UC_CAPITAL_STEP: (f64, f64) = (250.0, 4.35);
/// New Style Jobseeker's Allowance per week: 18 to 24, from 25.
pub(crate) const JSA: (f64, f64) = (75.65, 95.55);
/// Lower weekly rate of Attendance Allowance and of the daily living part
/// of Personal Independence Payment.
const CARE_LOWER: f64 = 76.70;
const CARERS_ALLOWANCE: f64 = 86.45;
const WARM_HOME: f64 = 150.0;
/// Winter Fuel Payment living alone: younger and older group; and the
/// yearly income above which it is taken back.
const WINTER_FUEL: (f64, f64) = (200.0, 300.0);
const WINTER_FUEL_INCOME: f64 = 35_000.0;
/// Scotland: Winter Heating Payment, once a winter.
const WINTER_HEATING_SCOTLAND: f64 = 62.0;
const MARRIAGE_ALLOWANCE: f64 = 252.0;
/// Healthy Start per week for a child aged 1 to 4.
const HEALTHY_START: f64 = 4.65;

const PC: Source = Source {
    label: "GOV.UK: Pension Credit, what you'll get",
    url: "https://www.gov.uk/pension-credit/what-youll-get",
};
const UC: Source = Source {
    label: "GOV.UK: Universal Credit, what you'll get",
    url: "https://www.gov.uk/universal-credit/what-youll-get",
};
const JSA_SOURCE: Source = Source {
    label: "GOV.UK: Jobseeker's Allowance",
    url: "https://www.gov.uk/jobseekers-allowance",
};
const COUNCIL_TAX: Source = Source {
    label: "GOV.UK: How Council Tax works, who has to pay",
    url: "https://www.gov.uk/council-tax/who-has-to-pay",
};
const CTR: Source = Source {
    label: "GOV.UK: Apply for Council Tax Reduction",
    url: "https://www.gov.uk/apply-council-tax-reduction",
};
const WHD: Source = Source {
    label: "GOV.UK: Warm Home Discount Scheme",
    url: "https://www.gov.uk/the-warm-home-discount-scheme",
};
const WFP: Source = Source {
    label: "GOV.UK: Winter Fuel Payment",
    url: "https://www.gov.uk/winter-fuel-payment",
};
const CWP: Source = Source {
    label: "GOV.UK: Cold Weather Payment",
    url: "https://www.gov.uk/cold-weather-payment",
};
const TV: Source = Source {
    label: "GOV.UK: Get a free or discounted TV licence",
    url: "https://www.gov.uk/free-discount-tv-licence",
};
const NHS_CHARGE: Source = Source {
    label: "NHS: NHS prescription charges",
    url: "https://www.nhs.uk/nhs-services/prescriptions/nhs-prescription-charges/",
};
const NHS_PPC: Source = Source {
    label: "NHS: Save money with a prescription prepayment certificate",
    url: "https://www.nhs.uk/nhs-services/prescriptions/save-money-with-a-prescription-prepayment-certificate-ppc/",
};
const NHS_LIS: Source = Source {
    label: "NHS: NHS Low Income Scheme",
    url: "https://www.nhs.uk/nhs-services/help-with-health-costs/nhs-low-income-scheme-lis/",
};
const BUS: Source = Source {
    label: "GOV.UK: Apply for an older person's bus pass",
    url: "https://www.gov.uk/apply-for-elderly-person-bus-pass",
};
const AA: Source = Source {
    label: "GOV.UK: Attendance Allowance",
    url: "https://www.gov.uk/attendance-allowance",
};
const PIP: Source = Source {
    label: "GOV.UK: Personal Independence Payment",
    url: "https://www.gov.uk/pip",
};
const CA: Source = Source {
    label: "GOV.UK: Carer's Allowance",
    url: "https://www.gov.uk/carers-allowance",
};
const MA: Source = Source {
    label: "GOV.UK: Marriage Allowance",
    url: "https://www.gov.uk/marriage-allowance",
};
const HS: Source = Source {
    label: "GOV.UK: Healthy Start",
    url: "https://www.gov.uk/healthy-start",
};
const BB: Source = Source {
    label: "GOV.UK: Apply for or renew a Blue Badge",
    url: "https://www.gov.uk/apply-blue-badge",
};
const COUNCIL_HELP: Source = Source {
    label: "GOV.UK: Get help with the cost of living from your local council",
    url: "https://www.gov.uk/cost-living-help-local-council",
};

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

fn monthly(weekly: f64) -> f64 {
    cents(weekly * WEEKS_PER_MONTH)
}

/// `yes` when `met`, otherwise `No`.
fn when(met: bool, yes: Fit) -> Fit {
    if met {
        yes
    } else {
        Fit::No
    }
}

/// Support a household in the United Kingdom could claim, by the answers in
/// `input`. `None` when there is no table for `year`.
pub fn uk_support(input: &SupportInput, year: u16) -> Option<SupportReport> {
    if !UK_SUPPORT_YEARS.contains(&year) {
        return None;
    }
    let income = clean(input.net_income);
    let savings = clean(input.savings);
    let adults = input.adults.max(1);
    let couple = adults >= 2;
    let children = f64::from(input.children);
    let age = input.age;
    let scotland = input.scotland;

    // State Pension age is 66 rising to 67 for people born from April 1960:
    // at 66 it depends on the date of birth, unless a pension is drawn.
    let pension_age = age >= 67 || (age == 66 && input.pensioner);
    let maybe_pension_age = age == 66 && !input.pensioner;

    // Pension Credit: the Guarantee Credit level for this household.
    let guarantee = monthly(if couple { GUARANTEE.1 } else { GUARANTEE.0 });
    let assumed = ((savings - PC_SAVINGS.0).max(0.0) / PC_SAVINGS.1).floor() * WEEKS_PER_MONTH;
    let pc_gap = guarantee - income - assumed;
    let pc_fit = if pc_gap <= 0.0 {
        Fit::No
    } else if pension_age && !couple {
        Fit::Likely
    } else {
        // A couple: both must have reached State Pension age.
        when(pension_age || maybe_pension_age, Fit::Check)
    };

    // Universal Credit without help with rent, income taken as take-home pay.
    let uc_open = age >= 18 && !pension_age && savings <= UC_CAPITAL.1;
    let standard = match (couple, age >= 25) {
        (false, false) => UC_STANDARD.0,
        (false, true) => UC_STANDARD.1,
        (true, false) => UC_STANDARD.2,
        (true, true) => UC_STANDARD.3,
    };
    let from_capital =
        ((savings - UC_CAPITAL.0).max(0.0) / UC_CAPITAL_STEP.0).floor() * UC_CAPITAL_STEP.1;
    let uc_most = (standard + UC_CHILD * children - from_capital).max(0.0);
    let allowance = if input.children > 0 || input.disability {
        UC_WORK_ALLOWANCE
    } else {
        0.0
    };
    let uc_award = uc_most - UC_TAPER * (income - allowance).max(0.0);
    let uc_fit = if !uc_open {
        Fit::No
    } else if uc_award > 0.0 {
        Fit::Likely
    } else {
        Fit::Check
    };
    let on_uc = uc_fit == Fit::Likely;
    let on_pc = pc_fit != Fit::No;
    let low_income = on_uc || on_pc;

    let living_alone = adults == 1;
    let winter_fuel_fit = if living_alone && income * 12.0 > WINTER_FUEL_INCOME {
        Fit::No
    } else if age >= 67 {
        Fit::Likely
    } else {
        when(age == 66, Fit::Check)
    };

    let mut entries = vec![
        SupportEntry {
            key: "pension_credit",
            group: Group::Income,
            fit: pc_fit,
            little_known: false,
            vienna_only: false,
            name: "Pension Credit",
            gives: "Tops a low income up to a weekly minimum from State Pension age. The amount shown is the top-up per month. Getting it also opens other help: Council Tax Reduction, help with NHS costs, the Warm Home Discount, and a free TV licence from 75.",
            how: "For people over State Pension age in England, Scotland or Wales whose weekly income is below the Guarantee Credit level. In a couple both partners must have reached State Pension age. The first 10,000 of savings are ignored; each 500 above counts as 1 a week of income. Claim online, by phone or by post from the Pension Service.",
            income_limit: Some(guarantee),
            amount: (pc_fit != Fit::No).then(|| cents(pc_gap)),
            figures_year: year,
            source: PC,
        },
        SupportEntry {
            key: "universal_credit",
            group: Group::Income,
            fit: uc_fit,
            little_known: false,
            vienna_only: false,
            name: "Universal Credit",
            gives: "A monthly payment for people of working age with a low income or out of work. The amount shown is the standard allowance and the child amounts less 55p for each pound of take-home pay, before any help with rent. The limit shown is where that reaches zero; with help with rent it is higher.",
            how: "For people aged 18 or over and under State Pension age with 16,000 or less in savings. Savings above 6,000 lower the payment. Claim online; the first payment comes about five weeks later and an advance can be asked for. Other benefits such as Jobseeker's Allowance are taken off the payment. In Scotland it can be paid twice a month.",
            income_limit: uc_open.then(|| cents(uc_most / UC_TAPER + allowance)),
            amount: on_uc.then(|| cents(uc_award)),
            figures_year: year,
            source: UC,
        },
        SupportEntry {
            key: "new_style_jsa",
            group: Group::Income,
            fit: when(input.jobless && age >= 18 && !pension_age, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "New Style Jobseeker's Allowance",
            gives: "A payment every two weeks for up to 182 days after losing a job. Savings and a partner's income do not count. The amount shown is the rate for your age per month.",
            how: "For people who worked as employees and paid National Insurance, usually in the last two full tax years, and who work less than 16 hours a week. Claim online; Jobcentre Plus then invites you to an interview where you agree what you will do to find work. It can be claimed together with Universal Credit.",
            income_limit: None,
            amount: (input.jobless && age >= 18 && !pension_age)
                .then(|| monthly(if age >= 25 { JSA.1 } else { JSA.0 })),
            figures_year: year,
            source: JSA_SOURCE,
        },
        SupportEntry {
            key: "uk_council_single",
            group: Group::Income,
            fit: when(living_alone, Fit::Likely),
            little_known: false,
            vienna_only: false,
            name: "Council Tax: single person discount",
            gives: "25 % off the Council Tax bill for an adult who lives alone, or when everyone else in the home is not counted, such as full-time students.",
            how: "Not automatic: apply to your local council. A home where nobody is counted gets 50 % off. A home adapted for a disabled person can be billed one band lower.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: COUNCIL_TAX,
        },
        SupportEntry {
            key: "uk_council_reduction",
            group: Group::Income,
            fit: when(low_income || input.jobless, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Council Tax Reduction",
            gives: "Lowers the Council Tax bill for people on a low income or on benefits, by up to the whole bill.",
            how: "Each council runs its own scheme with its own rules and income limits. Apply to your local council.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: CTR,
        },
        SupportEntry {
            key: "warm_home_discount",
            group: Group::Energy,
            fit: when(low_income, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Warm Home Discount",
            gives: "150 off the electricity bill once a winter, as a credit on the bill. The amount shown is per year.",
            how: "In England and Wales it comes automatically if you get a means-tested benefit such as Universal Credit or Pension Credit, your name is on the bill and your supplier takes part; a letter comes between late October and early January. In Scotland some groups must apply to their supplier, and the number of discounts is limited. Not available in Northern Ireland.",
            income_limit: None,
            amount: low_income.then_some(WARM_HOME),
            figures_year: year,
            source: WHD,
        },
        SupportEntry {
            key: "winter_fuel",
            group: Group::Energy,
            fit: winter_fuel_fit,
            little_known: false,
            vienna_only: false,
            name: "Winter Fuel Payment",
            gives: "Between 100 and 300 towards heating, once a winter, for people born on or before 27 June 1960. The amount shown is for a person living alone.",
            how: "Paid automatically in November or December to most people; claim by 31 March 2027 if you get no listed benefit and never had it. With an income above 35,000 a year the tax office takes it back. In Scotland the Pension Age Winter Heating Payment replaces it, with the same income threshold.",
            income_limit: None,
            amount: if living_alone && !scotland && winter_fuel_fit == Fit::Likely {
                // 300 for people born before 28 September 1946.
                match age {
                    81.. => Some(WINTER_FUEL.1),
                    80 => None,
                    _ => Some(WINTER_FUEL.0),
                }
            } else {
                None
            },
            figures_year: year,
            source: WFP,
        },
        SupportEntry {
            key: "cold_weather",
            group: Group::Energy,
            fit: when(
                on_pc || (on_uc && (input.disability || input.children > 0)),
                Fit::Check,
            ),
            little_known: false,
            vienna_only: false,
            name: "Cold Weather Payment",
            gives: "25 for each run of seven days at zero degrees or below between 1 November and 31 March. In Scotland the Winter Heating Payment of 62 comes once a winter instead, whatever the weather.",
            how: "Automatic for people on Pension Credit, and for people on Universal Credit who are not working and have a health condition or a child under 5. Tell the office about a new baby or a child under 5, or no payment comes.",
            income_limit: None,
            amount: (scotland && (on_pc || (on_uc && (input.disability || input.children > 0))))
                .then_some(WINTER_HEATING_SCOTLAND),
            figures_year: year,
            source: CWP,
        },
        SupportEntry {
            key: "uk_tv_licence",
            group: Group::Energy,
            fit: when(age >= 75 && on_pc, pc_fit),
            little_known: false,
            vienna_only: false,
            name: "Free TV licence",
            gives: "A free TV licence for everyone at the address.",
            how: "For people aged 75 or over who get Pension Credit, or whose partner at the address does. Apply online or by phone; from 74 you can apply ahead. People who are registered blind get half off.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: TV,
        },
        SupportEntry {
            key: "uk_prescriptions",
            group: Group::Health,
            fit: if !(16..60).contains(&age) || (on_pc && pc_fit == Fit::Likely) {
                Fit::Likely
            } else {
                when(on_pc || on_uc, Fit::Check)
            },
            little_known: false,
            vienna_only: false,
            name: "Free NHS prescriptions",
            gives: "No charge per prescription item; the charge in England is 9.90 an item.",
            how: "In England free under 16, from 60, with the Guarantee part of Pension Credit, and on Universal Credit when take-home pay is low enough. New Style Jobseeker's Allowance alone does not make them free. If unsure at the pharmacy, pay and ask for form FP57 to claim the money back. In Wales prescriptions are free; the official page for Scotland could not be read.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: NHS_CHARGE,
        },
        SupportEntry {
            key: "uk_prepay",
            group: Group::Health,
            fit: when((16..60).contains(&age), Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Prescription prepayment certificate",
            gives: "All prescriptions for 12 months for 114.50, or for 3 months for 32.05. Worth it from 12 items a year.",
            how: "For people in England who pay for prescriptions and need them often. Buy it online, by phone or in some pharmacies.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: NHS_PPC,
        },
        SupportEntry {
            key: "nhs_low_income",
            group: Group::Health,
            fit: when(savings <= UC_CAPITAL.1 && (low_income || input.jobless), Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "NHS Low Income Scheme",
            gives: "Full or part help with prescriptions, dental treatment, eye tests, glasses and travel to treatment. A partner is covered too.",
            how: "For people with a low income and 16,000 or less in savings; it does not depend on getting a benefit. Apply online or with form HC1. Money already paid can be claimed back within three months.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: NHS_LIS,
        },
        SupportEntry {
            key: "uk_bus_pass",
            group: Group::Transport,
            fit: if pension_age || (scotland && age >= 60) {
                Fit::Likely
            } else {
                when(age >= 60 || input.disability, Fit::Check)
            },
            little_known: false,
            vienna_only: false,
            name: "Free bus pass",
            gives: "Free travel on local buses.",
            how: "In England from State Pension age; in London, Wales, Scotland and Northern Ireland from 60. Disabled people can get a pass at any age. Apply to your local council; in Scotland it is the National Entitlement Card.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: BUS,
        },
        SupportEntry {
            key: "attendance_allowance",
            group: Group::Care,
            fit: when(input.care_need && (pension_age || maybe_pension_age), Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Attendance Allowance",
            gives: "A weekly payment for people over State Pension age who need help or supervision because of illness or disability. Income and savings do not count. The amount shown is the lower rate per month.",
            how: "The help must have been needed for at least six months; having a carer is not a condition. Claim online or by post. It can raise Pension Credit and Council Tax Reduction. In Scotland apply for Pension Age Disability Payment instead.",
            income_limit: None,
            amount: (input.care_need && (pension_age || maybe_pension_age))
                .then(|| monthly(CARE_LOWER)),
            figures_year: year,
            source: AA,
        },
        SupportEntry {
            key: "pip",
            group: Group::Care,
            fit: when(
                (input.disability || input.care_need) && age >= 16 && !pension_age,
                Fit::Check,
            ),
            little_known: false,
            vienna_only: false,
            name: "Personal Independence Payment (PIP)",
            gives: "A payment every four weeks for people aged 16 to State Pension age with a long-term condition or disability, in a daily living part and a mobility part. Income and savings do not count. The amount shown is the lower daily living rate per month.",
            how: "The difficulties must be expected to last at least 12 months. Start the claim by phone, then return the form within one month; an assessment follows. In Scotland apply for Adult Disability Payment instead.",
            income_limit: None,
            amount: ((input.disability || input.care_need) && age >= 16 && !pension_age)
                .then(|| monthly(CARE_LOWER)),
            figures_year: year,
            source: PIP,
        },
        SupportEntry {
            key: "carers_allowance",
            group: Group::Care,
            fit: when(input.carer && age >= 16, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Carer's Allowance",
            gives: "A weekly payment for people who care for someone at least 35 hours a week. The amount shown is per month.",
            how: "The person cared for must get a disability benefit such as Attendance Allowance or PIP. Your own earnings must be 204 a week or less after tax and expenses, and a State Pension of the same amount or more rules it out. Claim online; it can be backdated three months. In Scotland apply for Carer Support Payment instead.",
            income_limit: None,
            amount: (input.carer && age >= 16).then(|| monthly(CARERS_ALLOWANCE)),
            figures_year: year,
            source: CA,
        },
        SupportEntry {
            key: "marriage_allowance",
            group: Group::Income,
            fit: when(couple, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Marriage Allowance",
            gives: "A partner with an income below the Personal Allowance passes 1,260 of it to the other, which lowers that partner's tax. The amount shown is the most it saves per year.",
            how: "For married couples and civil partners where the receiving partner pays tax at the basic rate (in Scotland the starter, basic or intermediate rate). Apply online; it renews by itself and can be backdated to 6 April 2022.",
            income_limit: None,
            amount: couple.then_some(MARRIAGE_ALLOWANCE),
            figures_year: year,
            source: MA,
        },
        SupportEntry {
            key: "healthy_start",
            group: Group::Health,
            fit: when(input.children > 0 && on_uc, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Healthy Start",
            gives: "A prepaid card for milk, fruit and vegetables, and free vitamins, for pregnant women and children under 4. The amount shown is for one child aged 1 to 4 per month; a baby under 1 gets twice that.",
            how: "For families on Universal Credit with take-home pay of 408 a month or less, and some other benefits. Apply online. In Scotland Best Start Foods replaces it.",
            income_limit: None,
            amount: (input.children > 0 && on_uc).then(|| monthly(HEALTHY_START)),
            figures_year: year,
            source: HS,
        },
        SupportEntry {
            key: "blue_badge",
            group: Group::Transport,
            fit: when(input.disability, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Blue Badge",
            gives: "Parking close to where you are going, for people with a disability or a health condition that affects walking. Usually valid for three years.",
            how: "Automatic with some benefits, such as PIP with 8 points or more for moving around; otherwise the local council decides. Apply online. It costs up to 10 in England and 20 in Scotland and is free in Wales.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: BB,
        },
        SupportEntry {
            key: "crisis_fund",
            group: Group::Income,
            fit: when(low_income || input.jobless, Fit::Check),
            little_known: false,
            vienna_only: false,
            name: "Help from your local council in a crisis",
            gives: "Help with energy and water bills, food and essential items when money runs out. It does not lower any benefit.",
            how: "In England councils pay it from the Crisis and Resilience Fund, which replaced the Household Support Fund in April 2026; you do not have to be on benefits, and each council sets its rules. In Scotland it is the Scottish Welfare Fund with its Crisis Grant and Community Care Grant, in Wales the Discretionary Assistance Fund. Ask your local council.",
            income_limit: None,
            amount: None,
            figures_year: year,
            source: COUNCIL_HELP,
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
        uk_support(input, 2026).expect("2026 has a table")
    }

    fn entry<'a>(report: &'a SupportReport, key: &str) -> Option<&'a SupportEntry> {
        report.entries.iter().find(|entry| entry.key == key)
    }

    fn fit(report: &SupportReport, key: &str) -> Fit {
        entry(report, key).map_or(Fit::No, |entry| entry.fit)
    }

    fn amount(report: &SupportReport, key: &str) -> Option<f64> {
        entry(report, key).and_then(|entry| entry.amount)
    }

    #[test]
    fn a_single_pensioner_below_the_guarantee_level_gets_the_gap() {
        let input = SupportInput {
            age: 72,
            net_income: 900.0,
            pensioner: true,
            ..Default::default()
        };
        let r = report(&input);
        // 238 a week is 1,031.33 a month.
        assert_eq!(
            entry(&r, "pension_credit").and_then(|e| e.income_limit),
            Some(1031.33)
        );
        assert_eq!(fit(&r, "pension_credit"), Fit::Likely);
        assert_eq!(amount(&r, "pension_credit"), Some(131.33));
        assert_eq!(fit(&r, "universal_credit"), Fit::No);
        assert_eq!(fit(&r, "winter_fuel"), Fit::Likely);
        assert_eq!(amount(&r, "winter_fuel"), Some(200.0));
        assert_eq!(fit(&r, "uk_prescriptions"), Fit::Likely);
        assert_eq!(fit(&r, "uk_bus_pass"), Fit::Likely);
        assert_eq!(fit(&r, "uk_council_single"), Fit::Likely);
        // Under 75: no free TV licence yet.
        assert_eq!(fit(&r, "uk_tv_licence"), Fit::No);
        assert!(uk_support(&input, 2027).is_none());
    }

    #[test]
    fn savings_count_as_income_for_pension_credit() {
        let input = SupportInput {
            age: 80,
            net_income: 900.0,
            pensioner: true,
            savings: 20_000.0,
            ..Default::default()
        };
        // 10,000 over the ignored amount is 20 a week, 86.67 a month:
        // 1,031.33 less 900 less 86.67, in exact figures 44.66.
        assert_eq!(amount(&report(&input), "pension_credit"), Some(44.66));
        let rich = SupportInput {
            savings: 30_000.0,
            ..input
        };
        assert_eq!(fit(&report(&rich), "pension_credit"), Fit::No);
    }

    #[test]
    fn universal_credit_tapers_with_pay_and_stops_at_the_capital_limit() {
        let input = SupportInput {
            age: 30,
            net_income: 500.0,
            ..Default::default()
        };
        let r = report(&input);
        // 424.90 less 55 % of 500.
        assert_eq!(amount(&r, "universal_credit"), Some(149.9));
        assert_eq!(fit(&r, "universal_credit"), Fit::Likely);
        // With a child: 728.84, and the first 710 of pay are free.
        let family = SupportInput {
            children: 1,
            net_income: 1_000.0,
            ..input.clone()
        };
        assert_eq!(amount(&report(&family), "universal_credit"), Some(569.34));
        let earner = SupportInput {
            net_income: 3_000.0,
            ..input.clone()
        };
        assert_eq!(fit(&report(&earner), "universal_credit"), Fit::Check);
        let saver = SupportInput {
            savings: 16_001.0,
            ..input
        };
        assert_eq!(fit(&report(&saver), "universal_credit"), Fit::No);
    }

    #[test]
    fn scotland_changes_the_bus_pass_and_the_winter_payments() {
        let input = SupportInput {
            age: 61,
            net_income: 300.0,
            disability: true,
            ..Default::default()
        };
        assert_eq!(fit(&report(&input), "uk_bus_pass"), Fit::Check);
        assert_eq!(amount(&report(&input), "cold_weather"), None);
        let scot = SupportInput {
            scotland: true,
            ..input
        };
        let r = report(&scot);
        assert_eq!(fit(&r, "uk_bus_pass"), Fit::Likely);
        assert_eq!(amount(&r, "cold_weather"), Some(62.0));
    }

    #[test]
    fn a_job_loss_and_caring_bring_their_entries() {
        let input = SupportInput {
            age: 45,
            jobless: true,
            carer: true,
            adults: 2,
            ..Default::default()
        };
        let r = report(&input);
        // 95.55 a week.
        assert_eq!(amount(&r, "new_style_jsa"), Some(414.05));
        assert_eq!(amount(&r, "carers_allowance"), Some(374.62));
        assert_eq!(fit(&r, "marriage_allowance"), Fit::Check);
        assert_eq!(fit(&r, "uk_council_single"), Fit::No);
        assert_eq!(fit(&r, "attendance_allowance"), Fit::No);
    }

    #[test]
    fn every_entry_has_its_texts_and_a_source() {
        let r = report(&SupportInput::default());
        assert_eq!(r.entries.len(), 20);
        for e in &r.entries {
            assert!(!e.name.is_empty() && !e.gives.is_empty() && !e.how.is_empty());
            assert!(e.source.url.starts_with("https://"), "{}", e.key);
            assert!(!e.little_known && !e.vienna_only);
        }
    }
}
