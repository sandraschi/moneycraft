//! Austrian gross to net against the Finance Ministry's Brutto-Netto-Rechner.
//!
//! The twelve cases were obtained by operating the calculator on 2026-12-29
//! (docs/TAX_SOURCES_AT.md, section 10): employee, no children, defaults.
//! Each row: year, gross, Vienna, then for month / 13th / 14th the social
//! insurance, wage tax and net, then the net of the year.

use moneycraft_core::planner::{at_net_salary, at_rules, AtSalaryInput, AT_YEARS};

type Slip = (f64, f64, f64);

#[rustfmt::skip]
const CALCULATOR: [(u16, f64, bool, Slip, Slip, Slip, f64); 12] = [
    (2026, 2500.0, true,  (434.25, 166.18, 1899.57),   (403.00, 88.62, 2008.38),   (403.00, 125.82, 1971.18),  26774.40),
    (2026, 4000.0, true,  (732.80, 548.41, 2718.79),   (682.80, 161.83, 3155.37),  (682.80, 199.03, 3118.17),  38899.02),
    (2026, 8000.0, true,  (1269.58, 2002.16, 4728.26), (1365.60, 360.86, 6273.54), (1000.30, 419.98, 6579.72), 69592.38),
    (2026, 2500.0, false, (428.00, 168.05, 1903.95),   (403.00, 88.62, 2008.38),   (403.00, 125.82, 1971.18),  26826.96),
    (2026, 4000.0, false, (722.80, 552.41, 2724.79),   (682.80, 161.83, 3155.37),  (682.80, 199.03, 3118.17),  38971.02),
    (2026, 8000.0, false, (1252.25, 2010.47, 4737.28), (1365.60, 360.86, 6273.54), (1000.30, 419.98, 6579.72), 69700.62),
    (2027, 2500.0, true,  (421.75, 159.65, 1918.60),   (390.50, 89.37, 2020.13),   (390.50, 126.57, 1982.93),  27026.26),
    (2027, 4000.0, true,  (732.80, 531.25, 2735.95),   (682.80, 161.83, 3155.37),  (682.80, 199.03, 3118.17),  39104.94),
    (2027, 8000.0, true,  (1357.51, 1932.15, 4710.34), (1365.60, 360.86, 6273.54), (1164.17, 410.15, 6425.68), 69223.30),
    (2027, 2500.0, false, (415.50, 161.53, 1922.97),   (390.50, 89.37, 2020.13),   (390.50, 126.57, 1982.93),  27078.70),
    (2027, 4000.0, false, (722.80, 535.25, 2741.95),   (682.80, 161.83, 3155.37),  (682.80, 199.03, 3118.17),  39176.94),
    (2027, 8000.0, false, (1338.99, 1941.04, 4719.97), (1365.60, 360.86, 6273.54), (1164.17, 410.15, 6425.68), 69338.86),
];

fn cent(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.011
}

