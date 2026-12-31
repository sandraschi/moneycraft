# MoneyCraft tools reference

Every CLI command and every MCP tool of MoneyCraft, for users and for LLM agents.
Checked against the code and the built binary of version 0.7.0 on 2026-12-29.
Sources: `crates/moneycraft-mcp/src/main.rs`, `Command` in `crates/moneycraft-core/src/lib.rs`,
and `crates/moneycraft-core/src/planner/`.

## 1. CLI and MCP server

`moneycraft-cli` is one binary with two faces. As a CLI you run `moneycraft-cli <command>` and it
prints the result. As an MCP server you run `moneycraft-cli --mcp`; it then reads JSON-RPC
requests from stdin, one per line, and writes one answer per line to stdout, so an LLM client can
call the same functions as tools. Both faces send a `Command` to the same `dispatch` function, so
a CLI command and its MCP tool return the same JSON. From the repo root, without installing:
`cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- <command>`.

Output format: there is no global `--json` switch. Every command already prints pretty-printed
JSON. Two exceptions: `audit` prints only the `report` part, and running the binary with no
command prints two lines of plain text. The only `--json` option belongs to `plan`, where it
carries the input. Results carry `"success": true` or `"success": false` with an `error` and
often a `hint`. Global options: `--mcp`, `--help`, `--version`.

The MCP server answers `initialize`, `tools/list`, `tools/call`, `resources/list`,
`resources/read`, `prompts/list` and `prompts/get`. It speaks protocol version 2026-07-28 and
also accepts 2025-11-25, 2025-06-18, 2025-03-26 and 2024-11-05. A tool result is the JSON as
text in `result.content[0].text`.

## 2. CLI commands

32 commands (the `Commands` enum in `main.rs`, the same 32 that `--help` lists, not counting
`help` itself). Examples omit options that have defaults.

| Command | What it does | Example |
|---|---|---|
| `status` | App name, version, module list | `moneycraft-cli status` |
| `sources` | Lists the market data sources and their delays | `moneycraft-cli sources` |
| `ticker [SYMBOL]` | 60 price bars, indicators and a summary. `--source` default `synthetic` | `moneycraft-cli ticker AAPL --source yahoo` |
| `audit <ADDRESS>` | Contract audit report. `--chain` default `Ethereum` | `moneycraft-cli audit 0xabc --chain Ethereum` |
| `backtest <STRATEGY>` | Returns fixed demo figures scaled to `--capital` (see section 5) | `moneycraft-cli backtest Momentum --symbol BTC` |
| `portfolio` | Values the default ledger with Yahoo prices | `moneycraft-cli portfolio` |
| `panics` | List of historical financial crises | `moneycraft-cli panics` |
| `historic-instruments` | List of historical papers and indices | `moneycraft-cli historic-instruments` |
| `simulate-wealth` | Projects checking account, Festgeld and Bausparer against inflation | `moneycraft-cli simulate-wealth --income 2500 --years 5` |
| `plan <TOPIC>` | Personal finance planner (section 4) | `moneycraft-cli plan rules --country at` |
| `compare <SYMBOLS>` | Percent-return series for several symbols, comma-separated. `--bars` default 60 | `moneycraft-cli compare "DJIA,SPX,KOSPI"` |
| `derivatives [SYMBOL]` | Funding rates and liquidation map from generated demo data | `moneycraft-cli derivatives BTC/USD` |
| `news` | Headlines with sentiment tags from a built-in demo feed | `moneycraft-cli news` |
| `ai <WORKFLOW>` | Fixed template for STRATEGY_GEN, STRESS_TEST, SENTIMENT_ALPHA or EXECUTION_ROUTER | `moneycraft-cli ai STRESS_TEST --asset EUR/USD` |
| `paper-account` | Shows a fixed demo account with demo positions | `moneycraft-cli paper-account` |
| `paper-open [SYMBOL]` | Computes a paper position (margin, liquidation price). Stores nothing | `moneycraft-cli paper-open BTC/USD --side LONG --leverage 5` |
| `paper-close <ID>` | Confirms a close. Stateless, realized result is always 0 | `moneycraft-cli paper-close POS-101` |
| `paper-reset` | Confirms a reset. `--balance` default 100000 | `moneycraft-cli paper-reset --balance 50000` |
| `place-order [SYMBOL]` | Always refuses: there is no live order routing | `moneycraft-cli place-order AAPL --quantity 1` |
| `ledger-add <SYMBOL>` | Books a buy or sale into the ledger. Needs `--quantity` and `--price` | `moneycraft-cli ledger-add SAP.DE --quantity 10 --price 180` |
| `ledger-holdings` | Holdings with cost basis (first in, first out), no market prices | `moneycraft-cli ledger-holdings` |
| `ledger-transactions` | Bookings, newest first. `--symbol`, `--limit` default 200 | `moneycraft-cli ledger-transactions --symbol SAP.DE` |
| `ledger-import <PATH>` | Imports a broker or bank CSV export | `moneycraft-cli ledger-import export.csv --venue flatex` |
| `ledger-valuation` | Holdings with prices, unrealized result, KESt estimate. `--source` default `yahoo` | `moneycraft-cli ledger-valuation --source synthetic` |
| `stripe-status` | Says whether a Stripe key is set and its mode. Never prints the key | `moneycraft-cli stripe-status` |
| `stripe-sync` | Copies Stripe objects into a local mirror. `--resource`, `--db`, `--fixtures` | `moneycraft-cli stripe-sync --fixtures fixtures-dir` |
| `stripe-subscriptions` | Lists subscriptions by status. `--db`, `--fixtures` | `moneycraft-cli stripe-subscriptions --fixtures fixtures-dir` |
| `stripe-reconcile` | Compares the mirror with fresh data, changes nothing | `moneycraft-cli stripe-reconcile --db mirror.db --fixtures fixtures-dir` |
| `universe` | Every symbol you can query, plus 20 major currencies | `moneycraft-cli universe` |
| `fx <AMOUNT>` | Offline currency conversion. `--from` default USD, `--to` default EUR | `moneycraft-cli fx 100 --from USD --to EUR` |
| `brokers` | Lists broker venues and order limits | `moneycraft-cli brokers` |
| `broker-place [SYMBOL]` | Paper order through the `paper` venue. `--dry-run` checks only | `moneycraft-cli broker-place AAPL --quantity 2 --dry-run` |

The ledger commands take `--db <file>`. Without it they open the default ledger: `moneycraft-ledger.db` in the
current directory if that file exists, otherwise `%LOCALAPPDATA%\moneycraft\moneycraft-ledger.db`
(on other systems `$XDG_DATA_HOME/moneycraft` or `~/.local/share/moneycraft`), created if it is
missing. `status` prints the path as `ledger_file`. `portfolio` always uses that default file.
`ledger-add` also takes `--side` (default BUY), `--asset-class`, `--currency` (default EUR),
`--venue` (default manual), `--date` (YYYY-MM-DD or DD.MM.YYYY), `--fees` and `--note`.

## 3. MCP tools

33 tools. How counted: the entries of the `tools` array in the `tools/list` answer in
`main.rs`, confirmed by sending `tools/list` to the running server (it returned 33 names). That
is the 32 commands above plus `moneycraft_skill_read`. Every tool has a matching arm in
`tools/call`. Note: the description of the MCP prompt `moneycraft-operator-manual` still says
"all 25 MoneyCraft tools"; the code has 33.

Arguments marked `*` are required by the schema. All others are optional.

| Tool | Arguments | Returns |
|---|---|---|
| `finance_status` | none | App name, version, module list |
| `finance_list_data_sources` | none | Data sources with delays |
| `finance_ticker` | `symbol*` string, `source` string, `bar_count` integer | Bars, indicators, summary, `source`, `status_note`, `is_live` |
| `finance_audit_contract` | `address*` string, `chain` string | `report` of the contract audit |
| `finance_backtest` | `strategy*` string, `symbol` string, `capital` number | Fixed demo figures scaled to the capital |
| `finance_portfolio` | none | Valuation of the default ledger with Yahoo prices |
| `finance_stripe_status` | none | `configured`, `mode`, `base_url`; never the key |
| `finance_stripe_sync` | `resource` string, `db` string, `fixtures` string | Sync report for the local mirror |
| `finance_stripe_subscriptions` | `db` string, `fixtures` string | Subscriptions with a count per status |
| `finance_stripe_reconcile` | `db` string, `fixtures` string, `fixtures_base` string | Missing and changed objects; changes nothing |
| `finance_universe` | none | `symbols` (symbol, name, class) and `currencies` |
| `finance_fx_convert` | `amount*` number, `from*` string, `to*` string | `rate` and `converted`, marked indicative |
| `finance_brokers` | none | `brokers`, `limits`, `live_armed: false` |
| `finance_broker_place` | `symbol*` string, `broker` string, `side` string, `order_type` string, `quantity` number, `leverage` number, `price` number, `dry_run` boolean | `ack` of the paper venue, or a refusal |
| `finance_historic_panics` | none | List of historical crises |
| `finance_historic_instruments` | none | List of historical instruments |
| `finance_simulate_personal_wealth` | `income`, `living_costs`, `checking`, `festgeld`, `festgeld_interest`, `bausparer_monthly`, `bausparer_balance`, `inflation` numbers, `years` integer | `report` with the projection |
| `finance_plan` | `topic*` string, `country` string (`at`, `us` or `uk`), `year` integer, `input` object | Planner report (section 4) |
| `finance_compare` | `symbols*` array of strings, `source` string, `bar_count` integer | One percent-return series per symbol |
| `finance_derivatives` | `symbol*` string | `derivatives` demo data |
| `finance_news` | none | `headlines` from the demo feed |
| `finance_ai_workflow` | `workflow_type*` string, `prompt` string, `target_asset` string | Fixed template for the workflow |
| `finance_paper_account` | none | Fixed demo `account` with positions |
| `finance_paper_open` | `symbol*` string, `side` string, `order_type` string, `quantity` number, `leverage` number, `price` number | Computed paper `position` |
| `finance_paper_close` | `position_id*` string | Confirmation, realized result 0 |
| `finance_paper_reset` | `initial_balance` number | Confirmation with the balance |
| `finance_place_order` | `symbol*` string, `side` string, `quantity` number, `price` number | Always `success: false` (live orders refused) |
| `finance_ledger_add` | `symbol*` string, `quantity*` number, `price*` number, `side`, `asset_class`, `currency`, `venue`, `date`, `note`, `db` strings, `fees` number | `id` of the booking |
| `finance_ledger_holdings` | `db` string | Holdings with cost basis |
| `finance_ledger_transactions` | `symbol` string, `limit` integer, `db` string | Bookings, newest first |
| `finance_ledger_import` | `path*` string, `venue` string, `db` string | Imported and skipped rows |
| `finance_ledger_valuation` | `source` string, `db` string | Valuation with KESt estimate |
| `moneycraft_skill_read` | `name*` string (`moneycraft-workflow` or `moneycraft-ledger`) | The bundled skill manual as markdown in `content` |

