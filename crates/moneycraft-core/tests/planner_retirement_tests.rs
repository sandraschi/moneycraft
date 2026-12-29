//! Retirement estimates: Austrian Pensionskonto and Abfertigung neu, US
//! savings and Social Security.

use moneycraft_core::planner::{
    at_corridor_age_months, at_regular_age_for_woman, at_retirement, at_rules, us_claim_factor,
    us_primary_insurance_amount, us_retirement, us_rules, AtRetirementInput, UsRetirementInput,
};

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.011
}

fn at_input() -> AtRetirementInput {
    AtRetirementInput {
        age: 35,
        retire_age: 65,
        gross_monthly: 4000.0,
        pension_credit_now: 5000.0,
        bv_balance_now: 0.0,
        bv_return: 0.0,
        regular_age: 0.0,
        ..Default::default()
    }
}

#[test]
fn austrian_pension_adds_one_credit_per_year() {
    let rules = at_rules(2026).expect("2026 rules");
    let r = at_retirement(&at_input(), rules);
    // 4,000 x 14 x 1.78 % = 996.80 a year; 30 years on top of 5,000.
    assert!(close(r.yearly_credit, 996.80), "{}", r.yearly_credit);
    assert!(close(r.credit_at_retirement, 34_904.0));
    assert_eq!(r.adjustment, 0.0);
    assert!(close(r.gross_pension_monthly, 34_904.0 / 14.0));
    assert_eq!(r.years_to_go, 30);
}

#[test]
fn austrian_credit_stops_at_the_contribution_ceiling() {
    let rules = at_rules(2026).expect("2026 rules");
    let mut input = at_input();
    input.gross_monthly = 20_000.0;
    let r = at_retirement(&input, rules);
    assert!(close(
        r.yearly_credit,
        rules.hoechstbeitragsgrundlage * 14.0 * 0.0178
    ));
}

#[test]
fn austrian_early_and_late_retirement_change_the_pension() {
    let rules = at_rules(2026).expect("2026 rules");
    let regular = at_retirement(&at_input(), rules);
    let mut early = at_input();
    early.retire_age = 62;
    early.birth_year = 1960; // born before 1964: 62 is still allowed
    let early = at_retirement(&early, rules);
    assert!((early.adjustment + 0.153).abs() < 1e-9);
    assert!(early.gross_pension_monthly < regular.gross_pension_monthly);

    let mut late = at_input();
    late.retire_age = 75; // limited to 68
    let late = at_retirement(&late, rules);
    assert_eq!(late.retire_age, 68);
    assert!((late.adjustment - 0.153).abs() < 1e-9);
    assert!(late.gross_pension_monthly > regular.gross_pension_monthly);
}

#[test]
fn abfertigung_neu_grows_by_its_rate_and_pays_out_after_six_percent() {
    let rules = at_rules(2026).expect("2026 rules");
    let r = at_retirement(
        &AtRetirementInput {
            age: 55,
            retire_age: 65,
            gross_monthly: 3000.0,
            pension_credit_now: 0.0,
            bv_balance_now: 0.0,
            bv_return: 0.0,
            regular_age: 0.0,
            ..Default::default()
        },
        rules,
    );
    // 3,000 x 14 x 1.53 % = 642.60 a year for 10 years.
    assert!(close(r.bv_balance_at_retirement, 6426.0));
    assert!(close(r.bv_lump_sum_net, 6426.0 * 0.94));
}

#[test]
fn austrian_estimate_survives_awkward_input() {
    let rules = at_rules(2027).expect("2027 rules");
    let r = at_retirement(
        &AtRetirementInput {
            age: 80,
            retire_age: 10,
            gross_monthly: f64::NAN,
            pension_credit_now: -5.0,
            bv_balance_now: f64::INFINITY,
            bv_return: f64::NAN,
            regular_age: f64::NAN,
            ..Default::default()
        },
        rules,
    );
    assert_eq!(r.years_to_go, 0);
    assert_eq!(r.gross_pension_monthly, 0.0);
    assert_eq!(r.replacement_rate, 0.0);
    assert!(r.bv_lump_sum_net.is_finite());
}

#[test]
fn social_security_claim_factors_match_the_published_ones() {
    // Full retirement age 67: 70 % at 62, 100 % at 67, 124 % at 70.
    assert!((us_claim_factor(62) - 0.70).abs() < 1e-9);
    assert!((us_claim_factor(64) - 0.80).abs() < 1e-9);
    assert!((us_claim_factor(67) - 1.0).abs() < 1e-9);
    assert!((us_claim_factor(70) - 1.24).abs() < 1e-9);
    // Outside the allowed ages the nearest allowed age counts.
    assert_eq!(us_claim_factor(50), us_claim_factor(62));
    assert_eq!(us_claim_factor(90), us_claim_factor(70));
}

#[test]
fn primary_insurance_amount_follows_the_three_bands() {
    let rules = us_rules(2026).expect("2026 rules");
    let (first, second) = rules.pia_bend_points;
    // Below the first bend point: 90 % of average monthly earnings.
    let low = us_primary_insurance_amount(12.0 * 1000.0, rules);
    assert!(1000.0 < first);
    assert!(close(low, 900.0));
    // Between the bend points.
    let mid_aime = ((first + second) / 2.0).floor();
    let mid = us_primary_insurance_amount(mid_aime * 12.0, rules);
    let expected = 0.9 * first + 0.32 * (mid_aime - first);
    assert!((mid - expected).abs() < 0.11, "{mid} vs {expected}");
    // Earnings above the wage base do not raise the benefit.
    let top = us_primary_insurance_amount(rules.social_security_wage_base, rules);
    assert_eq!(us_primary_insurance_amount(5_000_000.0, rules), top);
    assert!(top > mid && mid > low);
}

