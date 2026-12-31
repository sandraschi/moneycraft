# MoneyCraft - User Guide & Reference Manual

**MoneyCraft Local-First Financial Intelligence & Quantitative Terminal**  
**Version**: `0.7.0` • **Control Port**: `14117` • **Safety**: Pure Safe Rust (`0 unsafe` in workspace) • **Trading Posture**: Paper-only (`live_armed: false`)

---

## Get Started

MoneyCraft is an offline-first, pure-Rust quantitative finance workstation, time-series terminal, and personal portfolio ledger built with `egui 0.37` and backed by `DatabaseCraft` SQLite B-Trees. It combines institutional-style market analysis (global indices, G10 forex crosses, multi-asset normalized comparison, 1720-2026 historical panic archives, Monte Carlo backtesting, and EVM honeypot bytecode auditing) with beginner-friendly personal finance tools (inflation erosion simulator for Girokonto/Festgeld/Bausparer and a local FIFO portfolio ledger with Austrian KESt estimation).

**MoneyCraft cannot move real money.** `PlaceOrder` (`finance_place_order`) always refuses; only the `paper` broker venue is compiled (`finance_brokers`), and all live feeds are read-only.

Since 2026-12-29 MoneyCraft also has a **Planner** for personal finance in Austria and the USA (separate modes, tax years 2026 and 2027). Since 2026-12-31 the United Kingdom is a third mode (GBP, tax year 2026 to 2027 only): pay after income tax and National Insurance, and the new State Pension with a workplace pension pot. It has no Health and no Student loans tab, uses the income tax of England, Wales and Northern Ireland, or Scottish income tax when you tick "I live in Scotland", and for a National Insurance record that starts before April 2016 you type in the weekly amount from your official forecast. It is the screen the app starts on. Planner results are estimates from the published rules, not tax advice.

### Planner first (5 steps)

1. **Open the Planner**: it is the first desk in the DESKS bar, and the "Plan my finances" card on the welcome screen. Choose **Austria (EUR)**, **USA (USD)** or **United Kingdom (GBP)** and the tax year at the top. The welcome card asks for the country and opens the Planner for it. Each country keeps its own numbers. On the Overview, the guide "Make this plan yours" leads through three steps (your pay, your month, your cushion and debts); a step is ticked when its numbers differ from the worked example, and "Hide this guide" puts it away for good. While the Planner is open, the market ribbon, the news wire, the command bar and the index list are hidden; the language picker is at the right of the menu bar.
2. **Income**: enter your gross pay. Austria shows the three kinds of payslip (regular month, 13th and 14th salary); the USA shows federal income tax, Social Security and Medicare. "Use this net income in the budget" carries the result over.
3. **Budget and Safety**: replace the example numbers with your own. Safety holds the emergency fund and the debt list with two payoff orders, and below them **If you lose your job**: what the unemployment insurance of your country pays per month and for how long, what follows it, how long your cash lasts, and the steps to take in order with their deadlines. It takes your pay from the Income tab and your costs and cash from the emergency fund. In the USA enter your state (CA, NY, TX, FL and MA have figures) or the weekly benefit your state's calculator shows. Below that, **If you fall ill for a long time** lists who pays in which order (employer, health insurance or sick pay, then rehabilitation, pension or disability benefit), for how many weeks and about how much per month, with the steps and deadlines; where the amount depends on your insurance record it says so instead of guessing. The last card, **Work in change**, shows what a pay cut does to your plan, what a retraining would cost against your cash, and what a basic income would change; it links to the published occupation outlooks and makes no forecast of its own.
   **Health (USA only)**: enter your plan's premium, deductible, coinsurance and out-of-pocket maximum. The tab shows a typical year, the worst year, the HSA limit and the tax a pre-tax premium and an HSA save. In Austria health insurance is part of the social insurance on the Income tab, so the tab is not shown.
   **Student loans (USA only)**: enter what you owe on federal student loans and the interest rate. The tab compares four repayment plans (Standard, Tiered Standard, RAP, IBR) by payment now, years, total paid and interest, marks the plans that are closed to you, and shows the student loan interest deduction. Income and filing status come from the Income tab.