Differences from the CLI worth knowing:

- `finance_simulate_personal_wealth` also reads `festgeld_term` and `bausparer_interest`
  (numbers), although the schema does not list them. Defaults are the same as the CLI defaults.
- `finance_broker_place` defaults `quantity` to 0 when it is left out; the CLI defaults to 1.
- `finance_plan` takes the inputs as the object `input`; the CLI takes them as text in `--json`.
- The two skill manuals are also MCP resources (`skill://moneycraft-workflow/SKILL.md`,
  `skill://moneycraft-ledger/SKILL.md`).

## 4. Planner (`plan` / `finance_plan`)

```
moneycraft-cli plan <topic> [--country at|us|uk] [--year N] [--json '{...}']
```

Twenty-seven topics: `budget`, `housing_cost`, `moving`, `energy`, `purchase`, `mortgage`, `rent_or_buy`, `wohn_ticket`, `coop_flat`, `new_build`, `inherited_home`, `uk_home`, `emergency`, `net_worth`, `goal`, `debt`, `savings`,
`salary`, `retirement`, `health`, `student_loan`, `support`, `job_loss`, `sickness`, `pension_extras`, `work`, `rules`. `moving`, `purchase`, `rent_or_buy`, `new_build` and `inherited_home` need a country and no year; `mortgage`, `wohn_ticket` (`at` only) and `uk_home` (`uk` only) a country and a year (2026, 2027); `coop_flat` needs neither; the other topics up to `savings` need neither. `salary`,
`retirement` and `rules` need `--country` (`at`, `austria`, `aut`, `us`, `usa`, `uk`, `gb`) and use a
tax-year table. `health` and `student_loan` are for `--country us` only, `support`, `job_loss`, `sickness` and `work` answer for all three countries, `pension_extras` for `at` and `uk`. The United Kingdom has
one table: 2026, which is the tax year 6 April 2026 to 5 April 2027.

**Estimates, not advice.** Results of `salary`, `retirement`, `health`, `student_loan` and `rules` are estimates for
planning, computed from the published rules of the tax year named in the result (`tax_year`).
They are not tax advice and not a pension statement. Each such result carries `estimate: true`,
a `note` saying so, and the list of `sources`. The other six topics are plain arithmetic on your
own numbers.

**Tax years.** Tables exist for 2026 and 2027, for both countries. Without `--year` the newest
table (2027) is used. Any other year is an error; figures of another year are never used in its
place.

**Out of scope, as the code says:**

- USA: federal only. No state or local tax. Wages only, standard deduction, no credits, no
  other income. `salary` takes a health premium and an HSA contribution off the pay when its
  four health fields are filled; `health` reports the tax they save on its own. `student_loan`
  covers federal Direct Loans on four repayment plans; see its section for what it leaves out.
- Austria, salary: an employee with 14 equal salaries, no children, no commuter allowance, no
  benefits in kind. Only the monthly payroll; the yearly tax assessment is not included.
- Austria, retirement: the pension is shown gross (`gross_pension_monthly`, 14 payments a
  year). The code takes no tax or insurance off it. Only the Abfertigung payout is shown after
  its flat tax.
- Retirement figures are in today's money for both countries.

**Input rules.** In PowerShell 7 pass JSON in single quotes, without backslashes:
`--json '{"gross_monthly": 3500}'`. Every field is optional. A missing field counts as its
default, which is 0 or an empty list unless the tables below say otherwise, so
`plan retirement --country us` with no input succeeds and reports zeros. A field name the topic
does not know is refused with an error that names it and shows an example input (since
2026-12-29; before that it was ignored). Negative amounts and
non-numbers count as 0. Rates are fractions: 0.05 means 5 percent. Money is in EUR for `at` and
USD for `us`.

The example outputs below are real runs, shortened to the key fields.

### budget

| Field | Meaning | Default |
|---|---|---|
| `net_income` | Monthly income after tax | 0 |
| `needs` | Rent, utilities, food, insurance, transport, minimum debt payments | 0 |
| `wants` | Everything chosen, not required | 0 |
| `saving` | Savings, investments and extra debt payments | 0 |

`moneycraft-cli plan budget --json '{"net_income": 3000, "needs": 1500, "wants": 600, "saving": 400}'`

```json
{ "leftover": 500.0, "overspent": false, "savings_rate": 0.1333,
  "split": [0.5, 0.2, 0.1333], "reference_50_30_20": [1500.0, 900.0, 600.0] }
```

### housing_cost

What the home costs each month and how much of the net income that is. No country, no
year, no built-in figures.

| Field | Meaning | Default |
|---|---|---|
| `net_income` | Monthly income after tax | 0 |
| `rent_or_loan` | Rent, cooperative charge or loan payment | 0 |
| `running_costs` | Running costs billed with the home (Betriebskosten, HOA fee) | 0 |
| `heating` | Heating and hot water | 0 |
| `electricity` | Electricity | 0 |
| `internet_phone` | Internet and phone | 0 |
| `insurance` | Household insurance | 0 |
| `repair_reserve` | Money put aside for repairs | 0 |
| `other` | Anything else for the home | 0 |
| `warn_share` | Share of net income (0.4 is 40 %) above which `above_level` is true; your choice, no law sets one | 0 (no warning) |

`moneycraft-cli plan housing_cost --json '{"net_income": 2600, "rent_or_loan": 620, "running_costs": 180, "heating": 70, "electricity": 55, "internet_phone": 45, "insurance": 15}'`

```json
{ "monthly": 985.0, "yearly": 11820.0, "fixed": 860.0, "by_use": 125.0,
  "share_of_income": 0.3788, "left_after": 1615.0, "above_level": false }
```

`by_use` is heating plus electricity, the part that changes with use. `share_of_income` is
missing when `net_income` is 0.

### moving

Moving out and sharing: the cash a move needs on day one, how long saving for it takes, and
a split of rent by room size and of bills by head. Needs `--country`, no year.

| Field | Type | Meaning |
|---|---|---|
| `rent_monthly`, `bills_monthly` | number | Rent and bills of the whole new home per month |
| `people` | integer | People living there, you included (default 1) |
| `room_sizes` | list of numbers | Room sizes, yours first; one per person, else the rent is split equally |
| `deposit` | number | Your part of the deposit; 0 uses the usual Austrian amount or the English cap |
| `agent_fee`, `furnishing`, `moving_costs` | number | One-off costs |
| `overlap_months`, `cost_today_monthly` | number | Months the old home is still paid, and what it costs per month |
| `saved`, `saving_monthly` | number | Money set aside and what you can save per month |

`moneycraft-cli plan moving --country at --json '{"rent_monthly": 1200, "bills_monthly": 180, "people": 3, "room_sizes": [20, 15, 15], "furnishing": 800, "moving_costs": 200, "saved": 1000, "saving_monthly": 300}'`

```json
{ "success": true, "topic": "moving",
  "report": { "my_monthly": 540.0, "change_monthly": 540.0, "deposit_used": 1620.0, "deposit_basis": "at_usual",
    "deposit_above_cap": false, "agent_fee_to_check": false, "overlap_cost": 0.0,
    "cash_day_one": 2620.0, "still_missing": 1620.0, "months_to_save": 5.4,
    "shares": [ { "person": 1, "rent": 480.0, "bills": 60.0, "total": 540.0 },
                { "person": 2, "rent": 360.0, "bills": 60.0, "total": 420.0 } ],
    "steps": [ { "key": "at_deposit", "text": "..." } ], "sources": [ { "label": "...", "url": "..." } ] } }
```

`deposit_basis` is `own`, `at_usual` (Austria: 3 gross monthly rents are usual; the law names
no maximum), `uk_cap` (England: 5 weeks' rent, 6 from a yearly rent of 50,000) or `none` (USA:
state law, nothing assumed). `cash_day_one` is deposit, agent fee, furnishing, moving costs
and the overlap; the first rent of the new home is not in it. `months_to_save` counts no
interest. Scotland, Wales and Northern Ireland and US state rules were not read. Sources:
`docs/HOUSING_SOURCES_AT_RENT.md` sections 2 and 3, `docs/HOUSING_SOURCES_UK.md` section 5,
`docs/HOUSING_SOURCES_US.md` section 11; not checked by a second reader.

### energy

Energy offers: what today's contract and up to two offers cost in the first year and from
the second, so a welcome bonus does not hide the lasting price. No country, no year; every
price is typed, the app holds no tariffs.

| Field | Type | Meaning |
|---|---|---|
| `use_kwh_year` | number | Use per year in kWh, from the last bill |
| `offers` | list | Up to three; the first is today's contract. Each: `base_fee_year`, `price_kwh`, `bonus_first_year` |

`moneycraft-cli plan energy --json '{"use_kwh_year": 3000, "offers": [{"base_fee_year": 60, "price_kwh": 0.30}, {"base_fee_year": 48, "price_kwh": 0.25, "bonus_first_year": 100}]}'`

```json
{ "success": true, "topic": "energy",
  "report": { "cheapest_later": 2, "cheapest_first_year": 2, "bonus_hides_price": false,
    "offers": [ { "offer": 1, "first_year": 960.0, "later_year": 960.0, "later_monthly": 80.0,
                  "saving_first_year": 0.0, "saving_later_year": 0.0 },
                { "offer": 2, "first_year": 698.0, "later_year": 798.0, "later_monthly": 66.5,
                  "saving_first_year": 262.0, "saving_later_year": 162.0 } ] } }
```

