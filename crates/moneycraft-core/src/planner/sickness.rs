//! A long illness: who pays in which order, for how long and about how
//! much, what comes after (rehabilitation, invalidity pension, disability
//! benefit), and the steps to take.
//!
//! A sequence with amounts where the offices publish a rule. What depends
//! on a person's insurance record or a medical finding has no amount.
//! Figures and quotes: `docs/SOCIAL_SOURCES_AT_WORK.md` (sections 5 and 6),
//! `docs/SOCIAL_SOURCES_UK.md` (sections 4, 5 and 7) and
//! `docs/SOCIAL_SOURCES_US.md` (sections 6 to 8).

use serde::{Deserialize, Serialize};

use super::clean;
use super::job_loss::{cents, runway, Step, WEEKS_PER_MONTH};
use super::rules::Source;
use super::rules_at::at_rules;
use super::salary_at::{at_net_salary, AtSalaryInput};
use super::support::uk::{JSA, UC_CAPITAL, UC_STANDARD};

pub const AT_SICKNESS_YEARS: [u16; 2] = [2026, 2027];
pub const UK_SICKNESS_YEARS: [u16; 1] = [2026];
pub const US_SICKNESS_YEARS: [u16; 2] = [2026, 2027];

const DAYS_PER_MONTH: f64 = 365.0 / 12.0;

// Austria.
/// Krankengeld from day 43 as a share of the assessment basis.
const AT_SICK_RATE: f64 = 0.60;
/// Krankengeld is free of wage tax up to this much a day, 20 % above it.
const AT_TAX_FREE_DAILY: f64 = 30.0;
const AT_TAX_ABOVE: f64 = 0.20;
/// Weeks of half pay after the weeks of full pay.
const AT_HALF_PAY_WEEKS: f64 = 4.0;

// United Kingdom, 2026 to 2027.
const UK_SSP_WEEKLY: f64 = 123.25;
const UK_SSP_SHARE: f64 = 0.80;
const UK_SSP_WEEKS: f64 = 28.0;
const UK_ESA_ASSESSMENT_WEEKS: f64 = 13.0;
/// New Style ESA in the support group, a week.
const UK_ESA_SUPPORT: f64 = 145.90;
/// Universal Credit health element for claims from 6 April 2026, a month.
const UK_UC_HEALTH: f64 = 217.26;

// USA.
/// Months before the first SSDI payment.
const US_SSDI_WAIT_MONTHS: f64 = 5.0;
/// SSI federal payment a month: (single, couple) for 2026 and 2027.
const US_SSI: [(f64, f64); 2] = [(994.0, 1_491.0), (1_029.0, 1_544.0)];
/// SSI resource limits: single, couple.
const US_SSI_RESOURCES: (f64, f64) = (2_000.0, 3_000.0);

