# Holdings ledger (FIFO)

The **Portfolio Ledger** tracks your real stocks, ETFs, bonds and cash locally in a SQLite database (`moneycraft-ledger.db`) backed by `databasecraft-store`. Nothing leaves your machine.

## Adding transactions and FIFO lots

- Record buys and sells with ticker symbol, quantity, unit price, currency and venue (for example, `SAP.DE`, `BUY`, `10`, `228`, `flatex`).
- **Strict FIFO lot accounting**: sells consume your oldest lots first. If a `SELL` exceeds held quantity, MoneyCraft refuses the entry rather than fabricating negative inventory.
- **Separate currency totals**: `EUR`, `USD` and other currencies are totaled separately without silently blending exchange rates.
- **No crypto in the real ledger**: crypto symbols (`BTC`, `ETH`, `SOL`, etc.) are refused in the holdings ledger; keep crypto practice in the Fantasy Paper Trading desk.

## Importing broker CSV files

You can import CSV statements from brokers and banks:

- Supports both `;` and `,` delimiters, UTF-8 and `cp1252` encodings, and German or English column headers.
- Malformed rows and crypto rows are skipped cleanly.
- **Watch out for duplicates**: re-importing the same CSV file books rows a second time. Back up `moneycraft-ledger.db` to `moneycraft-ledger.db.bak` and check existing transactions before running a bulk import.

## Valuation and Austrian KESt estimate

- Value your current holdings against 15-minute delayed Yahoo quotes (`ledger-valuation --source yahoo`). Missing quotes report `no quote` (`null`) rather than inventing prices.
- For Austrian accounts, MoneyCraft computes an indicative `27.5%` KESt estimate on realized year-to-date gains. Treat this as a planning estimate, not tax advice.
