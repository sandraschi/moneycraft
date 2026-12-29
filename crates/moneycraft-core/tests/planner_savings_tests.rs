//! Savings growth against closed-form values and awkward inputs.

use moneycraft_core::planner::{savings, SavingsInput};

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

#[test]
fn zero_return_is_the_sum_paid_in() {
    let r = savings(&SavingsInput {
        start_amount: 1000.0,
        monthly: 100.0,
        years: 10,
        ..SavingsInput::default()
    });
    assert!(close(r.end_balance, 13000.0, 1e-6));
    assert!(close(r.paid_in, 13000.0, 1e-6));
    assert!(close(r.gains, 0.0, 1e-6));
    assert_eq!(r.tax_paid, 0.0);
    assert_eq!(r.years.len(), 10);
}

#[test]
fn untaxed_growth_matches_annuity_formula() {
    let r = savings(&SavingsInput {
        start_amount: 5000.0,
        monthly: 200.0,
        years: 20,
        annual_return: 0.06,
        ..SavingsInput::default()
    });
    let rate: f64 = 0.06 / 12.0;
    let growth = (1.0 + rate).powi(240);
    let expected = 5000.0 * growth + 200.0 * (growth - 1.0) / rate;
    assert!(
        close(r.end_balance, expected, 0.01),
        "{} vs {expected}",
        r.end_balance
    );
}

#[test]
fn tax_lowers_the_result_and_is_reported() {
    let base = SavingsInput {
        start_amount: 10000.0,
        monthly: 0.0,
        years: 1,
        annual_return: 0.12,
        ..SavingsInput::default()
    };
    let free = savings(&base);
    let taxed = savings(&SavingsInput {
        tax_on_gains: 0.25,
        ..base
    });
    let gain = free.end_balance - 10000.0;
    assert!(close(taxed.tax_paid, gain * 0.25, 1e-6));
    assert!(close(
        taxed.end_balance,
        free.end_balance - gain * 0.25,
        1e-6
    ));
}

#[test]
fn inflation_shrinks_the_real_balance() {
    let r = savings(&SavingsInput {
        start_amount: 12100.0,
        years: 2,
        annual_inflation: 0.10,
        ..SavingsInput::default()
    });
    assert!(close(r.end_balance_real, 10000.0, 1e-6));
}

#[test]
fn losses_are_not_taxed() {
    let r = savings(&SavingsInput {
        start_amount: 10000.0,
        years: 3,
        annual_return: -0.05,
        tax_on_gains: 0.275,
        ..SavingsInput::default()
    });
    assert_eq!(r.tax_paid, 0.0);
    assert!(r.end_balance < 10000.0 && r.end_balance > 0.0);
}

#[test]
fn awkward_inputs_stay_finite() {
    let bad = [0.0, -5.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for a in bad {
        for b in bad {
            for years in [0, 1, 500] {
                let r = savings(&SavingsInput {
                    start_amount: a,
                    monthly: b,
                    years,
                    annual_return: a,
                    annual_inflation: b,
                    tax_on_gains: a,
                });
                assert!(r.end_balance.is_finite() && r.end_balance >= 0.0);
                assert!(r.end_balance_real.is_finite() && r.tax_paid.is_finite());
                assert!(r.years.len() <= 100);
            }
        }
    }
}