4. **Net worth, Goals, Savings, Retirement**: each tab shows the result after tax and inflation where that applies, and the Retirement tab lists the official sources for the year.
5. **Overview**: six tiles and a short list of what to do next. The plan is saved in `%LOCALAPPDATA%\moneycraft\planner.json` on this computer only.

Money basics for each country, with worked examples: `docs/MONEY_BASICS_AT.md` and `docs/MONEY_BASICS_US.md`; in the app under Help > Getting Started > Money Basics.

### Get Started (5-Step First-Run Tour)

1. **Launch & Inspect Personal Wealth**: Run `cargo run -p moneycraft-app` (or `moneycraft`). MoneyCraft opens in **Personal Wealth** with pre-populated Euro cashflow defaults (Girokonto, Festgeld, Bausparer, and 3.8% inflation) so you immediately see nominal vs. real purchasing power.
2. **Switch to the Time-Series Terminal**: Click **Terminal** in the top quick-accelerator bar (or `View -> Chart Canvas`). Pick a global index (`DJIA`, `SPX`, `DAX`, `KOSPI`) or any Yahoo symbol, toggle `Candlestick` / `Heikin-Ashi` / `Mountain Area`, and enable `SMA 20`, `EMA 50`, `BBands`, `Vol`, `RSI`, or `Panics`.
3. **Compare Assets on a Zero Baseline**: Open **Multi-Comparison** to overlay normalized `%` returns (`(P_t - P_0) / P_0 * 100`) across disparate scales (e.g., `DJIA` vs `KOSPI` vs `EUR/USD`).
4. **Book Real Holdings or Run Paper Trades**: Use **Portfolio Ledger** (backed by `moneycraft-ledger.db`) for real stocks, ETFs, bonds, and cash with FIFO cost basis, or **Fantasy Trading** for risk-free `1x-50x` leveraged paper simulations.
5. **Open the AI Chat Dock & Help Center**: Press `Ctrl+J` to toggle the offline **AI Chat Dock** for instant local queries, or `Ctrl+K` / `Ctrl+Shift+P` for the **Command Palette**.

---

## Functions

MoneyCraft is structured as a 6-crate Rust workspace plus a WebAssembly build (`apps/moneycraft-web`):

| Crate | Responsibility |
|---|---|
| `moneycraft-core` | Headless `Command::dispatch` bus, personal wealth projection engine, `ledger` FIFO SQLite module, `history` (19 panics & sovereign instruments), `i18n` (7 locales), and embedded `skills` + `HELP.md`. |
| `moneycraft-feed` | Market data connectors (`yahoo`, `binance`, `hyperliquid`, `ecb`, `synthetic`), technical indicators (`SMA`, `EMA`, `Bollinger`, `RSI`), FX cross math, and sandbox EVM bytecode auditor. |
| `moneycraft-broker` | `Broker` trait (`PaperBroker` only by default), risk/leverage limit validation, and `dry_run` order verification. |
| `moneycraft-mcp` | Dual-mode binary (`moneycraft-cli`): human CLI subcommands and MCP `2026-07-28` `stdio` server (33 tools + `resources/list` / `resources/read` + `prompts/list`). |
| `moneycraft-ui` | Shared `egui 0.37` terminal UI, universal 8-menu bar with `switch_on_hover`, `Ctrl+J` AI Chat Dock, and `tofu_guard`. |
| `moneycraft-app` | Native desktop runner (`moneycraft`) with `--smoke` headless verification. |

