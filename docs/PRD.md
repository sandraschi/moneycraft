# MoneyCraft Product Requirements Document (PRD)

**Disclaimer:** MoneyCraft is not for piracy, for breaking DRM or for metadata from grey
sources, and this project gives no advice on torrenting or piracy sites. It is also not a
licensed financial or tax advisor: every figure it shows is an estimate, and it never moves
real money.

Merged on 2026-12-29 from the former root `PRD.md` and the former `docs/PRD.md` pointer page.
Nothing was removed; the pointer page's text follows Part 2.

## Part 1: What MoneyCraft Is (For Founders & Friends)

Keeping track of personal or small-business finances, investments, cash reserves, and financial goals usually ends up scattered across three banking portals, a brokerage app, and an outdated spreadsheet.

**MoneyCraft** is a private, local-first financial workstation that brings your accounts, budgets, portfolio tracking, and financial planning into one fast desktop app on your own computer. You stay in complete control of your sensitive financial records without handing your bank logins or net-worth history to a third-party cloud aggregator.

**What MoneyCraft deliberately does not do:** It is not a licensed financial advisor and never executes live trades or bank transfers without your explicit, verified confirmation.

---

## Part 2: Engineering & Acceptance Specification

**Title**: MoneyCraft Local-First Financial Intelligence & Algorithmic Terminal  
**Version**: 0.3.0  
**Target Architecture**: Native Rust, egui 0.37, DatabaseCraft SQLite Engine  
**Standard Control Port**: 14117  

---

## 1. Problem Statement
Commercial financial terminals (Bloomberg, Refinitiv) demand prohibitive annual fees (\$24,000-\$32,000/yr), whereas consumer platforms (TradingView, SeekingAlpha) aggressively monetize user telemetry and gate basic indicators behind subscription paywalls. Furthermore, decentralized finance is rife with predatory honeypot tokens and hidden fee traps.

## 2. Product Objectives
- **Zero SaaS Cost**: 100% free, local-first, and self-hosted on local hardware.
- **Zero Privacy Leakage**: All trade journals, portfolio holdings, and tax calculations remain local in DatabaseCraft.
- **Bloomberg-Grade UX**: High-contrast obsidian canvas, amber ticker ribbons, continuous time-series curves, and snapping crosshair tooltips.
- **Cross-Asset Scope**: Unified coverage across G10 Forex (EUR, USD, JPY, GBP, CNY), Crypto, Equities, and Precious Metals.
- **Actionable AI Agents**: Native integration of BQuant strategy synthesis, macro stress testing, sentiment alpha scoring, and smart execution routing.

## 3. Core Functional Requirements
1. **Financial Time-Series Charting**:
   - 60-bar continuous simulation with stochastic volatility and intraday wicks.
   - Dual candlestick / mountain area / Heikin-Ashi visualizations.
   - Technical overlays: SMA 20, EMA 50, Bollinger Bands (2σ), Volume profile, and RSI 14.
2. **Forex Desk**:
   - G10 currency pairs with 2-to-4 decimal pip precision.
3. **Live Breaking News Wire**:
   - Streaming horizontal ticker with semantic category tags and sentiment scoring.
4. **Agentic AI Quantitative Workflows**:
   - BQuant Assistant code generation.
   - PORT Enterprise macro stress-testing.
   - NLP sentiment catalyst scoring.
   - Smart Order Routing (SOR) execution slicing.
5. **Smart Contract Honeypot Auditor**:
   - Bytecode analysis flagging excessive transfer taxes, blacklists, and mint backdoors.
6. **Algorithmic Backtester**:
   - Monte Carlo simulation computing Sharpe, Sortino, and Max Drawdown.
7. **Local Tax & Portfolio Ledger**:
   - Local FIFO/LIFO cost basis accounting.

## 4. UI/UX Architecture & Menu Bar Standard

In accordance with [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md):
- **Pattern 2 (Viewport-Centric Craft Workstation):** Persistent financial time-series chart viewport and trading terminal with amber ticker ribbons. Top quick button row acts as accelerators into the `View` menu. To add a new asset desk or indicator panel:
  1. Register a visibility toggle in the `View` or `Window` menu.
  2. Add an entry in the sidebar Analytics / Asset toolbox.
  3. Wire the action directly into the universal `Command::dispatch` bus.
- **Top Menu Bar Hierarchy:**
  - `File`: New Portfolio (`Ctrl+N`), Open Ledger (`Ctrl+O`), Open Recent ▸, Save Ledger (`Ctrl+S`), Save As... (`Ctrl+Shift+S`), Export Tax / CSV (`Ctrl+E`), Close Portfolio (`Ctrl+W`), Quit (`Ctrl+Q`).
  - `Edit`: Undo (`Ctrl+Z`), Redo (`Ctrl+Y`), Cut, Copy, Paste, Preferences (`Ctrl+,`).
  - `View`: Chart Canvas, Ticker Ribbon, Order Book, News Wire, Backtest Dashboard, Theme (`Dark`/`Light`).
  - `Insert`: Add Asset Watchlist, Add Transaction, Add Custom Indicator, Add Alert Trigger.
  - `Modify`: Adjust Timeframe, Edit Position, Recalculate Basis (FIFO/LIFO), Tune Overlay Parameters.
  - `Commands`: Run Monte Carlo Backtest, Audit Smart Contract Bytecode, Stress Test Portfolio (PORT), Fetch Feed Updates.
  - `Window`: Reset Layout, Chart Viewport, Portfolio Inspector, Trade Journal, News Terminal.
  - `Help` (Mandatory 5-Dialog Suite): `Command Palette...` (`Ctrl+K`), `Keyboard Shortcuts...` (`F1`), `Project Files & Docs...`, `Licenses & Notices...`, `About MoneyCraft`.
