# MoneyCraft: known gaps

What is missing, uncertain or only an example, as found on 2026-12-29. A gap that is closed
gets a date and stays in the list.

## Planner

| Gap | Effect | State |
| :--- | :--- | :--- |
| Austria: the pension is shown gross | Health insurance and wage tax on the pension are not deducted, so the real payout is lower. The pensioner health insurance rate is not in `docs/TAX_SOURCES_AT.md`. | Open |
| Austria: no family bonus, commuter allowance, special expenses, sole-earner credit | Net pay of people with children or a long commute is shown too low. | Open |
| Austria: employees only | No self-employed income (SVS), no pensioners, no part-year work. | Open |
| USA: federal tax only | No state or local income tax, no credits, no health premiums, no itemised deductions. | Open. Health premiums and the HSA contribution are taken off the pay since 2026-12-30 (see the health rows below); the rest is open. |
| USA: Social Security assumes 35 working years at today's pay | Too high for people with gaps or rising pay, too low for others. | Open |
| USA: uncertain or missing items | The HSA catch-up amount and some 2027 figures are marked as not confirmed in `docs/TAX_SOURCES_US.md`. | Open |
| Austria: uncertain or missing items | Items marked as not confirmed in `docs/TAX_SOURCES_AT.md` (for example the 2027 premium for the state-sponsored pension plan). | Open |
| Savings tax is charged every year | Right for Austrian accumulating funds only as an approximation; too cautious for US taxable accounts, where tax is due on sale. | Open |
| One return for every year | No bad years, no sequence risk. | Open |
| A misspelled input field was ignored | Unknown fields are now refused with an error that names them. A field left out is still read as zero. | Closed 2026-12-29 |
| Austria: one regular pension age for everyone | The Retirement tab and `regular_age` now take the lower age of women born 1964 to June 1968; it is entered by hand, not worked out from a date of birth. | Closed 2026-12-29 |
| Austria: retirement only in whole years | Deduction and bonus are counted per full year between the retirement age and the regular age. | Closed 2026-12-29: counted per month (0.425 % a month); the earliest start follows the date of birth (62 rising to 63). Insurance months and the protected cases are not checked. |
| USA: Social Security uses the bend points of the chosen tax year and a full retirement age of 67 | Right for people born 1960 or later, in today's money; the real bend points are those of the year a person turns 62. | Open. Not planned: people born before 1960 are past full retirement age, and future bend points are not known. Claim ages are whole years. |
| USA: no health insurance costs | Premiums, deductibles, the out-of-pocket maximum, HSA, ACA marketplace plans and Medicare are not modelled. A premium can only be typed in as a budget expense. For many US households this is the largest missing item. | Partly closed 2026-12-30: the Health tab and `plan health` work out a typical and a worst year from premium, deductible, coinsurance and out-of-pocket maximum, with the HSA limit, the HDHP check and the tax saved (2026 and 2027 figures). Still open: copays, care outside the network, premium tax credits, Medicare, Medicaid, dental and vision plans, state rules. |
| USA: health costs are not taken off the take-home pay | The Income tab still shows pay before the premium and the HSA contribution; the Health tab shows the tax they save separately, and the premium has to be put into the budget by hand. | Closed 2026-12-30: the Income tab and `plan salary` take the premium and the worker's own HSA contribution off the pay, with the tax they save (fields `health_premium`, `health_premium_pretax`, `hsa_contribution`, `hsa_via_payroll`). A tick box on the Income tab switches it off. The share of doctor and hospital bills is still not taken off the pay. |
| USA: pre-tax premium not confirmed from an IRS document | That a premium taken from pay before tax is free of income tax and FICA was not read from an IRS source (`docs/TAX_SOURCES_US.md`, section 7a). It is applied only when the user ticks the box. | Closed 2026-12-30: IRS Publication 15-B (2026) lists accident and health benefits as exempt from income tax withholding, Social Security and Medicare; IRS Notice 2026-5 settles that bronze and catastrophic Marketplace plans count for an HSA from 2026. Quotes in `docs/TAX_SOURCES_US.md`, section 7a. Publication 15-B was read through a fetch agent, not a second time. |
| USA: no student loan rules | Student loans can be entered as ordinary debts (balance, rate, payment). Federal repayment plans, forgiveness and the interest deduction are not modelled. | Partly closed 2026-12-30: the Student loans tab and `plan student_loan` compare the Standard, Tiered Standard, RAP and IBR plans and work out the interest deduction (2026 and 2027 limits; rates of loans paid out July 2026 to June 2027). Still open: parent PLUS and consolidation loans, PAYE and ICR, Graduated and Extended plans, Public Service Loan Forgiveness, pauses in repayment, private loans, tax on a forgiven balance, several loans at different rates, Alaska and Hawaii poverty guidelines. |
| USA: student loan payments are not in the budget or the debt list | The Student loans tab stands alone; the monthly payment has to be typed into the budget by hand, and the loan into the Safety tab's debts. | Open |
| USA: RAP bands and the poverty guideline are held at 2026 values | Whether the RAP income bands are adjusted for inflation was not read from a source; the 2027 poverty guideline was not published on 2026-12-30. Long projections with rising income therefore overstate the payment somewhat. | Open |
| Both countries: no cost of care in old age | Care at home, retirement and nursing homes, Pflegegeld (Austria), long-term care insurance and Medicaid (USA) are not modelled, in neither the retirement estimate nor the goals. | Open |
| One goal, no history | The Goals tab holds one goal; net worth has no yearly history. | Open |
| Housing: no tax on selling a home | "Rent or buy" and "Inherited home" count no Immobilienertragsteuer (Austria), no gain exclusion (USA), no Capital Gains Tax (UK). The rules are named in the notes. A buyer or heir who would owe tax is shown too rich. | Open |
| Housing: no income tax on rent from an inherited home | The "let it" path shows rent before tax in every country. | Open |
| Housing: sold money earns nothing in "Inherited home" | The "sell it" path counts the proceeds as cash, while the other two paths get the value growth. The comparison leans towards keeping the home. | Open |
| Housing: public housing checklist for Vienna only | Other Austrian provinces and cities, US housing vouchers and English council housing have no checklist. The Vienna bonus points are named, not worked out. | Open |
| Housing: UK energy uses one price cap period for a whole year | 2026 uses October to December 2026, 2027 uses January to March 2027. Ofgem sets the cap every 3 months. | Open |