### Key Capabilities
- **Planner (Austria, USA and United Kingdom)**: net pay, budget against the 50/30/20 guide, emergency fund, debt payoff (highest interest first or smallest balance first), net worth, savings goals, long-term saving after tax and inflation, and a retirement estimate (Austria: pension account and Abfertigung neu; USA: 401(k), IRA and Social Security). The sums live in `moneycraft-core` (`planner`), so the window, `moneycraft-cli plan` and the MCP tool `finance_plan` give the same numbers. Every tax figure is listed with its source in `docs/TAX_SOURCES_AT.md` and `docs/TAX_SOURCES_US.md`.
- **Skins, languages and the welcome screen**: 11 skins with light and dark partners (View > Skin), Ctrl + mouse wheel zoom, seven languages (the six translations are machine-made and unreviewed), and a welcome screen with three starts and three readiness checks (Help > Welcome Screen...).
- **Personal Wealth & Inflation Simulator**: Models monthly net income, living costs, Girokonto (`0%`), Festgeld (`3.0%` 3-year), and Bausparvertrag (`1.5%`) against macro inflation, computing net real yield and the Rule of 72 purchasing-power halving horizon.
- **Time-Series Terminal & 19 Historic Panics (1720-2022)**: 10 global indices, 15 quick stocks + custom Yahoo tickers, G10 forex (`FROM`/`TO` across 20 majors), and deep-archive series (`EIC`, `UK_CONSOLS`, `SOUTH_SEA`) with interactive crisis annotations.
- **Sovereign Portfolio Ledger (`moneycraft-ledger.db`)**: Local SQLite FIFO lot accounting, multi-currency totals, broker/bank CSV import (German/English headers, `;`/`,` delimiters, UTF-8/`cp1252`), and Austrian KESt (`27.5%`) realized-gain estimates.
- **Monte Carlo Backtester & EVM Honeypot Auditor**: 10,000-path strategy simulation (Sharpe, max drawdown, win rate) and local EVM bytecode inspection for transfer-tax traps, blacklists, and unrenounced mint privileges.
- **Fleet-Standard i18n**: Zero-disk-I/O compile-time localization across `EN`, `DE`, `FR`, `ES`, `JA`, `KO`, and `ZH`.

---

## Usage (GUI, CLI & MCP)

### In the window

The desktop program is `moneycraft` (crate `moneycraft-app`).
- **Launch**: `cargo run -p moneycraft-app`
- **Headless Smoke Gate**: `cargo run -p moneycraft-app -- --smoke` (verifies `Command::Status`, control port `14117`, market feed dispatch, and `tofu_guard` with zero window creation).
- **Menu & Keyboard**: `Ctrl+K` / `Ctrl+Shift+P` (Command Palette), `F1` / `Ctrl+/` (Keyboard Shortcuts), `Ctrl+J` (AI Chat Dock), `Ctrl+,` (Preferences), mouse wheel over chart (pure view zoom without refetching).

- **Start options**: `--workspace NAME` (planner, terminal, wealth, ...), `--country at|us|uk`, `--plan-tab NAME`, `--skin NAME`, `--lang CODE`, `--welcome`, and `--screenshot PATH` to save one picture and exit. `moneycraft --help` lists them. They change one run only; nothing is saved.
- **Support**: Planner > **Support** asks a few things about your household (age, net income per month, adults and children, pension, being out of work, care need, disability, and by country Vienna, Scotland, savings, caring for someone, Medicare) and lists the public support whose published conditions look met: "Likely for you", "Worth checking" and, folded away, what the answers rule out. Each entry says what it gives, who gets it and where to apply, the income limit for your household, an amount where one can be worked out, and links to its official page. Entries few people use carry the mark "Little known", for example the Kulturpass in Vienna (free entry to partner museums). City entries are for Vienna only; other cities and the other Länder have support of their own that is not listed yet. In the United Kingdom the list follows the rules of England for the tax year 2026 to 2027 and names the Scottish replacements (Adult Disability Payment, Carer Support Payment, the winter payments, the bus pass from 60); Wales and Northern Ireland differ in places. In the USA it covers federal programs and the federal frame (SSI, Medicare Savings Programs, Extra Help, SNAP, LIHEAP, Lifeline, tax credits, cover after a job loss); the states set many limits and amounts, and those are not worked out. The list decides nothing; the office named in each entry does. Once you have changed the answers, the plan report gets a Support section.
- **Housing**: Planner > **Housing** asks where you live now and what you are thinking about, takes what your home costs each month (rent or loan, running costs, heating, electricity, internet, insurance, repair reserve) and shows the total per month and year, the share of your net pay and what is left. The warning level is yours to set; no law sets one. The net pay comes from the Budget tab; the Budget's needs are not changed. Below it, **Moving out and sharing** shows the cash a move needs on day one, how many months of saving that is, and a split of rent by room size and bills by head; **Energy offers** compares your contract with up to two offers in the first year and after it, from prices you type. **Buying a home** lists the side costs of a purchase one by one with their official pages, works out the loan and the own funds it needs, and shows the monthly payment, the interest over the term, the payment after a rate rise and the largest loan your take-home pay carries. The reference points (Austrian lending guidance, the US 20 % and conforming-limit marks) are shown as inside or outside, not as a decision. The tab has a bar of sections at the top. **Rent or buy** sets the wealth of a renter and of a buyer side by side for every year, in today's money, with three cases of value growth and the input that moves the result most; it forecasts nothing. **Vienna: public and cooperative** (Austria) holds your answers against the published conditions of the Wiener Wohn-Ticket, each one met, not met or open, and promises nothing; next to it a cooperative flat is costed over the years with the part of the entry contribution that comes back. Other Austrian provinces are not built. **London and England** (United Kingdom) adds Council Tax, leasehold charges, energy at the Ofgem price cap, the Lifetime ISA bonus and shared ownership. **New build and house** shows the cash due at each legal payment stage (Austria), the months with two housing costs and the monthly cost after moving in. **Inherited home** compares living in it, letting it and selling it. No tax on a sale or on rental income is worked out in any of them (`docs/HOUSING_PLAN.md`).
- **Export report**: the Excel workbook has a summary sheet with charts, a coloured sheet per section, a cash flow sheet and a PivotTable of it (`docs/EXPORTS.md`).
- **Export report**: Planner > **Export report** writes the whole plan to `Documents\MoneyCraft\`: as a web page by MoneyCraft itself, and as PDF or Word (WordCraft), Excel workbook (GridCraft) or designed layout (DesignCraft) when those apps are installed. An entry is greyed out when its app is missing. From the command line: `moneycraft --export-plan plan.pdf` (add `--designed` for the DesignCraft layout, `--example` for the worked example). Details and limits: `docs/EXPORTS.md`.

### On the command line

The command line program is `moneycraft-cli`.
```powershell
# Planner: topics budget, emergency, net_worth, goal, debt, savings, salary, retirement, health (USA), student_loan (USA), rules
cargo run -p moneycraft-mcp --bin moneycraft-cli -- plan rules --country at
cargo run -p moneycraft-mcp --bin moneycraft-cli -- plan salary --country at --year 2026 --json '{"gross_monthly": 3500}'
cargo run -p moneycraft-mcp --bin moneycraft-cli -- plan retirement --country us

