//! US federal student loans: repayment plans and the interest deduction.
//! Expected values are worked by hand from the figures in
//! `docs/TAX_SOURCES_US.md`, section 10.

use moneycraft_core::planner::{
    rap_monthly, student_interest_deduction, tiered_years, us_rules, us_student_loan, FilingStatus,
    PlanCost, RepaymentPlan, UsStudentLoanInput, UsStudentLoanReport, FEDERAL_RATES,
};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.01
}

fn plan(report: &UsStudentLoanReport, plan: RepaymentPlan) -> &PlanCost {
    report
        .plans
        .iter()
        .find(|p| p.plan == plan)
        .expect("plan in report")
}

#[test]
fn rap_payment_follows_the_published_table() {
    // StudentAid.gov, "Monthly Payment Amount Based on Your AGI Range".
    assert!(close(rap_monthly(0.0, 0), 10.0));
    assert!(close(rap_monthly(10_000.0, 0), 10.0));
    assert!(close(rap_monthly(10_001.0, 0), 10.0));
    assert!(close(rap_monthly(20_000.0, 0), 16.67));
    assert!(close(rap_monthly(20_001.0, 0), 33.34));
    assert!(close(rap_monthly(30_000.0, 0), 50.0));
    assert!(close(rap_monthly(40_000.0, 0), 100.0));
    assert!(close(rap_monthly(50_001.0, 0), 208.34));
    assert!(close(rap_monthly(60_000.0, 0), 250.0));
    assert!(close(rap_monthly(60_001.0, 0), 300.01));
    assert!(close(rap_monthly(90_001.0, 0), 675.01));
    assert!(close(rap_monthly(100_000.0, 0), 750.0));
    assert!(close(rap_monthly(100_001.0, 0), 833.34));
    assert!(close(rap_monthly(250_000.0, 0), 2_083.33));
    // 50 less per dependent, never under 10.
    assert!(close(rap_monthly(60_000.0, 2), 150.0));
    assert!(close(rap_monthly(40_000.0, 3), 10.0));
}

#[test]
fn tiered_standard_period_follows_the_balance() {
    assert_eq!(tiered_years(24_999.99), 10);
    assert_eq!(tiered_years(25_000.0), 15);
    assert_eq!(tiered_years(49_999.99), 15);
    assert_eq!(tiered_years(50_000.0), 20);
    assert_eq!(tiered_years(99_999.99), 20);
    assert_eq!(tiered_years(100_000.0), 25);
}

#[test]
fn deduction_shrinks_between_the_two_incomes() {
    let r26 = us_rules(2026).expect("2026");
    let r27 = us_rules(2027).expect("2027");
    let single = FilingStatus::Single;
    let joint = FilingStatus::MarriedJoint;
    // At most 2,500, and never more than the interest paid.
    assert!(close(
        student_interest_deduction(4_000.0, 50_000.0, single, r26),
        2_500.0
    ));
    assert!(close(
        student_interest_deduction(900.0, 50_000.0, single, r26),
        900.0
    ));
    // 2026: 85,000 to 100,000; joint 175,000 to 205,000.
    assert!(close(
        student_interest_deduction(2_500.0, 85_000.0, single, r26),
        2_500.0
    ));
    assert!(close(
        student_interest_deduction(2_500.0, 92_500.0, single, r26),
        1_250.0
    ));
    assert!(close(
        student_interest_deduction(2_500.0, 100_000.0, single, r26),
        0.0
    ));
    assert!(close(
        student_interest_deduction(2_500.0, 190_000.0, joint, r26),
        1_250.0
    ));
    assert!(close(
        student_interest_deduction(2_500.0, 205_000.0, joint, r26),
        0.0
    ));
    // 2027: 90,000 to 105,000; joint 180,000 to 210,000.
    assert!(close(
        student_interest_deduction(2_500.0, 92_500.0, single, r27),
        2_083.33
    ));
    assert!(close(
        student_interest_deduction(2_500.0, 195_000.0, joint, r27),
        1_250.0
    ));
    assert!(close(
        student_interest_deduction(2_500.0, 97_500.0, FilingStatus::HeadOfHousehold, r27),
        1_250.0
    ));
}