Savings are against today's contract at its lasting price. Not built from slice H3: typical
use when the bill is unknown, a split of the yearly running-cost statement, district heating
price build-up, binding periods in the sums.

### purchase

Purchase side costs: every cost of buying a home as its own line, the total, the loan and
the own funds the purchase needs. Needs `--country`, no year. Austrian figures are those in
force on 30 December 2026.

| Field | Type | Meaning |
|---|---|---|
| `price`, `own_funds` | number | Price of the home and money of your own |
| `loan` | number | The loan; 0 works out what is missing after the own funds |
| `agent` | boolean | Austria: you pay an estate agent (the legal maximum is listed) |
| `first_time_buyer`, `additional_home` | boolean | United Kingdom: relief for first-time buyers, surcharge for a further home |
| `contract_costs`, `other_costs` | number | Typed costs without an official figure; USA: the closing costs from the Loan Estimate |

`moneycraft-cli plan purchase --country at --json '{"price": 400000, "own_funds": 100000, "agent": true, "contract_costs": 6000}'`

```json
{ "success": true, "topic": "purchase",
  "report": { "total": 43001.01, "share_of_price": 0.108, "loan": 343001.01,
    "own_funds_needed": 100000.0, "own_funds_missing": 0.0, "first_time_relief": false,
    "lines": [ { "key": "at_transfer_tax", "amount": 14000.0, "at_most": false, "label": "Grunderwerbsteuer (3.5 %)", "source": { "label": "...", "url": "..." } },
               { "key": "at_register_ownership", "amount": 4400.0 },
               { "key": "at_register_mortgage", "amount": 4116.01 },
               { "key": "at_filing_fee", "amount": 85.0 },
               { "key": "at_agent", "amount": 14400.0, "at_most": true },
               { "key": "contract", "amount": 6000.0 } ],
    "steps": [ { "key": "at_tax", "text": "..." } ] } }
```

Austria: Grunderwerbsteuer 3.5 % of the price, land register 1.1 % of the price and 1.2 % of
the loan, filing fee 85, agent fee at most 3 % plus 20 % VAT (4 % up to 36,336.42, then
1,453.46 up to 48,448.51). United Kingdom: Stamp Duty Land Tax for England and Northern
Ireland from 1 April 2025, with first-time buyer relief up to 500,000 and 5 points more for
a further home; with `{"price": 400000, "own_funds": 60000, "first_time_buyer": true}` the
tax is 5,000.00. USA: nothing is worked out; `typical_low` and `typical_high` give 2 to 5 %
of the price as the range the CFPB names.

Limits: the mortgage fee is taken on the loan, although banks often secure more; family
transfers and inheritances (stepped tax on the Grundstueckswert) are not worked out; the
Austrian fee exemption for a home ended for filings from 1 July 2026 and is not offered;
Scotland and Wales have their own taxes, not read; no non-resident surcharge. Sources:
`docs/HOUSING_SOURCES_AT_BUY.md` sections 1 to 3, `docs/HOUSING_SOURCES_UK.md` section 1,
`docs/HOUSING_SOURCES_US.md` section 5; not checked by a second reader.

### mortgage

Mortgage and affordability: the payment, the interest in all, the balance year by year, the
payment after a rate rise, the largest loan the income carries, and the reference points of
the country. Needs `--country`; years 2026 and 2027.

| Field | Type | Meaning |
|---|---|---|
| `price`, `loan` | number | Price of the home (for the loan-to-value share) and the loan |
| `rate` | number | Yearly interest rate (default 0.035) |
| `years` | integer | Term (default 25, at most 50) |
| `extra_monthly` | number | Paid on top each month |
| `rate_rise` | number | Rate rise to test, in points (default 0.02) |
| `net_income_monthly`, `other_debts_monthly` | number | Take-home pay and other loan payments per month |
| `accepted_share` | number | Share of net income you accept for all loan payments (default 0.35) |

`moneycraft-cli plan mortgage --country at --year 2026 --json '{"price": 400000, "loan": 300000, "rate": 0.04, "years": 30, "net_income_monthly": 4500}'`

```json
{ "tax_year": 2026, "currency": "EUR", "estimate": true,
  "report": { "payment_monthly": 1432.25, "payment_after_rise": 1798.65, "total_interest": 215608.52,
    "months_to_payoff": 360, "interest_saved": 0.0, "loan_to_value": 0.75, "burden_share": 0.318,
    "largest_loan": 329901.45, "balance_by_year": [ 294716.89, "..." ],
    "checks": [ { "key": "at_ltv", "ok": true, "value": 0.75, "limit": 0.9 },
                { "key": "at_burden", "ok": true, "value": 0.318, "limit": 0.4 },
                { "key": "at_term", "ok": true, "value": 30.0, "limit": 35.0 } ],
    "steps": [ { "key": "at_guidance", "text": "..." } ] } }
```

Reference points. Austria: the guidance of the FMA and the stability board (loan at most
90 % of the value, loan burden at most 40 % of net income, term at most 35 years); the
binding rule ended on 30 June 2025, so these are not limits. USA: a down payment of 20 % or
more (below it private mortgage insurance may be required), the 30-year term of a qualified
mortgage, the baseline conforming limit of the year (832,750 in 2026, 855,400 in 2027).
United Kingdom: no check; the note names the limit on loans of 4.5 times income.

Limits: one fixed rate over the whole term, the rate rise is applied from the first month;
the Austrian burden uses twelve monthly net pays, not the yearly income with the 13th and
14th salary; no private mortgage insurance or FHA premium, no high-cost-area limits, no
fees. Sources: `docs/HOUSING_SOURCES_AT_BUY.md` section 4, `docs/HOUSING_SOURCES_US.md`
sections 1 to 4, `docs/HOUSING_SOURCES_UK.md` section 4; not checked by a second reader.

### rent_or_buy

Rent or buy over time: the wealth of a renter and of a buyer year by year, in today's money.
Needs `--country` (for the notes), no year.

| Field | Type | Meaning |
|---|---|---|
| `rent_monthly`, `rent_rise` | number | Rent today and its yearly rise (default 0.03) |
| `price`, `own_funds`, `side_costs` | number | The purchase; the loan is what is missing |
| `rate`, `loan_years` | number, integer | Loan interest (default 0.035) and term (default 25) |
| `owner_costs_monthly` | number | Running costs and repair reserve of the owner, today; they rise with inflation |
| `value_growth`, `return_rate`, `inflation` | number | Per year; defaults 0.02, 0.04, 0.025 |
| `tax_on_gains` | number | Share of the return taken as tax (Austria: 0.275 for securities) |
| `years` | integer | Years to look ahead (default 20, at most 60) |
| `selling_cost_share` | number | Share of the value lost when selling (default 0.03, typed, no source) |

`moneycraft-cli plan rent_or_buy --country at --json '{"rent_monthly": 1200, "price": 350000, "own_funds": 90000, "side_costs": 30000, "owner_costs_monthly": 350, "tax_on_gains": 0.275}'`

```json
{ "success": true, "topic": "rent_or_buy",
  "report": { "loan": 290000.0, "payment_monthly": 1451.81, "difference_end": 98557.0, "overtake_year": 8,
    "strongest": "value_growth",
    "years": [ { "year": 5, "renter": 122927.0, "buyer": 110045.0 }, { "year": 20, "renter": 161643.0, "buyer": 260200.0 } ],
    "cases": [ { "key": "lower", "difference_end": 43496.0, "overtake_year": 13 },
               { "key": "typed", "difference_end": 98557.0, "overtake_year": 8 },
               { "key": "higher", "difference_end": 164891.0, "overtake_year": 5 } ],
    "levers": [ { "key": "rent_rise", "change": 30376.0 }, { "key": "value_growth", "change": 66334.0 },
                { "key": "return_rate", "change": -21512.0 }, { "key": "rate", "change": -35661.0 } ] } }
```

Method: both start with the own funds. Each month the one who pays less puts the difference
aside at the return after tax. The buyer's wealth is the home's value less selling costs and
the loan, plus what was put aside. `cases` shifts the value growth by one point each way;
`levers` says what one more point of an input does to the end difference.

Limits: one return, one growth rate and one loan rate for every year; no forecast. No tax
on a sale (the rules are in the notes: Austria Immobilienertragsteuer and the main-residence
exemption, USA gain exclusion, UK Private Residence Relief). No US mortgage interest
deduction. The rent rise is typed; the Austrian caps are a note, not a limit on the input.
Sources: `docs/HOUSING_SOURCES_AT_RENT.md` section 4c, `docs/HOUSING_SOURCES_AT_BUY.md`
section 5, `docs/HOUSING_SOURCES_US.md` section 6, `docs/HOUSING_SOURCES_UK.md` section 10;
not checked by a second reader.

### wohn_ticket

Vienna: a person's answers against the published access conditions of the Wiener
Wohn-Ticket (allocation rules in force since 22 September 2026). A checklist, no decision.
Country `at` only; years 2026 and 2027 (income limits).

| Field | Type | Meaning |
|---|---|---|
| `age` | integer | 0: not said |
| `years_in_vienna` | number | Years of main residence in Vienna without a break |
| `status_ok` | boolean or null | Austrian, EU, EEA or Swiss citizen, recognised refugee, or Daueraufenthalt EU |
| `household` | integer | Persons who will live in the flat |
| `net_income_year` | number | Net household income per year with 13th and 14th salary; 0: not said |
| `tenancy_trouble` | boolean or null | Tenancy ended by a court for misconduct in the last five years, or serious arrears |

`moneycraft-cli plan wohn_ticket --country at --json '{"age": 27, "years_in_vienna": 6, "status_ok": true, "household": 2, "net_income_year": 52000, "tenancy_trouble": false}'`

```json
{ "tax_year": 2027, "currency": "EUR", "estimate": true,
  "report": { "income_limit": 94250.0, "met": 5, "not_met": 0, "cannot_tell": 0,
    "conditions": [ { "key": "age", "verdict": "met" }, { "key": "residence", "verdict": "met" },
                    { "key": "status", "verdict": "met" }, { "key": "income", "verdict": "met" },
                    { "key": "tenancy", "verdict": "met" } ] } }
```