# Runtime status & ticker universe
cargo run -p moneycraft-mcp --bin moneycraft-cli -- status
cargo run -p moneycraft-mcp --bin moneycraft-cli -- universe
cargo run -p moneycraft-mcp --bin moneycraft-cli -- ticker EUR/USD --source yahoo

# Multi-asset comparison & personal wealth simulation
cargo run -p moneycraft-mcp --bin moneycraft-cli -- compare "DJIA,SPX,KOSPI" --bars 60
cargo run -p moneycraft-mcp --bin moneycraft-cli -- simulate-wealth --income 2500 --inflation 3.8 --years 10

# Sovereign ledger (real holdings) & broker dry-run
cargo run -p moneycraft-mcp --bin moneycraft-cli -- ledger-add SAP.DE --side BUY --quantity 10 --price 228 --venue flatex
cargo run -p moneycraft-mcp --bin moneycraft-cli -- ledger-holdings
cargo run -p moneycraft-mcp --bin moneycraft-cli -- ledger-valuation --source yahoo

# Stripe billing mirror: read only, offline with recorded files or live with STRIPE_SECRET_KEY
cargo run -p moneycraft-mcp --bin moneycraft-cli -- stripe-status
cargo run -p moneycraft-mcp --bin moneycraft-cli -- stripe-sync --db billing.db --fixtures crates/moneycraft-core/tests/fixtures/stripe
cargo run -p moneycraft-mcp --bin moneycraft-cli -- stripe-reconcile --db billing.db --fixtures crates/moneycraft-core/tests/fixtures/stripe
cargo run -p moneycraft-mcp --bin moneycraft-cli -- broker-place --broker paper AAPL --dry-run
```

### For agents (MCP)

The MCP server (protocol `2026-07-28`) is started with `moneycraft-cli --mcp`.
Line-delimited JSON-RPC over `stdio` (diagnostics on `stderr` only):
- **Discovery & Market Tools**: `finance_status`, `finance_universe`, `finance_list_data_sources`, `finance_ticker`, `finance_compare`, `finance_derivatives`, `finance_news`, `finance_historic_panics`, `finance_historic_instruments`, `finance_fx_convert`.
- **Analysis & Sandbox Tools**: `finance_simulate_personal_wealth`, `finance_backtest`, `finance_ai_workflow`, `finance_audit_contract`, `finance_brokers`, `finance_broker_place`, `finance_paper_account`, `finance_paper_open`, `finance_paper_close`, `finance_paper_reset`, `finance_place_order`.
- **Ledger Tools**: `finance_ledger_add`, `finance_ledger_holdings`, `finance_ledger_transactions`, `finance_ledger_import`, `finance_ledger_valuation`, `finance_portfolio`.
- **Stripe Tools** (read only): `finance_stripe_status`, `finance_stripe_sync`, `finance_stripe_subscriptions`, `finance_stripe_reconcile`.
- **Planner Tool**: `finance_plan` with `topic`, `country` (`at`, `us` or `uk`), `year` and `input`. A wrong input is answered with an example of the right one. All tools and commands: `docs/TOOLS.md`.
- **Bundled Skills**: `moneycraft_skill_read` tool plus `resources/list` and `resources/read` (`skill://moneycraft-workflow/SKILL.md`, `skill://moneycraft-ledger/SKILL.md`).

