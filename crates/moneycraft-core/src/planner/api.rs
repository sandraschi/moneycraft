//! One entry point for the command bus, the CLI and the MCP tool: a topic, an
//! optional country and tax year, and the inputs as JSON.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{json, Value};

use super::{
    at_net_salary, at_retirement, at_rules, budget, debt_payoff, emergency_fund, goal, net_worth,
    savings, uk_net_salary, uk_retirement, uk_rules, us_health, us_retirement, us_rules,
    us_student_loan, us_take_home, Country, AT_YEARS, UK_YEARS, US_YEARS,
};

/// Every topic [`run`] accepts. `health` and `student_loan` are for the USA only.
pub const TOPICS: [&str; 27] = [
    "budget",
    "housing_cost",
    "moving",
    "energy",
    "purchase",
    "mortgage",
    "rent_or_buy",
    "wohn_ticket",
    "coop_flat",
    "new_build",
    "inherited_home",
    "uk_home",
    "emergency",
    "net_worth",
    "goal",
    "debt",
    "savings",
    "salary",
    "retirement",
    "health",
    "student_loan",
    "support",
    "job_loss",
    "sickness",
    "pension_extras",
    "work",
    "rules",
];

/// Shown with every result that applies tax or pension rules.
pub const ESTIMATE_NOTE: &str =
    "Estimate for planning from the published rules of the tax year shown. Not tax advice.";

fn fail(error: String, hint: &str) -> Value {
    json!({ "success": false, "error": error, "hint": hint })
}

fn parse_country(text: Option<&str>) -> Result<Country, Value> {
    match text.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
        Some("at" | "austria" | "aut") => Ok(Country::At),
        Some("us" | "usa" | "united states") => Ok(Country::Us),
        Some("uk" | "gb" | "gbr" | "united kingdom" | "britain") => Ok(Country::Uk),
        Some(other) => Err(fail(
            format!("Unknown country '{other}'."),
            "Use country \"at\" (Austria), \"us\" (USA) or \"uk\" (United Kingdom).",
        )),
        None => Err(fail(
            "This topic needs a country.".to_string(),
            "Add country \"at\" (Austria), \"us\" (USA) or \"uk\" (United Kingdom).",
        )),
    }
}

/// The year asked for, or the newest year in the table. An unknown year is
/// an error: figures of another year are never used in its place.
fn pick_year(asked: Option<u16>, known: &[u16]) -> Result<u16, Value> {
    let newest = known.iter().copied().max().unwrap_or_default();
    match asked {
        None => Ok(newest),
        Some(year) if known.contains(&year) => Ok(year),
        Some(year) => Err(fail(
            format!("No rule table for tax year {year}."),
            &format!("Available years: {known:?}. Leave year out for {newest}."),
        )),
    }
}

fn read<T: DeserializeOwned>(input: Value, example: &str) -> Result<T, Value> {
    let input = if input.is_null() { json!({}) } else { input };
    serde_json::from_value(input).map_err(|e| {
        fail(
            format!("The input does not fit this topic: {e}."),
            &format!("Example input: {example}"),
        )
    })
}

fn plain<R: Serialize>(topic: &str, report: R) -> Value {
    json!({ "success": true, "topic": topic, "report": report })
}

fn with_rules<R: Serialize, S: Serialize>(
    topic: &str,
    country: Country,
    year: u16,
    report: R,
    sources: S,
) -> Value {
    json!({
        "success": true,
        "topic": topic,
        "country": country.code(),
        "currency": country.currency().code(),
        "tax_year": year,
        "estimate": true,
        "note": ESTIMATE_NOTE,
        "report": report,
        "sources": sources,
    })
}

/// Runs one planner calculation. Never panics: every problem comes back as
/// `{"success": false, "error": ..., "hint": ...}`.
pub fn run(topic: &str, country: Option<&str>, year: Option<u16>, input: Value) -> Value {
    match run_inner(topic, country, year, input) {
        Ok(value) | Err(value) => value,
    }
}