#[test]
fn matches_the_ministry_calculator_in_all_twelve_cases() {
    let mut wrong = Vec::new();
    for (year, gross, vienna, month, s13, s14, net_year) in CALCULATOR {
        let rules = at_rules(year).expect("year has rules");
        let r = at_net_salary(
            &AtSalaryInput {
                gross_monthly: gross,
                vienna,
                job_existed_2026: true,
            },
            rules,
        );
        let got = [
            ("month", r.month, month),
            ("13th", r.thirteenth, s13),
            ("14th", r.fourteenth, s14),
        ];
        for (name, slip, want) in got {
            if !(cent(slip.social_insurance, want.0)
                && cent(slip.wage_tax, want.1)
                && cent(slip.net, want.2))
            {
                wrong.push(format!(
                    "{year} {gross} vienna={vienna} {name}: got {:?}, want {want:?}",
                    (slip.social_insurance, slip.wage_tax, slip.net)
                ));
            }
        }
        // The year total may differ by a few cents of rounding.
        if (r.net_annual - net_year).abs() > 0.05 {
            wrong.push(format!(
                "{year} {gross} vienna={vienna} year: {} vs {net_year}",
                r.net_annual
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "{} mismatches:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn a_wrong_rate_would_be_caught() {
    // Negative control: with the pension rate off by 0.1 point the first
    // calculator case no longer matches.
    let mut rules = at_rules(2026).expect("2026").clone();
    rules.pv += 0.001;
    let r = at_net_salary(
        &AtSalaryInput {
            gross_monthly: 4000.0,
            vienna: false,
            job_existed_2026: true,
        },
        &rules,
    );
    assert!(!cent(r.month.net, 2724.79));
}

#[test]
fn new_job_in_2027_pays_the_higher_unemployment_rate() {
    let rules = at_rules(2027).expect("2027");
    let mut input = AtSalaryInput {
        gross_monthly: 2500.0,
        vienna: false,
        job_existed_2026: true,
    };
    let existing = at_net_salary(&input, rules);
    input.job_existed_2026 = false;
    let new = at_net_salary(&input, rules);
    // 1.5 % against 2 % of 2,500.
    assert!(cent(
        new.month.social_insurance - existing.month.social_insurance,
        12.50
    ));
    assert!(new.month.net < existing.month.net);
}

#[test]
fn marginal_pay_has_no_deductions() {
    let rules = at_rules(2026).expect("2026");
    let r = at_net_salary(
        &AtSalaryInput {
            gross_monthly: 500.0,
            ..AtSalaryInput::default()
        },
        rules,
    );
    assert!(r.marginal_employment);
    assert_eq!(r.month.social_insurance, 0.0);
    assert_eq!(r.month.wage_tax, 0.0);
    assert_eq!(r.thirteenth.wage_tax, 0.0);
    assert!(cent(r.net_annual, 7000.0));
}

#[test]
fn very_high_pay_uses_the_higher_bonus_bands() {
    let rules = at_rules(2026).expect("2026");
    let r = at_net_salary(
        &AtSalaryInput {
            gross_monthly: 30_000.0,
            ..AtSalaryInput::default()
        },
        rules,
    );
    // 13th: 30,000 minus 13,860 * 17.07 % = 27,634.10 after insurance;
    // 620 free, 24,380 at 6 %, the remaining 2,634.10 at 27 %.
    assert!(cent(r.thirteenth.social_insurance, 2365.90));
    assert!(cent(
        r.thirteenth.wage_tax,
        24_380.0 * 0.06 + 2_634.10 * 0.27
    ));
    // 14th: ceiling used up, so no insurance; all of it in the 27 % band
    // until 25,000 of that band are used, then 35.75 %.
    assert_eq!(r.fourteenth.social_insurance, 0.0);
    let in_27 = 25_000.0 - 2_634.10;
    assert!(cent(
        r.fourteenth.wage_tax,
        in_27 * 0.27 + (30_000.0 - in_27) * 0.3575
    ));
}

#[test]
fn unknown_years_have_no_rules() {
    assert!(at_rules(2025).is_none());
    assert!(at_rules(2028).is_none());
    for year in AT_YEARS {
        assert_eq!(at_rules(year).map(|r| r.year), Some(year));
    }
    assert!(at_rules(2027).expect("2027").zukunftsvorsorge.is_none());
}

#[test]
fn awkward_inputs_stay_finite_and_net_never_exceeds_gross() {
    for year in AT_YEARS {
        let rules = at_rules(year).expect("rules");
        for gross in [
            0.0,
            -1.0,
            f64::NAN,
            f64::INFINITY,
            0.01,
            551.10,
            551.11,
            2225.0,
            1e9,
        ] {
            for vienna in [false, true] {
                let r = at_net_salary(
                    &AtSalaryInput {
                        gross_monthly: gross,
                        vienna,
                        job_existed_2026: false,
                    },
                    rules,
                );
                assert!(r.net_annual.is_finite() && r.net_annual >= 0.0, "{gross}");
                assert!(r.net_annual <= r.gross_annual + 0.01, "{gross}");
                assert!(r.effective_rate.is_finite() && (0.0..1.0).contains(&r.effective_rate));
            }
        }
    }
}
