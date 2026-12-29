//! Planner tools against closed-form values, plus the awkward inputs a person
//! will type sooner or later: zero, negative, not-a-number, dates in the past.

use moneycraft_core::planner::{
    budget, debt_payoff, emergency_fund, goal, net_worth, BudgetInput, Debt, DebtInput,
    EmergencyInput, GoalInput, Item, NetWorthInput, Strategy,
};

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

#[test]
fn budget_savings_rate() {
    let r = budget(&BudgetInput {
        net_income: 4000.0,
        needs: 2000.0,
        wants: 1200.0,
        saving: 800.0,
    });
    assert!(close(r.savings_rate, 0.20, 1e-12));
    assert!(close(r.leftover, 0.0, 1e-9));
    assert_eq!(r.reference_50_30_20, [2000.0, 1200.0, 800.0]);
    assert!(close(r.split[0], 0.5, 1e-12) && close(r.split[1], 0.3, 1e-12));
    assert!(!r.overspent);
}

#[test]
fn budget_flags_overspending() {
    let r = budget(&BudgetInput {
        net_income: 2000.0,
        needs: 1500.0,
        wants: 700.0,
        saving: 0.0,
    });
    assert!(r.overspent);
    assert!(close(r.leftover, -200.0, 1e-9));
}

#[test]
fn emergency_gap_and_months() {
    let mut input = EmergencyInput {
        monthly_costs: 2000.0,
        months_wanted: 6.0,
        cash_now: 3000.0,
        monthly_saving: 500.0,
    };
    let r = emergency_fund(&input);
    assert_eq!(r.target, 12000.0);
    assert_eq!(r.gap, 9000.0);
    assert_eq!(r.months_to_target, Some(18));
    assert!(close(r.months_covered, 1.5, 1e-12));

    input.monthly_saving = 0.0;
    assert_eq!(emergency_fund(&input).months_to_target, None);

    input.cash_now = 20000.0;
    let done = emergency_fund(&input);
    assert_eq!(done.gap, 0.0);
    assert_eq!(done.months_to_target, Some(0));
}

#[test]
fn goal_zero_return_is_straight_division() {
    let r = goal(&GoalInput {
        target_today: 12000.0,
        months: 24,
        start_amount: 0.0,
        annual_return: 0.0,
        annual_inflation: 0.0,
    });
    assert!(close(r.monthly_needed, 500.0, 1e-9));
    assert!(!r.already_due);
}

#[test]
fn goal_with_return_matches_annuity_formula() {
    let r = goal(&GoalInput {
        target_today: 10000.0,
        months: 12,
        start_amount: 0.0,
        annual_return: 0.06,
        annual_inflation: 0.0,
    });
    let rate: f64 = 0.06 / 12.0;
    let expected = 10000.0 * rate / ((1.0 + rate).powi(12) - 1.0);
    assert!(
        close(r.monthly_needed, expected, 0.01),
        "{} vs {expected}",
        r.monthly_needed
    );
    // Paying that amount for 12 months at that rate reaches the target.
    let mut pot = 0.0;
    for _ in 0..12 {
        pot = pot * (1.0 + rate) + r.monthly_needed;
    }
    assert!(close(pot, 10000.0, 0.01), "{pot}");
}

#[test]
fn goal_inflation_raises_the_target() {
    let r = goal(&GoalInput {
        target_today: 10000.0,
        months: 24,
        start_amount: 0.0,
        annual_return: 0.0,
        annual_inflation: 0.10,
    });
    assert!(close(r.target_nominal, 12100.0, 1e-6));
}

#[test]
fn goal_in_the_past_is_already_due() {
    for months in [0, -6] {
        let r = goal(&GoalInput {
            target_today: 5000.0,
            months,
            start_amount: 1200.0,
            annual_return: 0.05,
            annual_inflation: 0.02,
        });
        assert!(r.already_due);
        assert!(close(r.monthly_needed, 3800.0, 1e-9));
        assert!(r.monthly_needed.is_finite());
    }
}

#[test]
fn goal_already_funded_needs_nothing() {
    let r = goal(&GoalInput {
        target_today: 1000.0,
        months: 12,
        start_amount: 5000.0,
        annual_return: 0.03,
        annual_inflation: 0.02,
    });
    assert_eq!(r.monthly_needed, 0.0);
}

fn loan(name: &str, balance: f64, apr: f64, minimum: f64) -> Debt {
    Debt {
        name: name.to_string(),
        balance,
        apr,
        minimum,
    }
}