const OEGK_EFZ: Source = Source {
    label: "OeGK: Entgeltfortzahlung im Krankheitsfall",
    url: "https://www.gesundheitskasse.at/cdscontent/?contentid=10007.904712&portal=oegkdgportal",
};
const OEGK_KG: Source = Source {
    label: "OeGK: Krankengeld",
    url: "https://www.gesundheitskasse.at/krankengeld",
};
const PV_IV: Source = Source {
    label: "PV: Invaliditaets- und Berufsunfaehigkeitspension",
    url: "https://www.pv.at/web/pension/pensionsarten/invaliditaets-und-berufsunfaehigkeitspension",
};
const PV_REHA: Source = Source {
    label: "PV: Rehabilitationsgeld, Umschulungsgeld",
    url: "https://www.pv.at/web/pension/pensionsarten/invaliditaets-und-berufsunfaehigkeitspension/rehabilitationsgeld-umschulungsgeld",
};
const UK_SSP: Source = Source {
    label: "GOV.UK: Statutory Sick Pay",
    url: "https://www.gov.uk/statutory-sick-pay/what-youll-get",
};
const UK_ESA: Source = Source {
    label: "GOV.UK: Employment and Support Allowance",
    url: "https://www.gov.uk/employment-support-allowance/what-youll-get",
};
const UK_UC_HEALTH_SOURCE: Source = Source {
    label: "GOV.UK: Health conditions, disability and Universal Credit",
    url: "https://www.gov.uk/health-conditions-disability-universal-credit/report-health-condition-disability",
};
const US_SSD: Source = Source {
    label: "USA.gov: Social Security disability, SSDI and SSI",
    url: "https://www.usa.gov/social-security-disability",
};
const US_SSA_2027: Source = Source {
    label: "SSA: Cost-of-Living Increase and Other Determinations for 2027",
    url: "https://www.govinfo.gov/content/pkg/FR-2026-10-26/html/2026-21796.htm",
};
const US_EDD: Source = Source {
    label: "California EDD: State Disability Insurance",
    url: "https://edd.ca.gov/en/disability/about_the_state_disability_insurance_sdi_program/",
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SicknessInput {
    /// Pay before tax per month. Austria: the monthly salary that is paid
    /// 14 times a year.
    pub gross_monthly: f64,
    /// Take-home pay per month. 0: unknown (Austria works it out itself).
    pub net_monthly: f64,
    pub age: u32,
    /// Years with the present employer (Austria: sets the weeks of full pay).
    pub years_with_employer: f64,
    /// Years of insured work in all.
    pub years_insured: f64,
    pub adults: u32,
    /// What the household spends per month.
    pub monthly_costs: f64,
    /// Cash and savings that can be used.
    pub cash: f64,
}

impl Default for SicknessInput {
    fn default() -> Self {
        Self {
            gross_monthly: 0.0,
            net_monthly: 0.0,
            age: 40,
            years_with_employer: 5.0,
            years_insured: 15.0,
            adults: 1,
            monthly_costs: 0.0,
            cash: 0.0,
        }
    }
}

/// One stretch of the illness, in order.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Stage {
    /// Stable name, for translations and tests.
    pub key: &'static str,
    pub label: &'static str,
    /// How long it lasts at most. `None`: no fixed end.
    pub weeks: Option<f64>,
    /// Money per month, after tax where the rule is known. `None`: depends
    /// on the person's record or on a plan this app cannot see.
    pub monthly: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SicknessReport {
    pub tax_year: u16,
    pub stages: Vec<Stage>,
    /// Take-home pay per month before the illness, where known.
    pub net_before_monthly: Option<f64>,
    /// Austria: insurance months needed for an invalidity pension or
    /// Rehabilitationsgeld at this age, and whether the years given reach it.
    pub waiting_months_needed: Option<u32>,
    pub waiting_met: Option<bool>,
    /// Months until the cash is used up, counting a stage without a known
    /// amount as no income. `None`: the income covers the costs to the end,
    /// or no costs were given.
    pub months_covered: Option<f64>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

fn finish(
    year: u16,
    input: &SicknessInput,
    stages: Vec<Stage>,
    net_before: Option<f64>,
    waiting: Option<(u32, bool)>,
    steps: Vec<Step>,
    sources: Vec<Source>,
) -> SicknessReport {
    let costs = clean(input.monthly_costs);
    let phases: Vec<(f64, f64)> = stages
        .iter()
        .filter_map(|stage| Some((stage.weeks? / WEEKS_PER_MONTH, stage.monthly.unwrap_or(0.0))))
        .collect();
    let last = stages
        .iter()
        .rev()
        .find(|stage| stage.weeks.is_none())
        .and_then(|stage| stage.monthly)
        .unwrap_or(0.0);
    let months_covered = (costs > 0.0)
        .then(|| runway(clean(input.cash), costs, &phases, last))
        .flatten();
    SicknessReport {
        tax_year: year,
        stages: stages
            .into_iter()
            .map(|stage| Stage {
                weeks: stage.weeks.map(|weeks| (weeks * 10.0).round() / 10.0),
                monthly: stage.monthly.map(cents),
                ..stage
            })
            .collect(),
        net_before_monthly: net_before.map(cents),
        waiting_months_needed: waiting.map(|(months, _)| months),
        waiting_met: waiting.map(|(_, met)| met),
        months_covered: months_covered.map(|months| (months * 10.0).round() / 10.0),
        steps,
        sources,
    }
}

/// Insurance months needed at `age` for the Austrian invalidity pension: 6
/// before 27, 60 up to 50, then one more for each month of age, up to 180.
pub fn at_waiting_months(age: u32) -> u32 {
    match age {
        0..=26 => 6,
        27..=50 => 60,
        _ => (60 + (age - 50) * 12).min(180),
    }
}

/// Entgeltfortzahlung, Krankengeld and what follows. `None` without a table
/// for `year`.
pub fn at_sickness(input: &SicknessInput, year: u16) -> Option<SicknessReport> {
    if !AT_SICKNESS_YEARS.contains(&year) {
        return None;
    }
    let rules = at_rules(year)?;
    let gross = clean(input.gross_monthly);
    let net = |gross_monthly: f64| {
        at_net_salary(
            &AtSalaryInput {
                gross_monthly,
                ..Default::default()
            },
            rules,
        )
        .net_annual
            / 12.0
    };
    let full = net(gross);
    let service = clean(input.years_with_employer);
    let full_weeks = if service > 25.0 {
        12.0
    } else if service > 15.0 {
        10.0
    } else if service > 1.0 {
        8.0
    } else {
        6.0
    };
    // Krankengeld: 60 % of the assessment basis from day 43, taken here as
    // the monthly pay up to the contribution ceiling; free of wage tax up to
    // 30 a day, 20 % on the rest.
    let basis_daily = gross.min(rules.hoechstbeitragsgrundlage) / 30.0;
    let after_tax = |daily: f64| daily - AT_TAX_ABOVE * (daily - AT_TAX_FREE_DAILY).max(0.0);
    let half_benefit = after_tax(AT_SICK_RATE * basis_daily / 2.0) * DAYS_PER_MONTH;
    // With the special payments no longer paid, the basis is raised by a sixth.
    let benefit = after_tax(AT_SICK_RATE * basis_daily * 7.0 / 6.0) * DAYS_PER_MONTH;
    let benefit_weeks = if clean(input.years_insured) >= 0.5 {
        52.0
    } else {
        26.0
    };
    let needed = at_waiting_months(input.age);
    let met = clean(input.years_insured) * 12.0 >= f64::from(needed);
    let known = gross > 0.0;

    let stages = vec![
        Stage {
            key: "at_full_pay",
            label: "Full pay from the employer",
            weeks: Some(full_weeks),
            monthly: known.then_some(full),
        },
        Stage {
            key: "at_half_pay",
            label: "Half pay from the employer plus half Krankengeld",
            weeks: Some(AT_HALF_PAY_WEEKS),
            monthly: known.then_some(net(gross / 2.0) + half_benefit),
        },
        Stage {
            key: "at_krankengeld",
            label: "Krankengeld from the health insurance",
            weeks: Some(benefit_weeks),
            monthly: known.then_some(benefit),
        },
        Stage {
            key: "at_after",
            label: "Rehabilitationsgeld, Umschulungsgeld or invalidity pension",
            weeks: None,
            monthly: None,
        },
    ];
    let steps = vec![
        Step {
            key: "at_sick_note",
            text: "Tell your employer at once and see a doctor; the sick note mostly goes to the health insurance from the doctor. The employer keeps paying: full pay for 6 weeks in the first year of service, 8 weeks after 1 year, 10 after 15 years, 12 after 25 years, then 4 weeks of half pay.",
        },
        Step {
            key: "at_krankengeld_start",
            text: "Krankengeld from the OeGK starts when the employer's pay has run out or is down to half, from day 4 of the sick leave at the earliest. It is 50 % of the assessment basis up to day 42 and 60 % from day 43, and half of that while the employer still pays half.",
        },
        Step {
            key: "at_krankengeld_papers",
            text: "The OeGK needs the Arbeits- und Entgeltbestaetigung from your employer and your bank details. No application is needed after that; the money comes every 4 weeks in arrears. It is free of wage tax up to 30.00 a day, with 20 % on the part above.",
        },
        Step {
            key: "at_krankengeld_length",
            text: "Krankengeld runs for 26 weeks, for up to 52 weeks if you were insured for at least 6 of the last 12 months, and in cases set by the OeGK's statutes for up to 78 weeks. Sick leaves for the same illness that are no more than 13 weeks apart are added up.",
        },
        Step {
            key: "at_before_end",
            text: "Contact the OeGK before the Krankengeld runs out: with its end the health insurance mostly ends too (Aussteuerung).",
        },
        Step {
            key: "at_pension_application",
            text: "If you cannot go back to work, apply to the Pensionsversicherung (PV) for an invalidity or occupational disability pension, online or on the form, with medical findings and your jobs of the last 15 years. Every such application is first treated as an application for rehabilitation. Since 1 September 2026 you may bring a person of trust to the medical examination.",
        },
        Step {
            key: "at_waiting",
            text: "The waiting period must be met: 60 insurance months in the last 120 calendar months before age 50, one more month for each month of age after that up to 180, only 6 months before age 27, or 180 contribution months at any age. It does not apply after a work accident or an occupational disease.",
        },
        Step {
            key: "at_temporary",
            text: "Born from 1964 and the condition is temporary, for at least 6 months: no pension, but Rehabilitationsgeld from the OeGK for as long as it lasts, with a re-examination at least once a year, or Umschulungsgeld from the AMS during retraining. Apply at the AMS within 4 weeks of the PV's decision, or it is paid only from the day you apply.",
        },
        Step {
            key: "at_pension_amount",
            text: "A permanent condition brings the pension. It comes from your pension account; before age 60 the months up to 60 are added as if worked, up to 469 months in all, and 4.2 % a year is taken off for the time before the regular pension age, at most 13.8 %. The job must be ended or suspended first.",
        },
        Step {
            key: "at_care",
            text: "If you are expected to need care for at least 6 months, apply for Pflegegeld as well; with a degree of disability of 50 % or more the Behindertenpass brings further relief. The Support tab lists both.",
        },
    ];
    Some(finish(
        year,
        input,
        stages,
        known.then_some(full),
        Some((needed, met)),
        steps,
        vec![OEGK_EFZ, OEGK_KG, PV_IV, PV_REHA],
    ))
}

/// Statutory Sick Pay, New Style ESA and Universal Credit. `None` without a
/// table for `year`.
pub fn uk_sickness(input: &SicknessInput, year: u16) -> Option<SicknessReport> {
    if !UK_SICKNESS_YEARS.contains(&year) {
        return None;
    }
    let age = input.age;
    let working_age = (18..66).contains(&age);
    let weekly_pay = clean(input.gross_monthly) * 12.0 / 52.0;
    let ssp = UK_SSP_WEEKLY.min(UK_SSP_SHARE * weekly_pay) * WEEKS_PER_MONTH;
    // New Style ESA needs National Insurance in the last two full tax years.
    let esa_ok = clean(input.years_insured) >= 2.0 && working_age;
    let esa_assessment = if age >= 25 { JSA.1 } else { JSA.0 } * WEEKS_PER_MONTH;
    let couple = input.adults.max(1) >= 2;
    let standard = match (couple, age >= 25) {
        (false, false) => UC_STANDARD.0,
        (false, true) => UC_STANDARD.1,
        (true, false) => UC_STANDARD.2,
        (true, true) => UC_STANDARD.3,
    };
    let uc_open = clean(input.cash) <= UC_CAPITAL.1 && working_age;
    // ESA is taken off Universal Credit, so the higher of the two is shown.
    let pick = |esa: f64, uc: f64| match (esa_ok, uc_open) {
        (true, true) => Some(esa.max(uc)),
        (true, false) => Some(esa),
        (false, true) => Some(uc),
        (false, false) => None,
    };
    let stages = vec![
        Stage {
            key: "uk_ssp",
            label: "Statutory Sick Pay from the employer",
            weeks: Some(UK_SSP_WEEKS),
            monthly: (weekly_pay > 0.0).then_some(ssp),
        },
        Stage {
            key: "uk_assessment",
            label: "New Style ESA or Universal Credit while you are assessed",
            weeks: Some(UK_ESA_ASSESSMENT_WEEKS),
            monthly: pick(esa_assessment, standard),
        },
        Stage {
            key: "uk_after",
            label: "After the assessment, if you are found unable to work",
            weeks: None,
            monthly: pick(UK_ESA_SUPPORT * WEEKS_PER_MONTH, standard + UK_UC_HEALTH),
        },
    ];
    let steps = vec![
        Step {
            key: "uk_tell",
            text: "Tell your employer by their deadline, or within 7 days if they have none. After more than 7 days off in a row you need a fit note from your doctor.",
        },
        Step {
            key: "uk_ssp",
            text: "Statutory Sick Pay is 123.25 a week, or 80 % of your average weekly earnings if that is lower, for up to 28 weeks. Since 6 April 2026 it is paid from the first full day of sickness and to every employee, whatever the earnings. Your contract may give more.",
        },
        Step {
            key: "uk_before_end",
            text: "When Statutory Sick Pay ends or is refused, the employer gives you form SSP1 within 7 days. You can claim New Style Employment and Support Allowance up to 3 months before the sick pay ends.",
        },
        Step {
            key: "uk_esa",
            text: "New Style ESA needs National Insurance paid or credited in the 2 full tax years before the year of the claim; the self-employed can qualify. Claim online, or by phone on 0800 055 6688. It is up to 95.55 a week (75.65 under 25) for the 13 weeks of the assessment, then up to 95.55 in the work-related activity group, where it ends after 365 days, or up to 145.90 in the support group, with no time limit. Half of a private pension above 85 a week is taken off.",
        },
        Step {
            key: "uk_uc",
            text: "With a low household income and 16,000 or less in savings, claim Universal Credit too and report the health condition. After 28 days you may be sent the WCA50 questionnaire and have a Work Capability Assessment. Until it is decided a new claim gets the standard allowance only. Then the health element adds 217.26 a month, or 429.80 with a severe or lifelong condition or near the end of life.",
        },
        Step {
            key: "uk_pip",
            text: "Personal Independence Payment is for the extra costs of a long-term condition and does not depend on income or savings. The Support tab lists it with Council Tax Reduction and the health cost schemes.",
        },
    ];
    Some(finish(
        year,
        input,
        stages,
        (input.net_monthly > 0.0).then(|| clean(input.net_monthly)),
        None,
        steps,
        vec![UK_SSP, UK_ESA, UK_UC_HEALTH_SOURCE],
    ))
}

/// Social Security disability and SSI. `None` without a table for `year`.
pub fn us_sickness(input: &SicknessInput, year: u16) -> Option<SicknessReport> {
    let ssi = match year {
        2026 => US_SSI[0],
        2027 => US_SSI[1],
        _ => return None,
    };
    let couple = input.adults.max(1) >= 2;
    let (payment, limit) = if couple {
        (ssi.1, US_SSI_RESOURCES.1)
    } else {
        (ssi.0, US_SSI_RESOURCES.0)
    };
    let stages = vec![
        Stage {
            key: "us_employer",
            label: "Your employer's sick leave and disability plan, or a state program",
            weeks: Some(US_SSDI_WAIT_MONTHS * WEEKS_PER_MONTH),
            monthly: None,
        },
        Stage {
            key: "us_ssdi",
            label: "Social Security Disability Insurance, from your earnings record",
            weeks: None,
            monthly: None,
        },
        Stage {
            key: "us_ssi",
            label: "Supplemental Security Income, with little income and few resources",
            weeks: None,
            monthly: (clean(input.cash) <= limit).then_some(payment),
        },
    ];
    let steps = vec![
        Step {
            key: "us_employer",
            text: "Check your employer's sick leave and short-term disability plan first. Some states run their own short-term disability insurance; California's State Disability Insurance is one. Other states were not read for this app.",
        },
        Step {
            key: "us_ssdi",
            text: "Apply for Social Security Disability Insurance online, by phone or in person at the Social Security Administration. It depends on your age, the disability and enough years of work with Social Security tax paid. After approval there is a five-month waiting period before the first payment.",
        },
        Step {
            key: "us_ssdi_work",
            text: "The amount comes from your earnings record; your Social Security statement shows it. Earning more than 1,690 a month in 2026 (1,770 in 2027) counts as substantial work and ends the claim; in a trial work period, months above 1,210 (1,270 in 2027) are counted.",
        },
        Step {
            key: "us_medicare",
            text: "Medicare Part A starts only after 24 months of disability benefits. Until then keep health cover through COBRA or a Marketplace plan: the card above on losing a job gives the deadlines.",
        },
        Step {
            key: "us_ssi",
            text: "With little or no income and resources of at most 2,000 (3,000 for a couple), Supplemental Security Income pays up to 994 a month in 2026 and 1,029 in 2027, for a couple 1,491 and 1,544. It needs no work history. Apply the same way.",
        },
        Step {
            key: "us_support",
            text: "With a low income, check SNAP and help with energy bills in your state: the Support tab lists them.",
        },
    ];
    Some(finish(
        year,
        input,
        stages,
        (input.net_monthly > 0.0).then(|| clean(input.net_monthly)),
        None,
        steps,
        vec![US_SSD, US_SSA_2027, US_EDD],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::expect_used)]
    fn at(input: &SicknessInput) -> SicknessReport {
        at_sickness(input, 2026).expect("2026 has a table")
    }

    #[allow(clippy::expect_used)]
    fn uk(input: &SicknessInput) -> SicknessReport {
        uk_sickness(input, 2026).expect("2026 has a table")
    }

    fn stage<'a>(report: &'a SicknessReport, key: &str) -> Option<&'a Stage> {
        report.stages.iter().find(|stage| stage.key == key)
    }

    #[test]
    fn austrian_full_pay_weeks_follow_the_years_of_service() {
        let weeks = |years: f64| {
            let report = at(&SicknessInput {
                gross_monthly: 3_000.0,
                years_with_employer: years,
                ..Default::default()
            });
            stage(&report, "at_full_pay").and_then(|stage| stage.weeks)
        };
        assert_eq!(weeks(0.5), Some(6.0));
        assert_eq!(weeks(5.0), Some(8.0));
        assert_eq!(weeks(16.0), Some(10.0));
        assert_eq!(weeks(26.0), Some(12.0));
        assert!(at_sickness(&SicknessInput::default(), 2025).is_none());
    }

    #[test]
    fn austrian_krankengeld_is_60_percent_of_the_raised_basis_after_tax() {
        let report = at(&SicknessInput {
            gross_monthly: 3_000.0,
            ..Default::default()
        });
        // 3,000 / 30 = 100 a day; 60 % of seven sixths is 70; 20 % tax on the
        // 40 above 30 leaves 62; times 365 / 12.
        let benefit = stage(&report, "at_krankengeld").and_then(|stage| stage.monthly);
        assert_eq!(benefit, Some(1_885.83));
        assert_eq!(
            stage(&report, "at_krankengeld").and_then(|stage| stage.weeks),
            Some(52.0)
        );
        // Half pay: 30 a day of Krankengeld, tax-free, on top of the net of
        // half the pay.
        let half = stage(&report, "at_half_pay")
            .and_then(|stage| stage.monthly)
            .unwrap_or(0.0);
        let full = report.net_before_monthly.unwrap_or(0.0);
        assert!(half > 912.5 && half < full, "{half} against {full}");
        // No amount for what follows.
        assert_eq!(
            stage(&report, "at_after").map(|stage| stage.monthly),
            Some(None)
        );
    }

    #[test]
    fn the_austrian_waiting_period_grows_after_50() {
        assert_eq!(at_waiting_months(26), 6);
        assert_eq!(at_waiting_months(40), 60);
        assert_eq!(at_waiting_months(52), 84);
        assert_eq!(at_waiting_months(64), 180);
        let young = at(&SicknessInput {
            gross_monthly: 3_000.0,
            years_insured: 4.0,
            ..Default::default()
        });
        assert_eq!(young.waiting_months_needed, Some(60));
        assert_eq!(young.waiting_met, Some(false));
        assert_eq!(at(&SicknessInput::default()).waiting_met, Some(true));
    }

    #[test]
    fn uk_sick_pay_is_capped_and_esa_or_universal_credit_follows() {
        let report = uk(&SicknessInput {
            gross_monthly: 3_000.0,
            ..Default::default()
        });
        // 123.25 a week for 28 weeks.
        let ssp = stage(&report, "uk_ssp");
        assert_eq!(ssp.and_then(|stage| stage.monthly), Some(534.08));
        assert_eq!(ssp.and_then(|stage| stage.weeks), Some(28.0));
        // Assessment: Universal Credit 424.90 beats ESA 95.55 a week (414.05).
        assert_eq!(
            stage(&report, "uk_assessment").and_then(|stage| stage.monthly),
            Some(424.9)
        );
        // After: 424.90 + 217.26 beats 145.90 a week (632.23).
        assert_eq!(
            stage(&report, "uk_after").and_then(|stage| stage.monthly),
            Some(642.16)
        );
        // Low pay: 80 % of 100 a week.
        let low = uk(&SicknessInput {
            gross_monthly: 100.0 * 52.0 / 12.0,
            ..Default::default()
        });
        assert_eq!(
            stage(&low, "uk_ssp").and_then(|stage| stage.monthly),
            Some(346.67)
        );
        // Savings above 16,000: ESA alone.
        let saver = uk(&SicknessInput {
            gross_monthly: 3_000.0,
            cash: 20_000.0,
            ..Default::default()
        });
        assert_eq!(
            stage(&saver, "uk_after").and_then(|stage| stage.monthly),
            Some(632.23)
        );
    }

    #[test]
    fn the_us_shows_ssi_by_year_and_only_under_the_resource_limit() {
        let poor = SicknessInput {
            cash: 1_500.0,
            ..Default::default()
        };
        let ssi = |input: &SicknessInput, year: u16| {
            us_sickness(input, year)
                .and_then(|report| stage(&report, "us_ssi").and_then(|stage| stage.monthly))
        };
        assert_eq!(ssi(&poor, 2026), Some(994.0));
        assert_eq!(ssi(&poor, 2027), Some(1_029.0));
        let couple = SicknessInput {
            adults: 2,
            cash: 2_500.0,
            ..Default::default()
        };
        assert_eq!(ssi(&couple, 2027), Some(1_544.0));
        let saver = SicknessInput {
            cash: 2_500.0,
            ..Default::default()
        };
        assert_eq!(ssi(&saver, 2026), None);
        assert!(us_sickness(&poor, 2025).is_none());
    }

    #[test]
    fn the_cash_runway_walks_through_the_stages() {
        // United Kingdom, costs 1,500, cash 9,000: 28 weeks short by 965.92,
        // 13 weeks short by 1,075.10, then short by 857.84 a month.
        let report = uk(&SicknessInput {
            gross_monthly: 3_000.0,
            monthly_costs: 1_500.0,
            cash: 9_000.0,
            ..Default::default()
        });
        let first = 28.0 / WEEKS_PER_MONTH * (1_500.0 - 123.25 * WEEKS_PER_MONTH);
        let second = 13.0 / WEEKS_PER_MONTH * (1_500.0 - 424.9);
        assert!(first + second > 9_000.0);
        let expected = 28.0 / WEEKS_PER_MONTH + (9_000.0 - first) / (1_500.0 - 424.9);
        let months = report.months_covered.unwrap_or(0.0);
        assert!(
            (months - expected).abs() < 0.06,
            "{months} against {expected}"
        );
        // No costs given: no figure.
        assert_eq!(uk(&SicknessInput::default()).months_covered, None);
    }
}
