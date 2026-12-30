//! US health insurance costs against sums worked by hand and against the
//! limits printed in the IRS and CMS documents (docs/TAX_SOURCES_US.md).

use moneycraft_core::planner::{us_health, us_rules, Coverage, UsHealthInput, UsRules};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.005
}

fn rules(year: u16) -> &'static UsRules {
    us_rules(year).expect("year has rules")
}

/// Single, 85,000 wages, a self-only plan through the employer.
fn base() -> UsHealthInput {
    UsHealthInput {
        coverage: Coverage::SelfOnly,
        premium_monthly: 150.0,
        premium_pretax: true,
        deductible: 2000.0,
        coinsurance: 0.2,
        out_of_pocket_max: 6000.0,
        expected_care: 3000.0,
        hsa_own: 1500.0,
        hsa_via_payroll: true,
        age: 35,
        gross_annual: 85_000.0,
        ..Default::default()
    }
}

#[test]
fn a_typical_year_adds_premiums_deductible_and_coinsurance() {
    let r = us_health(&base(), rules(2026));
    assert!(close(r.premium_annual, 1800.0));
    // 2,000 deductible plus 20 % of the 1,000 above it.
    assert!(close(r.expected_out_of_pocket, 2200.0));
    assert!(close(r.typical_year, 4000.0));
    assert!(close(r.typical_monthly, 4000.0 / 12.0));
    assert!(close(r.worst_year, 7800.0));
    assert!(!r.out_of_pocket_max_assumed && !r.out_of_pocket_max_above_legal);
}

#[test]
fn the_out_of_pocket_maximum_caps_a_bad_year() {
    let mut input = base();
    input.expected_care = 100_000.0;
    let r = us_health(&input, rules(2026));
    assert!(close(r.expected_out_of_pocket, 6000.0));
    assert!(close(r.typical_year, r.worst_year));
}

#[test]
fn bills_below_the_deductible_are_paid_in_full() {
    let mut input = base();
    input.expected_care = 800.0;
    assert!(close(
        us_health(&input, rules(2026)).expected_out_of_pocket,
        800.0
    ));
}

#[test]
fn pre_tax_premium_and_payroll_hsa_save_income_tax_and_fica() {
    // 3,300 less pay, all in the 22 % bracket: 726.00 income tax, and 7.65 %
    // Social Security and Medicare: 252.45.
    let r = us_health(&base(), rules(2026));
    assert!(r.hsa_eligible);
    assert!(close(r.hsa_counted, 1500.0));
    assert!(close(r.tax_saved, 978.45), "{}", r.tax_saved);
    assert!(close(r.typical_year_after_tax, 4000.0 - 978.45));
}

#[test]
fn an_hsa_paid_directly_saves_income_tax_only() {
    let mut input = base();
    input.premium_pretax = false;
    input.hsa_via_payroll = false;
    let r = us_health(&input, rules(2026));
    assert!(close(r.tax_saved, 330.0), "{}", r.tax_saved);
}

#[test]
fn the_thresholds_of_a_high_deductible_plan_follow_the_year() {
    let mut input = base();
    input.deductible = 1700.0;
    assert!(us_health(&input, rules(2026)).hsa_eligible);
    // 2027 asks for 1,750.
    assert!(!us_health(&input, rules(2027)).hsa_eligible);
    input.deductible = 1699.0;
    assert!(!us_health(&input, rules(2026)).hsa_eligible);
    input.deductible = 2000.0;
    input.out_of_pocket_max = 8501.0;
    assert!(!us_health(&input, rules(2026)).hsa_eligible);
    assert!(us_health(&input, rules(2027)).hsa_eligible);
}

#[test]
fn a_plan_that_is_not_hsa_eligible_counts_no_hsa_money() {
    let mut input = base();
    input.deductible = 500.0;
    input.hsa_employer = 400.0;
    let r = us_health(&input, rules(2026));
    assert!(!r.hsa_eligible);
    assert!(close(r.hsa_counted, 0.0) && close(r.hsa_total, 0.0));
    assert!(r.hsa_capped);
    // Only the pre-tax premium saves tax: 1,800 at 22 % and 7.65 %.
    assert!(close(r.tax_saved, 1800.0 * 0.2965), "{}", r.tax_saved);
    // The plan's own documents win over the threshold check.
    input.hsa_eligible_stated = true;
    let r = us_health(&input, rules(2026));
    assert!(r.hsa_eligible && close(r.hsa_total, 1900.0));
}

#[test]
fn the_hsa_limit_counts_the_employer_and_the_catch_up_from_55() {
    let mut input = base();
    input.coverage = Coverage::Family;
    input.deductible = 4000.0;
    input.out_of_pocket_max = 12_000.0;
    input.hsa_own = 9000.0;
    input.hsa_employer = 2000.0;
    let r = us_health(&input, rules(2026));
    assert!(close(r.hsa_limit, 8750.0));
    assert!(close(r.hsa_counted, 6750.0) && r.hsa_capped);
    input.age = 55;
    let r = us_health(&input, rules(2026));
    assert!(close(r.hsa_limit, 9750.0));
    assert!(close(r.hsa_counted, 7750.0));
    assert!(close(us_health(&input, rules(2027)).hsa_limit, 10_000.0));
}

#[test]
fn without_a_maximum_the_legal_marketplace_limit_stands_in() {
    let mut input = base();
    input.out_of_pocket_max = 0.0;
    let r = us_health(&input, rules(2026));
    assert!(r.out_of_pocket_max_assumed);
    assert!(close(r.out_of_pocket_max, 10_600.0));
    // Above the 8,500 a high deductible health plan may have.
    assert!(!r.hsa_eligible);
    assert!(close(
        us_health(&input, rules(2027)).out_of_pocket_max,
        12_000.0
    ));
    input.coverage = Coverage::Family;
    assert!(close(
        us_health(&input, rules(2026)).out_of_pocket_max,
        21_200.0
    ));
}

#[test]
fn a_maximum_above_the_legal_limit_is_flagged() {
    let mut input = base();
    input.out_of_pocket_max = 11_000.0;
    assert!(us_health(&input, rules(2026)).out_of_pocket_max_above_legal);
    assert!(!us_health(&input, rules(2027)).out_of_pocket_max_above_legal);
}

#[test]
fn nonsense_input_gives_zeros_not_a_crash() {
    let input = UsHealthInput {
        premium_monthly: f64::NAN,
        deductible: -5.0,
        coinsurance: 7.0,
        out_of_pocket_max: f64::INFINITY,
        expected_care: f64::NEG_INFINITY,
        hsa_own: f64::NAN,
        ..Default::default()
    };
    let r = us_health(&input, rules(2027));
    assert!(r.typical_year.is_finite() && close(r.typical_year, 0.0));
    assert!(r.worst_year.is_finite() && r.tax_saved.is_finite());
}
