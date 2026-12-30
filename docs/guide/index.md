# MoneyCraft User Guide

Welcome to MoneyCraft, a local-first personal finance planner for Austria and the USA, a FIFO holdings ledger, and a delayed-quote markets terminal written in pure Rust. Your numbers stay on your own computer.

**Important:** MoneyCraft cannot move real money. There is no live broker connection and `PlaceOrder` always refuses; the trading desk is a paper-only sandbox. Planner results are estimates from published rules, not tax or financial advice.

![MoneyCraft Planner Overview for Austria](../screenshots/planner-overview-at.png)

## Start here

1. [Getting started](getting-started.md): install MoneyCraft, pick Austria (EUR) or USA (USD), and build your first personal plan in ten minutes.
2. [Personal finance planner](planner.md): net pay, 50/30/20 budget, emergency fund, debt payoff, US health insurance and student loans, savings, retirement and exporting reports.

## Holdings and markets

3. [Holdings ledger (FIFO)](holdings-ledger.md): record real stocks, ETFs, bonds and cash, import broker CSVs, value your holdings and estimate Austrian KESt.
4. [Markets terminal, wealth simulator and paper desk](terminal-and-wealth.md): 15-minute delayed charts, multi-asset comparison, historic panics, inflation erosion and risk-free paper trading.

## Automation and help

5. [Working headless (CLI and MCP)](working-headless.md): startup flags, `moneycraft-cli` commands, offline Stripe mirror and the `moneycraft-cli --mcp` server.
6. [Troubleshooting, FAQ and shortcuts](troubleshooting-and-faq.md): data locations, feed delays, CSV duplicate caveats, backups and keyboard shortcuts.

## About this guide

- For country-specific money basics with worked examples, see [docs/MONEY_BASICS_AT.md](../MONEY_BASICS_AT.md) and [docs/MONEY_BASICS_US.md](../MONEY_BASICS_US.md).
- Official tax sources are listed in [docs/TAX_SOURCES_AT.md](../TAX_SOURCES_AT.md) and [docs/TAX_SOURCES_US.md](../TAX_SOURCES_US.md).
- Developer plans, gap lists and full tool schemas stay in the parent `docs/` folder (including [docs/TOOLS.md](../TOOLS.md) and [docs/EXPORTS.md](../EXPORTS.md)).
