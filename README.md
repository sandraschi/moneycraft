# MoneyCraft

A personal finance planner for Austria, the USA and the United Kingdom, a local ledger of what you own, and a
markets terminal with delayed quotes, in one desktop app that keeps your numbers on your own
computer.

> **User Guide:** Start with the task-oriented [**MoneyCraft User Guide**](docs/guide/index.md) (offline PDF/EPUB manual in `docs/booklet/`).

## Status

Version 0.7.0 (pre-release). State of the source on 2026-12-29; the planner, the skins, the
translations and the welcome screen were added after the v0.7.0 download was built and are
listed under "Unreleased" in [CHANGELOG.md](CHANGELOG.md).

- Works: the planner for employees in Austria and the USA (tax years 2026 and 2027), the
  holdings ledger, charts with delayed quotes, paper trading, the CLI and the MCP server.
- Sample data, not live: the news wire, the AI workflow desk, the crypto derivatives desk and
  the backtester show built-in examples. They are marked Partial in the matrix below.
- Not built: live trading (orders are always refused), US state taxes, the Austrian net
  pension (the pension is shown before tax and health insurance).
- All planner results are estimates from the published rules. They are not tax advice and not
  financial advice.
- Translations (German, French, Spanish, Japanese, Korean, Chinese) are machine-made and have
  not been reviewed by a native speaker. Details: [docs/i18n.md](docs/i18n.md).
- Known gaps: [docs/gaps.md](docs/gaps.md).

## Is this real trading? No. (Read this first)