Each condition is `met`, `not_met` or `cannot_tell` (nothing said). Income limits, net per
year: 2026 61,280 / 91,320 / 103,330 / 115,360 for one to four persons, plus 6,730 each
further; 2027 63,240 / 94,250 / 106,650 / 119,040, plus 6,940.

Limits: the bonus points that decide the ranking are named, not worked out; no documents
list; no waiting times; the rent ceiling of 50 % of household income is a note. Other
Austrian provinces and cities: not built. Source: `docs/HOUSING_SOURCES_AT_VIENNA.md`
sections 1 and 2; not checked by a second reader.

### coop_flat

A flat of a non-profit housing association (Genossenschaftswohnung) over the years, with the
part of the entry contribution that comes back, next to a private rent. Austrian law and the
Vienna city loan; no country, no year.

| Field | Type | Meaning |
|---|---|---|
| `contribution` | number | Entry contribution (Finanzierungsbeitrag) |
| `charge_monthly`, `charge_rise` | number | Monthly charge with running costs and its yearly rise (default 0.025) |
| `years` | integer | Years you plan to stay (default 10) |
| `building_age` | integer | Age of the building when you move in |
| `city_loan`, `city_loan_years` | number, integer | Eigenmittelersatzdarlehen of the city of Vienna and its term (10, 15, 20 or 25) |
| `private_rent_monthly`, `private_rent_rise` | number | A comparable private rent and its rise (default 0.03) |

`moneycraft-cli plan coop_flat --json '{"contribution": 20000, "charge_monthly": 750, "years": 10, "city_loan": 10000, "city_loan_years": 15, "private_rent_monthly": 1100}'`

```json
{ "report": { "cash_first": 10000.0, "charges_total": 100830.44, "refund": 18000.0, "written_down": 2000.0,
    "city_loan_payment": 359.79, "city_loan_interest": 696.68, "city_loan_open": 3500.9,
    "cost_total": 103527.12, "cost_monthly": 862.73, "private_total": 151323.21, "saved": 47796.09 } }
```

The entry contribution is written down by 1 % for each year since the building was first
used (Wohnungsgemeinnuetzigkeitsgesetz section 17); the city loan costs 1 % interest and is
repaid half-yearly; what is still owed is due on moving out.

Limits: sums in the money of each year, no inflation and no return on the money tied up; the
income limits and the other conditions of the city loan are a note, not a check; the purchase
option (after 5 and up to 20 years) is a note; Wohnbeihilfe is not worked out; no comparison
with buying (see `rent_or_buy`). Source: `docs/HOUSING_SOURCES_AT_VIENNA.md` sections 3 to
5; not checked by a second reader.

### new_build

A flat bought before completion, or a house built on a plot: cash per stage, the months
with two housing costs, the total with a reserve, the monthly cost after moving in. Needs
`--country`, no year.

| Field | Type | Meaning |
|---|---|---|
| `flat_price` | number | Price of the new-build flat; 0 means a house is built |
| `payment_plan` | text | Austria: `a` or `b` (Ratenplan of the contract, default `b`) |
| `land_price`, `building_budget`, `reserve_share` | number | House: plot, budget and reserve for overrun (default 0.10 of the budget) |
| `side_costs`, `own_funds` | number | Purchase side costs with connection charges; money of your own |
| `months_until_move_in`, `rent_monthly` | integer, number | Months until you move in (default 18) and the rent paid until then |
| `rate`, `loan_years` | number, integer | Loan interest and term |
| `running_costs_monthly`, `commute_monthly` | number | After moving in |

`moneycraft-cli plan new_build --country at --json '{"flat_price": 320000, "side_costs": 30000, "own_funds": 90000, "months_until_move_in": 18, "rent_monthly": 950, "running_costs_monthly": 300}'`

```json
{ "report": { "kind": "flat", "total": 350000.0, "loan": 260000.0, "own_funds_used": 90000.0,
    "rent_until_move_in": 17100.0, "interest_while_building": 6825.0, "double_cost": 23925.0,
    "payment_monthly": 1301.62, "monthly_after": 1601.62,
    "stages": [ { "key": "start", "share": 0.1, "amount": 32000.0 }, { "key": "shell", "share": 0.3, "amount": 96000.0 },
                { "key": "installations", "amount": 64000.0 }, { "key": "facade", "amount": 38400.0 },
                { "key": "ready", "amount": 54400.0 }, { "key": "complete", "amount": 28800.0 },
                { "key": "rest", "amount": 6400.0 } ] } }
```

`stages` is filled for a flat in Austria only: the most that may fall due at each stage
under the Bautraegervertragsgesetz, section 10 (plan A 15, 35, 20, 12, 12, 4 %; plan B 10,
30, 20, 12, 17, 9 %; 2 % three years after handover).

Limits: interest while building assumes the loan is drawn evenly; no building cost per
square metre, no provincial housing subsidy, no connection charge figures, no commuter
allowance, no VAT question. Source: `docs/HOUSING_SOURCES_AT_BUY.md` section 6; not checked
by a second reader.

### inherited_home

An inherited home on three paths: live in it, let it, sell it. Needs `--country`, no year.

| Field | Type | Meaning |
|---|---|---|
| `value` | number | Market value of the whole home, typed |
| `tax_value` | number | Austria: Grundstueckswert of the whole home; 0 uses the market value (too high) |
| `share`, `family` | number, boolean | Your share (default 1.0); Austria: heir in the family group (default true) |
| `loan_left` | number | Loan left on your share |
| `keeping_costs_monthly`, `renovation` | number | Costs of keeping it (loan payments included) and the renovation budget |
| `rent_monthly`, `current_housing_monthly` | number | Rent it could earn; what you pay for housing today |
| `years`, `value_growth`, `selling_cost_share` | integer, number | Defaults 10, 0.02, 0.03 |

`moneycraft-cli plan inherited_home --country at --json '{"value": 400000, "tax_value": 300000, "keeping_costs_monthly": 300, "renovation": 20000, "rent_monthly": 1100, "current_housing_monthly": 900}'`

```json
{ "report": { "transfer_tax": 2250.0, "register_fee": 1320.0, "register_fee_at_most": true, "transfer_costs": 3570.0,
    "best": "let",
    "paths": [ { "key": "live", "cash_first": 23570.0, "monthly": 600.0, "wealth_after": 536028.0 },
               { "key": "let", "cash_first": 23570.0, "monthly": 800.0, "wealth_after": 560028.0 },
               { "key": "sell", "cash_first": 3570.0, "monthly": 0.0, "wealth_after": 384430.0 } ] } }
```

Austria: Grunderwerbsteuer in steps on the Grundstueckswert (0.5 % to 250,000, 2 % to
400,000, 3.5 % above); the land register fee is 1.1 %, for the family group on at most 30 %
of the value, so that line is an upper end. USA and United Kingdom: `transfer_tax` is null.

Limits: no income tax on the rent, no tax on a later sale, no estate or inheritance tax, no
valuation, no division among heirs; sold money is cash without a return, so the comparison
leans towards keeping the home; acquisitions of the last five years are not added up; the
loan is counted as it stands today. UK tax rules for an inherited home were not read.
Sources: `docs/HOUSING_SOURCES_AT_BUY.md` sections 1, 2, 5 and 8,
`docs/HOUSING_SOURCES_US.md` section 7; not checked by a second reader.

### uk_home

England, London first: Council Tax, leasehold charges, energy at the Ofgem price cap, the
Lifetime ISA bonus and a shared ownership home. Country `uk` only; years 2026 and 2027.

| Field | Type | Meaning |
|---|---|---|
| `council_tax_year` | number | From your council's page; 0 uses `band` |
| `band` | text | A to H: the Wandsworth 2026/27 charge as a worked case |
| `single_adult` | boolean | One adult in the home: 25 % off |
| `service_charge_year`, `ground_rent_year` | number | Leasehold costs |
| `electricity_kwh`, `gas_kwh` | number | Use per year |
| `lisa_saving_year` | number | Paid into a Lifetime ISA per year |
| `shared_full_price`, `shared_share`, `shared_deposit_share`, `shared_rent_monthly` | number | Shared ownership (defaults: share 0.25, deposit 0.10) |
| `rate`, `loan_years` | number, integer | Loan for the share (defaults 0.045, 25) |

`moneycraft-cli plan uk_home --country uk --year 2026 --json '{"band": "D", "service_charge_year": 1800, "ground_rent_year": 250, "electricity_kwh": 2500, "gas_kwh": 9500, "lisa_saving_year": 4000, "shared_full_price": 400000, "shared_share": 0.4, "shared_rent_monthly": 550}'`

```json
{ "tax_year": 2026, "currency": "GBP", "estimate": true,
  "report": { "council_tax_year": 1020.35, "council_tax_basis": "wandsworth", "leasehold_year": 2050.0,
    "cap_period": "1 October to 31 December 2026", "electricity_year": 858.13, "gas_year": 865.48,
    "energy_year": 1723.61, "monthly": 399.5, "lisa_bonus_year": 1000.0, "lisa_price_too_high": false,
    "shared": { "share_price": 160000.0, "deposit": 16000.0, "loan": 144000.0, "payment_monthly": 800.4,
                "monthly": 1500.4, "usual_share": true } } }
```

Year 2026 uses the cap period 1 October to 31 December 2026 (electricity 26.32 p/kWh and
54.83 p a day, gas 7.97 p/kWh and 29.68 p a day); year 2027 uses 1 January to 31 March 2027
(32.69 and 54.77; 10.96 and 29.65). Typical use (2,500 and 9,500 kWh) gives the yearly
figures Ofgem publishes: 1,723 and 2,166 GBP.

Limits: a year at one cap period's prices; Direct Debit, average region. Wandsworth has the
lowest Council Tax in England, so the worked case is a floor, not a guess for your council.
Council housing: links and a note, no checklist. No Right to Buy, no Local Housing
Allowance, no Capital Gains Tax. Scotland, Wales and Northern Ireland: not built. Source:
`docs/HOUSING_SOURCES_UK.md` sections 2, 3, 7 and 8; not checked by a second reader.

### emergency

| Field | Meaning | Default |
|---|---|---|
| `monthly_costs` | What a month costs you | 0 |
| `months_wanted` | How many months the fund should cover | 0 |
| `cash_now` | Cash on hand today | 0 |
| `monthly_saving` | What you add each month | 0 |

