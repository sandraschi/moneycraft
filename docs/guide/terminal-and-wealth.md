# Markets terminal, wealth simulator and paper desk

Alongside the Planner and Holdings Ledger, MoneyCraft includes a local markets terminal, an inflation erosion simulator and a paper-only trading sandbox.

## Time-Series Terminal

Switch to **Terminal** from the top bar (or `View -> Chart Canvas`):

- **Instruments**: 10 global indices (`DJIA`, `SPX`, `DAX`, `KOSPI`, etc.), 15 quick stocks plus custom Yahoo tickers, and G10 forex crosses across 20 major currencies.
- **Chart types & overlays**: toggle `Candlestick`, `Heikin-Ashi` or `Mountain Area`, and overlay `SMA 20`, `EMA 50`, `BBands`, `Vol`, `RSI`, or **Panics** (19 historic crisis annotations from 1720 to 2022, including archive series like `EIC`, `UK_CONSOLS` and `SOUTH_SEA`).
- **Pure-view zoom**: scroll the mouse wheel over the chart to zoom into the most recent bars locally with zero network refetch.
- **Data feed delays**: `yahoo` quotes are delayed ~15 minutes; `ecb` is the daily fixing (~14:15 CET); `synthetic` runs completely offline for airplane mode and deterministic testing.

## Multi-Asset Comparison

Open **Multi-Comparison** to plot assets with different price scales on a shared zero-baseline `%` return axis (`(P_t - P_0) / P_0 * 100`), such as `DJIA` vs `KOSPI` vs `EUR/USD`.

## Personal Wealth & Inflation Simulator

Open **Personal Wealth** to model Euro cashflow across **Girokonto** (`0%`), **Festgeld** (`3.0%`), and **Bausparvertrag** (`1.5%`) against inflation, showing nominal vs. real purchasing power and the Rule of 72 halving horizon.

## Paper Trading and Sample Desks

- **Fantasy Paper Trading**: practice opening and closing simulated positions with zero live order routing. `PlaceOrder` is always refused in default builds.
- **Sample-data desks**: the news wire, AI workflow desk, crypto derivatives desk and Monte Carlo backtester display built-in example data and templates, not live feeds. Do not make real financial decisions from them.
- **AI Chat Dock (`Ctrl+J`)**: offline local assistant with quick chips (`Status`, `Portfolio`, `Universe`, `Sources`, `Skills`) to inspect live state and copy CLI/MCP snippets.
