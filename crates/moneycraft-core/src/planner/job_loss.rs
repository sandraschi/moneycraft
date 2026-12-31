//! Losing a job: what the unemployment insurance of the country pays, for
//! how long, what follows it, how long the household's cash lasts, and the
//! steps to take with their deadlines.
//!
//! An estimate from the published rules. The office works from its own
//! record of past pay and insured time. Figures and quotes:
//! `docs/SOCIAL_SOURCES_AT_WORK.md`, `docs/SOCIAL_SOURCES_UK.md` (sections 1
//! to 3) and `docs/SOCIAL_SOURCES_US.md` (sections 1 to 5).

use serde::{Deserialize, Serialize};

use super::clean;
use super::rules::Source;
use super::rules_at::at_rules;
use super::salary_at::{at_net_salary, AtSalaryInput};
use super::support::uk::{JSA, UC_CAPITAL, UC_CHILD, UC_STANDARD};

pub const AT_JOB_LOSS_YEARS: [u16; 2] = [2026, 2027];
pub const UK_JOB_LOSS_YEARS: [u16; 1] = [2026];
pub const US_JOB_LOSS_YEARS: [u16; 2] = [2026, 2027];

const DAYS_PER_MONTH: f64 = 365.0 / 12.0;
pub(crate) const WEEKS_PER_MONTH: f64 = 52.0 / 12.0;

// Austria.
/// Highest assessment basis per month, special payments included (2026; no
/// figure for 2027 was found, so 2026 is used for both years).
const AT_BASIS_CAP: f64 = 6_825.0;
/// Ausgleichszulage standard for a single person per month, 2026 and 2027.
const AT_STANDARD: (f64, f64) = (1_308.39, 1_351.57);
/// Family supplement per day and child.
const AT_FAMILY_DAILY: f64 = 0.97;

// United Kingdom.
/// Statutory redundancy pay: cap on a week's pay, most years counted.
const UK_WEEK_PAY_CAP: f64 = 751.0;
const UK_REDUNDANCY_YEARS: u32 = 20;

/// One example state of the USA: weekly benefit range, weeks range, and the
/// divisor of high-quarter wages where the federal table gives one.
struct UsState {
    code: &'static str,
    weekly: (f64, f64),
    weeks: (u32, u32),
    /// Weekly benefit as high-quarter wages divided by this.
    quarter_divisor: Option<f64>,
}

const US_STATES: [UsState; 5] = [
    UsState {
        code: "CA",
        weekly: (40.0, 450.0),
        weeks: (14, 26),
        // The table gives 1/23 to 1/26; the lower result is used.
        quarter_divisor: Some(26.0),
    },
    UsState {
        code: "NY",
        weekly: (140.0, 869.0),
        weeks: (26, 26),
        quarter_divisor: None,
    },
    UsState {
        code: "TX",
        weekly: (75.0, 605.0),
        weeks: (10, 26),
        quarter_divisor: Some(25.0),
    },
    UsState {
        code: "FL",
        weekly: (32.0, 275.0),
        weeks: (9, 12),
        quarter_divisor: None,
    },
    UsState {
        // Half the average weekly wage plus 25 per dependent: 13 weeks in a
        // quarter, so the divisor is 26.
        code: "MA",
        weekly: (60.0, 1_105.0),
        weeks: (10, 30),
        quarter_divisor: Some(26.0),
    },
];
const MA_DEPENDENT: f64 = 25.0;
/// The usual most weeks in a state that is not one of the five.
const US_USUAL_WEEKS: u32 = 26;