If you installed this from the repo hoping to trade: **MoneyCraft cannot move real money.** There is no broker connection, no exchange account, no order routing. The trading desk is a **fantasy/paper sandbox** - it simulates fills against delayed or synthetic feeds so you can learn, test ideas, and bankrupt yourself with day trading only *in your imagination* (dark joke, real warning: the habits transfer, the profits don't).

Concretely: `PaperOpen`/`PaperClose` never touch a venue, `PlaceOrder` refuses instead of faking a fill, and every live-data pipe in the building is read-only (Yahoo 15-min delayed, Binance/Hyperledger public klines, ECB daily fixing).

**Going live is a defined, small job, not a rewrite.** The seams already exist: one `Command` enum, one `MarketFeed` abstraction, one set of `Paper*` arms that a broker adapter can replace 1:1. With an hour of Opus or Argon, a forker can wire a real venue behind each asset class and own a genuine little Bloomberg desk. See **[LIVE_TRADING_PLAN.md](LIVE_TRADING_PLAN.md)** for the venue-by-venue scaffold (stocks, forex, sovereign bonds, crypto), the safety rails it demands, and what to wire first.

## Screenshots

The numbers in the pictures are the worked example the planner starts with, not real data.

![Planner overview, Austria](docs/screenshots/planner-overview-at.png)

![Net pay for Austria: the three kinds of payslip](docs/screenshots/planner-income-at.png)

![Retirement estimate, USA](docs/screenshots/planner-retirement-us.png)

![Welcome screen in the light skin, German](docs/screenshots/welcome-light-de.png)

## What it does

- Shows what is left of your pay after tax and contributions: Austria with the 13th and 14th
  salary, USA with federal tax, Social Security and Medicare.
- Splits your month into needs, wants and saving, and tells you when the plan spends more than
  comes in.
- Tracks the emergency fund and says how long it takes to fill.
- Works out when your debts are paid off, highest interest first or smallest balance first.
- Adds up what you own and what you owe.
- Shows long-term saving after tax and inflation, in today's money.
- Estimates retirement income: the Austrian pension account and severance fund, or the US
  401(k), IRA and Social Security.
- Names the tax year and the official source next to every tax figure.
- Keeps a ledger of your real holdings with FIFO cost basis, CSV import and valuation.
- Charts indices, shares and currencies with quotes delayed by about 15 minutes.

### Soul

MoneyCraft should feel like a calm desk for your own money: numbers first, no sales talk, no
promise of returns. Results are cautious on purpose and say what they leave out. The app starts
in the "Battle Console" skin (dark, cyan accents), and its light partner is one click away
under View > Skin; this replaces the fleet default skin because the charts were designed on a
dark canvas. Every skin is checked for readable contrast by `tests/skin_contrast.rs`.

## Feature matrix

Checked against the code on 2026-12-29.

| Feature | State | Notes |
| :--- | :--- | :--- |
| Planner: net pay, Austria | Implemented | Employee, no children; tax years 2026, 2027 |
| Planner: net pay, USA | Implemented | Federal only; standard deduction; no state tax |
| Planner: budget, emergency fund, debt payoff, net worth, goals, savings | Implemented | Same sums for both countries |
| Planner: federal student loans, USA | Partial | Compares the Standard, Tiered Standard, RAP and IBR repayment plans; student loan interest deduction. No parent PLUS, consolidation, PAYE, ICR or Public Service Loan Forgiveness |
| Planner: health insurance costs, USA | Partial | Typical and worst year from premium, deductible, coinsurance, out-of-pocket maximum; HSA limit and tax saved. No copays, premium tax credits or Medicare |
| Planner: retirement, Austria | Partial | Pension shown gross; severance fund net of 6 % tax |
| Planner: retirement, USA | Partial | Assumes 35 working years at today's pay; before tax |
| Planner from the CLI and MCP (`plan`, `finance_plan`) | Implemented | [docs/TOOLS.md](docs/TOOLS.md) |
| Planner report as a web page (Planner > Export report, `--export-plan`) | Implemented | No other app needed; [docs/EXPORTS.md](docs/EXPORTS.md) |
| Planner report as PDF, Word, Excel workbook and DesignCraft layout | Partial | Made by WordCraft, GridCraft and DesignCraft when they are installed; tried with one version of each; the workbook has a summary with charts, styled sheets, a cash flow sheet and a PivotTable; PDF and Word have no charts; designed layout has plain tables |
| Support finder (what a household could claim) | Partial | Built: Planner > Support and topic `support` for all three countries, every entry with its official page. Austria with Vienna: 15 entries and a "little known" mark (Kulturpass, Mobilpass, pension bonus, prescription fee cap, ORF fee exemption). United Kingdom: 20 entries on the rules of England for 2026 to 2027, with the Scottish replacements named. USA: 17 entries, federal programs and the federal frame only; state limits and amounts are not worked out. It lists and compares one income figure; it decides nothing. City entries are for Vienna only: other Austrian cities and the other Laender are to be done. No UK or US entry carries the "little known" mark, because the pages read give no take-up figures. Not built: Wales and Northern Ireland where they differ, US state rules, Medicaid and CHIP for people under 65 ([docs/UK_AND_SOCIAL_PLAN.md](docs/UK_AND_SOCIAL_PLAN.md)). Figures in `docs/SOCIAL_SOURCES_AT_SUPPORT.md`, `docs/SOCIAL_SOURCES_UK.md` and `docs/SOCIAL_SOURCES_US.md`, not yet checked by a second reader |
| Losing a job (benefit, duration, steps) | Partial | Built: Planner > Safety > "If you lose your job" and topic `job_loss`. Austria: Arbeitslosengeld, duration, the 4-week block after quitting, Notstandshilfe. United Kingdom: New Style Jobseeker's Allowance, Universal Credit without help with rent, statutory redundancy pay. USA: five example states (CA, TX, MA with a formula, NY and FL with the range), or your own weekly figure. Each with a checklist of steps and the months the cash lasts. An estimate: the offices work from their own record of past pay. Not built: other US states, benefit extensions ([docs/UK_AND_SOCIAL_PLAN.md](docs/UK_AND_SOCIAL_PLAN.md)) |
| Long illness and invalidity (sequence, amounts, steps) | Partial | Built: Planner > Safety > "If you fall ill for a long time" and topic `sickness`. Austria: Entgeltfortzahlung, Krankengeld, then Rehabilitationsgeld, Umschulungsgeld or invalidity pension with the waiting period. United Kingdom: Statutory Sick Pay, New Style ESA, Universal Credit with the health element. USA: employer plan or state program, SSDI with its five-month wait, SSI. Amounts only where a published rule gives one; pensions and SSDI depend on the insurance record and are not estimated |
| More pension rules (Austria, United Kingdom) | Partial | Built: Planner > Retirement > "More pension rules" and topic `pension_extras`. Austria: Ausgleichszulage, Schwerarbeitspension, Langzeitversichertenpension, Fruehstarterbonus, Kindererziehungszeiten, Pensionssplitting, Teilpension. United Kingdom: Pension Credit, voluntary contributions for missing years with cost and payback, National Insurance credits, deferring. Each with how well your answers fit, an amount where a published rule gives one, and the official page. Not built: Savings Credit, the contracted-out deduction, widow and orphan pensions |
| Work in change (pay cut, retraining, basic income, outlook links) | Partial | Built: Planner > Safety > "Work in change" and topic `work`: what a pay cut does to the plan, what a retraining costs against your cash, a basic income as a line of income, the Austrian Weiterbildungszeit, and links to published occupation outlooks with their dates. By decision (2026-12-31) the app shows no forecast figures and gives no verdict on a job. Retraining support in the UK and the USA is linked, not worked out |
| United Kingdom in the planner (pay, new State Pension, workplace pension) | Partial | Tax year 2026 to 2027 only; income tax for England, Wales and Northern Ireland, or Scottish income tax by a tick box ([docs/TAX_SOURCES_UK_SCOTLAND.md](docs/TAX_SOURCES_UK_SCOTLAND.md); gov.scot still calls its 2026 to 2027 bands proposed); no student finance; a State Pension record from before April 2016 needs the official forecast typed in. Sources: [docs/PENSION_SOURCES_UK.md](docs/PENSION_SOURCES_UK.md), `docs/HOUSING_SOURCES_UK.md` section 11. Figures not yet checked by a second reader |
| Housing planner (rent or buy, running costs, public and cooperative housing) | Partial | Built: Planner > Housing with living situation and monthly housing cost, topic `housing_cost`; "Moving out and sharing" (cash on day one, months of saving, rent split by room size, deposit as usual in Austria or capped in England), topic `moving`; "Energy offers" (your contract against two offers, first year and after, typed prices only), topic `energy`; "Buying a home" with the side costs line by line (Austria: Grunderwerbsteuer, land register, agent limit; UK: Stamp Duty Land Tax for England and Northern Ireland; USA: typed closing costs against the usual range), topic `purchase`, and the loan (payment, interest, rate rise, largest loan for your income, reference points per country), topic `mortgage`. Also built: "Rent or buy" (wealth of renter and buyer year by year in today's money, three cases of value growth), topic `rent_or_buy`; Vienna: a checklist against the Wiener Wohn-Ticket conditions, topic `wohn_ticket`, and the cost of a cooperative flat with the entry contribution that comes back, topic `coop_flat`; "New build and house" (legal payment stages in Austria, two housing costs, total with reserve), topic `new_build`; "Inherited home" (live in it, let it, sell it), topic `inherited_home`; England: Council Tax, leasehold charges, energy at the Ofgem cap, Lifetime ISA, shared ownership, topic `uk_home`. Left out and why: [docs/HOUSING_PLAN.md](docs/HOUSING_PLAN.md) (public housing for Vienna only; no tax on a sale or on rent; other Austrian provinces, Scotland, Wales and Northern Ireland not built). Official figures are recorded in `docs/HOUSING_SOURCES_*.md`, used for deposits, purchase side costs, lending reference points, Vienna income limits, payment stages and the UK price cap |
| Holdings ledger (FIFO, CSV import, valuation, KESt estimate) | Implemented | No crypto; re-importing a file books it twice |
| Charts, indices, forex, multi-asset compare | Implemented | Yahoo quotes delayed 15 minutes; ECB daily fixing |
| Wealth and inflation simulator | Implemented | Girokonto, Festgeld, Bausparer |
| Paper trading | Partial | Practice only; closing a position is a stateless demo |
| Backtester | Partial | Returns the same example figures for every strategy |
| Contract auditor | Partial | Not re-checked on 2026-12-29 |
| News wire, AI workflows, crypto derivatives desk | Partial | Built-in sample data and templates, not live |
| Stripe billing mirror (read only) | Partial | Tested against recorded files, not a real account |
| Skins with light and dark partners, Ctrl + mouse wheel zoom | Implemented | 11 skins |
| Languages: en, de, fr, es, ja, ko, zh | Partial | Machine translation, unreviewed |
| Welcome screen | Implemented | Help > Welcome Screen... |
| Browser build | Partial | Compiles (`wasm32`); plain skins, nothing saved |
| Live trading | Planned | Orders are refused; see [LIVE_TRADING_PLAN.md](LIVE_TRADING_PLAN.md) |
| US state taxes, Austrian net pension, family allowances | Planned | [docs/TIERED_PLAN.md](docs/TIERED_PLAN.md) |

## Install

From a local checkout (Windows):

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

The v0.7.0 pre-release on GitHub (2026-12-22) has these files for Windows x64. It does not
contain the planner yet.

- `moneycraft-0.7.0-setup.exe`: installer for your user account, no admin rights needed.
- `moneycraft.exe`: the desktop window.
- `moneycraft-cli.exe`: command line and MCP server.
- `moneycraft-v0.7.0.mcpb`: extension for Claude Desktop.
- `moneycraft-0.7.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.

## Quick Start

```powershell
# Run desktop terminal
cargo run -p moneycraft-app

# Run CLI ticker
cargo run -p moneycraft-mcp --bin moneycraft-cli -- ticker EUR/USD
cargo run -p moneycraft-mcp --bin moneycraft-cli -- ticker USD/JPY

# Run test suite
cargo test --workspace
```

First steps in the window:

1. Start MoneyCraft. The welcome screen offers three starts; on "Plan my finances" choose Austria or USA.
   The Planner opens with a three-step guide: your pay, your month, your cushion and debts.
2. Choose Austria or USA at the top of the Planner, then the tax year.
3. On Income, enter your gross pay and read your net pay.
4. On Budget and Safety, replace the example numbers with your own.
5. Go back to Overview: it lists what to do next.

The longer tour is in [HELP.md](HELP.md), and in the app under Help > Getting Started.

## For agents (MCP)

`moneycraft-cli --mcp` is an MCP server over stdio. A client entry looks like this (use the
full path of the exe on your computer):

```json
{
  "mcpServers": {
    "moneycraft": { "command": "moneycraft-cli", "args": ["--mcp"] }
  }
}
```

Every tool and CLI command is listed in [docs/TOOLS.md](docs/TOOLS.md). The planner is the
tool `finance_plan`; on the command line:

```powershell
moneycraft-cli plan salary --country at --year 2026 --json '{"gross_monthly": 3500}'
```

## Documentation

| File | What it holds |
| :--- | :--- |
| [HELP.md](HELP.md) | The user guide; the same text is in the app's Help |
| [docs/MONEY_BASICS_AT.md](docs/MONEY_BASICS_AT.md) | Money basics for Austria, with worked examples |
| [docs/MONEY_BASICS_US.md](docs/MONEY_BASICS_US.md) | Money basics for the USA, with worked examples |
| [docs/TAX_SOURCES_AT.md](docs/TAX_SOURCES_AT.md), [docs/TAX_SOURCES_US.md](docs/TAX_SOURCES_US.md) | Every tax figure with its official source |
| [docs/PENSION_SOURCES_UK.md](docs/PENSION_SOURCES_UK.md), [docs/UK_AND_SOCIAL_PLAN.md](docs/UK_AND_SOCIAL_PLAN.md) | UK State Pension and workplace pension figures with their sources; the plan for the UK and the social provision slices |
| [docs/TOOLS.md](docs/TOOLS.md) | Every CLI command and MCP tool |
| [docs/EXPORTS.md](docs/EXPORTS.md) | The plan report: kinds, the craft apps that make them, command line, limits |
| [docs/HOUSING_PLAN.md](docs/HOUSING_PLAN.md), [docs/HOUSING_APP_ALTERNATIVE.md](docs/HOUSING_APP_ALTERNATIVE.md) | Plan for a housing planner inside MoneyCraft, and the alternative as its own app |
| [docs/commands.md](docs/commands.md) | The Command Palette commands |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | Crates, data flow, where data is stored |
| [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) | Build, test, screenshots, adding texts and tax years |
| [docs/i18n.md](docs/i18n.md) | Languages, how texts are translated and checked |
| [docs/gaps.md](docs/gaps.md) | What is missing or uncertain, dated |
| [docs/TIERED_PLAN.md](docs/TIERED_PLAN.md) | The roadmap |
| [docs/PRD.md](docs/PRD.md) | Product requirements |
| [CHANGELOG.md](CHANGELOG.md), [CHANGELOG_LATEST.md](CHANGELOG_LATEST.md) | What changed |
| [LIVE_TRADING_PLAN.md](LIVE_TRADING_PLAN.md), [PORTFOLIO_SPEC.md](PORTFOLIO_SPEC.md), [SPEC.md](SPEC.md) | Earlier specifications |
| [AGENTS.md](AGENTS.md), [llms.txt](llms.txt) | Rules and pointers for coding agents |

## Part of the Craft family

MoneyCraft stores its ledger with DatabaseCraft and shares its skins and its translation engine
with the other craft apps. The table of sibling apps is in [HELP.md](HELP.md) under Other
Crafts.

For a different kind of planning, see [UbiCraft](https://github.com/sandraschi/ubicraft). MoneyCraft
plans your own money under today's tax and pension rules. UbiCraft is a speculative simulator of
the next 15 years (2026 to 2041): what basic income, robots and AI could do to wages, prices and
work in the whole economy. It is a scenario tool, not a forecast, and the two apps do not exchange
numbers.

## Lineage - the Storytold craft-app pattern

Storytold ArtCraft ([storytold/artcraft](https://github.com/storytold/artcraft) - "the IDE for artists") was the starting point. The 16 craft apps in the Storytold stable each ship one binary that is both the human CLI and the agent MCP server (stdio), headless-first, with `run.json` + report artifacts. That modus operandi and harness is what this repo implements; the code here is independent, the pattern is shared.

## Build from source

The sibling repository `databasecraft` must be checked out next to this one.

```powershell
cargo build --workspace --exclude moneycraft-web
cargo test --workspace --exclude moneycraft-web
cargo run -p moneycraft-app
```

More in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md); `just --list` shows the recipes.

## Earlier README text (kept)

The sections below are the README as it was before 2026-12-29, kept word for word. Where they
disagree with the Status and the feature matrix above, the sections above are right.

**MoneyCraft** is an offline-first, pure-Rust quantitative finance studio, time-series terminal, and local-first algorithmic workbench for the sandraschi fleet.

```
┌────────────────────────────────────────────────────────────────────────┐
│               MONEYCRAFT SOVEREIGN TERMINAL v0.7.0                     │
│                  Control Port: 14117 // Rust egui 0.37                 │
├────────────────────────────────────────────────────────────────────────┤
│ 💶 Personal Wealth & Inflation| Girokonto, Festgeld, Bausparer vs Drag  │
│ 🌐 Global Indices Desk      | DJIA, SPX, NDX, DAX, N225, KOSPI, FTSE…+3 │
│ 📈 Multi-Asset Comparison   | Normalized % Return Overlays (0.0% Base) │
│ ⏱️ Date Range Presets       | 1D, 1W, 1M, 3M, YTD, 1Y Presets          │
│ 📊 Time-Series Terminal     | 🕯️ Candlesticks, Mountain Area, Heikin-Ashi│
│ 📈 Technical Indicators     | SMA 20, EMA 50, Bollinger Bands, Vol, RSI│
│ 💱 Forex Desk     | Any FROM/TO cross of 20 majors (Yahoo 15m)  │
│ 🔥 Crypto Derivatives Desk  | Hyperliquid Funding Arbitrage & Liq Map  │
│ 🎮 Fantasy Paper Trading    | 1x-50x Leverage Futures & Spot Sandbox   │
│ ⚡ Breaking News Wire       | Real-time Macro/FX wire with NLP Sentiment│
│ 🧠 Agentic AI Quant Workflows| Strategy Gen, PORT Stress-Test, Alpha, SOR│
│ 🛡️ EVM Honeypot Auditor    | Local Sandbox bytecode scam analyzer      │
│ ⚙️ Monte Carlo Backtester  | 10,000-path simulation (Sharpe, Drawdown) │
│ 💼 Local Tax Ledger     | Offline FIFO/LIFO private balance sheet   │
└────────────────────────────────────────────────────────────────────────┘
```

## Key Modules & Capabilities

1. **Beginner Personal Wealth & Inflation Erosion Simulator**:
   - Compounding engine modeling monthly income (e.g. 2,000 €/mo), living expenses, Girokonto (0% interest), Festgeld (3.0% 3-year term), and Bausparvertrag (1.5% interest + monthly contributions).
   - Real-time diagnostic HUD exposing interest earned vs inflation drag and net real yield.
   - Rule of 72 halving alert showing years until real purchasing power is halved.
   - Year-by-year table comparing nominal bank app balance against real purchasing power with cumulative silent inflation losses.
   - Actionable beginner portfolio playbook (Emergency cash buffer, Geldmarkt-ETF DBX0AN, MSCI World ETF, and physical gold).

2. **Global Market Indices Desk & Date Ranges**:
   - Major world benchmarks: Dow Jones (`DJIA`), S&P 500 (`SPX`), Nasdaq-100 (`NDX`), DAX 40 (`DAX`), Nikkei 225 (`N225`), KOSPI (`KOSPI`), FTSE 100 (`FTSE`), and Hang Seng (`HSI`).
   - One-click date range presets: `1D`, `1W`, `1M`, `3M`, `YTD`, and `1Y`.

3. **Multi-Asset Normalized Return Comparison Graph**:
   - Zero-baseline normalized percentage return curves allowing fair side-by-side comparison across assets of vastly different nominal scales (e.g. DJIA at 42,200 vs KOSPI at 2,580 vs EUR/USD at 1.0845).

4. **Bloomberg-Grade Time-Series Charting**:
   - High-density 60-bar stochastic time-series canvas with true black obsidian background (`#06080c`).
   - Dynamic switching between standard candlesticks, filled mountain area curves, and smoothed Heikin-Ashi.
   - Built-in technical indicators: SMA 20, EMA 50, Bollinger Bands ribbon (2σ), Volume profile, and RSI 14 oscillator.
   - Snapping crosshair HUD projecting time, open, high, low, close, and volume.

2. **G10 Forex Desk**:
   - Complete support for Euro (`EUR`), US Dollar (`USD`), Japanese Yen (`JPY`), British Pound (`GBP`), and Chinese Renminbi (`CNY/RMB`).
   - 4-decimal and 2-decimal pip scaling across chart axes and tooltips.

3. **Breaking News Wire & NLP Sentiment Ticker**:
   - Continuous horizontal news ribbon below main navigation bar.
   - Real-time sentiment tagging: `🟢 BULLISH`, `🔴 BEARISH`, and `🟡 NEUTRAL` with semantic polarity scores.

4. **Agentic AI Quantitative Workflows**:
   - **BQuant Strategy Generator**: Natural language prompt to vectorized Python/Rust strategy code, Sharpe ratio, and drawdown metrics.
   - **PORT Macro Shock Stress-Testing**: Central bank interest rate simulations, factor betas, and portfolio $\text{VaR}_{99}$.
   - **NLP Sentiment Alpha**: Real-time transcript and news catalyst analysis.
   - **Smart Order Routing (SOR)**: Adaptive VWAP block slicing across venues to minimize market impact.

5. **Anti-Scam EVM Honeypot Auditor**:
   - Local sandbox EVM simulation detecting transfer taxes (>5%), blacklist backdoors, and unrenounced mint privileges.

6. **Microsecond Monte Carlo Backtester**:
   - 10,000-path algorithmic testing with win rates, maximum drawdowns, and Sharpe ratios.

7. **Zero-Leakage Local Portfolio Ledger**:
   - Local private SQLite database (backed by **DatabaseCraft** B-Trees).
   - Real-time FIFO/LIFO capital gains tax accounting.

8. **Stripe Billing Mirror (read only)**:
   `stripe-sync` copies customers, products, prices, subscriptions and invoices into local SQLite tables, `stripe-subscriptions` lists them, and `stripe-reconcile` reports what is missing or has drifted. It reads a live account with your own `STRIPE_SECRET_KEY`, or recorded JSON files offline (`--fixtures`). It never charges, refunds or cancels anything. CLI and MCP only, not in the browser build. The live path is tested against a local stand-in server, not yet against a real Stripe account.

## Architecture

- `crates/moneycraft-feed`: Market feeds, stochastic drift generator, technical indicators, and sandbox EVM.
- `crates/moneycraft-core`: Quantitative command bus (`Command::dispatch`), port `14117`, and AI workflow engines.
- `crates/moneycraft-mcp`: Line-delimited MCP stdio server + CLI (`moneycraft-cli`).
- `crates/moneycraft-app`: Native desktop graphical terminal (`moneycraft`).

## Standard Port
Assigned port: **14117** (registered in `mcp-central-docs/operations/WEBAPP_PORTS.md`).

## Status - does today / next week / non-goals

**Does today:** 4-crate Rust workspace (core/feed/mcp/app) + root
PRD/SPEC/HELP; feed ingest + backtest verbs declared; historical
deep-archive to 1720/1850 with panic annotations; 2 test fns.

**Next week:** paper-only safety rule enforced in code + credential
redaction; backtest fixture tests (known series → known numbers, no
lookahead); first democraft recipe on fixtures.

**Non-goals:** not financial advice; no live-money trading - paper-only by
default, no exceptions.

## Product Requirements

- [Product Requirements Document (PRD)](PRD.md) - plain-language overview (Part 1) and engineering specification (Part 2).

## License

MIT or Apache-2.0, at your option. See [LICENSE-MIT](LICENSE-MIT) and
[LICENSE-APACHE](LICENSE-APACHE).
