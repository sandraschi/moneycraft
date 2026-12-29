# MoneyCraft - Tiered Execution Plan

**Parent Standard:** [`RUST_ARTCRAFT_STANDARD.md`](../../mcp-central-docs/standards/RUST_ARTCRAFT_STANDARD.md)  
**Menu Bar Standard:** [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md)  
**Architecture Model:** 4-Tier ArtCraft Incremental Delivery  
**Status:** Active  

---

## Architecture Flow

```
Tier 1: Core Engine ──> Tier 2: MCP / CLI ──> Tier 3: Desktop UI ──> Tier 4: Menu Bar, Help & Packaging
(moneycraft-core)       (moneycraft-mcp)       (moneycraft-app)       (Hardened Workstation)
```

---

## Tier Specifications

### Tier 1 - Core Quantitative Engine & Bus (`moneycraft-core`, `moneycraft-feed`)
- [x] L1 `Command::dispatch` universal quant bus (port 14117).
- [x] Multi-asset financial time-series simulation and technical overlays (SMA, EMA, Bollinger, RSI).
- [x] G10 Forex desk and streaming news wire analyzer.
- [x] EVM bytecode honeypot auditor.
- [x] Monte Carlo algorithmic backtester.
- [x] Local FIFO/LIFO tax and portfolio ledger via DatabaseCraft.
- [x] `#![forbid(unsafe_code)]` and zero-panic clippy lints.

### Tier 2 - Headless Driver & FastMCP (`moneycraft-mcp`, `moneycraft-broker`)
- [x] Unified CLI `moneycraft-cli` with `--json` output.
- [x] FastMCP stdio server communicating over JSON-RPC 2.0.
- [x] Paper trading execution broker with fill simulation and safety fences.
- [x] Complete tool catalog mirroring `Command::dispatch` operations.
- [x] Headless `--smoke` verification without window initialization.

### Tier 3 - Desktop Workstation UI (`moneycraft-app`)
- [x] Immediate-mode `egui` 0.37 / `wgpu` workstation.
- [x] Financial time-series canvas (candlestick / mountain / Heikin-Ashi) with snapping tooltips.
- [x] Amber ticker ribbons, news wire stream, and multi-asset watchlist.

### Tier 4 - Craft Menu Bar Standard, Help Suite & Hardened Verification
- [x] Universal 8-menu bar (`File`, `Edit`, `View`, `Insert`, `Modify`, `Commands`, `Window`, `Help`) with `switch_on_hover`.
- [x] Mandatory 5-dialog Help suite (`Command Palette...`, `Keyboard Shortcuts...`, `Project Files & Docs...`, `Licenses & Notices...`, `About MoneyCraft`).
- [x] Fleet UI/UX Pattern 2 adherence: viewport-centric navigation, top button row mapped to View toggles, panel visibility managed via `View` / `Window`.
- [x] Tofu Guard verification (100% font glyph coverage, zero tofu placeholder boxes).
- [x] Headless `--smoke` parity validation.
- [ ] Standalone release binary packaging and NSIS installer.

### Tier 5 - Personal finance planner, translations, skins (added 2026-12-29)
- [x] 2026-12-29: Planner core in `moneycraft-core` (`planner`): budget, emergency fund, net worth, goal, debt payoff, savings after tax and inflation; 52 tests.
- [x] 2026-12-29: Rule tables for Austria and the USA, tax years 2026 and 2027, each figure with its source (`docs/TAX_SOURCES_AT.md`, `docs/TAX_SOURCES_US.md`).
- [x] 2026-12-29: Net pay for Austria (14 salaries) and the USA (federal); retirement estimates for both.
- [x] 2026-12-29: `moneycraft-cli plan` and the MCP tool `finance_plan`.
- [x] 2026-12-29: Planner workspace with a country switch; plan saved per country.
- [x] 2026-12-29: All screens read their texts from a catalog; de, fr, es, ja, ko, zh machine-translated (unreviewed); two pseudo-locales.
- [x] 2026-12-29: Shared craft skins with light and dark partners; Ctrl + mouse wheel zoom; contrast test.
- [x] 2026-12-29: Welcome screen on the 3-3-1 pattern.
- [x] 2026-12-29: README stack: feature matrix, screenshots, changelog, tool reference, architecture, development, money basics, gaps.
- [ ] US state income taxes.
- [ ] Austrian net pension (health insurance and wage tax on the pension).
- [ ] Austrian family bonus, commuter allowance and special expenses.
- [ ] Self-employed income in both countries.
- [ ] Several goals at once; a yearly net worth history.
- [ ] Review of the six translations by native speakers.
- [x] 2026-12-29: `HELP.md` headings as the menu bar standard spells them, and `PRD.md` merged into `docs/PRD.md` (Sandra approved both in the session).
- [ ] Replace the sample data of the news wire, AI desk, backtester and derivatives desk with real sources, or label the desks as examples in the window.
- [x] 2026-12-29: Planner inputs refuse unknown fields; regular pension age for Austrian women born 1964 to June 1968; ledger in the app data folder; example-data notes on the sample desks; port label removed; `shell.rs` and the MCP `main.rs` split into modules.