## Other screens

| Gap | Effect | State |
| :--- | :--- | :--- |
| News wire shows built-in headlines | The headlines and the time next to them are examples, not news. Since 2026-12-29 the wire is marked "(example)" in the window. | Open, labelled |
| AI workflow desk returns templates | No model is called; the text is illustrative. The screen carries an example-data note since 2026-12-29. | Open, labelled |
| Backtester returns the same figures for every strategy | The result says nothing about the strategy entered. The screen carries an example-data note since 2026-12-29. | Open, labelled |
| Crypto derivatives desk uses example data | Funding rates and the liquidation map are not live. The screen carries an example-data note since 2026-12-29. | Open, labelled |
| Paper trading: closing a position is a stateless demo | The paper account does not keep a history. | Open |
| Ledger: importing the same CSV twice books it twice | Check the transactions before importing. | Open |
| Stripe mirror not tested against a real account | Only against recorded files and a local stand-in server. | Open |
| Wealth screen: the third column runs slightly past the right edge | Cosmetic, at the default window size. | Closed 2026-12-29: the slider has its own line; checked by screenshot at the default size. |

## Translations and fonts

| Gap | Effect | State |
| :--- | :--- | :--- |
| Six languages are machine-translated | No native speaker has reviewed them; tax terms may be off. | Open |
| Japanese, Korean, Chinese: Latin and CJK text sit on slightly different baselines | Mixed labels look uneven. The fonts come from the shared craft font kit, so the fix belongs there. | Open |
| Fleet layers gate fails | `moneycraft-app` and `apps/moneycraft-web` both depend on `moneycraft-ui`, which the gate forbids. The shared UI crate is what lets the desktop and web apps show the same screens; changing it means merging crates or an agreed exception. | Open, needs a decision |
| The provider table and the market headlines stay in English | They come from the feed crate, not from the catalog. | Open |
| Window titles of some dialogs change their internal id with the language | A dialog can lose its position when the language is switched. | Closed 2026-12-29 in code: dialogs and collapsing sections have fixed ids. A live language switch was not tested. |

## Documents and standards

| Gap | Effect | State |
| :--- | :--- | :--- |
| `HELP.md` kept its numbered headings | The seven headings are now spelled as the menu bar standard wants. | Closed 2026-12-29 |
| `PRD.md` was at the repo root | Merged into `docs/PRD.md`; the root file is a one-line pointer. | Closed 2026-12-29 |
| The README is longer than 250 lines | The earlier README text is kept in the file instead of being moved out. | Open |
| The in-app help is not rendered from `HELP.md` | It reads translated rows from the catalog, so the two can drift apart. | Open |
| The window and the CLI named a control port 14117 | The header label and the CLI messages are gone; About and `status` call it reserved and say nothing listens on it. Older text in the README and HELP.md still mentions the port. | Closed 2026-12-29 |
| The ledger file was created in the folder the program was started from | A new ledger now goes to `%LOCALAPPDATA%\moneycraft`. A ledger file already in the start folder still wins, so old ledgers keep working; `status` shows which file is used. | Closed 2026-12-29 |
| Two source files were over 800 lines | `crates/moneycraft-ui/src/shell.rs` and `crates/moneycraft-mcp/src/main.rs` were split into modules. | Closed 2026-12-29 |
| The installer download (v0.7.0) is older than the source | It has no planner, skins or translations. | Open |
