//! US rules against figures the IRS prints itself.
//!
//! The revenue procedures state the tax at the start of the top bracket for
//! each filing status ("$192,979.25 plus 37% of the excess over $640,600").
//! Reproducing those amounts from the bracket table checks every threshold
//! and rate below the top one. Quotes: docs/TAX_SOURCES_US.md.

use moneycraft_core::planner::{
    bracket_tax, us_long_term_gain_tax, us_rules, us_take_home, FilingStatus, UsTakeHomeInput,
    US_YEARS,
};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 0.005
}

#[test]
fn bracket_tables_reproduce_the_irs_printed_amounts() {
    let printed = [
        (2026, FilingStatus::Single, 640_600.0, 192_979.25),
        (2026, FilingStatus::MarriedJoint, 768_700.0, 206_583.50),
        (2026, FilingStatus::HeadOfHousehold, 640_600.0, 191_171.00),
        (2027, FilingStatus::Single, 661_375.0, 199_237.75),
        (2027, FilingStatus::MarriedJoint, 793_650.0, 213_290.50),
        (2027, FilingStatus::HeadOfHousehold, 661_350.0, 197_360.00),
    ];
    for (year, status, income, tax) in printed {
        let rules = us_rules(year).expect("year has rules");
        let got = bracket_tax(rules.brackets(status), income);
        assert!(close(got, tax), "{year} {status:?}: {got} vs {tax}");
    }
}

#[test]
fn a_wrong_threshold_would_be_caught() {
    // Negative control: the same check fails when one threshold is off by 100.
    let rules = us_rules(2026).expect("2026");
    let mut brackets = rules.brackets(FilingStatus::Single).to_vec();
    brackets[2].over += 100.0;
    assert!(!close(bracket_tax(&brackets, 640_600.0), 192_979.25));
}

#[test]
fn unknown_years_have_no_rules() {
    assert!(us_rules(2025).is_none());
    assert!(us_rules(2028).is_none());
    for year in US_YEARS {
        assert_eq!(us_rules(year).map(|r| r.year), Some(year));
    }
}

#[test]
fn take_home_single_100k_2026() {
    let rules = us_rules(2026).expect("2026");
    let r = us_take_home(
        &UsTakeHomeInput {
            gross_annual: 100_000.0,
            filing_status: FilingStatus::Single,
            k401_traditional: 0.0,
            age: 35,
        },
        rules,
    );
    // 100,000 - 16,100 = 83,900 taxable.
    // 12,400 * 10% + 38,000 * 12% + 33,500 * 22% = 1,240 + 4,560 + 7,370.
    assert!(close(r.taxable_income, 83_900.0));
    assert!(close(r.federal_income_tax, 13_170.0));
    assert!(close(r.social_security, 6_200.0));
    assert!(close(r.medicare, 1_450.0));
    assert!(close(r.net_annual, 79_180.0));
    assert!(close(r.marginal_rate, 0.22));
    assert!(close(r.effective_rate, 0.2082));
}

#[test]
fn k401_lowers_income_tax_but_not_fica_and_is_capped() {
    let rules = us_rules(2026).expect("2026");
    let mut input = UsTakeHomeInput {
        gross_annual: 100_000.0,
        filing_status: FilingStatus::Single,
        k401_traditional: 10_000.0,
        age: 35,
    };
    let r = us_take_home(&input, rules);
    assert!(close(r.taxable_income, 73_900.0));
    assert!(close(r.social_security, 6_200.0));
    assert!(!r.k401_capped);

    input.k401_traditional = 60_000.0;
    let capped = us_take_home(&input, rules);
    assert!(capped.k401_capped);
    assert!(close(capped.k401_counted, 24_500.0));
    input.age = 55;
    assert!(close(us_take_home(&input, rules).k401_counted, 32_500.0));
    input.age = 61;
    assert!(close(us_take_home(&input, rules).k401_counted, 35_750.0));
    input.age = 64;
    assert!(close(us_take_home(&input, rules).k401_counted, 32_500.0));
}

#[test]
fn high_wages_stop_social_security_and_add_medicare() {
    let rules = us_rules(2027).expect("2027");
    let r = us_take_home(
        &UsTakeHomeInput {
            gross_annual: 300_000.0,
            filing_status: FilingStatus::Single,
            k401_traditional: 0.0,
            age: 40,
        },
        rules,
    );
    assert!(close(r.social_security, 192_300.0 * 0.062));
    assert!(close(r.medicare, 300_000.0 * 0.0145 + 100_000.0 * 0.009));
}

#[test]
fn long_term_gain_uses_the_zero_fifteen_twenty_steps() {
    let rules = us_rules(2026).expect("2026");
    let single = FilingStatus::Single;
    // All of the gain fits under the 0 % threshold (49,450).
    assert!(close(
        us_long_term_gain_tax(10_000.0, 30_000.0, 56_100.0, single, rules),
        0.0
    ));
    // 40,000 other income, 20,000 gain: 9,450 at 0 %, 10,550 at 15 %.
    assert!(close(
        us_long_term_gain_tax(20_000.0, 40_000.0, 76_100.0, single, rules),
        10_550.0 * 0.15
    ));
    // Above 545,500 everything is at 20 %, plus 3.8 % NIIT on the whole gain.
    assert!(close(
        us_long_term_gain_tax(50_000.0, 600_000.0, 700_000.0, single, rules),
        50_000.0 * 0.20 + 50_000.0 * 0.038
    ));
}

#[test]
fn awkward_inputs_stay_finite() {
    let rules = us_rules(2026).expect("2026");
    for gross in [0.0, -1.0, f64::NAN, f64::INFINITY, 1e15] {
        for k in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            for status in FilingStatus::ALL {
                let r = us_take_home(
                    &UsTakeHomeInput {
                        gross_annual: gross,
                        filing_status: status,
                        k401_traditional: k,
                        age: 0,
                    },
                    rules,
                );
                assert!(
                    r.net_annual.is_finite() && r.net_annual >= 0.0,
                    "{gross} {k}"
                );
                assert!(r.effective_rate.is_finite() && r.federal_income_tax.is_finite());
                assert!(us_long_term_gain_tax(gross, k, gross, status, rules).is_finite());
            }
        }
    }
}