#[test]
fn standard_plan_repays_in_ten_years() {
    let rules = us_rules(2026).expect("2026");
    let report = us_student_loan(
        &UsStudentLoanInput {
            balance: 30_000.0,
            rate: 0.06,
            agi: 55_000.0,
            ..Default::default()
        },
        rules,
    );
    let standard = plan(&report, RepaymentPlan::Standard);
    // 30,000 at 0.5 % a month over 120 months: 333.06 a month.
    assert!(close(standard.monthly_first, 333.06));
    assert_eq!(standard.months, 120);
    assert!((standard.total_paid - 39_967.38).abs() < 1.0);
    assert!(close(
        standard.total_interest,
        standard.total_paid - 30_000.0
    ));
    assert!(close(standard.forgiven, 0.0));
    // First-year interest is under 2,500 and fully deductible at this income:
    // the tax saved is 12 % of it (55,000 - 16,100 = 38,900 is in the 12 % band).
    assert!(close(standard.deduction, standard.first_year_interest));
    assert!(close(
        standard.tax_saved,
        standard.first_year_interest * 0.12
    ));
    // 30,000 is in the 15-year tier.
    assert_eq!(report.tiered_years, 15);
    let tiered = plan(&report, RepaymentPlan::TieredStandard);
    assert_eq!(tiered.months, 180);
    assert!(close(tiered.monthly_first, 253.16));
    assert!(tiered.total_paid > standard.total_paid);
    assert_eq!(report.lowest_total, Some(RepaymentPlan::Standard));
}

#[test]
fn rap_waives_unpaid_interest_and_tops_up_the_principal() {
    let rules = us_rules(2026).expect("2026");
    let report = us_student_loan(
        &UsStudentLoanInput {
            balance: 30_000.0,
            rate: 0.0652,
            agi: 25_000.0,
            ..Default::default()
        },
        rules,
    );
    let rap = plan(&report, RepaymentPlan::Rap);
    // 2 % of 25,000 is 500 a year, 41.67 a month: less than the interest of
    // 163 a month, so the interest is waived and the principal falls by the
    // payment each month (the match equals the payment while it is under 50).
    assert!(close(rap.monthly_first, 41.67));
    assert_eq!(rap.months, 360);
    assert!(close(rap.total_paid, 15_000.0));
    assert!(close(rap.total_interest, 15_000.0));
    assert!(close(rap.principal_matched, 15_000.0));
    assert!(close(rap.forgiven, 15_000.0));
    assert!(rap.interest_waived > 0.0);
    // IBR asks even less here: 10 % of the 1,060 above 23,940 is 8.83 a month.
    assert!(close(plan(&report, RepaymentPlan::Ibr).monthly_first, 8.83));
    assert_eq!(report.lowest_payment, Some(RepaymentPlan::Ibr));
}

#[test]
fn rap_at_a_good_income_repays_early() {
    let rules = us_rules(2026).expect("2026");
    let report = us_student_loan(
        &UsStudentLoanInput {
            balance: 20_000.0,
            rate: 0.0652,
            agi: 80_000.0,
            ..Default::default()
        },
        rules,
    );
    let rap = plan(&report, RepaymentPlan::Rap);
    // 7 % of 80,000 is 466.67 a month.
    assert!(close(rap.monthly_first, 466.67));
    assert!(rap.months < 60 && close(rap.forgiven, 0.0));
    assert!(close(rap.interest_waived, 0.0) && close(rap.principal_matched, 0.0));
}