---

## Tips & Tricks

- **Start the Budget From Your Real Net Pay**: on the Planner's Income tab, "Use this net income in the budget" copies the calculated net pay, so the budget does not rest on a guess.
- **Compare Both Debt Orders**: on Safety, switch between highest interest first and smallest balance first and read the interest you will pay. The first costs least; the second clears one debt soonest.
- **Use a Low Return for Near Goals**: for a goal under five years, set the expected return on the Goals tab near the savings rate. Money you need soon does not belong in shares.
- **Set Tax to 0 Inside a 401(k) or IRA**: the Savings tab taxes gains every year, which fits a taxable account. For US retirement accounts set the tax on gains to 0.
- **Zoom the Whole Window**: hold Ctrl and turn the mouse wheel. View > Skin switches the skin; each has a light and a dark partner.
- **Use `finance_universe` First**: Before querying `finance_ticker` or `finance_compare`, call `finance_universe` to see exact supported indices, equities, 20 major currencies, and historic instruments.
- **Dry-Run Broker Orders**: Pass `--dry-run` (CLI) or `"dry_run": true` (`finance_broker_place`) to validate venue limits, leverage caps, and margin math without booking a position.
- **Airplane Mode & Deterministic Testing**: Switch feed source to `synthetic` for zero-latency offline random-walk bars that work without network access.
- **Pure-View Chart Zoom**: Scroll the mouse wheel over the Terminal canvas to zoom into the most recent N bars. It rescales axes and overlays locally with zero network refetch.
- **Fast Local Queries with `Ctrl+J`**: Open the AI Chat Dock (`Ctrl+J`) and click chips (`Status`, `Portfolio`, `Universe`, `Sources`, `Skills`) or type questions to inspect live state and copy CLI/MCP snippets.

---

## Common Pitfalls & Safety