fn run_inner(
    topic: &str,
    country: Option<&str>,
    year: Option<u16>,
    input: Value,
) -> Result<Value, Value> {
    Ok(match topic {
        "budget" => plain(
            topic,
            budget(&read(
                input,
                r#"{"net_income": 3000, "needs": 1500, "wants": 600, "saving": 400}"#,
            )?),
        ),
        "housing_cost" => plain(
            topic,
            super::housing::housing_cost(&read(
                input,
                r#"{"net_income": 2600, "rent_or_loan": 620, "running_costs": 180, "heating": 70, "electricity": 55, "internet_phone": 45, "insurance": 15, "warn_share": 0.35}"#,
            )?),
        ),
        "moving" => plain(
            topic,
            super::housing::moving(
                &read(
                    input,
                    r#"{"rent_monthly": 1200, "bills_monthly": 180, "people": 3, "room_sizes": [20, 15, 15], "furnishing": 800, "moving_costs": 200, "saved": 1000, "saving_monthly": 300}"#,
                )?,
                parse_country(country)?,
            ),
        ),
        "energy" => plain(
            topic,
            super::housing::energy(&read(
                input,
                r#"{"use_kwh_year": 3000, "offers": [{"base_fee_year": 60, "price_kwh": 0.30}, {"base_fee_year": 48, "price_kwh": 0.25, "bonus_first_year": 100}]}"#,
            )?),
        ),
        "purchase" => plain(
            topic,
            super::housing::purchase(
                &read(
                    input,
                    r#"{"price": 400000, "own_funds": 100000, "agent": true, "contract_costs": 6000}"#,
                )?,
                parse_country(country)?,
            ),
        ),
        "mortgage" => {
            let country = parse_country(country)?;
            let year = pick_year(year, &super::housing::mortgage::MORTGAGE_YEARS)?;
            let input = read(
                input,
                r#"{"price": 400000, "loan": 300000, "rate": 0.04, "years": 30, "extra_monthly": 0, "rate_rise": 0.02, "net_income_monthly": 4500, "other_debts_monthly": 0, "accepted_share": 0.35}"#,
            )?;
            let report = super::housing::mortgage(&input, country, year)
                .ok_or_else(|| missing(year))?;
            let sources = report.sources.clone();
            with_rules(topic, country, year, report, sources)
        }
        "rent_or_buy" => plain(
            topic,
            super::housing::rent_or_buy(
                &read(
                    input,
                    r#"{"rent_monthly": 1200, "rent_rise": 0.03, "price": 350000, "own_funds": 90000, "side_costs": 30000, "rate": 0.035, "loan_years": 25, "owner_costs_monthly": 350, "value_growth": 0.02, "return_rate": 0.04, "tax_on_gains": 0.275, "inflation": 0.025, "years": 20, "selling_cost_share": 0.03}"#,
                )?,
                parse_country(country)?,
            ),
        ),
        "wohn_ticket" => {
            use super::housing::vienna::{wohn_ticket, WOHN_TICKET_YEARS};
            if parse_country(country)? != Country::At {
                return Err(fail(
                    "The Wiener Wohn-Ticket is a topic for Austria, city of Vienna.".to_string(),
                    "Use country \"at\". For the United Kingdom see topic \"uk_home\".",
                ));
            }
            let year = pick_year(year, &WOHN_TICKET_YEARS)?;
            let input = read(
                input,
                r#"{"age": 27, "years_in_vienna": 6, "status_ok": true, "household": 2, "net_income_year": 52000, "tenancy_trouble": false}"#,
            )?;
            let report = wohn_ticket(&input, year).ok_or_else(|| missing(year))?;
            let sources = report.sources.clone();
            with_rules(topic, Country::At, year, report, sources)
        }
        "coop_flat" => plain(
            topic,
            super::housing::coop_flat(&read(
                input,
                r#"{"contribution": 20000, "charge_monthly": 750, "charge_rise": 0.025, "years": 10, "building_age": 0, "city_loan": 10000, "city_loan_years": 15, "private_rent_monthly": 1100, "private_rent_rise": 0.03}"#,
            )?),
        ),
        "new_build" => plain(
            topic,
            super::housing::project(
                &read(
                    input,
                    r#"{"flat_price": 320000, "payment_plan": "b", "side_costs": 30000, "own_funds": 90000, "months_until_move_in": 18, "rent_monthly": 950, "rate": 0.035, "loan_years": 25, "running_costs_monthly": 300, "commute_monthly": 0}"#,
                )?,
                parse_country(country)?,
            ),
        ),
        "inherited_home" => plain(
            topic,
            super::housing::inherited(
                &read(
                    input,
                    r#"{"value": 400000, "tax_value": 300000, "share": 1.0, "family": true, "loan_left": 0, "keeping_costs_monthly": 300, "renovation": 20000, "rent_monthly": 1100, "current_housing_monthly": 900, "years": 10, "value_growth": 0.02, "selling_cost_share": 0.03}"#,
                )?,
                parse_country(country)?,
            ),
        ),
        "uk_home" => {
            use super::housing::uk_home::{uk_home, UK_HOME_YEARS};
            if parse_country(country)? != Country::Uk {
                return Err(fail(
                    "uk_home is a topic for the United Kingdom.".to_string(),
                    "Use country \"uk\". Other countries: topics \"housing_cost\" and \"energy\".",
                ));
            }
            let year = pick_year(year, &UK_HOME_YEARS)?;
            let input = read(
                input,
                r#"{"band": "D", "single_adult": false, "service_charge_year": 1800, "ground_rent_year": 250, "electricity_kwh": 2500, "gas_kwh": 9500, "lisa_saving_year": 4000, "shared_full_price": 400000, "shared_share": 0.4, "shared_deposit_share": 0.1, "shared_rent_monthly": 550, "rate": 0.045, "loan_years": 25}"#,
            )?;
            let report = uk_home(&input, year).ok_or_else(|| missing(year))?;
            let sources = report.sources.clone();
            with_rules(topic, Country::Uk, year, report, sources)
        }
        "emergency" => plain(
            topic,
            emergency_fund(&read(
                input,
                r#"{"monthly_costs": 1800, "months_wanted": 6, "cash_now": 2000, "monthly_saving": 300}"#,
            )?),
        ),
        "net_worth" => plain(
            topic,
            net_worth(&read(
                input,
                r#"{"assets": [{"kind": "Savings", "amount": 12000}], "debts": []}"#,
            )?),
        ),
        "goal" => plain(
            topic,
            goal(&read(
                input,
                r#"{"target_today": 20000, "months": 60, "start_amount": 2000, "annual_return": 0.03, "annual_inflation": 0.025}"#,
            )?),
        ),
        "debt" => plain(
            topic,
            debt_payoff(&read(
                input,
                r#"{"debts": [{"name": "Card", "balance": 3000, "apr": 0.19, "minimum": 90}], "extra_monthly": 100}"#,
            )?),
        ),
        "savings" => plain(
            topic,
            savings(&read(
                input,
                r#"{"start_amount": 5000, "monthly": 300, "years": 20, "annual_return": 0.05, "annual_inflation": 0.025, "tax_on_gains": 0.275}"#,
            )?),
        ),
        "salary" => match parse_country(country)? {
            Country::At => {
                let year = pick_year(year, &AT_YEARS)?;
                let rules = at_rules(year).ok_or_else(|| missing(year))?;
                let report = at_net_salary(&read(input, r#"{"gross_monthly": 3500}"#)?, rules);
                with_rules(topic, Country::At, year, report, rules.sources)
            }
            Country::Us => {
                let year = pick_year(year, &US_YEARS)?;
                let rules = us_rules(year).ok_or_else(|| missing(year))?;
                let report = us_take_home(&read(input, r#"{"gross_annual": 85000}"#)?, rules);
                with_rules(topic, Country::Us, year, report, rules.sources)
            }
            Country::Uk => {
                let year = pick_year(year, &UK_YEARS)?;
                let rules = uk_rules(year).ok_or_else(|| missing(year))?;
                let report = uk_net_salary(&read(input, r#"{"gross_annual": 38000}"#)?, rules);
                with_rules(topic, Country::Uk, year, report, rules.sources)
            }
        },
        "retirement" => match parse_country(country)? {
            Country::At => {
                let year = pick_year(year, &AT_YEARS)?;
                let rules = at_rules(year).ok_or_else(|| missing(year))?;
                let report = at_retirement(
                    &read(
                        input,
                        r#"{"age": 35, "retire_age": 65, "gross_monthly": 3500, "pension_credit_now": 4000}"#,
                    )?,
                    rules,
                );
                with_rules(topic, Country::At, year, report, rules.sources)
            }
            Country::Us => {
                let year = pick_year(year, &US_YEARS)?;
                let rules = us_rules(year).ok_or_else(|| missing(year))?;
                let report = us_retirement(
                    &read(
                        input,
                        r#"{"age": 40, "retire_age": 67, "salary": 85000, "balance_now": 50000, "employee_contribution": 8000, "annual_return": 0.06, "annual_inflation": 0.025, "claim_age": 67}"#,
                    )?,
                    rules,
                );
                with_rules(topic, Country::Us, year, report, rules.sources)
            }
            Country::Uk => {
                let year = pick_year(year, &UK_YEARS)?;
                let rules = uk_rules(year).ok_or_else(|| missing(year))?;
                let report = uk_retirement(
                    &read(
                        input,
                        r#"{"birth_year": 1986, "birth_month": 6, "birth_day": 15, "age": 40, "qualifying_years": 15, "gross_annual": 38000, "pot_now": 30000, "retire_age": 67}"#,
                    )?,
                    rules,
                );
                with_rules(topic, Country::Uk, year, report, rules.sources)
            }
        },
        "health" => match parse_country(country)? {
            Country::At => {
                return Err(fail(
                    "The health topic covers the USA only.".to_string(),
                    "In Austria health insurance is part of the social insurance taken from pay: see topic \"salary\" with country \"at\".",
                ))
            }
            Country::Us => {
                let year = pick_year(year, &US_YEARS)?;
                let rules = us_rules(year).ok_or_else(|| missing(year))?;
                let report = us_health(
                    &read(
                        input,
                        r#"{"coverage": "SelfOnly", "premium_monthly": 150, "premium_pretax": true, "deductible": 2000, "coinsurance": 0.2, "out_of_pocket_max": 6000, "expected_care": 3000, "hsa_own": 1500, "hsa_via_payroll": true, "age": 35, "gross_annual": 85000}"#,
                    )?,
                    rules,
                );
                with_rules(topic, Country::Us, year, report, rules.sources)
            }
            Country::Uk => {
                return Err(fail(
                    "The health topic covers the USA only.".to_string(),
                    "In the United Kingdom the National Health Service is paid from taxes: see topic \"salary\" with country \"uk\".",
                ))
            }
        },
        "student_loan" => match parse_country(country)? {
            Country::At => {
                return Err(fail(
                    "The student_loan topic covers US federal student loans only.".to_string(),
                    "For a loan in Austria use topic \"debt\", which works out the payoff of any loan.",
                ))
            }
            Country::Us => {
                let year = pick_year(year, &US_YEARS)?;
                let rules = us_rules(year).ok_or_else(|| missing(year))?;
                let report = us_student_loan(
                    &read(
                        input,
                        r#"{"balance": 30000, "rate": 0.0652, "agi": 55000, "filing_status": "Single"}"#,
                    )?,
                    rules,
                );
                with_rules(topic, Country::Us, year, report, rules.sources)
            }
            Country::Uk => {
                return Err(fail(
                    "The student_loan topic covers US federal student loans only.".to_string(),
                    "UK student loan repayment plans are not built. For any loan use topic \"debt\".",
                ))
            }
        },
        "support" => match parse_country(country)? {
            Country::At => {
                let year = pick_year(year, &super::support::AT_SUPPORT_YEARS)?;
                let input = read(
                    input,
                    r#"{"age": 70, "net_income": 1100, "adults": 1, "children": 0, "vienna": true, "pensioner": true}"#,
                )?;
                let report = super::support::at_support(&input, year).ok_or_else(|| missing(year))?;
                let sources: Vec<_> = report.entries.iter().map(|entry| entry.source).collect();
                with_rules(topic, Country::At, year, report, sources)
            }
            Country::Uk => {
                let year = pick_year(year, &super::support::UK_SUPPORT_YEARS)?;
                let input = read(
                    input,
                    r#"{"age": 72, "net_income": 900, "adults": 1, "children": 0, "pensioner": true, "savings": 4000}"#,
                )?;
                let report = super::support::uk_support(&input, year).ok_or_else(|| missing(year))?;
                let sources: Vec<_> = report.entries.iter().map(|entry| entry.source).collect();
                with_rules(topic, Country::Uk, year, report, sources)
            }
            Country::Us => {
                let year = pick_year(year, &super::support::US_SUPPORT_YEARS)?;
                let input = read(
                    input,
                    r#"{"age": 70, "net_income": 1200, "adults": 1, "children": 0, "savings": 3000}"#,
                )?;
                let report = super::support::us_support(&input, year).ok_or_else(|| missing(year))?;
                let sources: Vec<_> = report.entries.iter().map(|entry| entry.source).collect();
                with_rules(topic, Country::Us, year, report, sources)
            }
        },
        "job_loss" => {
            let country = parse_country(country)?;
            let example = match country {
                Country::At => {
                    r#"{"gross_monthly": 3500, "age": 45, "years_worked": 12, "children": 1, "monthly_costs": 2400, "cash": 6000}"#
                }
                Country::Uk => {
                    r#"{"gross_monthly": 3500, "net_monthly": 2700, "age": 45, "years_worked": 10, "monthly_costs": 2200, "cash": 5000}"#
                }
                Country::Us => {
                    r#"{"gross_monthly": 5000, "net_monthly": 4000, "us_state": "TX", "monthly_costs": 3600, "cash": 6000}"#
                }
            };
            let input = read(input, example)?;
            use super::job_loss::{
                at_job_loss, uk_job_loss, us_job_loss, AT_JOB_LOSS_YEARS, UK_JOB_LOSS_YEARS,
                US_JOB_LOSS_YEARS,
            };
            let (year, report) = match country {
                Country::At => {
                    let year = pick_year(year, &AT_JOB_LOSS_YEARS)?;
                    (year, at_job_loss(&input, year))
                }
                Country::Uk => {
                    let year = pick_year(year, &UK_JOB_LOSS_YEARS)?;
                    (year, uk_job_loss(&input, year))
                }
                Country::Us => {
                    let year = pick_year(year, &US_JOB_LOSS_YEARS)?;
                    (year, us_job_loss(&input, year))
                }
            };
            let report = report.ok_or_else(|| missing(year))?;
            let sources = report.sources.clone();
            with_rules(topic, country, year, report, sources)
        }
        "sickness" => {
            let country = parse_country(country)?;
            let example = match country {
                Country::At => {
                    r#"{"gross_monthly": 3500, "age": 45, "years_with_employer": 6, "years_insured": 20, "monthly_costs": 2400, "cash": 6000}"#
                }
                Country::Uk => {
                    r#"{"gross_monthly": 3000, "net_monthly": 2400, "age": 45, "years_insured": 20, "monthly_costs": 1500, "cash": 9000}"#
                }
                Country::Us => {
                    r#"{"gross_monthly": 5000, "net_monthly": 4000, "adults": 1, "monthly_costs": 3600, "cash": 6000}"#
                }
            };
            let input = read(input, example)?;
            use super::sickness::{
                at_sickness, uk_sickness, us_sickness, AT_SICKNESS_YEARS, UK_SICKNESS_YEARS,
                US_SICKNESS_YEARS,
            };
            let (year, report) = match country {
                Country::At => {
                    let year = pick_year(year, &AT_SICKNESS_YEARS)?;
                    (year, at_sickness(&input, year))
                }
                Country::Uk => {
                    let year = pick_year(year, &UK_SICKNESS_YEARS)?;
                    (year, uk_sickness(&input, year))
                }
                Country::Us => {
                    let year = pick_year(year, &US_SICKNESS_YEARS)?;
                    (year, us_sickness(&input, year))
                }
            };
            let report = report.ok_or_else(|| missing(year))?;
            let sources = report.sources.clone();
            with_rules(topic, country, year, report, sources)
        }
        "pension_extras" => {
            use super::pension_extras::{
                at_pension_extras, uk_pension_extras, AT_PENSION_EXTRAS_YEARS,
                UK_PENSION_EXTRAS_YEARS,
            };
            match parse_country(country)? {
                Country::At => {
                    let year = pick_year(year, &AT_PENSION_EXTRAS_YEARS)?;
                    let input = read(
                        input,
                        r#"{"age": 58, "pension_monthly": 1100, "insured_years": 38, "heavy_work_years": 12, "months_before_20": 30, "children": 2}"#,
                    )?;
                    let report = at_pension_extras(&input, year).ok_or_else(|| missing(year))?;
                    let sources: Vec<_> = report.options.iter().map(|o| o.source).collect();
                    with_rules(topic, Country::At, year, report, sources)
                }
                Country::Uk => {
                    let year = pick_year(year, &UK_PENSION_EXTRAS_YEARS)?;
                    let input = read(
                        input,
                        r#"{"age": 60, "pension_monthly": 780, "qualifying_years": 27, "savings": 12000, "defer_years": 1}"#,
                    )?;
                    let report = uk_pension_extras(&input, year).ok_or_else(|| missing(year))?;
                    let sources: Vec<_> = report.options.iter().map(|o| o.source).collect();
                    with_rules(topic, Country::Uk, year, report, sources)
                }
                Country::Us => {
                    return Err(fail(
                        "The pension_extras topic covers Austria and the United Kingdom.".to_string(),
                        "For the USA see topic \"retirement\" for the claiming age and topic \"support\" for SSI and Medicare help.",
                    ))
                }
            }
        }
        "work" => {
            let country = parse_country(country)?;
            let year = pick_year(year, &super::work_change::WORK_YEARS)?;
            let input = read(
                input,
                r#"{"net_monthly": 3000, "monthly_costs": 2600, "cash": 6000, "pay_drop": 0.2, "basic_income_monthly": 0, "course_cost": 2000, "months_training": 6, "training_support_monthly": 1500}"#,
            )?;
            let report = super::work_change::work_change(&input, country, year)
                .ok_or_else(|| missing(year))?;
            let sources: Vec<_> = report.outlook.iter().chain(&report.training).copied().collect();
            with_rules(topic, country, year, report, sources)
        }
        "rules" => match parse_country(country)? {
            Country::At => {
                let year = pick_year(year, &AT_YEARS)?;
                let rules = at_rules(year).ok_or_else(|| missing(year))?;
                with_rules(topic, Country::At, year, rules, rules.sources)
            }
            Country::Us => {
                let year = pick_year(year, &US_YEARS)?;
                let rules = us_rules(year).ok_or_else(|| missing(year))?;
                with_rules(topic, Country::Us, year, rules, rules.sources)
            }
            Country::Uk => {
                let year = pick_year(year, &UK_YEARS)?;
                let rules = uk_rules(year).ok_or_else(|| missing(year))?;
                with_rules(topic, Country::Uk, year, rules, rules.sources)
            }
        },
        other => {
            return Err(fail(
                format!("Unknown planner topic '{other}'."),
                &format!("Topics: {}.", TOPICS.join(", ")),
            ))
        }
    })
}

fn missing(year: u16) -> Value {
    fail(
        format!("No rule table for tax year {year}."),
        "Leave year out to use the newest table.",
    )
}