- **Behavioral Mechanics:** Smooth `switch_on_hover` between top-level menus, zero-unsafe immediate-mode rendering, and headless `--smoke` parity.

## 5. Personal Finance Planner (added 2026-12-29)

**Status 2026-12-29:** built for employees in Austria and the USA, tax years 2026 and 2027. Open points are listed in [`docs/gaps.md`](gaps.md).

1. **Two separate modes**: Austria (EUR) and USA (USD) behind a country switch. Each mode keeps its own numbers. There is no cross-border plan.
2. **Tabs**: Overview with next steps, Income (net pay), Budget, Safety (emergency fund and debt payoff), Net worth, Goals, Savings, Retirement.
3. **After tax and inflation**: long-term results are shown in today's money next to the nominal figure.
4. **Tax figures**: for the chosen tax year only, each with year and official source shown in the window and listed in `docs/TAX_SOURCES_AT.md` and `docs/TAX_SOURCES_US.md`. An unknown year is an error, never a silent fallback.
5. **Wording**: every result is labelled an estimate and not tax advice. The window says what a calculation leaves out.
6. **One engine**: the sums live in `moneycraft-core`. The window calls them directly; `moneycraft-cli plan` and the MCP tool `finance_plan` reach them through the command bus. All three return the same numbers.
7. **Privacy**: the plan is stored in `%LOCALAPPDATA%\moneycraft\planner.json` and is not sent anywhere.

**Acceptance:** the Austrian net pay matches the Ministry of Finance calculator in the tested cases; the rule tables are covered by tests in `crates/moneycraft-core/tests/planner_*`; the catalog test finds no literal text in the planner screens.

---

## Earlier docs/PRD.md page (kept)

**Canonical spec:** this file (workspace at v0.7.0; see `README.md` for shipped modules)
**Companions:** [`../LIVE_TRADING_PLAN.md`](../LIVE_TRADING_PLAN.md),
[`../PORTFOLIO_SPEC.md`](../PORTFOLIO_SPEC.md), [`../SPEC.md`](../SPEC.md),
[`../HELP.md`](../HELP.md)
**Control port:** 14117 (`moneycraft --control 14117`)
**Crates:** `moneycraft-core` (L1 quant bus, port 14117) /
`moneycraft-feed` (market feeds, indicators, sandbox EVM) /
`moneycraft-broker` (paper execution) / `moneycraft-mcp` (L2 stdio + CLI) /
`moneycraft-app` (L3 egui terminal)

## Summary (do not drift; edit Part 1 and Part 2 above instead)

MoneyCraft is the offline-first quantitative terminal: personal wealth and
inflation simulator, global indices desk, normalized multi-asset overlays,
candlestick/mountain/Heikin-Ashi canvas with SMA/EMA/Bollinger/Volume/RSI,
G10 forex, news wire with NLP sentiment, quant agent workflows (BQuant,
PORT stress, SOR), EVM honeypot auditor, 10k-path Monte Carlo backtester,
and a local FIFO/LIFO tax ledger on DatabaseCraft B-Trees.

## Tier mapping
See [`TIERED_PLAN.md`](TIERED_PLAN.md) for full execution breakdown:
- Tier 1: Core quant bus, indicators, sandbox EVM, DatabaseCraft B-Tree storage.
- Tier 2: Headless stdio MCP server (`moneycraft-cli --mcp`) + CLI with paper execution.
- Tier 3: Immediate-mode `egui` terminal (`moneycraft-app`) with continuous charts and news wire.
- Tier 4: Craft Menu Bar Standard (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) with `switch_on_hover`, 5-dialog Help suite, View toggles, Tofu Guard scans, and headless `--smoke` parity.

## Safety (binding)

MoneyCraft cannot move real money. `PaperOpen`/`PaperClose` simulate fills;
`PlaceOrder` refuses instead of faking a fill; every live-data pipe is
read-only (Yahoo 15-min delayed, public klines, ECB daily fixing). Going
live is a defined small job per `LIVE_TRADING_PLAN.md`, never a silent
flag flip. No leverage above paper sandbox, no broker keys in the repo.

## Non-goals

Not financial advice; no live-money trading by default, no exceptions; no
telemetry exfiltration of holdings or journals.

## Gates

`cargo clippy --workspace --all-targets --all-features -- -D warnings`,
`cargo test --workspace` (fixture series with known numbers, no lookahead),
`cargo fmt --all --check`, byte-exact MCP stdio probe, `Cargo.lock`
committed, no `target/` / `*.bak` / `*.exe` in status.