- **Planner Results Are Estimates, Not Advice**: they follow the published rules for the tax year shown and cover an employee with no special circumstances. Austria: no family bonus, commuter allowance or special expenses. USA: federal tax with the standard deduction only; state and local income taxes and credits are not included in the take-home pay. The Income tab takes the health premium and your own HSA contribution from the Health tab off the pay (a tick box switches that off); your share of doctor and hospital bills is not taken off. The Health tab does not know copays, care outside the network, premium tax credits or Medicare.
- **The Austrian Pension Is Shown Gross**: health insurance and wage tax still come off it. The net pension is not calculated.
- **US Social Security Is a Rough Figure**: it assumes 35 working years at today's pay. Your statement at ssa.gov has the figure from your real record.
- **A Steady Return Is an Assumption**: the Savings and Retirement tabs use one return for every year. Real markets fall in some years, and nobody can promise a return.
- **Some Desks Show Sample Data**: the news wire, the AI workflow desk, the crypto derivatives desk and the backtester show built-in examples and templates, not live information. Do not act on them.
- **Translations Are Unreviewed**: the German, French, Spanish, Japanese, Korean and Chinese texts are machine-made. Where a translated tax term is unclear, switch to English.
- **Ledger Reconciliation & Insufficient FIFO Lots**: `moneycraft-core::ledger` enforces strict FIFO lot accounting. A `SELL` whose quantity exceeds held lots is **refused** rather than fabricating negative inventory. Always reconcile partial fills and splits before booking sells.
- **Currency & Floating-Point Rounding**: `ledger` stores prices and quantities as SQLite `REAL` (`f64`) and aggregates `totals_by_currency` separately per currency (`EUR`, `USD`, etc.) without silently mixing currencies. Use `finance_fx_convert` only for indicative math - it is not a tradable FX quote.
- **CSV Import Duplicates & Encoding**: `finance_ledger_import` supports `;`/`,` and UTF-8/`cp1252` with German/English headers, and skips malformed or crypto rows cleanly. However, **re-importing the same CSV file does not deduplicate previously booked rows**. Always check `finance_ledger_transactions` first to avoid double-counting.
- **Backup Before Bulk Edits or Imports**: Before running `finance_ledger_import` on a large broker export or modifying historical lots, copy `moneycraft-ledger.db` to `moneycraft-ledger.db.bak`.
- **Crypto Refused in Real Ledger**: `finance_ledger_add` and `finance_ledger_import` refuse crypto symbols (`BTC`, `ETH`, `SOL`, `BTC/USD`, etc.). Keep crypto simulations in the Fantasy Paper Trading desk (`finance_paper_open`).
- **Feed Delay Semantics**: `yahoo` is 15-minute delayed; `ecb` is a daily fixing (~14:15 CET); `synthetic` is simulated; only `binance` and `hyperliquid` public feeds are real-time crypto. Missing quotes return `null` (`no quote`) rather than invented prices.
- **KESt Tax Disclaimer**: The `27.5%` Austrian KESt calculation on realized YTD gains is an **estimate only**, not tax advice.

---

## Planned Extensions

Per `LIVE_TRADING_PLAN.md`, the `moneycraft-broker` trait seam is in place (`PaperBroker` only). Planned extensions include:
- **Feature-Gated Live Broker Adapters**: `broker-oanda` (OANDA v20 FX practice -> live), `broker-alpaca` (US equities), `broker-ibkr` (IBKR Client Portal Gateway for EU/US stocks, FX, and sovereign bonds), and `broker-kraken` / Hyperliquid perps - all disabled in default builds and gated behind explicit `dry_run` + confirmation rails.
- **Enhanced Ledger Deduplication & Reconciliation**: Optional idempotency keys / import-hash tracking for repeated CSV/OFX statements.
- **Interactive Multi-Panel Layout Persistence**: Saving custom dock/panel visibility across sessions.
- **Planner Extensions** (as in `docs/TIERED_PLAN.md`, Tier 5): US state income taxes; the Austrian net pension (health insurance and wage tax on the pension); Austrian family bonus, commuter allowance and special expenses; self-employed income in both countries; several goals at once; a yearly net worth history; a review of the six translations by native speakers.

---

## Other Crafts

| Craft App | Role & Boundary | Handoff / Integration with MoneyCraft |
|---|---|---|
| `databasecraft` | Local SQLite B-Tree storage & query engine | `moneycraft-core` and `moneycraft-app` depend on `databasecraft-store` to persist `moneycraft-ledger.db` locally with zero cloud telemetry. |
| `democraft` | Automated demo & screenshot harness | Runs deterministic CLI/GUI verification recipes against MoneyCraft's `--smoke` and fixture outputs. |
| `codercraft` | Codebase & workspace engineering studio | Develops and audits Rust crates across the fleet; never modifies upstream Storytold reference repos. |
| `calendarcraft` | Local calendar & scheduling workstation | Tracks tax deadlines, Festgeld maturity dates, and recurring savings reminders independently of MoneyCraft's ledger. |
| `taskcraft` | Local task & workflow tracker | Manages personal finance checklists (e.g., quarterly portfolio rebalancing, CSV export backups). |
| `ubicraft` | Speculative 15-year simulator (2026 to 2041) for basic income, robots and AI in the whole economy | A different kind of planning: MoneyCraft plans your own money under today's rules; UbiCraft asks how those rules could change. It is a scenario tool, not a forecast, and no numbers pass between the two apps. https://github.com/sandraschi/ubicraft |