#[test]
fn debt_single_loan_matches_amortisation() {
    let r = debt_payoff(&DebtInput {
        debts: vec![loan("card", 1000.0, 0.12, 100.0)],
        extra_monthly: 0.0,
        strategy: Strategy::Avalanche,
    });
    // The same loan worked out month by month here.
    let (mut balance, mut interest, mut months) = (1000.0_f64, 0.0_f64, 0u32);
    while balance > 0.005 {
        let i = balance * 0.01;
        interest += i;
        balance = balance + i - 100.0_f64.min(balance + i);
        months += 1;
    }
    assert_eq!(months, 11);
    assert_eq!(r.months, Some(11));
    assert!(close(r.total_interest, interest, 0.01));
    assert_eq!(r.balances.len(), 11);
    assert_eq!(r.balances.last().copied(), Some(0.0));
    assert_eq!(r.never, None);
}

#[test]
fn debt_avalanche_pays_highest_rate_first() {
    let r = debt_payoff(&DebtInput {
        debts: vec![
            loan("small", 500.0, 0.05, 25.0),
            loan("costly", 5000.0, 0.20, 100.0),
        ],
        extra_monthly: 200.0,
        strategy: Strategy::Avalanche,
    });
    assert_eq!(r.order, vec!["costly", "small"]);
    assert!(r.months.is_some());
}

#[test]
fn debt_snowball_pays_smallest_balance_first() {
    let debts = vec![
        loan("small", 500.0, 0.05, 25.0),
        loan("costly", 5000.0, 0.20, 100.0),
    ];
    let snow = debt_payoff(&DebtInput {
        debts: debts.clone(),
        extra_monthly: 200.0,
        strategy: Strategy::Snowball,
    });
    let aval = debt_payoff(&DebtInput {
        debts,
        extra_monthly: 200.0,
        strategy: Strategy::Avalanche,
    });
    assert_eq!(snow.order, vec!["small", "costly"]);
    // Avalanche never costs more interest than snowball.
    assert!(aval.total_interest <= snow.total_interest + 1e-9);
}

#[test]
fn debt_minimum_below_interest_reports_never() {
    // 10,000 at 24 % costs 200 a month; paying 150 never ends.
    let r = debt_payoff(&DebtInput {
        debts: vec![loan("trap", 10000.0, 0.24, 150.0)],
        extra_monthly: 0.0,
        strategy: Strategy::Avalanche,
    });
    assert_eq!(r.months, None);
    assert!(close(r.never.unwrap_or(-1.0), 50.0, 1e-9));
    assert!(r.balances.is_empty());
}

#[test]
fn debt_with_no_debts_is_done() {
    let r = debt_payoff(&DebtInput::default());
    assert_eq!(r.months, Some(0));
    assert_eq!(r.total_interest, 0.0);
}

#[test]
fn networth_totals_and_change() {
    let item = |kind: &str, amount: f64| Item {
        kind: kind.to_string(),
        amount,
    };
    let r = net_worth(&NetWorthInput {
        assets: vec![
            item("Cash", 5000.0),
            item("Home", 300000.0),
            item("Cash", 2500.0),
        ],
        debts: vec![item("Mortgage", 180000.0)],
        previous_total: Some(120000.0),
    });
    assert_eq!(r.assets_total, 307500.0);
    assert_eq!(r.debts_total, 180000.0);
    assert_eq!(r.total, 127500.0);
    assert_eq!(r.change, Some(7500.0));
    assert_eq!(r.assets_by_kind[0], ("Home".to_string(), 300000.0));
    assert_eq!(r.assets_by_kind[1], ("Cash".to_string(), 7500.0));
}

#[test]
fn planner_zero_and_negative_inputs_are_finite() {
    let bad = [0.0, -100.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY];
    for a in bad {
        for b in bad {
            let r = budget(&BudgetInput {
                net_income: a,
                needs: b,
                wants: b,
                saving: a,
            });
            assert!(r.savings_rate.is_finite() && r.leftover.is_finite());
            assert!(r.split.iter().all(|v| v.is_finite()));

            let e = emergency_fund(&EmergencyInput {
                monthly_costs: a,
                months_wanted: b,
                cash_now: a,
                monthly_saving: b,
            });
            assert!(e.target.is_finite() && e.gap.is_finite() && e.months_covered.is_finite());

            let g = goal(&GoalInput {
                target_today: a,
                months: 12,
                start_amount: b,
                annual_return: a,
                annual_inflation: b,
            });
            assert!(g.monthly_needed.is_finite() && g.target_nominal.is_finite());
            assert!(g.monthly_needed >= 0.0);

            let d = debt_payoff(&DebtInput {
                debts: vec![loan("x", a, b, a)],
                extra_monthly: b,
                strategy: Strategy::Snowball,
            });
            assert!(d.total_interest.is_finite());
            assert!(d.balances.iter().all(|v| v.is_finite()));

            let n = net_worth(&NetWorthInput {
                assets: vec![Item {
                    kind: "a".into(),
                    amount: a,
                }],
                debts: vec![Item {
                    kind: "d".into(),
                    amount: b,
                }],
                previous_total: Some(a),
            });
            assert!(n.total.is_finite());
            assert!(n.change.is_none_or(f64::is_finite));
        }
    }
}
