# Working headless (CLI and MCP)

The desktop window (`moneycraft`), command line (`moneycraft-cli`) and MCP server (`moneycraft-cli --mcp`) all call the same headless `moneycraft-core` engine, so calculations match everywhere.

## Desktop startup flags (`moneycraft`)

Flags apply to one run only and do not overwrite saved preferences:

```powershell
moneycraft --smoke
moneycraft --workspace planner --country at --plan-tab income
moneycraft --welcome --skin battle --lang en
moneycraft --export-plan plan.html
moneycraft --screenshot out.png
```

## Command-line tool (`moneycraft-cli`)

### Planner commands

```powershell
moneycraft-cli plan rules --country at
moneycraft-cli plan salary --country at --year 2026 --json '{"gross_monthly": 3500}'
moneycraft-cli plan retirement --country us
```

Supported planner topics: `budget`, `emergency`, `net_worth`, `goal`, `debt`, `savings`, `salary`, `retirement`, `health` (USA), `student_loan` (USA), and `rules`.

### Markets, wealth simulation and holdings ledger

```powershell
moneycraft-cli status
moneycraft-cli universe
moneycraft-cli ticker EUR/USD --source yahoo
moneycraft-cli compare "DJIA,SPX,KOSPI" --bars 60
moneycraft-cli simulate-wealth --income 2500 --inflation 3.8 --years 10

moneycraft-cli ledger-add SAP.DE --side BUY --quantity 10 --price 228 --venue flatex
moneycraft-cli ledger-holdings
moneycraft-cli ledger-valuation --source yahoo
moneycraft-cli broker-place --broker paper AAPL --dry-run
```

### Read-only Stripe billing mirror

```powershell
moneycraft-cli stripe-status
moneycraft-cli stripe-sync --db billing.db --fixtures crates/moneycraft-core/tests/fixtures/stripe
moneycraft-cli stripe-reconcile --db billing.db --fixtures crates/moneycraft-core/tests/fixtures/stripe
```

## MCP server for AI assistants (`moneycraft-cli --mcp`)

Start with `moneycraft-cli --mcp` (line-delimited JSON-RPC over `stdio`, diagnostics on `stderr`). It exposes 33 tools across market data (`finance_universe`, `finance_ticker`, `finance_compare`), planner (`finance_plan`), FIFO ledger (`finance_ledger_*`), paper sandbox (`finance_paper_*`), read-only Stripe mirror (`finance_stripe_*`), and bundled skills (`moneycraft_skill_read`). Full schemas: [docs/TOOLS.md](../TOOLS.md).
