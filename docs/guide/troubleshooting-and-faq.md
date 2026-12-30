# Troubleshooting, FAQ and shortcuts

## Frequently asked questions and common pitfalls

### Can MoneyCraft place real trades?
No. `PlaceOrder` always refuses, only the `paper` broker is compiled, and all market feeds are read-only.

### Why are my planner numbers different from my exact payslip or tax return?
Planner results follow published rules for an employee with no special circumstances:
- **Austria**: does not yet include family bonus, commuter allowance or special expenses; the pension estimate is shown gross (before health insurance and wage tax).
- **USA**: federal income tax with the standard deduction only (no state/local taxes or credits); Social Security assumes 35 working years at today's pay; Health tab excludes copays, out-of-network care, premium tax credits and Medicare.

### Why did a CSV import double my holdings?
`ledger-import` does not deduplicate previously imported rows. Always back up `moneycraft-ledger.db` before importing and inspect `ledger-transactions` first.

### Why was my `SELL` or crypto entry refused in the ledger?
- A `SELL` exceeding held FIFO lots is refused so inventory never goes negative.
- Crypto symbols (`BTC`, `ETH`, `SOL`, etc.) are refused in the real holdings ledger; use the Fantasy Paper Trading desk for crypto simulations.

### Why is an export format greyed out under Planner -> Export report?
HTML export is built in. PDF/Word, Excel and DesignCraft exports require WordCraft, GridCraft or DesignCraft to be installed on your computer.

### Where are my files stored?
- **Personal plan**: `%LOCALAPPDATA%\moneycraft\planner.json`
- **Holdings ledger**: `moneycraft-ledger.db`
- **Exported reports**: `Documents\MoneyCraft\`

### Translations look odd for a tax term
The German, French, Spanish, Japanese, Korean and Chinese translations are machine-generated and unreviewed. Switch back to English (`EN`) in the menu bar whenever a tax term is unclear.

---

## Keyboard and mouse shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + K` or `Ctrl + Shift + P` | Open Command Palette |
| `F1` or `Ctrl + /` | Open Keyboard Shortcuts |
| `Ctrl + J` | Toggle offline AI Chat Dock |
| `Ctrl + ,` | Open Preferences |
| `Ctrl + Mouse Wheel` | Zoom the entire window |
| `Mouse Wheel` (over chart) | Pure-view zoom on recent bars (no refetch) |