`moneycraft-cli plan emergency --json '{"monthly_costs": 1800, "months_wanted": 6, "cash_now": 2000, "monthly_saving": 300}'`

```json
{ "target": 10800.0, "gap": 8800.0, "months_covered": 1.11, "months_to_target": 30 }
```

### net_worth

| Field | Meaning | Default |
|---|---|---|
| `assets` | List of `{"kind": text, "amount": number}`; `kind` is free text | empty |
| `debts` | Same shape as `assets` | empty |
| `previous_total` | Total of the last snapshot, to show the change | none |

`moneycraft-cli plan net_worth --json '{"assets": [{"kind": "Savings", "amount": 12000}], "debts": []}'`

```json
{ "total": 12000.0, "assets_total": 12000.0, "assets_by_kind": [["Savings", 12000.0]], "change": null }
```

### goal

| Field | Meaning | Default |
|---|---|---|
| `target_today` | What the goal costs in today's money | 0 |
| `months` | Months until the money is needed; 0 or less means due now | 0 |
| `start_amount` | What is already saved | 0 |
| `annual_return` | Expected yearly return on the savings | 0 |
| `annual_inflation` | Expected yearly price rise of the goal | 0 |

`moneycraft-cli plan goal --json '{"target_today": 20000, "months": 60, "start_amount": 2000, "annual_return": 0.03, "annual_inflation": 0.025}'`

```json
{ "monthly_needed": 314.09, "target_nominal": 22628.16, "start_grows_to": 2323.23, "already_due": false }
```

### debt

| Field | Meaning | Default |
|---|---|---|
| `debts` | List of `{"name", "balance", "apr", "minimum"}`: yearly rate and minimum monthly payment | empty |
| `extra_monthly` | Paid on top of the minimums every month | 0 |
| `strategy` | `"Avalanche"` (highest rate first) or `"Snowball"` (smallest balance first) | `"Avalanche"` |

`moneycraft-cli plan debt --json '{"debts": [{"name": "Card", "balance": 3000, "apr": 0.19, "minimum": 90}], "extra_monthly": 100}'`

```json
{ "months": 19, "total_interest": 479.76, "monthly_payment": 190.0, "order": ["Card"], "never": null }
```

The report also holds `balances`, the total balance after each month.

### savings

| Field | Meaning | Default |
|---|---|---|
| `start_amount` | Balance today | 0 |
| `monthly` | Paid in at the end of each month | 0 |
| `years` | Whole years to project | 0 |
| `annual_return` | Expected yearly return before tax | 0 |
| `annual_inflation` | Expected yearly inflation | 0 |
| `tax_on_gains` | Share of each year's gains taken as tax (0.275 is 27.5 percent); 0 for a tax-free account | 0 |

`moneycraft-cli plan savings --json '{"start_amount": 5000, "monthly": 300, "years": 20, "annual_return": 0.05, "annual_inflation": 0.025, "tax_on_gains": 0.275}'`

```json
{ "end_balance": 116135.57, "end_balance_real": 70874.16, "paid_in": 77000.0,
  "gains": 39135.57, "tax_paid": 14844.53 }
```

The report also holds `years`, one row per year. `end_balance_real` is in today's money.

### salary

Austria (`--country at`):

| Field | Meaning | Default |
|---|---|---|
| `gross_monthly` | Monthly gross salary, paid 14 times a year | 0 |
| `vienna` | The job is in Vienna | false |
| `job_existed_2026` | The job already existed on 2026-12-31; matters only for low pay from 2027 on | true |

`moneycraft-cli plan salary --country at --year 2026 --json '{"gross_monthly": 3500}'`

```json
{ "tax_year": 2026, "currency": "EUR", "estimate": true,
  "report": {
    "month": { "gross": 3500.0, "social_insurance": 632.45, "wage_tax": 406.72, "net": 2460.83 },
    "thirteenth": { "net": 2765.6 }, "fourteenth": { "net": 2728.4 },
    "gross_annual": 49000.0, "net_annual": 35023.96, "net_monthly_average": 2918.66,
    "effective_rate": 0.2852 } }
```

Estimate for tax year 2026, not tax advice.

USA (`--country us`):

| Field | Meaning | Default |
|---|---|---|
| `gross_annual` | Yearly wages before anything is taken off | 0 |
| `filing_status` | `"Single"`, `"MarriedJoint"` or `"HeadOfHousehold"` (spelled exactly so) | `"Single"` |
| `k401_traditional` | Planned yearly pre-tax 401(k) contribution | 0 |
| `age` | Age at the end of the year, for the 401(k) catch-up | 0 |
| `health_premium` | Yearly health insurance premium the worker pays; comes off the pay | 0 |
| `health_premium_pretax` | The premium is taken from pay before tax: free of income tax, Social Security and Medicare tax | false |
| `hsa_contribution` | The worker's own yearly HSA contribution, within the legal limit (`plan health` reports it as `hsa_counted`); free of income tax, comes off the pay | 0 |
| `hsa_via_payroll` | The HSA contribution goes through payroll: also free of Social Security and Medicare tax | false |

With `{"gross_annual": 85000, "k401_traditional": 6000, "health_premium": 1800, "health_premium_pretax": true, "hsa_contribution": 1500, "hsa_via_payroll": true}`
the report gives `"taxable_income": 59600.0`, `"federal_income_tax": 7824.0`, `"social_security": 5065.4`,
`"medicare": 1184.65`, `"health_premium": 1800.0`, `"hsa_contribution": 1500.0` and `"net_annual": 61625.95`.
Without the four health fields the same wages give `"net_annual": 63947.5`: the pay falls by
3,300.00 of costs less 978.45 of tax saved.

`moneycraft-cli plan salary --country us --year 2026 --json '{"gross_annual": 85000}'`

```json
{ "tax_year": 2026, "currency": "USD", "estimate": true,
  "report": { "taxable_income": 68900.0, "federal_income_tax": 9870.0, "social_security": 5270.0,
    "medicare": 1232.5, "net_annual": 68627.5, "net_monthly": 5718.96, "marginal_rate": 0.22 } }
```
Estimate for tax year 2026, federal only, not tax advice.

United Kingdom (`--country uk`):

| Field | Type | Meaning |
|---|---|---|
| `gross_annual` | number | Gross pay per year, GBP |
| `pension_rate` | fraction | Own pension contribution on qualifying earnings (default 0.05) |
| `employer_pension_rate` | fraction | Employer's contribution on qualifying earnings (default 0.03) |
| `scotland` | boolean | Lives in Scotland: Scottish income tax bands (default false) |

`moneycraft-cli plan salary --country uk --json '{"gross_annual": 42000}'`

```json
{ "tax_year": 2026, "currency": "GBP", "estimate": true,
  "report": { "personal_allowance": 12570.0, "qualifying_earnings": 35760.0, "pension_own": 1788.0,
    "pension_employer": 1072.8, "taxable_income": 27642.0, "income_tax": 5528.4,
    "national_insurance": 2354.4, "net_annual": 32329.2, "net_monthly": 2694.1,
    "marginal_rate": 0.27, "employer_ni": 5550.0, "employer_cost": 48622.8 } }
```

Estimate for the tax year 6 April 2026 to 5 April 2027. Income tax for England, Wales and
Northern Ireland; with `"scotland": true` the Scottish bands are used instead (`docs/TAX_SOURCES_UK_SCOTLAND.md`). The pension contribution is taken off before
income tax (a net pay arrangement); National Insurance is worked out on the year. Student loan
repayments are not included. The figures and their quotes are in
`docs/HOUSING_SOURCES_UK.md` (section 11) and `docs/PENSION_SOURCES_UK.md`.

### retirement

Austria (`--country at`). The retirement age is limited to 62 to 68.

| Field | Meaning | Default |
|---|---|---|
| `age` | Age today | 0 |
| `retire_age` | Planned retirement age | 0 (then moved to the earliest allowed start) |
| `retire_months` | Months on top of `retire_age`, 0 to 11 | 0 |
| `birth_year` | Year of birth; sets the earliest start of the early pension | 0 (tax year minus `age`) |
| `birth_month` | Month of birth, 1 to 12 | 0 (counts as December) |
| `gross_monthly` | Gross monthly pay, paid 14 times a year | 0 |
| `pension_credit_now` | "Gesamtgutschrift" from the Pensionskonto statement: yearly gross pension earned so far | 0 |
| `bv_balance_now` | Balance of the Abfertigung neu | 0 |
| `bv_return` | Yearly return of the Vorsorgekasse above inflation | 0 |

`moneycraft-cli plan retirement --country at --json '{"age": 35, "retire_age": 65, "gross_monthly": 3500, "pension_credit_now": 4000}'`

```json
{ "tax_year": 2027, "currency": "EUR", "estimate": true,
  "report": { "years_to_go": 30, "yearly_credit": 872.2, "gross_pension_monthly": 2154.71,
    "gross_pension_yearly": 30166.0, "replacement_rate": 0.6156,
    "bv_balance_at_retirement": 22491.0, "bv_lump_sum_net": 21141.54 } }
```

Estimate from the 2027 table. The pension is gross, per payment, 14 payments a year.

USA (`--country us`). The claim age is limited to 62 to 70.

| Field | Meaning | Default |
|---|---|---|
| `age` | Age today | 0 |
| `retire_age` | Planned retirement age | 0 |
| `salary` | Yearly pay before tax | 0 |
| `balance_now` | 401(k) and IRA balances today | 0 |
| `employee_contribution` | Own 401(k) contribution per year; limited to the legal maximum | 0 |
| `employer_match` | Employer match per year | 0 |
| `annual_return` | Expected yearly return | 0 |
| `annual_inflation` | Expected yearly inflation | 0 |
| `claim_age` | Age at which Social Security is claimed | 0 (then limited to 62) |

`moneycraft-cli plan retirement --country us --json '{"age": 40, "retire_age": 67, "salary": 85000, "balance_now": 50000, "employee_contribution": 8000, "annual_return": 0.06, "annual_inflation": 0.025, "claim_age": 67}'`