const AMS_AMOUNT: Source = Source {
    label: "oesterreich.gv.at: Hoehe des Arbeitslosengeldes",
    url: "https://www.oesterreich.gv.at/de/themen/arbeit_beruf_und_pension/arbeitslosigkeit/1/Seite.3610006",
};
const AMS_CLAIM: Source = Source {
    label: "AMS: Arbeitslosengeld",
    url: "https://www.ams.at/arbeitsuchende/arbeitslos-was-tun/geld-vom-ams/arbeitslosengeld",
};
const AMS_NH: Source = Source {
    label: "AMS: Notstandshilfe",
    url: "https://www.ams.at/arbeitsuchende/arbeitslos-was-tun/geld-vom-ams/notstandshilfe",
};
const UK_JSA: Source = Source {
    label: "GOV.UK: Jobseeker's Allowance",
    url: "https://www.gov.uk/jobseekers-allowance",
};
const UK_UC: Source = Source {
    label: "GOV.UK: Universal Credit, how to claim",
    url: "https://www.gov.uk/universal-credit/how-to-claim",
};
const UK_REDUNDANCY: Source = Source {
    label: "GOV.UK: Redundancy, statutory redundancy pay",
    url: "https://www.gov.uk/redundancy-your-rights/redundancy-pay",
};
const US_DOL: Source = Source {
    label: "U.S. Department of Labor: Unemployment Insurance",
    url: "https://www.dol.gov/general/topic/unemployment-insurance",
};
const US_USA: Source = Source {
    label: "USA.gov: Unemployment benefits",
    url: "https://www.usa.gov/unemployment-benefits",
};
const US_HC: Source = Source {
    label: "HealthCare.gov: If you lose job-based coverage",
    url: "https://www.healthcare.gov/have-job-based-coverage/if-you-lose-job-based-coverage/",
};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct JobLossInput {
    /// Pay before tax per month. Austria: the monthly salary that is paid
    /// 14 times a year.
    pub gross_monthly: f64,
    /// Take-home pay per month before the job loss, for the comparison.
    /// 0 leaves the comparison out (Austria works it out itself).
    pub net_monthly: f64,
    pub age: u32,
    /// Years of insured work. United Kingdom: years with the last employer.
    pub years_worked: f64,
    pub adults: u32,
    pub children: u32,
    /// You gave notice yourself, or lost the job through your own fault.
    pub quit: bool,
    /// What the household spends per month.
    pub monthly_costs: f64,
    /// Cash and savings that can be used.
    pub cash: f64,
    /// USA: the state, as CA, NY, TX, FL or MA. Anything else: no estimate
    /// without `own_weekly_benefit`.
    pub us_state: String,
    /// USA: the weekly benefit your state's calculator shows. 0 if unknown.
    pub own_weekly_benefit: f64,
}

impl Default for JobLossInput {
    fn default() -> Self {
        Self {
            gross_monthly: 0.0,
            net_monthly: 0.0,
            age: 40,
            years_worked: 5.0,
            adults: 1,
            children: 0,
            quit: false,
            monthly_costs: 0.0,
            cash: 0.0,
            us_state: String::new(),
            own_weekly_benefit: 0.0,
        }
    }
}

/// One step of the checklist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Step {
    /// Stable name, for translations and tests.
    pub key: &'static str,
    pub text: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct JobLossReport {
    pub tax_year: u16,
    /// The published conditions that can be checked from the answers look
    /// met. `false`: see `steps` for what else applies.
    pub qualifies: bool,
    /// The insurance benefit per month. `None` when it cannot be estimated.
    pub benefit_monthly: Option<f64>,
    /// The same per day (Austria) or per week (United Kingdom, USA).
    pub benefit_unit: Option<f64>,
    /// Lowest and highest published benefit per week (USA, example states).
    pub benefit_range_weekly: Option<(f64, f64)>,
    /// Fewest and most weeks the benefit is paid.
    pub weeks: (u32, u32),
    /// Weeks without money at the start.
    pub wait_weeks: f64,
    /// What follows per month when the benefit ends: Notstandshilfe in
    /// Austria, Universal Credit in the United Kingdom. `None` in the USA.
    pub after_monthly: Option<f64>,
    /// A one-off payment from the employer: statutory redundancy pay.
    pub lump_sum: Option<f64>,
    /// Take-home pay per month before the job loss, where known.
    pub net_before_monthly: Option<f64>,
    /// The benefit as a share of that.
    pub replacement_rate: Option<f64>,
    /// What the household is short of per month while the benefit runs.
    pub shortfall_monthly: f64,
    /// Months until the cash is used up, counting the wait, the benefit and
    /// what follows it. `None`: the income covers the costs to the end.
    pub months_covered: Option<f64>,
    pub steps: Vec<Step>,
    pub sources: Vec<Source>,
}