#[test]
fn ibr_takes_a_share_of_income_above_the_protected_amount() {
    let rules = us_rules(2026).expect("2026");
    let input = UsStudentLoanInput {
        balance: 60_000.0,
        rate: 0.0652,
        agi: 45_000.0,
        ..Default::default()
    };
    let report = us_student_loan(&input, rules);
    // One person: 150 % of 15,960 is 23,940; 10 % of 21,060 is 175.50 a month.
    assert_eq!(report.family_size, 1);
    assert!(close(report.ibr_protected_income, 23_940.0));
    let ibr = plan(&report, RepaymentPlan::Ibr);
    assert!(close(ibr.monthly_first, 175.50));
    assert_eq!(ibr.months, 240);
    assert!(close(ibr.total_paid, 175.50 * 240.0));
    // The payment is under the interest of 326 a month: nothing is repaid.
    assert!(close(
        ibr.forgiven,
        60_000.0 + 326.0 * 240.0 - 175.50 * 240.0
    ));
    // Borrowed before July 2014: 15 % for 25 years.
    let old = us_student_loan(
        &UsStudentLoanInput {
            borrowed_before_july_2014: true,
            ..input.clone()
        },
        rules,
    );
    let ibr_old = plan(&old, RepaymentPlan::Ibr);
    assert!(close(ibr_old.monthly_first, 263.25));
    assert_eq!(ibr_old.months, 300);
    // A joint return with two dependents is a family of four: 150 % of 33,000.
    let family = us_student_loan(
        &UsStudentLoanInput {
            filing_status: FilingStatus::MarriedJoint,
            dependents: 2,
            ..input.clone()
        },
        rules,
    );
    assert_eq!(family.family_size, 4);
    assert!(close(family.ibr_protected_income, 49_500.0));
    assert!(close(plan(&family, RepaymentPlan::Ibr).monthly_first, 0.0));
    // At a high income the payment stops at the 10-year Standard amount.
    let rich = us_student_loan(
        &UsStudentLoanInput {
            agi: 400_000.0,
            ..input
        },
        rules,
    );
    assert!(close(
        plan(&rich, RepaymentPlan::Ibr).monthly_first,
        plan(&rich, RepaymentPlan::Standard).monthly_first
    ));
}

#[test]
fn a_new_loan_leaves_only_the_two_new_plans() {
    let rules = us_rules(2027).expect("2027");
    let report = us_student_loan(
        &UsStudentLoanInput {
            balance: 120_000.0,
            agi: 70_000.0,
            new_loan_from_july_2026: true,
            ..Default::default()
        },
        rules,
    );
    assert!(!plan(&report, RepaymentPlan::Standard).available);
    assert!(!plan(&report, RepaymentPlan::Ibr).available);
    assert!(plan(&report, RepaymentPlan::TieredStandard).available);
    assert!(plan(&report, RepaymentPlan::Rap).available);
    assert_eq!(report.tiered_years, 25);
    assert_ne!(report.lowest_total, Some(RepaymentPlan::Standard));
    assert_ne!(report.lowest_payment, Some(RepaymentPlan::Ibr));
    // No rate entered: the newest undergraduate rate stands in.
    assert!(report.rate_assumed && close(report.rate_used, 0.0652));
    assert!(close(FEDERAL_RATES.graduate, 0.0807) && close(FEDERAL_RATES.plus, 0.0907));
    assert_eq!(report.deduction_phase_out, (90_000.0, 105_000.0));
}

#[test]
fn rising_income_raises_the_rap_payment() {
    let rules = us_rules(2026).expect("2026");
    let report = us_student_loan(
        &UsStudentLoanInput {
            balance: 80_000.0,
            rate: 0.0807,
            agi: 48_000.0,
            income_growth: 0.03,
            ..Default::default()
        },
        rules,
    );
    let rap = plan(&report, RepaymentPlan::Rap);
    assert!(close(rap.monthly_first, 160.0));
    assert!(rap.monthly_last > rap.monthly_first);
}

#[test]
fn nonsense_input_stays_finite() {
    let rules = us_rules(2026).expect("2026");
    for balance in [0.0, -5.0, f64::NAN, f64::INFINITY, 1e12] {
        for agi in [0.0, -1.0, f64::NAN, 1e12] {
            for rate in [0.0, -1.0, f64::NAN, 9.0] {
                let report = us_student_loan(
                    &UsStudentLoanInput {
                        balance,
                        rate,
                        agi,
                        income_growth: f64::NAN,
                        dependents: 40,
                        ..Default::default()
                    },
                    rules,
                );
                for p in &report.plans {
                    for v in [
                        p.monthly_first,
                        p.monthly_last,
                        p.total_paid,
                        p.total_interest,
                        p.forgiven,
                        p.interest_waived,
                        p.principal_matched,
                        p.deduction,
                        p.tax_saved,
                    ] {
                        assert!(v.is_finite() && v >= 0.0, "{balance} {agi} {rate}: {p:?}");
                    }
                }
            }
        }
    }
    let empty = us_student_loan(&UsStudentLoanInput::default(), rules);
    assert_eq!(empty.lowest_total, None);
}