```json
{ "tax_year": 2027, "currency": "USD", "estimate": true,
  "report": { "years_to_go": 27, "contribution_used": 8000.0, "balance_at_retirement": 789334.64,
    "balance_real": 405244.19, "savings_income_monthly": 1350.81,
    "pia_monthly": 3043.7, "claim_factor": 1.0, "social_security_monthly": 3043.0 } }
```

Estimate from the 2027 table. `savings_income_monthly` is 4 percent of the real balance per
year, in today's dollars, before tax. Run with no `--json`, the same command succeeds with every
amount 0 and `claim_age` 62.

United Kingdom (`--country uk`). The new State Pension and a workplace pension pot.

| Field | Type | Meaning |
|---|---|---|
| `birth_year`, `birth_month`, `birth_day` | integers | Date of birth; it sets the State Pension age (default 1986-06-15) |
| `age` | integer | Age today (default 40) |
| `qualifying_years` | integer | Qualifying years on the National Insurance record so far |
| `keep_building` | boolean | Whether the years until State Pension age will count (default true) |
| `defer_weeks` | integer | Weeks the State Pension is put off; fewer than 9 add nothing |
| `forecast_weekly` | number | Weekly amount from the official forecast; above 0 it replaces the estimate from years |
| `gross_annual` | number | Gross pay per year, GBP |
| `pot_now` | number | Workplace and private pensions today |
| `pension_rate`, `employer_pension_rate` | fractions | Contributions on qualifying earnings (default 0.05 and 0.03) |
| `retire_age` | integer | Age at which paying into the pot stops (default 67) |
| `annual_return`, `annual_inflation` | fractions | Default 0.05 and 0.025 |

`moneycraft-cli plan retirement --country uk --json '{"birth_year": 1991, "birth_month": 6, "birth_day": 15, "age": 35, "qualifying_years": 12, "gross_annual": 42000, "pot_now": 25000, "retire_age": 68}'`

```json
{ "tax_year": 2026, "currency": "GBP", "estimate": true,
  "report": { "pension_age_months": 816, "pension_year": 2059, "pension_month": 6,
    "years_at_pension_age": 45, "years_counted": 35, "qualifies": true, "share_of_full": 1.0,
    "state_pension_weekly": 241.3, "state_pension_monthly": 1045.63, "state_pension_yearly": 12547.6,
    "weekly_per_year": 6.89, "contribution_yearly": 2860.8, "pot_real": 163541.59,
    "tax_free_lump_sum": 40885.4, "pot_income_monthly": 545.14 } }
```

Estimate from the 2026 table (tax year 2026 to 2027). Limits: the estimate from years does not
know a starting amount from before April 2016 or contracted-out years, so a person who worked
before then should pass `forecast_weekly` from gov.uk/check-state-pension. The State Pension
age for people born from April 1977 is the law as it stands and is under review.
`pot_income_monthly` is 4 percent of the real pot per year, before tax.

### health

USA only (`--country us`). A year of health insurance costs from the plan's own numbers, with the
legal limits of the tax year. With `--country at` it returns an error whose hint points to
`salary`, because Austrian health insurance is part of the social insurance taken from pay.

| Field | Meaning | Default |
|---|---|---|
| `coverage` | `"SelfOnly"` or `"Family"` | `"SelfOnly"` |
| `premium_monthly` | Your share of the premium per month | 0 |
| `premium_pretax` | The premium is taken from pay before tax | false |
| `deductible` | What you pay in a year before the plan pays | 0 |
| `coinsurance` | Your share of each bill after the deductible, 0 to 1 | 0 |
| `out_of_pocket_max` | The most you pay for covered care in a year | 0 (then the legal Marketplace limit of the year is used) |
| `expected_care` | Covered medical bills expected in a year | 0 |
| `hsa_eligible_stated` | The plan's documents say it is HSA-eligible; overrides the threshold check | false |
| `hsa_own` | Your HSA contribution per year; limited to the legal maximum | 0 |
| `hsa_employer` | Employer HSA contribution per year; counts toward the limit | 0 |
| `hsa_via_payroll` | Your HSA contribution goes through payroll (also saves FICA) | false |
| `age` | Age at the end of the year; from 55 the HSA limit is 1,000 higher | 0 |
| `gross_annual`, `filing_status`, `k401_traditional` | As in `salary`; used for the tax saved | 0, `"Single"`, 0 |

`moneycraft-cli plan health --country us --year 2026 --json '{"premium_monthly": 150, "premium_pretax": true, "deductible": 2000, "coinsurance": 0.2, "out_of_pocket_max": 6000, "expected_care": 3000, "hsa_own": 1500, "hsa_via_payroll": true, "age": 35, "gross_annual": 85000}'`

```json
{ "tax_year": 2026, "currency": "USD", "estimate": true,
  "report": { "premium_annual": 1800.0, "expected_out_of_pocket": 2200.0, "typical_year": 4000.0,
    "worst_year": 7800.0, "typical_monthly": 333.33, "hsa_eligible": true, "hsa_limit": 4400.0,
    "hsa_counted": 1500.0, "tax_saved": 978.45, "typical_year_after_tax": 3021.55,
    "legal_out_of_pocket_max": 10600.0, "hdhp_min_deductible": 1700.0,
    "hdhp_max_out_of_pocket": 8500.0 } }
```

`worst_year` is the premiums plus the out-of-pocket maximum. A plan counts for an HSA when its
deductible and maximum pass the two HDHP thresholds of the year, or when `hsa_eligible_stated`
is true; otherwise no HSA contribution is counted. Not calculated: copays, care outside the
network, premium tax credits, Medicare, Medicaid, dental and vision plans, state rules.

### student_loan

USA only (`--country us`). What four federal repayment plans cost for one balance, and the
student loan interest deduction. With `--country at` the result is an error whose hint points to
`debt`.

| Field | Meaning | Default |
|---|---|---|
| `balance` | What is owed today on federal Direct Loans | 0 |
| `rate` | Yearly interest rate, `0.0652` for 6.52 % | 0 (then the newest undergraduate rate is used and `rate_assumed` is true) |
| `agi` | Adjusted gross income of the year, with the spouse's on a joint return | 0 |
| `filing_status` | `"Single"`, `"MarriedJoint"` or `"HeadOfHousehold"` | `"Single"` |
| `dependents` | Dependents on the tax return; RAP takes 50 a month off per dependent | 0 |
| `family_size` | People in the household, for IBR | 0 (then the borrower, a spouse on a joint return, and the dependents) |
| `new_loan_from_july_2026` | Any loan was first disbursed on or after July 1, 2026: only the Tiered Standard Plan and RAP are open | false |
| `borrowed_before_july_2014` | The first loan is from before July 1, 2014: IBR takes 15 % for 25 years instead of 10 % for 20 | false |
| `income_growth` | Expected yearly rise of the income, `0.03` for 3 % | 0 |

The report lists four plans (`Standard`, `TieredStandard`, `Rap`, `Ibr`), each with `available`,
`monthly_first`, `monthly_last`, `months`, `total_paid`, `total_interest`, `forgiven`,
`interest_waived` and `principal_matched` (RAP), `first_year_interest`, `deduction` and
`tax_saved`. It also gives `lowest_total` and `lowest_payment` among the open plans,
`tiered_years`, `ibr_protected_income`, `federal_rates`, `deduction_max` and
`deduction_phase_out`.

`moneycraft-cli plan student_loan --country us --year 2026 --json '{"balance": 30000, "rate": 0.0652, "agi": 55000}'`

| Plan | `monthly_first` | `months` | `total_paid` | `total_interest` | `forgiven` |
|---|---|---|---|---|---|
| `Standard` | 340.95 | 120 | 40913.92 | 10913.92 | 0 |
| `TieredStandard` (15 years) | 261.66 | 180 | 47099.19 | 17099.19 | 0 |
| `Rap` | 229.17 | 230 | 52538.81 | 22538.81 | 0 |
| `Ibr` | 258.83 | 184 | 47460.54 | 17460.54 | 0 |

`lowest_total` is `Standard`, `lowest_payment` is `Rap`. On the Standard plan the first year's
interest is 1891.02, all of it deductible at this income, which saves 226.92 of federal income tax.

Not calculated: parent PLUS and consolidation loans, the PAYE and ICR plans, Graduated and
Extended plans, Public Service Loan Forgiveness, deferment, forbearance, default, private loans,
tax on a forgiven balance, and the higher poverty guidelines of Alaska and Hawaii. The income
bands of RAP and the poverty guideline are held at their 2026 values for every later year.

### support

Public support a household could claim, from a few answers. Three countries:

- `--country at`, years 2026 and 2027: 15 entries, among them the Ausgleichszulage, the
  pension bonus, the prescription fee exemption and cap, the ORF fee exemption with the
  social tariff for electricity, Pflegegeld, and for Vienna the Mindestsicherung, the
  Kulturpass and the Mobilpass. City entries are for Vienna only.
- `--country uk`, year 2026 (tax year 2026 to 2027): 20 entries on the rules of England,
  with the Scottish replacements named: Pension Credit, Universal Credit, New Style
  Jobseeker's Allowance, Council Tax discounts, Warm Home Discount, Winter Fuel and Cold
  Weather Payment, free TV licence, prescriptions, NHS Low Income Scheme, bus pass,
  Attendance Allowance, PIP, Carer's Allowance, Marriage Allowance, Healthy Start, Blue
  Badge, help from the council in a crisis.
- `--country us`, years 2026 and 2027 (figures of 2026): 17 entries, federal programs and
  the federal frame only: SSI, Medicare Savings Programs, Extra Help, SNAP, LIHEAP,
  Weatherization, Lifeline, EITC, the deduction and the credit for people aged 65 or over,
  unemployment insurance, Marketplace cover and COBRA after a job loss, SSDI, Medicaid for
  long-term care, food programs from 60, the Eldercare Locator.

