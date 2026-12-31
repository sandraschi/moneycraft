//! Housing slice 1: the living situation and the monthly housing cost.

use moneycraft_core::planner::api::{run, TOPICS};
use moneycraft_core::planner::housing::{
    housing_cost, topics_for, HousingCostInput, HousingPlan, HousingTopic, LivingSituation,
};
use serde_json::json;

fn example() -> HousingCostInput {
    HousingCostInput {
        net_income: 2600.0,
        rent_or_loan: 620.0,
        running_costs: 180.0,
        heating: 70.0,
        electricity: 55.0,
        internet_phone: 45.0,
        insurance: 15.0,
        repair_reserve: 0.0,
        other: 15.0,
        warn_share: 0.35,
    }
}

#[test]
fn the_parts_add_up_to_the_month_and_the_year() {
    let report = housing_cost(&example());
    assert_eq!(report.fixed, 875.0);
    assert_eq!(report.by_use, 125.0);
    assert_eq!(report.monthly, 1000.0);
    assert_eq!(report.yearly, 12_000.0);
    assert_eq!(report.left_after, 1600.0);
    let share = report.share_of_income.expect("income is set");
    assert!((share - 1000.0 / 2600.0).abs() < 1e-12);
}

#[test]
fn the_warning_follows_the_level_the_person_set() {
    // 38.5 % of income: above 35 %, below 40 %.
    assert!(housing_cost(&example()).above_level);
    let relaxed = HousingCostInput {
        warn_share: 0.40,
        ..example()
    };
    assert!(!housing_cost(&relaxed).above_level);
    let off = HousingCostInput {
        warn_share: 0.0,
        ..example()
    };
    assert!(!housing_cost(&off).above_level);
}

#[test]
fn no_income_means_no_share_and_no_warning() {
    let input = HousingCostInput {
        net_income: 0.0,
        ..example()
    };
    let report = housing_cost(&input);
    assert_eq!(report.share_of_income, None);
    assert!(!report.above_level);
    assert_eq!(report.left_after, -1000.0);
}

#[test]
fn bad_numbers_count_as_zero() {
    let input = HousingCostInput {
        rent_or_loan: f64::NAN,
        heating: -50.0,
        electricity: f64::INFINITY,
        ..example()
    };
    let report = housing_cost(&input);
    assert!(report.monthly.is_finite());
    assert_eq!(report.monthly, 255.0);
    assert_eq!(report.by_use, 0.0);
}

#[test]
fn the_monthly_cost_is_always_offered_and_each_part_once() {
    for situation in LivingSituation::CHOICES {
        let topics = topics_for(situation, &HousingPlan::ALL);
        assert!(topics.contains(&HousingTopic::MonthlyCost), "{situation:?}");
        let mut seen = topics.clone();
        seen.sort_by_key(|topic| topic.key());
        seen.dedup();
        assert_eq!(seen.len(), topics.len(), "{situation:?}");
    }
    assert_eq!(
        topics_for(LivingSituation::NotSet, &[]),
        vec![HousingTopic::MonthlyCost]
    );
}

#[test]
fn the_answers_lead_to_the_parts_of_the_plan() {
    assert_eq!(
        topics_for(LivingSituation::WithParents, &[HousingPlan::MoveOut]),
        vec![HousingTopic::MovingOut, HousingTopic::MonthlyCost]
    );
    let buying = topics_for(LivingSituation::PrivateRental, &[HousingPlan::BuyFlat]);
    assert_eq!(
        buying,
        vec![
            HousingTopic::MonthlyCost,
            HousingTopic::Energy,
            HousingTopic::RentOrBuy,
            HousingTopic::Mortgage,
            HousingTopic::PurchaseCosts,
        ]
    );
    assert!(
        !topics_for(LivingSituation::OwnerNoLoan, &[HousingPlan::Stay])
            .contains(&HousingTopic::Mortgage)
    );
}

#[test]
fn six_parts_of_the_housing_plan_are_built() {
    let all = topics_for(LivingSituation::SharedFlat, &HousingPlan::ALL);
    let built: Vec<_> = all.iter().filter(|topic| topic.built()).collect();
    assert_eq!(
        built,
        vec![
            &HousingTopic::MonthlyCost,
            &HousingTopic::Sharing,
            &HousingTopic::MovingOut,
            &HousingTopic::Energy,
            &HousingTopic::Mortgage,
            &HousingTopic::PurchaseCosts
        ]
    );
}

#[test]
fn keys_are_unique() {
    let mut keys: Vec<&str> = HousingPlan::ALL.iter().map(|plan| plan.key()).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), HousingPlan::ALL.len());
    let mut keys: Vec<&str> = LivingSituation::CHOICES.iter().map(|s| s.key()).collect();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), LivingSituation::CHOICES.len());
}

#[test]
fn the_topic_answers_through_the_shared_entry_point() {
    assert!(TOPICS.contains(&"housing_cost"));
    let out = run(
        "housing_cost",
        None,
        None,
        json!({"net_income": 2600, "rent_or_loan": 800, "heating": 100, "warn_share": 0.3}),
    );
    assert_eq!(out["success"], json!(true));
    assert_eq!(out["report"]["monthly"], json!(900.0));
    assert_eq!(out["report"]["above_level"], json!(true));
    let bad = run("housing_cost", None, None, json!({"rent": 800}));
    assert_eq!(bad["success"], json!(false));
}