pub(crate) fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Months the cash lasts through phases of (length in months, income per
/// month); the last phase has no end.
pub(crate) fn runway(cash: f64, costs: f64, phases: &[(f64, f64)], last: f64) -> Option<f64> {
    let mut cash = cash;
    let mut passed = 0.0;
    for (length, income) in phases {
        let short = costs - income;
        if short > 0.0 {
            let months = cash / short;
            if months < *length {
                return Some(passed + months);
            }
            cash -= short * length;
        }
        passed += length;
    }
    let short = costs - last;
    (short > 0.0).then(|| passed + cash / short)
}

struct Outcome {
    qualifies: bool,
    benefit_monthly: Option<f64>,
    benefit_unit: Option<f64>,
    benefit_range_weekly: Option<(f64, f64)>,
    weeks: (u32, u32),
    wait_weeks: f64,
    after_monthly: Option<f64>,
    lump_sum: Option<f64>,
    net_before: Option<f64>,
    steps: Vec<Step>,
    sources: Vec<Source>,
}

fn finish(year: u16, input: &JobLossInput, outcome: Outcome) -> JobLossReport {
    let costs = clean(input.monthly_costs);
    let cash = clean(input.cash) + outcome.lump_sum.unwrap_or(0.0);
    let benefit = if outcome.qualifies {
        outcome.benefit_monthly.unwrap_or(0.0)
    } else {
        0.0
    };
    let after = outcome.after_monthly.unwrap_or(0.0);
    let months_covered = (costs > 0.0)
        .then(|| {
            runway(
                cash,
                costs,
                &[
                    (outcome.wait_weeks / WEEKS_PER_MONTH, 0.0),
                    (f64::from(outcome.weeks.1) / WEEKS_PER_MONTH, benefit),
                ],
                after,
            )
        })
        .flatten();
    JobLossReport {
        tax_year: year,
        qualifies: outcome.qualifies,
        benefit_monthly: outcome.benefit_monthly.map(cents),
        benefit_unit: outcome.benefit_unit.map(cents),
        benefit_range_weekly: outcome.benefit_range_weekly,
        weeks: outcome.weeks,
        wait_weeks: outcome.wait_weeks,
        after_monthly: outcome.after_monthly.map(cents),
        lump_sum: outcome.lump_sum.map(cents),
        net_before_monthly: outcome.net_before.map(cents),
        replacement_rate: match (outcome.benefit_monthly, outcome.net_before) {
            (Some(benefit), Some(net)) if net > 0.0 => Some(benefit / net),
            _ => None,
        },
        shortfall_monthly: cents((costs - benefit).max(0.0)),
        months_covered: months_covered.map(|months| (months * 10.0).round() / 10.0),
        steps: outcome.steps,
        sources: outcome.sources,
    }
}

/// Arbeitslosengeld and Notstandshilfe. `None` without a table for `year`.
pub fn at_job_loss(input: &JobLossInput, year: u16) -> Option<JobLossReport> {
    let rules = at_rules(year)?;
    let standard = match year {
        2026 => AT_STANDARD.0,
        2027 => AT_STANDARD.1,
        _ => return None,
    };
    // The assessment basis includes one sixth for the special payments.
    let gross = clean(input.gross_monthly).min(AT_BASIS_CAP * 6.0 / 7.0);
    let pay = at_net_salary(
        &AtSalaryInput {
            gross_monthly: gross,
            ..Default::default()
        },
        rules,
    );
    let daily_net = pay.net_annual / 365.0;
    let basic = 0.55 * daily_net;
    let standard_daily = standard / 30.0;
    let family = AT_FAMILY_DAILY * f64::from(input.children);
    let low = basic < standard_daily;
    // A low basic amount is topped up to the standard, within 60 % of the
    // daily net income, or 80 % with the family supplements.
    let daily = if !low {
        basic + family
    } else if input.children == 0 {
        basic.max(standard_daily.min(0.60 * daily_net))
    } else {
        (basic + family).max((standard_daily + family).min(0.80 * daily_net))
    };
    let years = clean(input.years_worked);
    let weeks = if input.age >= 50 && years >= 9.0 {
        52
    } else if input.age >= 40 && years >= 6.0 {
        39
    } else if years >= 3.0 {
        30
    } else {
        20
    };
    // 52 weeks in the last 24 months; under 25, 26 weeks in the last 12.
    let qualifies = gross > 0.0 && (years >= 1.0 || (input.age < 25 && years >= 0.5));
    let share = if low { 0.95 } else { 0.92 };
    let after_daily = share * (daily - family) + family;

    let mut steps = vec![
        Step {
            key: "at_day_one",
            text: "Report to the AMS on the first day without work at the latest, online through MeinAMS or in person at your regional office. You can apply before the job ends. A late application leaves gaps in health and pension insurance.",
        },
        Step {
            key: "at_application",
            text: "The application for the benefit also registers you as looking for work. Have your social insurance number, address, phone and e-mail ready, and the details of your last job and training.",
        },
        Step {
            key: "at_agreement",
            text: "Agree the Betreuungsvereinbarung with your adviser: a binding plan of what you and the AMS will do. Keep every appointment; a missed check-in stops the money until you report in person again.",
        },
        Step {
            key: "at_offers",
            text: "Report the state of each job offer within 8 days and keep a list of your applications. Refusing a reasonable job or training costs the benefit for at least 6 weeks, 8 weeks each further time.",
        },
        Step {
            key: "at_changes",
            text: "Report work, illness and travel abroad at once, everything else within one week. After a break, report back the next day: money is paid only from the day you report back.",
        },
        Step {
            key: "at_side_job",
            text: "Since 1 January 2026 a minor job while on benefit is allowed only in five cases set by law, for example a minor job you already had for 26 weeks beside your main job. Otherwise no money is paid while it runs.",
        },
        Step {
            key: "at_notice",
            text: "You get a notice with start, end and amount. If the amount looks wrong, ask for a formal decision (Bescheid) within 3 months; a complaint against it must be made within 4 weeks.",
        },
        Step {
            key: "at_after",
            text: "When the benefit runs out, apply for Notstandshilfe: 92 % of the basic amount, 95 % for a low benefit, with no total time limit; apply again every 52 weeks. Your own other income counts.",
        },
    ];
    if input.quit {
        steps.insert(
            1,
            Step {
                key: "at_quit",
                text: "After giving notice yourself there is no benefit in the first 4 weeks; the total duration stays the same. Ending the job by mutual agreement has no such block. Apply on day one all the same, to stay insured.",
            },
        );
    }
    Some(finish(
        year,
        input,
        Outcome {
            qualifies,
            benefit_monthly: Some(daily * DAYS_PER_MONTH),
            benefit_unit: Some(daily),
            benefit_range_weekly: None,
            weeks: (weeks, weeks),
            wait_weeks: if input.quit { 4.0 } else { 0.0 },
            after_monthly: Some(after_daily * DAYS_PER_MONTH),
            lump_sum: None,
            net_before: Some(pay.net_annual / 12.0),
            steps,
            sources: vec![AMS_AMOUNT, AMS_CLAIM, AMS_NH],
        },
    ))
}

/// New Style Jobseeker's Allowance, Universal Credit and statutory
/// redundancy pay. `None` without a table for `year`.
pub fn uk_job_loss(input: &JobLossInput, year: u16) -> Option<JobLossReport> {
    if !UK_JOB_LOSS_YEARS.contains(&year) {
        return None;
    }
    let age = input.age;
    let years = clean(input.years_worked);
    let couple = input.adults.max(1) >= 2;
    // Paid as an employee in the last two full tax years, taken from the
    // years with the employer.
    let jsa_ok = years >= 2.0 && (18..66).contains(&age);
    let jsa_weekly = if age >= 25 { JSA.1 } else { JSA.0 };
    let jsa_monthly = jsa_weekly * WEEKS_PER_MONTH;
    let standard = match (couple, age >= 25) {
        (false, false) => UC_STANDARD.0,
        (false, true) => UC_STANDARD.1,
        (true, false) => UC_STANDARD.2,
        (true, true) => UC_STANDARD.3,
    };
    let uc_open = clean(input.cash) <= UC_CAPITAL.1 && (18..66).contains(&age);
    let uc = if uc_open {
        standard + UC_CHILD * f64::from(input.children)
    } else {
        0.0
    };
    // Jobseeker's Allowance is taken off Universal Credit pound for pound.
    let benefit = if jsa_ok { jsa_monthly.max(uc) } else { uc };

    let week_pay = (clean(input.gross_monthly) * 12.0 / 52.0).min(UK_WEEK_PAY_CAP);
    let counted = (years.floor() as u32).min(UK_REDUNDANCY_YEARS);
    let pay_weeks: f64 = (0..counted)
        .map(|back| match age.saturating_sub(back + 1) {
            41.. => 1.5,
            22..=40 => 1.0,
            _ => 0.5,
        })
        .sum();
    let lump_sum = (!input.quit && years >= 2.0 && week_pay > 0.0).then_some(week_pay * pay_weeks);

    let steps = vec![
        Step {
            key: "uk_redundancy",
            text: "If you were made redundant after 2 years or more with the employer, you are owed statutory redundancy pay: half a week's pay for each full year under 22, one week from 22 to 40, one and a half from 41, for at most 20 years and with a week's pay capped at 751. If it is not paid, claim within 6 months of the end of the job.",
        },
        Step {
            key: "uk_jsa",
            text: "Claim New Style Jobseeker's Allowance online if you worked as an employee and paid National Insurance in the last two full tax years. It is paid every two weeks for up to 182 days; savings and a partner's income do not count. It can be backdated up to 3 months in some cases.",
        },
        Step {
            key: "uk_uc",
            text: "Claim Universal Credit online on the same day if your household's income will be low and you have 16,000 or less in savings; a couple claims together. Finish the claim within 28 days of starting it. The claim date is the day you submit it.",
        },
        Step {
            key: "uk_wait",
            text: "The first Universal Credit payment comes about five weeks after the claim. If you cannot wait, ask for an advance of up to the first payment; it is usually decided the same day and is paid back out of later payments within 24 months.",
        },
        Step {
            key: "uk_interview",
            text: "Jobcentre Plus invites you to an interview, where you prove who you are and accept the claimant commitment: what you will do to find work. Without it nothing is paid; not keeping it can reduce or stop the payment.",
        },
        Step {
            key: "uk_council",
            text: "Ask your local council for Council Tax Reduction, and check free prescriptions and the NHS Low Income Scheme: the Support tab lists them.",
        },
    ];
    Some(finish(
        year,
        input,
        Outcome {
            qualifies: jsa_ok || uc_open,
            benefit_monthly: Some(benefit),
            benefit_unit: jsa_ok.then_some(jsa_weekly),
            benefit_range_weekly: None,
            weeks: if jsa_ok { (26, 26) } else { (0, 0) },
            wait_weeks: if jsa_ok { 3.0 } else { 5.0 },
            after_monthly: Some(uc),
            lump_sum,
            net_before: (input.net_monthly > 0.0).then(|| clean(input.net_monthly)),
            steps,
            sources: vec![UK_JSA, UK_UC, UK_REDUNDANCY],
        },
    ))
}

/// Unemployment insurance of the states. `None` without a table for `year`.
pub fn us_job_loss(input: &JobLossInput, year: u16) -> Option<JobLossReport> {
    if !US_JOB_LOSS_YEARS.contains(&year) {
        return None;
    }
    let code = input.us_state.trim().to_ascii_uppercase();
    let state = US_STATES.iter().find(|state| state.code == code);
    let quarter = clean(input.gross_monthly) * 3.0;
    let own = clean(input.own_weekly_benefit);
    let estimate = state.and_then(|state| {
        let divisor = state.quarter_divisor?;
        let extra = if state.code == "MA" {
            MA_DEPENDENT * f64::from(input.children)
        } else {
            0.0
        };
        Some((quarter / divisor).clamp(state.weekly.0, state.weekly.1) + extra)
    });
    let weekly = if own > 0.0 { Some(own) } else { estimate };

    let steps = vec![
        Step {
            key: "us_file",
            text: "File with the unemployment program of the state where you worked, as soon as possible after the job ends, online or by phone. Have the addresses and dates of your former jobs ready.",
        },
        Step {
            key: "us_fault",
            text: "The benefit is for people who lost the job through no fault of their own; each state sets its rules, and many look at your pay in the last 12 to 24 months.",
        },
        Step {
            key: "us_certify",
            text: "Keep the claim alive: states ask you to look for work, be able and available, and confirm that regularly. California, for example, has one unpaid week at the start and asks every two weeks.",
        },
        Step {
            key: "us_tax",
            text: "The benefit is taxable income. You can have federal tax withheld with Form W-4V; the state sends Form 1099-G after the year.",
        },
        Step {
            key: "us_health",
            text: "Sort out health cover within 60 days: losing cover from a job opens a Special Enrollment Period for a Marketplace plan, which starts on the first day of the month after the old cover ends. COBRA keeps the employer's plan for 18 months, at up to 102 % of its full cost, and must be chosen within 60 days.",
        },
        Step {
            key: "us_support",
            text: "With a low income, check SNAP and help with energy bills in your state: the Support tab lists them.",
        },
    ];
    Some(finish(
        year,
        input,
        Outcome {
            qualifies: !input.quit,
            benefit_monthly: weekly.map(|weekly| weekly * WEEKS_PER_MONTH),
            benefit_unit: weekly,
            benefit_range_weekly: state.map(|state| state.weekly),
            weeks: state.map_or((0, US_USUAL_WEEKS), |state| state.weeks),
            wait_weeks: 0.0,
            after_monthly: None,
            lump_sum: None,
            net_before: (input.net_monthly > 0.0).then(|| clean(input.net_monthly)),
            steps,
            sources: vec![US_DOL, US_USA, US_HC],
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::expect_used)]
    fn at(input: &JobLossInput) -> JobLossReport {
        at_job_loss(input, 2026).expect("2026 has a table")
    }

    #[allow(clippy::expect_used)]
    fn uk(input: &JobLossInput) -> JobLossReport {
        uk_job_loss(input, 2026).expect("2026 has a table")
    }

    #[allow(clippy::expect_used)]
    fn us(input: &JobLossInput) -> JobLossReport {
        us_job_loss(input, 2026).expect("2026 has a table")
    }

    #[test]
    fn austria_pays_55_percent_of_the_daily_net_income() {
        let input = JobLossInput {
            gross_monthly: 3_500.0,
            ..Default::default()
        };
        let r = at(&input);
        let net = r.net_before_monthly.unwrap_or(0.0);
        let daily = r.benefit_unit.unwrap_or(0.0);
        assert!((daily - 0.55 * net * 12.0 / 365.0).abs() < 0.01);
        assert!(r.qualifies);
        // 5 years of work at 40: 30 weeks.
        assert_eq!(r.weeks, (30, 30));
        assert_eq!(r.wait_weeks, 0.0);
        // Notstandshilfe is 92 % of the basic amount.
        let after = r.after_monthly.unwrap_or(0.0);
        let benefit = r.benefit_monthly.unwrap_or(0.0);
        assert!((after / benefit - 0.92).abs() < 0.001);
        assert!((r.replacement_rate.unwrap_or(0.0) - 0.55).abs() < 0.001);
    }

    #[test]
    fn austria_tops_up_a_low_benefit_and_adds_family_supplements() {
        let low = JobLossInput {
            gross_monthly: 1_600.0,
            ..Default::default()
        };
        let r = at(&low);
        let net_daily = r.net_before_monthly.unwrap_or(0.0) * 12.0 / 365.0;
        // 55 % is below the standard of 43.61 a day, so the benefit is
        // raised, to at most 60 % of the daily net income.
        let daily = r.benefit_unit.unwrap_or(0.0);
        assert!(daily > 0.55 * net_daily + 0.01);
        assert!(daily <= 0.60 * net_daily + 0.01);
        let family = JobLossInput {
            gross_monthly: 3_500.0,
            children: 2,
            ..Default::default()
        };
        let with = at(&family).benefit_unit.unwrap_or(0.0);
        let without = at(&JobLossInput {
            children: 0,
            ..family
        })
        .benefit_unit
        .unwrap_or(0.0);
        assert!((with - without - 1.94).abs() < 0.011);
    }

    #[test]
    fn austria_duration_follows_age_and_years_and_quitting_blocks_four_weeks() {
        let weeks = |age: u32, years: f64| {
            at(&JobLossInput {
                gross_monthly: 3_000.0,
                age,
                years_worked: years,
                ..Default::default()
            })
            .weeks
            .1
        };
        assert_eq!(weeks(30, 2.0), 20);
        assert_eq!(weeks(30, 3.0), 30);
        assert_eq!(weeks(45, 6.0), 39);
        assert_eq!(weeks(39, 12.0), 30);
        assert_eq!(weeks(52, 9.0), 52);
        let quit = at(&JobLossInput {
            gross_monthly: 3_000.0,
            quit: true,
            ..Default::default()
        });
        assert_eq!(quit.wait_weeks, 4.0);
        assert!(quit.steps.iter().any(|step| step.key == "at_quit"));
        let short = at(&JobLossInput {
            gross_monthly: 3_000.0,
            years_worked: 0.6,
            ..Default::default()
        });
        assert!(!short.qualifies);
        assert!(at_job_loss(&JobLossInput::default(), 2025).is_none());
    }

    #[test]
    fn the_uk_pays_the_higher_of_jsa_and_universal_credit_and_redundancy_pay() {
        let input = JobLossInput {
            gross_monthly: 3_500.0,
            age: 45,
            years_worked: 10.0,
            ..Default::default()
        };
        let r = uk(&input);
        // Universal Credit for a single person of 25 or over is 424.90 a
        // month; Jobseeker's Allowance of 95.55 a week is 414.05.
        assert_eq!(r.benefit_monthly, Some(424.9));
        assert_eq!(r.benefit_unit, Some(95.55));
        assert_eq!(r.after_monthly, Some(424.9));
        assert_eq!(r.weeks, (26, 26));
        // A week's pay of 807.69 is capped at 751. Ten years back from 45:
        // ages 44, 43, 42, 41 count 1.5 and six years count 1.
        assert_eq!(r.lump_sum, Some(9_012.0));
        let quit = uk(&JobLossInput {
            quit: true,
            ..input.clone()
        });
        assert_eq!(quit.lump_sum, None);
        // Savings above 16,000: no Universal Credit, the allowance alone.
        let saver = uk(&JobLossInput {
            cash: 20_000.0,
            ..input
        });
        assert_eq!(saver.benefit_monthly, Some(414.05));
        assert_eq!(saver.after_monthly, Some(0.0));
    }

    #[test]
    fn the_us_estimate_uses_the_state_formula_or_the_own_figure() {
        let input = JobLossInput {
            gross_monthly: 5_000.0,
            us_state: "tx".to_string(),
            ..Default::default()
        };
        // High quarter 15,000, one twenty-fifth is 600, under the cap of 605.
        let r = us(&input);
        assert_eq!(r.benefit_unit, Some(600.0));
        assert_eq!(r.benefit_monthly, Some(2_600.0));
        assert_eq!(r.weeks, (10, 26));
        assert_eq!(r.benefit_range_weekly, Some((75.0, 605.0)));
        // California caps at 450.
        let ca = us(&JobLossInput {
            us_state: "CA".to_string(),
            ..input.clone()
        });
        assert_eq!(ca.benefit_unit, Some(450.0));
        // New York: range only, until the own figure is given.
        let ny = JobLossInput {
            us_state: "NY".to_string(),
            ..input.clone()
        };
        assert_eq!(us(&ny).benefit_monthly, None);
        let own = us(&JobLossInput {
            own_weekly_benefit: 500.0,
            ..ny
        });
        assert_eq!(own.benefit_unit, Some(500.0));
        // Another state: no range, the usual 26 weeks at most.
        let other = us(&JobLossInput {
            us_state: "OH".to_string(),
            ..input
        });
        assert_eq!(other.benefit_range_weekly, None);
        assert_eq!(other.weeks, (0, 26));
    }

    #[test]
    fn the_cash_runway_counts_the_wait_the_benefit_and_what_follows() {
        // No income for 1 month, 1,000 for 2 months, then 500 for good, at
        // costs of 1,500 and 3,000 in cash: 1,500 gone after the wait, 1,000
        // more after the benefit, the last 500 last half a month.
        let months = runway(3_000.0, 1_500.0, &[(1.0, 0.0), (2.0, 1_000.0)], 500.0);
        assert_eq!(months, Some(3.5));
        // Costs covered by what follows: no end.
        assert_eq!(runway(3_000.0, 1_500.0, &[(1.0, 0.0)], 1_500.0), None);
        // The cash runs out during the wait.
        assert_eq!(runway(750.0, 1_500.0, &[(1.0, 0.0)], 0.0), Some(0.5));
        let r = us(&JobLossInput {
            gross_monthly: 5_000.0,
            us_state: "TX".to_string(),
            monthly_costs: 3_600.0,
            cash: 6_000.0,
            ..Default::default()
        });
        assert_eq!(r.shortfall_monthly, 1_000.0);
        // 26 weeks are 6 months: the cash lasts exactly that long, then
        // nothing is left for the months without benefit.
        assert_eq!(r.months_covered, Some(6.0));
    }
}
