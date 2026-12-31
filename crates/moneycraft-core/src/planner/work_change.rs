//! Work in change: what a pay cut does to the plan, what a retraining
//! costs against the cash at hand, what a basic income would change, and
//! where the published occupation outlooks are.
//!
//! The app gives no forecast and no verdict on a person's job (Sandra,
//! 2026-12-31: links only). The sums use the person's own figures; the one
//! published figure is the Austrian minimum of the Weiterbildungsbeihilfe.
//! Sources: `docs/SOCIAL_SOURCES_AT_WORK.md` (section 3) and
//! `docs/WORK_SOURCES.md`.

use serde::{Deserialize, Serialize};

use super::clean;
use super::clean_rate;
use super::job_loss::Step;
use super::Country;

pub const WORK_YEARS: [u16; 2] = [2026, 2027];

/// Austria: lowest Weiterbildungsbeihilfe per day, value of 2027. No value
/// for 2026 was found on the page.
const AT_TRAINING_MIN_DAILY_2027: f64 = 42.90;
const DAYS_PER_MONTH: f64 = 365.0 / 12.0;

/// A published page: a labour-market outlook or a training program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Link {
    /// Stable name, for tests.
    pub key: &'static str,
    pub title: &'static str,
    pub publisher: &'static str,
    /// The date printed on the page, or the day the page was read.
    pub date: &'static str,
    pub url: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorkChangeInput {
    /// Take-home pay per month today.
    pub net_monthly: f64,
    /// What the household spends per month.
    pub monthly_costs: f64,
    /// Cash and savings that can be used.
    pub cash: f64,
    /// Share of the pay that falls away, 0 to 1.
    pub pay_drop: f64,
    /// A basic income per month, if one were paid. 0: none.
    pub basic_income_monthly: f64,
    /// What a course or degree costs in all.
    pub course_cost: f64,
    /// Months of training without pay.
    pub months_training: u32,
    /// Support per month during the training. 0: none, or in Austria the
    /// published minimum where one is known.
    pub training_support_monthly: f64,
}