| Field | Type | Meaning |
|---|---|---|
| `age` | integer | Age (default 40) |
| `net_income` | number | Household net income per month; for a pension the monthly pension before tax plus other net income |
| `adults` | integer | Adults in the household, at least 1 |
| `children` | integer | Children: under 14 in Austria, children who live with you elsewhere |
| `vienna` | boolean | Main residence in Vienna |
| `pensioner` | boolean | Draws a pension (UK: a State Pension; USA: has Medicare) |
| `contribution_years` | integer | Years with contributions from work, for the pension bonus |
| `jobless` | boolean | Out of work (Austria: draws unemployment benefit or Notstandshilfe) |
| `care_need` | boolean | Someone needs care for more than 65 hours a month |
| `disability` | boolean | Austria: degree of disability of at least 50 %. Elsewhere: a long-term condition or disability |
| `scotland` | boolean | United Kingdom: lives in Scotland |
| `savings` | number | United Kingdom and USA: money, savings and investments of the household |
| `carer` | boolean | United Kingdom: cares for someone at least 35 hours a week |

`moneycraft-cli plan support --country at --year 2026 --json '{"age": 70, "net_income": 1100, "vienna": true, "pensioner": true}'`

```json
{ "tax_year": 2026, "currency": "EUR", "estimate": true,
  "report": { "likely": 9, "check": 2, "entries": [
    { "key": "ausgleichszulage", "fit": "likely", "income_limit": 1308.39, "amount": 208.39,
      "little_known": false, "vienna_only": false, "group": "income", "figures_year": 2026,
      "name": "Ausgleichszulage (top-up to a low pension)", "gives": "...", "how": "...",
      "source": { "label": "oesterreich.gv.at: Ausgleichszulage", "url": "https://..." } },
    { "key": "kulturpass", "fit": "likely", "income_limit": 1827.0, "amount": null,
      "little_known": true, "vienna_only": true, "group": "culture", "figures_year": 2026 } ] } }
```

`fit` is `likely` (the conditions that can be checked from the answers look met), `check`
(possible, depends on something the answers do not show) or `no`. Entries come likely first.
`amount` is per month or per year as the entry's `gives` text says. The list decides nothing:
the office named in each entry does. Limits: an entry with `figures_year` 2026 under
`--year 2027` uses figures read for 2026 only; the comparison uses one income figure, while
each office has its own rules for what counts as income; city entries are for Vienna only,
other cities and the other Laender have support of their own that is not listed. United
Kingdom: the Universal Credit amount takes the income as take-home pay and leaves out help
with rent; at age 66 State Pension age depends on the date of birth, so entries tied to it
come as "check" unless a State Pension is drawn; Wales and Northern Ireland are not worked
out, and free prescriptions in Scotland could not be confirmed from an official page. USA:
state limits and amounts are not worked out; "low income" for the state-run entries (SNAP,
LIHEAP, Weatherization) is a yardstick of this app (a federal test met, or income below the
EITC limit for the household), not a rule of those programs. Every figure is in
`docs/SOCIAL_SOURCES_AT_SUPPORT.md`, `docs/SOCIAL_SOURCES_UK.md`, `docs/PENSION_SOURCES_UK.md`
or `docs/SOCIAL_SOURCES_US.md` with its page and quote; those files were written from
official pages and have not been checked by a second reader.

### job_loss

Losing a job: what the unemployment insurance pays, for how long, what follows, how long the
cash lasts, and the steps to take with their deadlines. `--country at` (2026, 2027), `uk`
(2026) and `us` (2026, 2027).

| Field | Type | Meaning |
|---|---|---|
| `gross_monthly` | number | Pay before tax per month; Austria: the salary paid 14 times a year |
| `net_monthly` | number | Take-home pay per month, for the comparison; Austria works it out itself |
| `age` | integer | Age (default 40) |
| `years_worked` | number | Years of insured work; United Kingdom: years with the last employer (default 5) |
| `adults`, `children` | integer | Household; children bring family supplements (Austria), child amounts (UK), the dependents allowance (Massachusetts) |
| `quit` | boolean | You gave notice yourself or lost the job through your own fault |
| `monthly_costs`, `cash` | number | What the household spends per month, and the cash that can be used |
| `us_state` | string | USA: `CA`, `NY`, `TX`, `FL` or `MA`; another state gives no estimate without the next field |
| `own_weekly_benefit` | number | USA: the weekly benefit your state's calculator shows |

`moneycraft-cli plan job_loss --country at --year 2026 --json '{"gross_monthly": 3500, "age": 45, "years_worked": 12, "children": 1, "monthly_costs": 2400, "cash": 6000}'`

```json
{ "tax_year": 2026, "currency": "EUR", "estimate": true,
  "report": { "qualifies": true, "benefit_unit": 53.75, "benefit_monthly": 1634.77,
    "weeks": [39, 39], "wait_weeks": 0.0, "after_monthly": 1506.35, "lump_sum": null,
    "net_before_monthly": 2918.66, "replacement_rate": 0.56, "shortfall_monthly": 765.23,
    "months_covered": 7.8,
    "steps": [ { "key": "at_day_one", "text": "Report to the AMS on the first day without work at the latest, ..." } ] } }
```

- Austria: Arbeitslosengeld as 55 % of the daily net income (worked out from the gross pay
  with the tax table of the year), raised for a low benefit towards the Ausgleichszulage
  standard within 60 % (80 % with children) of the daily net income, plus 0.97 a day per
  child; 20, 30, 39 or 52 weeks by age and years; 4 weeks without money after quitting;
  then Notstandshilfe at 92 % or 95 %. `benefit_unit` is per day.
- United Kingdom: the higher of New Style Jobseeker's Allowance (182 days, needs two years
  as an employee) and Universal Credit without help with rent; statutory redundancy pay as
  `lump_sum`, counted with the cash. At age 45 with 10 years with the employer and
  3,500 a month: benefit 424.90 a month, redundancy pay 9,012. `benefit_unit` is per week.
