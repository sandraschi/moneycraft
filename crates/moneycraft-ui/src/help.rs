use super::*;

impl MoneyCraftGui {
    pub(crate) fn render_help(&mut self, ui: &mut egui::Ui) {
        let amber = theme_amber(ui);
        let green = theme_green(ui);
        let red = theme_red();

        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.heading(
                egui::RichText::new("📖 MONEYCRAFT OPERATOR MANUAL").color(amber),
            );
            ui.label(
                "Every function in this terminal, in one place. Pick a section below - each opens with the controls it documents.",
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("📊 Terminal").clicked() {
                    self.active_workspace = ActiveWorkspace::Terminal;
                    self.fetch_market_feed();
                }
                if ui.button("📡 Data Sources").clicked() {
                    self.active_workspace = ActiveWorkspace::DataSources;
                }
                if ui.button("💶 Wealth Sim").clicked() {
                    self.active_workspace = ActiveWorkspace::PersonalWealth;
                    self.run_wealth_simulation();
                }
                if ui.button("🎮 Paper Trading").clicked() {
                    self.active_workspace = ActiveWorkspace::FantasyTrading;
                    self.fetch_paper_account();
                }
            });
            ui.add_space(8.0);

            egui::CollapsingHeader::new("🖥️ Getting around")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("• Sidebar (left): every section is collapsible - collapse what you don't use so the rail never becomes a hundred-item scroll.");
                    ui.label("• Top menu bar: File (sync ledger, refresh feed, exit), Personal Wealth, Global Indices, Stocks, Forex Desk, Crypto & Perps, AI Workflows, Help.");
                    ui.label("• Top-right: Light/Dark theme switch, login state, interface language (EN/DE/FR/ES/JA/KO/ZH).");
                    ui.label("• News wire: the breaking-news ticker under the top bar cycles headlines - ▶ Next Wire skips ahead. Sentiment tags (BULLISH/BEARISH) color the wire.");
                    ui.label("• Status line (bottom): shows the active feed, last update note, and bar count for the current symbol.");
                });

            egui::CollapsingHeader::new("📊 Terminal chart - reading it")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("• FEED SOURCE dropdown: which pipe fills the chart. Yahoo = 15-min delayed exchange data (free). Binance/Hyperliquid = live crypto (free, 0s). ECB = daily central-bank fixing. Synthetic = offline random-walk for airplane mode.");
                    ui.label("• RANGE presets (1D … ALL-TIME 1720): each preset loads that many bars and refetches. Historic presets (1850/1720) switch to synthetic archive series.");
                    ui.label("• STYLE: Candlestick (green bull / red bear bodies + wicks), Mountain Area (close-line with fill), Heikin-Ashi (trend-averaged candles).");
                    ui.label("• OVERLAYS: SMA20 (cyan trend), EMA50 (gold trend), BBands (purple volatility envelope), Vol (volume bars + aggression tint), RSI (14-period momentum sub-panel, 70/30 bands).");
                    ui.label("• 🚩 Panics: crimson year markers for 1720/1825/1847/1857/1866/1873/1929/1987/2008/2020. Hover a marker for the crisis card (cause, drop, lesson).");
                    ui.label("• Hover the chart: crosshair + HUD card shows bar index, O/H/L/C and volume at the cursor.");
                    ui.colored_label(green, "• Wheel zoom: roll the mouse wheel over the chart to zoom into the last N bars. Pure view operation - no refetch, overlays stay aligned, price scale rescales. Zoom out fully (or change symbol, source or range) to reset.");
                });

            egui::CollapsingHeader::new("🔍 Picking symbols - indices, stocks, forex")
                .default_open(true)
                .show(ui, |ui| {
                    ui.label("• GLOBAL INDICES: 10 one-click benchmarks - DJIA, SPX, NDX, DAX, N225, KOSPI, FTSE, HSI, STOXX50, CAC40.");
                    ui.label("• STOCKS: 15 quick picks (AAPL, MSFT, NVDA, AMZN, META, TSLA, GOOGL, AMD, NFLX, JPM, XOM, JNJ, SAP.DE, ASML, SPY). Any other Yahoo ticker works too - type it in the custom field and press Load (e.g. SIE.DE, AIR.PA, NESN.SW).");
                    ui.label("• FOREX DESK: direction matters - EUR/USD and USD/EUR are different pairs with inverse prices. Pick FROM and TO out of the 20 majors, press ⇄ to swap, Load to chart. Quick pairs cover the 15 most-traded crosses.");
                    ui.label("• 20 majors: USD EUR JPY GBP CHF CAD AUD NZD CNY HKD SGD SEK NOK DKK MXN ZAR KRW INR BRL PLN.");
                    ui.colored_label(red, "• Delayed data only (Yahoo 15 min, ECB daily). Nothing here is a live quote or investment advice.");
                });

            egui::CollapsingHeader::new("📡 Data sources & the payola matrix")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Synthetic Offline: local random-walk, 0ms, $0. For backtests and offline use.");
                    ui.label("• Binance / Hyperliquid: live crypto klines and perp mark prices, $0, no key. The only real-time pipes in the building.");
                    ui.label("• Yahoo Finance: 10 indices + 15 stocks + any forex cross + gold + BTC/ETH/SOL, 15-min delayed, $0, no key. The default.");
                    ui.label("• ECB EuroFX: official daily reference rates (~14:15 CET), any cross computed via EUR, $0.");
                    ui.label("• TwelveData / Finnhub, IBKR Gateway, Polygon.io, Bloomberg B-PIPE: payola tiers - real-time exchange data costs money because exchanges own the quotes. IBKR passes through raw exchange fees (~$1.50/mo); Bloomberg charges ~$2.5k/mo per seat.");
                    if ui.button("Open the full payola matrix").clicked() {
                        self.active_workspace = ActiveWorkspace::DataSources;
                    }
                });

            egui::CollapsingHeader::new("📈 Multi-asset compare")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Overlays normalized % returns ((price − first) / first × 100) for the comparison basket so DJIA and SOL can share one chart.");
                    ui.label("• Legend chips (● symbol, colored) remove/add a series. Date ranges and feed source apply to the whole basket.");
                    ui.label("• 0.0% BASE line = basket start. Divergence from it is relative performance, not price.");
                });

            egui::CollapsingHeader::new("🔥 Crypto derivatives desk")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Funding table: 8h and annualized rates per venue (Hyperliquid, Binance, Bybit, OKX) plus open interest. The arb spread row = best long venue vs best short venue.");
                    ui.label("• Liquidation heatmap: notional stacked above (SHORT_LIQ) and below (LONG_LIQ) mark price - where forced sellers/buyers cluster.");
                    ui.label("• Only meaningful for BTC/ETH/SOL. For TradFi symbols it mirrors the spot price.");
                });

            egui::CollapsingHeader::new("🎮 Fantasy paper trading")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• LONG/SHORT, SPOT or PERP_FUTURES, quantity, 1x–50x leverage. Fill price = current chart price unless overridden.");
                    ui.label("• Liquidation price is computed from entry and leverage (≈ 90% adverse move ÷ leverage). Unrealized PnL updates against the live feed.");
                    ui.label("• Reset Account restores the €100,000 fantasy balance. Sandbox only - no orders ever leave this machine.");
                });

            egui::CollapsingHeader::new("AI workflows (4 modes)")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• STRATEGY_GEN: drafts a momentum + Bollinger mean-reversion ruleset for the current symbol.");
                    ui.label("• STRESS_TEST: runs the 10,000-path Monte Carlo macro shock suite (rate shock, liquidity freeze, FX deval).");
                    ui.label("• SENTIMENT_ALPHA: scores the news wire for the active symbol and tilts the signal.");
                    ui.label("• EXECUTION_ROUTER: picks venue/order slicing for a hypothetical fill (venue logic only - executes nothing).");
                    ui.label("• Prompt box is free text; Target Asset defaults to the chart symbol. Results render as JSON in the panel.");
                });

            egui::CollapsingHeader::new("🛡️ Honeypot auditor, ⚙️ backtester, 💼 ledger")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Auditor: paste a contract address + chain - flags honeypot/drainer patterns (transfer locks, mint traps, blacklist) with a 0–100 risk score. Read-only scan, never touches a wallet.");
                    ui.label("• Backtester: strategy name + symbol + starting capital → 10,000-path Monte Carlo report (median/percentiles, max drawdown). Synthetic paths, not a fill guarantee.");
                    ui.label("• Portfolio ledger: equity, available balance, margin used, win/loss counts, open positions table, estimated tax line. Reset restores the fantasy account.");
                });

            egui::CollapsingHeader::new("⌨️ Mouse & honesty notes")
                .default_open(false)
                .show(ui, |ui| {
                    ui.label("• Mouse: wheel over chart = zoom · hover = crosshair + OHLC HUD · hover a 🚩 marker = crisis card · click legend chips = toggle series.");
                    ui.label("• No grey-on-white anywhere by design; if you find unreadable text in either theme, report the panel and it gets fixed like the last three.");
                    ui.colored_label(red, "• Honesty rules: delayed data is labeled delayed; offline/synthetic series are labeled synthetic; missing keys or fixtures produce a refusal, never a faked number.");
                });
        });
    }
}
