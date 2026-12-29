//! Runs one `moneycraft-cli` subcommand: turns it into a `moneycraft_core::Command`,
//! dispatches it and prints the JSON answer.

use crate::cli::Commands;
use databasecraft_store::DatabaseStore;
use moneycraft_core::{dispatch, Command, APP_VERSION};
use serde_json::json;
use tokio::runtime::Runtime;

/// Run the subcommand given on the command line (`None` prints the short banner).
pub(crate) fn run_command(command: Option<Commands>, rt: &Runtime, store: &DatabaseStore) {
    match command {
        Some(Commands::Status) => {
            let res = rt.block_on(dispatch(Command::Status, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Sources) => {
            let res = rt.block_on(dispatch(Command::ListDataSources, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Ticker { symbol, source }) => {
            let res = rt.block_on(dispatch(
                Command::GetMarketFeed {
                    symbol,
                    bar_count: Some(60),
                    source: Some(source),
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Audit { address, chain }) => {
            let res = rt.block_on(dispatch(
                Command::AuditContract {
                    contract_address: address,
                    chain,
                },
                store,
            ));
            println!(
                "{}",
                serde_json::to_string_pretty(&res["report"]).unwrap_or_default()
            );
        }
        Some(Commands::Backtest {
            strategy,
            symbol,
            capital,
        }) => {
            let res = rt.block_on(dispatch(
                Command::RunBacktest {
                    strategy,
                    symbol,
                    initial_capital: capital,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Portfolio) => {
            let res = rt.block_on(dispatch(Command::PortfolioSummary, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Panics) => {
            let res = rt.block_on(dispatch(Command::GetHistoricPanics, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::HistoricInstruments) => {
            let res = rt.block_on(dispatch(Command::GetHistoricInstruments, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::SimulateWealth {
            income,
            living_costs,
            checking,
            festgeld,
            festgeld_interest,
            festgeld_term,
            bausparer_monthly,
            bausparer_balance,
            bausparer_interest,
            inflation,
            years,
        }) => {
            let cfg = moneycraft_core::PersonalWealthConfig {
                monthly_income_eur: income,
                monthly_living_costs_eur: living_costs,
                checking_balance_eur: checking,
                festgeld_principal_eur: festgeld,
                festgeld_interest_rate_pct: festgeld_interest,
                festgeld_term_years: festgeld_term,
                bausparer_monthly_deposit_eur: bausparer_monthly,
                bausparer_balance_eur: bausparer_balance,
                bausparer_interest_rate_pct: bausparer_interest,
                inflation_run_rate_pct: inflation,
                simulation_years: years,
            };
            let res = rt.block_on(dispatch(
                Command::SimulatePersonalWealth { config: cfg },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Plan {
            topic,
            country,
            year,
            json,
        }) => {
            let res = match serde_json::from_str::<serde_json::Value>(&json) {
                Ok(input) => rt.block_on(dispatch(
                    Command::Plan {
                        topic,
                        country,
                        year,
                        input,
                    },
                    store,
                )),
                Err(e) => json!({
                    "success": false,
                    "error": format!("--json is not valid JSON: {e}."),
                    "hint": "Pass an object, for example --json '{\"gross_monthly\": 3500}'."
                }),
            };
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Compare {
            symbols,
            bars,
            source,
        }) => {
            let syms: Vec<String> = symbols
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let res = rt.block_on(dispatch(
                Command::GetMultiSymbolFeed {
                    symbols: syms,
                    bar_count: Some(bars),
                    source: Some(source),
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Derivatives { symbol }) => {
            let res = rt.block_on(dispatch(
                Command::GetCryptoDerivativesFeed { symbol },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::News) => {
            let res = rt.block_on(dispatch(Command::GetNewsTicker, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Ai {
            workflow,
            prompt,
            asset,
        }) => {
            let res = rt.block_on(dispatch(
                Command::RunAiWorkflow {
                    workflow_type: workflow,
                    prompt,
                    target_asset: asset,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperAccount) => {
            let res = rt.block_on(dispatch(Command::PaperGetAccount, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperOpen {
            symbol,
            side,
            order_type,
            quantity,
            leverage,
            price,
        }) => {
            let res = rt.block_on(dispatch(
                Command::PaperOpenPosition {
                    symbol,
                    side,
                    order_type,
                    quantity,
                    leverage,
                    price,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperClose { position_id }) => {
            let res = rt.block_on(dispatch(Command::PaperClosePosition { position_id }, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PaperReset { balance }) => {
            let res = rt.block_on(dispatch(
                Command::PaperResetAccount {
                    initial_balance: balance,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::PlaceOrder {
            symbol,
            side,
            quantity,
            price,
        }) => {
            let res = rt.block_on(dispatch(
                Command::PlaceOrder {
                    symbol,
                    side,
                    quantity,
                    price,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerAdd {
            symbol,
            side,
            quantity,
            price,
            asset_class,
            currency,
            venue,
            date,
            fees,
            note,
            db,
        }) => {
            let acquired = date
                .as_deref()
                .and_then(moneycraft_core::ledger::parse_date_ms);
            let res = rt.block_on(dispatch(
                Command::LedgerAdd {
                    symbol,
                    asset_class,
                    side,
                    quantity,
                    price,
                    currency: Some(currency),
                    venue: Some(venue),
                    acquired_ms: acquired,
                    fees: Some(fees),
                    note,
                    db_path: db,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerHoldings { db }) => {
            let res = rt.block_on(dispatch(Command::LedgerHoldings { db_path: db }, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerTransactions { symbol, limit, db }) => {
            let res = rt.block_on(dispatch(
                Command::LedgerTransactions {
                    symbol,
                    limit: Some(limit),
                    db_path: db,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerImport { path, venue, db }) => {
            let res = rt.block_on(dispatch(
                Command::LedgerImportCsv {
                    path,
                    venue: Some(venue),
                    db_path: db,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::LedgerValuation { source, db }) => {
            let res = rt.block_on(dispatch(
                Command::LedgerValuation {
                    source: Some(source),
                    db_path: db,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeStatus) => {
            let res = rt.block_on(dispatch(Command::StripeStatus, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeSync {
            resource,
            db,
            fixtures,
        }) => {
            let res = rt.block_on(dispatch(
                Command::StripeSync {
                    resource,
                    db_path: db,
                    fixtures_dir: fixtures,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeSubscriptions { db, fixtures }) => {
            let res = rt.block_on(dispatch(
                Command::StripeSubscriptions {
                    db_path: db,
                    fixtures_dir: fixtures,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::StripeReconcile {
            db,
            fixtures,
            fixtures_base,
        }) => {
            let res = rt.block_on(dispatch(
                Command::StripeReconcile {
                    db_path: db,
                    fixtures_dir: fixtures,
                    fixtures_base,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Universe) => {
            let res = rt.block_on(dispatch(Command::Universe, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Fx { amount, from, to }) => {
            let res = rt.block_on(dispatch(Command::FxConvert { amount, from, to }, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::Brokers) => {
            let res = rt.block_on(dispatch(Command::BrokerStatus, store));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        Some(Commands::BrokerPlace {
            broker,
            symbol,
            side,
            order_type,
            quantity,
            leverage,
            price,
            dry_run,
        }) => {
            let res = rt.block_on(dispatch(
                Command::BrokerPlace {
                    broker: Some(broker),
                    symbol,
                    side,
                    order_type,
                    quantity,
                    leverage,
                    price,
                    dry_run,
                },
                store,
            ));
            println!("{}", serde_json::to_string_pretty(&res).unwrap_or_default());
        }
        None => {
            println!("MoneyCraft CLI v{APP_VERSION}");
            println!("Use --help to view available commands or --mcp to start JSON-RPC server.");
        }
    }
}