- USA: five example states from the federal comparison table of July 2026. California,
  Texas and Massachusetts have a formula (high-quarter wages divided by 26, 25 and 26,
  within the state's range); New York and Florida have the range only. Texas at 5,000 a
  month: 600 a week for 10 to 26 weeks. `benefit_unit` is per week.

`months_covered` counts the wait, the benefit for its longest duration and what follows;
`null` means the income covers the costs to the end. Limits: the offices work from their own
record of past pay (Austria: the months before the last 12), which this estimate does not
have; the Austrian highest assessment basis of 2026 is used for 2027 too; UK redundancy pay
takes the years as full years up to today; other US states and benefit extensions are not
worked out. Sources: `docs/SOCIAL_SOURCES_AT_WORK.md`, `docs/SOCIAL_SOURCES_UK.md` sections
1 to 3, `docs/SOCIAL_SOURCES_US.md` sections 1 to 5; not checked by a second reader.

### sickness

A long illness: who pays in which order, for how long and about how much, what follows, and
the steps to take. `--country at` (2026, 2027), `uk` (2026) and `us` (2026, 2027).

| Field | Type | Meaning |
|---|---|---|
| `gross_monthly` | number | Pay before tax per month; Austria: the salary paid 14 times a year |
| `net_monthly` | number | Take-home pay per month, for the comparison; Austria works it out itself |
| `age` | integer | Age (default 40) |
| `years_with_employer` | number | Austria: sets the weeks of full pay (default 5) |
| `years_insured` | number | Years of insured work in all (default 15) |
| `adults` | integer | Household; a couple has other Universal Credit and SSI amounts |
| `monthly_costs`, `cash` | number | What the household spends per month, and the cash that can be used |

`moneycraft-cli plan sickness --country at --year 2026 --json '{"gross_monthly": 3500, "age": 45, "years_with_employer": 6, "years_insured": 20, "monthly_costs": 2400, "cash": 6000}'`

```json
{ "tax_year": 2026, "currency": "EUR", "estimate": true,
  "report": { "net_before_monthly": 2918.66,
    "stages": [
      { "key": "at_full_pay", "label": "Full pay from the employer", "weeks": 8.0, "monthly": 2918.66 },
      { "key": "at_half_pay", "label": "Half pay from the employer plus half Krankengeld", "weeks": 4.0, "monthly": 2730.22 },
      { "key": "at_krankengeld", "label": "Krankengeld from the health insurance", "weeks": 52.0, "monthly": 2169.72 },
      { "key": "at_after", "label": "Rehabilitationsgeld, Umschulungsgeld or invalidity pension", "weeks": null, "monthly": null } ],
    "waiting_months_needed": 60, "waiting_met": true, "months_covered": 16.1,
    "steps": [ { "key": "at_sick_note", "text": "Tell your employer at once and see a doctor; ..." } ] } }
```

- Austria: full pay for 6, 8, 10 or 12 weeks by years of service, 4 weeks of half pay with
  half Krankengeld, then Krankengeld for 26 weeks (52 with half a year of insurance). What
  follows has no amount. `waiting_months_needed` is the waiting period for the invalidity
  pension at this age.
- United Kingdom: Statutory Sick Pay for 28 weeks (123.25 a week or 80 % of pay), 13 weeks of
  assessment, then the higher of New Style ESA in the support group and Universal Credit
  with the health element of 217.26. With 3,000 a month: 534.08, 424.90, 642.16 a month.
- USA: three lines. The employer's plan or a state program and Social Security Disability
  Insurance have no amount; Supplemental Security Income (994 in 2026, 1,029 in 2027, a
  couple 1,491 and 1,544) is shown when `cash` is within 2,000 (3,000 for a couple).

A stage with `"weeks": null` has no fixed end; `"monthly": null` means the amount depends on
the person's record. `months_covered` counts such a stage as no income. Limits: Austrian
Krankengeld is taken as 60 % of the monthly pay up to the contribution ceiling, raised by a
sixth, after wage tax; the page read does not name a ceiling, the general one of the year is
used; the days at 50 % are not modelled. The 52 weeks are counted from the end of the half
pay. UK contracts with better sick pay, the ESA work-related activity group (365 days) and
the higher health element of 429.80 are in the steps, not in the amounts. Sources:
`docs/SOCIAL_SOURCES_AT_WORK.md` sections 5 and 6, `docs/SOCIAL_SOURCES_UK.md` sections 4, 5
and 7, `docs/SOCIAL_SOURCES_US.md` sections 6 to 8; not checked by a second reader.

### pension_extras

Pension rules beside the main estimate: what can raise a state pension, start it earlier or
top up a low one. `--country at` (2026, 2027) and `uk` (2026). The USA gets a hint, not a list.

| Field | Type | Meaning |
|---|---|---|
| `age` | integer | Age today (default 45) |
| `pension_monthly` | number | The state pension you expect per month, before tax; Austria: one of the 14 payments |
| `other_income_monthly` | number | Other net income per month in retirement |
| `couple` | boolean | Living with a spouse or registered partner |
| `children` | integer | Children you mainly raised |
| `insured_years`, `heavy_work_years`, `months_before_20` | number | Austria: insured years so far, heavy-work years in the last 20, months worked before 20 |
| `qualifying_years`, `savings`, `defer_years` | number | United Kingdom: qualifying years at State Pension age, savings, years of putting the pension off |

`moneycraft-cli plan pension_extras --country at --year 2026 --json '{"age": 58, "pension_monthly": 1100, "insured_years": 38, "heavy_work_years": 12, "months_before_20": 30, "children": 2}'`

```json
{ "tax_year": 2026, "currency": "EUR", "estimate": true,
  "report": { "figures_year": 2026, "options": [
    { "key": "at_ausgleichszulage", "fit": "likely", "amount_monthly": 208.39, "cost": null, "payback_years": null,
      "name": "Ausgleichszulage (top-up of a low pension)", "text": "...", "source": { "label": "...", "url": "..." } },
    { "key": "at_schwerarbeit", "fit": "check", "amount_monthly": null },
    { "key": "at_fruehstarter", "fit": "likely", "amount_monthly": 36.6 },
    { "key": "at_kindererziehung", "fit": "likely", "amount_monthly": 301.24 } ] } }
```

`fit` is `likely`, `check` or `no`, as in `support`. Austria has seven options:
Ausgleichszulage, Schwerarbeitspension, Langzeitversichertenpension, Fruehstarterbonus,
Kindererziehungszeiten, Pensionssplitting, Teilpension. The United Kingdom has four: Pension
Credit, voluntary contributions for missing years (with `cost` and `payback_years`),
National Insurance credits, and deferring. With `{"age": 60, "pension_monthly": 780,
"qualifying_years": 27, "savings": 12000, "defer_years": 1}`: Pension Credit 234.00 a month;
six missing years cost 5,740.80 for 179.25 a month, paid back after 2.7 years; one year of
deferral gives up 9,360.00 for 45.07 a month, paid back after 17.3 years.

Limits: the early pensions are judged from the insured years reached by 60 or 62, counting
every year from today as insured; unemployment years and the birth-year rule for women are
in the text, not in the test. The child-raising figure is the most (four years per child at
the 2026 value). The Pensionsbonus is in topic `support`. Savings Credit, the additions to
Pension Credit and the contracted-out deduction are not worked out. Sources:
`docs/SOCIAL_SOURCES_AT_SUPPORT.md` section 1, `docs/SOCIAL_SOURCES_AT_WORK.md` section 7,
`docs/PENSION_SOURCES_UK.md` sections 1, 3, 4 and 5; not checked by a second reader.

### work

Work in change: what a pay cut does to the plan, what a retraining costs against the cash at
hand, what a basic income would change, and links to published occupation outlooks. All
three countries, 2026 and 2027. No forecast figures and no verdict on a job.

| Field | Type | Meaning |
|---|---|---|
| `net_monthly`, `monthly_costs`, `cash` | number | Take-home pay, household costs, cash that can be used |
| `pay_drop` | number | Share of the pay that falls away, 0 to 1 (default 0.2) |
| `basic_income_monthly` | number | A basic income per month, if one were paid |
| `course_cost` | number | Cost of a course or degree in all |
| `months_training` | integer | Months of training without pay (default 6) |
| `training_support_monthly` | number | Support per month you expect; 0 uses the published Austrian minimum where one is known |

`moneycraft-cli plan work --country at --year 2027 --json '{"net_monthly": 3000, "monthly_costs": 2600, "cash": 6000, "pay_drop": 0.2, "course_cost": 2000, "months_training": 6}'`

```json
{ "tax_year": 2027, "currency": "EUR", "estimate": true,
  "report": { "income_after_cut": 2400.0, "shortfall_after_cut": 200.0, "months_covered": 30.0,
    "cut_without_gap": 0.133, "training_support_used": 1304.88, "support_is_minimum": true,
    "training_cash_needed": 9770.75, "training_cash_left": -3770.75,
    "steps": [ { "key": "at_wbz_what", "text": "Weiterbildungszeit replaced the Bildungskarenz on 1 January 2026: ..." } ],
    "outlook": [ { "key": "...", "title": "...", "publisher": "...", "date": "...", "url": "..." } ],
    "training": [] } }
```

The one published figure in the sums is the Austrian minimum of the Weiterbildungsbeihilfe,
42.90 a day in 2027; no value for 2026 was found, so 2026 counts no support unless you give
one. `outlook` and `training` are links from `docs/WORK_SOURCES.md`, each with the date
printed on the page. Sources: `docs/SOCIAL_SOURCES_AT_WORK.md` section 3,
`docs/WORK_SOURCES.md`; not checked by a second reader.

### rules

No input. Prints the whole rule table of one country and year, with its sources.
Example: `moneycraft-cli plan rules --country at`

```json
{ "country": "AT", "currency": "EUR", "tax_year": 2027, "estimate": true,
  "report": { "year": 2027, "brackets": [ { "over": 0.0, "rate": 0.0 }, { "over": 13846.0, "rate": 0.2 } ],
    "geringfuegigkeitsgrenze": 551.1, "hoechstbeitragsgrundlage": 7410.0, "regelpensionsalter": 65 },
  "sources": [ { "label": "...", "url": "..." } ] }
```

The quote and URL behind every figure are in `docs/TAX_SOURCES_AT.md` and
`docs/TAX_SOURCES_US.md`.

### Errors

A problem never crashes the planner. It returns `success: false` with an `error` and a `hint`;
a wrong input shape gets an example input.
Example: `moneycraft-cli plan salary --country at --json '{"gross_monthly": "a lot"}'`

```json
{ "error": "The input does not fit this topic: invalid type: string \"a lot\", expected f64.",
  "hint": "Example input: {\"gross_monthly\": 3500}", "success": false }
```

| Case | `error` | `hint` |
|---|---|---|
| No country for salary, retirement, rules | `This topic needs a country.` | `Add country "at" (Austria), "us" (USA) or "uk" (United Kingdom).` |
| `--year 2020` | `No rule table for tax year 2020.` | `Available years: [2026, 2027]. Leave year out for 2027.` |
| `plan pension` | `Unknown planner topic 'pension'.` | Lists the topics |
| `plan health --country at` | `The health topic covers the USA only.` | Points to `salary` with country `at` |
| `--json 'not json'` | `--json is not valid JSON: ...` | An example `--json` value |

## 5. Safety

**Paper trading only.** No command and no tool sends a real order or moves real money.

- `place-order` / `finance_place_order` always return `success: false` with
  "Live order routing is not implemented - MoneyCraft is paper-trading only."
- `broker-place` / `finance_broker_place` know one venue, `paper`. Any other venue is refused
  ("not compiled into this binary"). `brokers` reports `live_armed: false` and the limits: at
  most 5x leverage and 25000 notional per order.
- `--dry-run` (MCP: `dry_run: true`) checks an order against the venue limits and stops there.
  The answer has `status: "DRY_RUN"` and the note "Validated against venue limits. Nothing was
  sent or booked." The price used is a built-in reference price, not a market quote.
- `paper-account`, `paper-open`, `paper-close` and `paper-reset` are stateless demo calls. The
  account and its positions are fixed values in the code; nothing is stored between calls.

**Demo and fixed data.** Do not read these as market facts: `backtest` returns the same fixed
figures for every strategy (only scaled to the capital), `ai` returns fixed templates and
executes nothing, `news` and `derivatives` come from built-in generators, and `fx` uses built-in
indicative rates (its answer says "not a tradable quote"). The `synthetic` data source is a
price model, not real prices.

**Network access.** Most commands work offline. These reach the network:

| Command / tool | Contacts | When |
|---|---|---|
| `ticker`, `compare` | Binance, Yahoo Finance, Hyperliquid or the ECB | Only with `--source binance`, `yahoo`, `hyperliquid` or `ecb`. The default `synthetic` is offline |
| `ledger-valuation` | The chosen price source, default Yahoo | Use `--source synthetic` to stay offline |
| `portfolio` | Yahoo (fixed) | Always |
| `stripe-sync`, `stripe-subscriptions`, `stripe-reconcile` | The Stripe API | Only without `--fixtures`, and only when a key is set. With `--fixtures` they read recorded JSON files |

If a price source cannot be reached, the feed falls back to the price model and says so:
`is_live` is false and `status_note` names the fallback. Quotes from Yahoo are delayed. The
Stripe functions only read; the status output says write operations are not implemented. The
planner reads no clock, file or network. The MCP server itself uses stdin and stdout only;
`main.rs` opens no socket (the port 14117 in the status output is only reported there).

**Files written.** Ledger commands create and write the default ledger file described above
(the current directory if a ledger is already there, otherwise the app data folder), or the
file given with `--db`. Stripe commands write only to the file given with
`--db`.

**Environment variables.** All `env::var` reads in the code:

| Variable | Read by | Purpose |
|---|---|---|
| `STRIPE_SECRET_KEY` | CLI and MCP (`moneycraft-core`) | Enables the live Stripe path. `stripe-status` reports only whether it is set and whether it is a test or live key |
| `STRIPE_API_BASE` | CLI and MCP (`moneycraft-core`) | Replaces the default `https://api.stripe.com` |
| `MONEYCRAFT_DB` | Desktop app only (`moneycraft-ui`) | Path of the app's database file; default `%LOCALAPPDATA%\moneycraft\moneycraft.db` |
| `MONEYCRAFT_PSEUDO` | Desktop app only (`moneycraft-ui`) | Value `1` adds the pseudo-locales (test languages) to the language picker |
| `LOCALAPPDATA` | Desktop app only (`moneycraft-ui`) | Base folder for the app's data (`%LOCALAPPDATA%\moneycraft`) |
| `XDG_CONFIG_HOME` | Desktop app only (`moneycraft-ui`) | Used by the welcome screen when `LOCALAPPDATA` is not set |

`CARGO_MANIFEST_DIR` and `OUT_DIR` are read only by a build script. The CLI and the MCP server
read no variable for market data; the data sources used here need no key.