fn us_input() -> UsRetirementInput {
    UsRetirementInput {
        age: 40,
        retire_age: 67,
        salary: 90_000.0,
        balance_now: 50_000.0,
        employee_contribution: 9_000.0,
        employer_match: 3_000.0,
        annual_return: 0.06,
        annual_inflation: 0.025,
        claim_age: 67,
    }
}

#[test]
fn us_savings_grow_and_lose_value_to_inflation() {
    let rules = us_rules(2026).expect("2026 rules");
    let r = us_retirement(&us_input(), rules);
    assert_eq!(r.years_to_go, 27);
    assert!(!r.contribution_capped);
    assert!(r.balance_at_retirement > 50_000.0 + 27.0 * 12_000.0);
    assert!(r.balance_real < r.balance_at_retirement);
    assert!(close(
        r.savings_income_monthly,
        r.balance_real * 0.04 / 12.0
    ));
    assert_eq!(r.social_security_monthly, r.pia_monthly.floor());
}

#[test]
fn us_contribution_is_limited_to_the_legal_maximum() {
    let rules = us_rules(2026).expect("2026 rules");
    let mut input = us_input();
    input.employee_contribution = 1_000_000.0;
    let r = us_retirement(&input, rules);
    assert!(r.contribution_capped);
    assert_eq!(r.contribution_used, rules.k401_limit_at_age(40));
    // At 55 the catch-up amount is added.
    input.age = 55;
    let older = us_retirement(&input, rules);
    assert!(older.contribution_used > r.contribution_used);
}

#[test]
fn claiming_later_pays_more_per_month() {
    let rules = us_rules(2027).expect("2027 rules");
    let mut input = us_input();
    input.claim_age = 62;
    let early = us_retirement(&input, rules).social_security_monthly;
    input.claim_age = 70;
    let late = us_retirement(&input, rules).social_security_monthly;
    assert!(late > early * 1.7, "{late} vs {early}");
}

#[test]
fn regular_age_of_women_rises_by_half_a_year_per_half_year_of_birth() {
    assert_eq!(at_regular_age_for_woman(1960, true), 60.0);
    assert_eq!(at_regular_age_for_woman(1964, false), 60.5);
    assert_eq!(at_regular_age_for_woman(1964, true), 61.0);
    // The source names this group: born July to December 1965, age 62.
    assert_eq!(at_regular_age_for_woman(1965, true), 62.0);
    assert_eq!(at_regular_age_for_woman(1968, false), 64.5);
    assert_eq!(at_regular_age_for_woman(1968, true), 65.0);
    assert_eq!(at_regular_age_for_woman(1990, false), 65.0);
}

#[test]
fn a_lower_regular_age_removes_the_deduction_and_allows_an_earlier_start() {
    let rules = at_rules(2026).expect("2026 rules");
    let mut input = at_input();
    input.age = 58;
    input.birth_year = 1960;
    input.retire_age = 62;
    let general = at_retirement(&input, rules);
    assert!(close(general.adjustment, -3.0 * 0.051));

    input.regular_age = 62.0;
    let woman = at_retirement(&input, rules);
    assert_eq!(woman.adjustment, 0.0);
    assert_eq!(woman.regular_age, 62.0);

    // Regular age 60.5: the start moves to 60 years and 6 months, without
    // deduction; 61 earns half a year of bonus.
    input.regular_age = 60.5;
    input.retire_age = 60;
    let early = at_retirement(&input, rules);
    assert_eq!((early.retire_age, early.retire_months), (60, 6));
    assert_eq!(early.adjustment, 0.0);
    input.retire_age = 61;
    let later = at_retirement(&input, rules);
    assert!(close(later.adjustment, 0.5 * 0.051));
}

#[test]
fn the_bonus_for_working_longer_stops_after_three_years() {
    let rules = at_rules(2026).expect("2026 rules");
    let mut input = at_input();
    input.regular_age = 62.0;
    input.retire_age = 68;
    let r = at_retirement(&input, rules);
    assert!(close(r.adjustment, 0.153), "{}", r.adjustment);
}

#[test]
fn the_corridor_pension_age_rises_by_two_months_per_quarter_of_birth() {
    assert_eq!(at_corridor_age_months(1963, 12), 62 * 12);
    assert_eq!(at_corridor_age_months(1964, 1), 62 * 12 + 2);
    assert_eq!(at_corridor_age_months(1964, 12), 62 * 12 + 8);
    assert_eq!(at_corridor_age_months(1965, 3), 62 * 12 + 10);
    assert_eq!(at_corridor_age_months(1965, 4), 63 * 12);
    assert_eq!(at_corridor_age_months(1990, 0), 63 * 12);
}

#[test]
fn people_born_from_1965_cannot_start_before_63() {
    let rules = at_rules(2026).expect("2026 rules");
    let mut input = at_input(); // 35 in 2026, born 1991
    input.retire_age = 62;
    let r = at_retirement(&input, rules);
    assert_eq!((r.retire_age, r.retire_months), (63, 0));
    assert_eq!(r.earliest_months, 63 * 12);
    assert!(close(r.adjustment, -24.0 * 0.00425));
}

#[test]
fn the_deduction_counts_single_months() {
    let rules = at_rules(2026).expect("2026 rules");
    let mut input = at_input();
    input.retire_age = 64;
    input.retire_months = 6;
    let r = at_retirement(&input, rules);
    assert_eq!((r.retire_age, r.retire_months), (64, 6));
    assert!(close(r.adjustment, -6.0 * 0.00425), "{}", r.adjustment);
    assert_eq!(r.months_to_go, 29 * 12 + 6);
    // 5,000 plus 29.5 years of 996.80.
    assert!(close(r.credit_at_retirement, 5000.0 + 29.5 * 996.80));
}