impl Default for WorkChangeInput {
    fn default() -> Self {
        Self {
            net_monthly: 0.0,
            monthly_costs: 0.0,
            cash: 0.0,
            pay_drop: 0.2,
            basic_income_monthly: 0.0,
            course_cost: 0.0,
            months_training: 6,
            training_support_monthly: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WorkChangeReport {
    pub tax_year: u16,
    /// Income per month after the pay cut, the basic income included.
    pub income_after_cut: f64,
    /// What is missing per month after the cut.
    pub shortfall_after_cut: f64,
    /// Months the cash covers that gap. `None`: no gap, or no costs given.
    pub months_covered: Option<f64>,
    /// The pay cut the plan can take without a gap, as a share of pay.
    pub cut_without_gap: f64,
    /// Support per month used for the training: the person's own figure,
    /// else the published minimum.
    pub training_support_used: f64,
    /// The support figure is the published Austrian minimum.
    pub support_is_minimum: bool,
    /// Cash the training needs: the course plus the months not covered.
    pub training_cash_needed: f64,
    /// Cash left after it; negative when the cash does not reach.
    pub training_cash_left: f64,
    /// How the country supports a training leave, where it was read.
    pub steps: Vec<Step>,
    pub outlook: Vec<Link>,
    pub training: Vec<Link>,
}

fn cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

const AT_STEPS: [Step; 4] = [
    Step {
        key: "at_wbz_what",
        text: "Weiterbildungszeit replaced the Bildungskarenz on 1 January 2026: a leave of 2 months to 1 year agreed with your employer, without pay, during which the AMS pays the Weiterbildungsbeihilfe. Part-time (Weiterbildungsteilzeit) cuts working time by 25 to 50 % for up to 2 years.",
    },
    Step {
        key: "at_wbz_who",
        text: "You need at least 12 months without a break with your present employer; after a master or diploma degree, 4 years of insured work. The training must take at least 20 hours a week (10 in part-time), be useful on the labour market beyond your employer, and not be abroad. No Kinderbetreuungsgeld or Wochengeld in the 26 weeks before.",
    },
    Step {
        key: "at_wbz_amount",
        text: "The amount follows your income in steps, with a minimum of 42.90 a day in 2027. With pay below 3,705.00 a month you first need an education advice session at an AMS BerufsInfoZentrum; above it the employer pays 15 % of the amount. A minor job with another employer is allowed.",
    },
    Step {
        key: "at_wbz_apply",
        text: "Apply at the AMS office or through MeinAMS; the agreement with the employer must be on the AMS form. Show progress after each module or at least every 6 months, or 75 % attendance.",
    },
];

const NOT_READ: [Step; 1] = [Step {
    key: "training_links",
    text: "Public support for retraining in this country is listed as links below; no amounts were taken into the sums. Enter the support you expect yourself.",
}];

/// The outlook pages and the training pages for a country, from
/// `docs/WORK_SOURCES.md`.
pub fn links(country: Country) -> (Vec<Link>, Vec<Link>) {
    let outlook = OUTLOOK
        .iter()
        .filter(|(scope, _)| scope.is_none_or(|scope| scope == country))
        .map(|(_, link)| *link)
        .collect();
    let training = TRAINING
        .iter()
        .filter(|(scope, _)| *scope == country)
        .map(|(_, link)| *link)
        .collect();
    (outlook, training)
}

/// The day the pages without a printed date were read.
const READ: &str = "read 2026-12-31";

/// Outlook pages: `None` applies to every country.
const OUTLOOK: &[(Option<Country>, Link)] = &[
    (
        Some(Country::At),
        Link {
            key: "ams_berufslexikon",
            title: "AMS Berufslexikon",
            publisher: "AMS Oesterreich",
            date: READ,
            url: "https://www.berufslexikon.at/",
        },
    ),
    (
        Some(Country::At),
        Link {
            key: "ams_bis",
            title: "AMS Berufsinformationssystem",
            publisher: "AMS Oesterreich",
            date: "2026-12-03",
            url: "https://bis.ams.or.at/bis/",
        },
    ),
    (
        Some(Country::At),
        Link {
            key: "ams_jobbarometer",
            title: "AMS JobBarometer",
            publisher: "AMS Oesterreich",
            date: READ,
            url: "https://jobbarometer.ams.at/",
        },
    ),
    (
        Some(Country::At),
        Link {
            key: "ams_biz",
            title: "BIZ - BerufsInfoZentren",
            publisher: "AMS Oesterreich",
            date: "2026-02-20",
            url: "https://www.ams.at/arbeitsuchende/aus-und-weiterbildung/berufsinformationen/biz---berufsinfozentren",
        },
    ),
    (
        Some(Country::Us),
        Link {
            key: "bls_ooh",
            title: "Occupational Outlook Handbook",
            publisher: "U.S. Bureau of Labor Statistics",
            date: "2026-08-27",
            url: "https://www.bls.gov/ooh/",
        },
    ),
    (
        Some(Country::Us),
        Link {
            key: "bls_projections",
            title: "Employment Projections",
            publisher: "U.S. Bureau of Labor Statistics",
            date: READ,
            url: "https://www.bls.gov/emp/",
        },
    ),
    (
        Some(Country::Us),
        Link {
            key: "onet",
            title: "O*NET OnLine",
            publisher: "sponsored by the U.S. Department of Labor",
            date: "2026-12-15",
            url: "https://www.onetonline.org/",
        },
    ),
    (
        Some(Country::Uk),
        Link {
            key: "uk_skills_report",
            title: "Skills England annual skills report and Sectoral Skills Needs Assessments 2026",
            publisher: "Department for Work and Pensions and Skills England",
            date: "2026-10-06",
            url: "https://www.gov.uk/government/publications/skills-england-annual-skills-report-and-sectoral-skills-needs-assessments-2026",
        },
    ),
    (
        Some(Country::Uk),
        Link {
            key: "uk_ai_skills",
            title: "AI skills for the UK workforce",
            publisher: "Skills England",
            date: "2025-11-04",
            url: "https://www.gov.uk/government/publications/ai-skills-for-the-uk-workforce",
        },
    ),
    (
        Some(Country::Uk),
        Link {
            key: "uk_explore_careers",
            title: "Explore careers",
            publisher: "National Careers Service",
            date: READ,
            url: "https://nationalcareers.service.gov.uk/explore-careers",
        },
    ),
    (
        None,
        Link {
            key: "oecd_outlook",
            title: "OECD Employment Outlook 2026",
            publisher: "OECD",
            date: "2026-07-07",
            url: "https://www.oecd.org/en/publications/oecd-employment-outlook-2026_7e710f54-en.html",
        },
    ),
    (
        None,
        Link {
            key: "oecd_ai",
            title: "AI and work",
            publisher: "OECD",
            date: READ,
            url: "https://www.oecd.org/en/topics/sub-issues/ai-and-work.html",
        },
    ),
    (
        None,
        Link {
            key: "ilo_genai",
            title: "How might generative AI impact different occupations?",
            publisher: "International Labour Organization",
            date: "2025-05-20",
            url: "https://www.ilo.org/resource/article/how-might-generative-ai-impact-different-occupations",
        },
    ),
    (
        None,
        Link {
            key: "wef_jobs",
            title: "The Future of Jobs Report 2027",
            publisher: "World Economic Forum (not a government source)",
            date: "2026-12-03",
            url: "https://www.weforum.org/publications/the-future-of-jobs-report-2027",
        },
    ),
];

const TRAINING: &[(Country, Link)] = &[
    (
        Country::At,
        Link {
            key: "at_wbz",
            title: "Weiterbildungszeit und Weiterbildungsteilzeit",
            publisher: "AMS Oesterreich",
            date: "2026-12-02",
            url: "https://www.ams.at/arbeitsuchende/aus-und-weiterbildung/so-foerdern-wir-ihre-aus--und-weiterbildung-/weiterbildungszeit-weiterbildungsteilzeit",
        },
    ),
    (
        Country::Uk,
        Link {
            key: "uk_bootcamps",
            title: "Skills Bootcamps",
            publisher: "Department for Education, Skills for Careers",
            date: READ,
            url: "https://www.skillsforcareers.education.gov.uk/pages/training-choice/skills-bootcamp",
        },
    ),
    (
        Country::Uk,
        Link {
            key: "uk_free_courses",
            title: "Free courses for jobs",
            publisher: "Department for Work and Pensions",
            date: "2025-07-29",
            url: "https://www.gov.uk/guidance/free-courses-for-jobs",
        },
    ),
    (
        Country::Uk,
        Link {
            key: "uk_lle",
            title: "Lifelong learning entitlement: what it is and how it will work",
            publisher: "Department for Education",
            date: "2026-10-30",
            url: "https://www.gov.uk/government/publications/lifelong-learning-entitlement-lle-overview/lifelong-learning-entitlement-overview",
        },
    ),
    (
        Country::Uk,
        Link {
            key: "uk_learner_loan",
            title: "Advanced Learner Loan",
            publisher: "GOV.UK",
            date: READ,
            url: "https://www.gov.uk/advanced-learner-loan",
        },
    ),
    (
        Country::Us,
        Link {
            key: "us_job_centers",
            title: "American Job Centers",
            publisher: "CareerOneStop, sponsored by the U.S. Department of Labor",
            date: READ,
            url: "https://www.careeronestop.org/LocalHelp/AmericanJobCenters/american-job-centers.aspx",
        },
    ),
    (
        Country::Us,
        Link {
            key: "us_wioa",
            title: "Workforce Innovation and Opportunity Act",
            publisher: "U.S. Department of Labor",
            date: READ,
            url: "https://www.dol.gov/agencies/eta/wioa",
        },
    ),
    (
        Country::Us,
        Link {
            key: "us_pell",
            title: "Federal Pell Grants",
            publisher: "Federal Student Aid",
            date: READ,
            url: "https://studentaid.gov/understand-aid/types/grants/pell",
        },
    ),
];

pub fn work_change(
    input: &WorkChangeInput,
    country: Country,
    year: u16,
) -> Option<WorkChangeReport> {
    if !WORK_YEARS.contains(&year) {
        return None;
    }
    let net = clean(input.net_monthly);
    let costs = clean(input.monthly_costs);
    let cash = clean(input.cash);
    let basic = clean(input.basic_income_monthly);
    let drop = clean_rate(input.pay_drop).min(1.0);

    let income_after_cut = net * (1.0 - drop) + basic;
    let shortfall = (costs - income_after_cut).max(0.0);
    let months_covered = (costs > 0.0 && shortfall > 0.0).then(|| cash / shortfall);
    let cut_without_gap = if net > 0.0 {
        ((net + basic - costs) / net).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let own_support = clean(input.training_support_monthly);
    let minimum = (country == Country::At && year == 2027)
        .then_some(AT_TRAINING_MIN_DAILY_2027 * DAYS_PER_MONTH);
    let (support, support_is_minimum) = match (own_support > 0.0, minimum) {
        (true, _) => (own_support, false),
        (false, Some(minimum)) => (minimum, true),
        (false, None) => (0.0, false),
    };
    let gap = (costs - support - basic).max(0.0);
    let needed = clean(input.course_cost) + gap * f64::from(input.months_training);

    let (outlook, training) = links(country);
    Some(WorkChangeReport {
        tax_year: year,
        income_after_cut: cents(income_after_cut),
        shortfall_after_cut: cents(shortfall),
        months_covered: months_covered.map(|months| (months * 10.0).round() / 10.0),
        cut_without_gap: (cut_without_gap * 1000.0).round() / 1000.0,
        training_support_used: cents(support),
        support_is_minimum,
        training_cash_needed: cents(needed),
        training_cash_left: cents(cash - needed),
        steps: if country == Country::At {
            AT_STEPS.to_vec()
        } else {
            NOT_READ.to_vec()
        },
        outlook,
        training,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan() -> WorkChangeInput {
        WorkChangeInput {
            net_monthly: 3_000.0,
            monthly_costs: 2_600.0,
            cash: 6_000.0,
            ..Default::default()
        }
    }

    #[test]
    fn a_pay_cut_shows_the_gap_and_how_long_the_cash_covers_it() {
        // 20 % off 3,000 leaves 2,400 against costs of 2,600.
        let report = work_change(&plan(), Country::Us, 2026);
        let report = report.as_ref();
        assert_eq!(report.map(|r| r.income_after_cut), Some(2_400.0));
        assert_eq!(report.map(|r| r.shortfall_after_cut), Some(200.0));
        assert_eq!(report.and_then(|r| r.months_covered), Some(30.0));
        // 400 of 3,000 can go before a gap opens.
        assert_eq!(report.map(|r| r.cut_without_gap), Some(0.133));
        assert!(work_change(&plan(), Country::Us, 2025).is_none());
    }

    #[test]
    fn a_basic_income_closes_the_gap() {
        let input = WorkChangeInput {
            basic_income_monthly: 500.0,
            ..plan()
        };
        let report = work_change(&input, Country::Uk, 2026);
        let report = report.as_ref();
        assert_eq!(report.map(|r| r.shortfall_after_cut), Some(0.0));
        assert_eq!(report.and_then(|r| r.months_covered), None);
        assert_eq!(report.map(|r| r.cut_without_gap), Some(0.3));
    }

    #[test]
    fn retraining_needs_the_course_and_the_months_not_covered() {
        // Own support of 1,500: 1,100 short for 6 months, plus the course.
        let input = WorkChangeInput {
            course_cost: 2_000.0,
            training_support_monthly: 1_500.0,
            ..plan()
        };
        let report = work_change(&input, Country::Us, 2026);
        let report = report.as_ref();
        assert_eq!(report.map(|r| r.training_cash_needed), Some(8_600.0));
        assert_eq!(report.map(|r| r.training_cash_left), Some(-2_600.0));
        assert_eq!(report.map(|r| r.support_is_minimum), Some(false));
    }

    #[test]
    fn austria_uses_the_published_minimum_for_2027_only() {
        let y27 = work_change(&plan(), Country::At, 2027);
        // 42.90 a day times 365 / 12.
        assert_eq!(
            y27.as_ref().map(|r| r.training_support_used),
            Some(1_304.88)
        );
        assert_eq!(y27.as_ref().map(|r| r.support_is_minimum), Some(true));
        assert_eq!(y27.as_ref().map(|r| r.steps.len()), Some(4));
        let y26 = work_change(&plan(), Country::At, 2026);
        assert_eq!(y26.as_ref().map(|r| r.training_support_used), Some(0.0));
        assert_eq!(y26.as_ref().map(|r| r.support_is_minimum), Some(false));
    }
}
