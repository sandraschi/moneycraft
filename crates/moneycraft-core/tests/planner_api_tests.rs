//! The planner through the command bus: topics, countries, tax years, errors.

use databasecraft_store::DatabaseStore;
use moneycraft_core::planner::api::{run, ESTIMATE_NOTE, TOPICS};
use moneycraft_core::{dispatch, Command};
use serde_json::{json, Value};

#[test]
fn every_topic_answers_with_empty_input() {
    for topic in TOPICS {
        let out = run(topic, Some("at"), None, json!({}));
        // Health costs and student loans are USA topics, uk_home is for the
        // United Kingdom; Austria gets a hint, not a sum.
        if topic == "health" || topic == "student_loan" || topic == "uk_home" {
            assert_eq!(out["success"], false, "{out}");
            assert!(out["hint"]
                .as_str()
                .is_some_and(|h| h.contains("salary") || h.contains("debt") || h.contains("uk")));
        } else {
            assert_eq!(out["success"], true, "{topic}: {out}");
        }
        let out = run(topic, Some("us"), None, Value::Null);
        // The pension extras are for Austria and the United Kingdom, the
        // Wohn-Ticket for Vienna, uk_home for the United Kingdom.
        let not_us = ["pension_extras", "wohn_ticket", "uk_home"].contains(&topic);
        assert_eq!(out["success"], !not_us, "{topic}: {out}");
    }
}

#[test]
fn the_united_kingdom_answers_salary_retirement_and_rules() {
    let out = run(
        "salary",
        Some("uk"),
        None,
        json!({ "gross_annual": 42000.0 }),
    );
    assert_eq!(out["success"], true, "{out}");
    assert_eq!(out["currency"], "GBP");
    assert_eq!(out["tax_year"], 2026);
    assert_eq!(out["report"]["income_tax"], 5528.4);
    assert_eq!(out["report"]["national_insurance"], 2354.4);
    assert_eq!(out["report"]["net_monthly"], 2694.1);

    let out = run(
        "retirement",
        Some("GB"),
        Some(2026),
        json!({ "birth_year": 1991, "age": 35, "qualifying_years": 12, "retire_age": 68 }),
    );
    assert_eq!(out["success"], true, "{out}");
    assert_eq!(out["report"]["pension_age_months"], 816);
    assert_eq!(out["report"]["state_pension_weekly"], 241.3);

    let out = run("rules", Some("uk"), None, Value::Null);
    assert_eq!(out["success"], true, "{out}");

    // One table only: another year is refused with the years there are.
    let out = run("salary", Some("uk"), Some(2027), json!({}));
    assert_eq!(out["success"], false, "{out}");
    assert!(out["hint"].as_str().is_some_and(|h| h.contains("2026")));

    // The National Health Service and student finance are not built.
    for topic in ["health", "student_loan"] {
        let out = run(topic, Some("uk"), None, json!({}));
        assert_eq!(out["success"], false, "{topic}: {out}");
    }
}

#[test]
fn austrian_salary_names_its_year_and_sources() {
    let out = run(
        "salary",
        Some("AT"),
        Some(2026),
        json!({ "gross_monthly": 4000.0, "vienna": true }),
    );
    assert_eq!(out["success"], true, "{out}");
    assert_eq!(out["country"], "AT");
    assert_eq!(out["currency"], "EUR");
    assert_eq!(out["tax_year"], 2026);
    assert_eq!(out["estimate"], true);
    assert_eq!(out["note"], ESTIMATE_NOTE);
    assert!(out["sources"].as_array().is_some_and(|s| !s.is_empty()));
    let net = out["report"]["month"]["net"].as_f64().unwrap_or_default();
    assert!(net > 2500.0 && net < 3000.0, "net {net}");
}

#[test]
fn us_salary_uses_dollars_and_the_newest_year_by_default() {
    let out = run(
        "salary",
        Some("us"),
        None,
        json!({ "gross_annual": 85000.0 }),
    );
    assert_eq!(out["success"], true, "{out}");
    assert_eq!(out["currency"], "USD");
    assert_eq!(out["tax_year"], 2027);
}

#[test]
fn an_unknown_year_is_an_error_not_a_fallback() {
    let out = run("salary", Some("at"), Some(2019), json!({}));
    assert_eq!(out["success"], false);
    assert!(out["error"].as_str().is_some_and(|e| e.contains("2019")));
    assert!(out["hint"].as_str().is_some_and(|h| h.contains("2026")));
}

#[test]
fn mistakes_come_back_with_a_way_forward() {
    let no_country = run("retirement", None, None, json!({}));
    assert_eq!(no_country["success"], false);
    assert!(no_country["hint"]
        .as_str()
        .is_some_and(|h| h.contains("\"at\"")));

    let bad_country = run("salary", Some("de"), None, json!({}));
    assert_eq!(bad_country["success"], false);

    let bad_topic = run("lottery", None, None, json!({}));
    assert!(bad_topic["hint"]
        .as_str()
        .is_some_and(|h| h.contains("budget")));

    let bad_shape = run("budget", None, None, json!({ "net_income": "lots" }));
    assert_eq!(bad_shape["success"], false);
    assert!(bad_shape["hint"]
        .as_str()
        .is_some_and(|h| h.contains("net_income")));
}

#[test]
fn the_command_bus_reaches_the_planner() {
    let store = DatabaseStore::open_in_memory().expect("in-memory store");
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let command: Command = serde_json::from_value(json!({
        "command": "Plan",
        "params": { "topic": "savings", "input": {
            "start_amount": 1000.0, "monthly": 100.0, "years": 10,
            "annual_return": 0.05, "annual_inflation": 0.02, "tax_on_gains": 0.275
        } }
    }))
    .expect("command parses");
    let out = rt.block_on(dispatch(command, &store));
    assert_eq!(out["success"], true, "{out}");
    let end = out["report"]["end_balance"].as_f64().unwrap_or_default();
    let real = out["report"]["end_balance_real"]
        .as_f64()
        .unwrap_or_default();
    assert!(end > 13_000.0 && real < end, "{end} {real}");
}

#[test]
fn a_misspelled_input_field_is_refused() {
    let store = DatabaseStore::open_in_memory().expect("in-memory store");
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let command: Command = serde_json::from_value(json!({
        "command": "Plan",
        "params": { "topic": "savings", "input": { "start_amount": 1000.0, "montly": 100.0 } }
    }))
    .expect("command parses");
    let out = rt.block_on(dispatch(command, &store));
    assert_eq!(out["success"], false, "{out}");
    assert!(out.to_string().contains("montly"), "{out}");
}
