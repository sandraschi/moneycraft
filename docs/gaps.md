# MoneyCraft: known gaps

What is missing, uncertain or only an example, as found on 2026-12-29. A gap that is closed
gets a date and stays in the list.

## Planner

| Gap | Effect | State |
| :--- | :--- | :--- |
| Austria: the pension is shown gross | Health insurance and wage tax on the pension are not deducted, so the real payout is lower. The pensioner health insurance rate is not in `docs/TAX_SOURCES_AT.md`. | Open |
| Austria: no family bonus, commuter allowance, special expenses, sole-earner credit | Net pay of people with children or a long commute is shown too low. | Open |
| Austria: employees only | No self-employed income (SVS), no pensioners, no part-year work. | Open |
| USA: federal tax only | No state or local income tax, no credits, no health premiums, no itemised deductions. | Open |
| USA: Social Security assumes 35 working years at today's pay | Too high for people with gaps or rising pay, too low for others. | Open |
| USA: uncertain or missing items | The HSA catch-up amount and some 2027 figures are marked as not confirmed in `docs/TAX_SOURCES_US.md`. | Open |
| Austria: uncertain or missing items | Items marked as not confirmed in `docs/TAX_SOURCES_AT.md` (for example the 2027 premium for the state-sponsored pension plan). | Open |
| Savings tax is charged every year | Right for Austrian accumulating funds only as an approximation; too cautious for US taxable accounts, where tax is due on sale. | Open |
| One return for every year | No bad years, no sequence risk. | Open |
| A misspelled input field is ignored | `plan` and `finance_plan` fill missing fields with zero, so a typo gives a result for the wrong input without an error. | Open |
| One goal, no history | The Goals tab holds one goal; net worth has no yearly history. | Open |

## Other screens

| Gap | Effect | State |
| :--- | :--- | :--- |
| News wire shows built-in headlines | The headlines and the time next to them are examples, not news. | Open |
| AI workflow desk returns templates | No model is called; the text is illustrative. | Open |
| Backtester returns the same figures for every strategy | The result says nothing about the strategy entered. | Open |
| Crypto derivatives desk uses example data | Funding rates and the liquidation map are not live. | Open |
| Paper trading: closing a position is a stateless demo | The paper account does not keep a history. | Open |
| Ledger: importing the same CSV twice books it twice | Check the transactions before importing. | Open |
| Stripe mirror not tested against a real account | Only against recorded files and a local stand-in server. | Open |
| Wealth screen: the third column runs slightly past the right edge | Cosmetic, at the default window size. | Open |

## Translations and fonts

| Gap | Effect | State |
| :--- | :--- | :--- |
| Six languages are machine-translated | No native speaker has reviewed them; tax terms may be off. | Open |
| Japanese, Korean, Chinese: Latin and CJK text sit on slightly different baselines | Mixed labels look uneven. The fonts come from the shared craft font kit, so the fix belongs there. | Open |
| The provider table and the market headlines stay in English | They come from the feed crate, not from the catalog. | Open |
| Window titles of some dialogs change their internal id with the language | A dialog can lose its position when the language is switched. | Open |

## Documents and standards

| Gap | Effect | State |
| :--- | :--- | :--- |
| `HELP.md` keeps its numbered headings | The menu bar standard wants seven headings spelled exactly (`## Get Started`, ...). Renaming them is blocked by the documentation hook until Sandra approves it. | Waiting for a decision |
| `PRD.md` is still at the repo root | The README stack standard wants it merged into `docs/PRD.md` with a pointer. Blocked by the same hook. | Waiting for a decision |
| The README is longer than 250 lines | The earlier README text is kept in the file instead of being moved out. | Open |
| The in-app help is not rendered from `HELP.md` | It reads translated rows from the catalog, so the two can drift apart. | Open |
| The documents name a control port 14117 | No port is opened: the number is only a constant shown in the status. The MCP server uses stdio. | Open |
| The ledger file is created in the folder the program was started from | `moneycraft-ledger.db` is not under `%LOCALAPPDATA%\moneycraft`, so starting from another folder shows an empty ledger. | Open |
| Two source files are over 800 lines | `crates/moneycraft-ui/src/shell.rs` and `crates/moneycraft-mcp/src/main.rs`. | Open |
| The installer download (v0.7.0) is older than the source | It has no planner, skins or translations. | Open |
