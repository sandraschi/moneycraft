# Changelog

Every release, newest first. The notes of the newest release are also in
[CHANGELOG_LATEST.md](CHANGELOG_LATEST.md).

## Unreleased

Work of 2026-12-29, in the source but not in a download yet.

### Added

- Planner workspace for personal finance in Austria and the USA, as separate modes with their
  own numbers: overview with next steps, net pay, budget, emergency fund, debt payoff, net
  worth, goals, long-term saving after tax and inflation, and a retirement estimate.
- Rule tables for the tax years 2026 and 2027 for both countries. Every figure has its official
  source and quote in `docs/TAX_SOURCES_AT.md` and `docs/TAX_SOURCES_US.md`.
- The planner on the command line (`moneycraft-cli plan`) and as the MCP tool `finance_plan`.
- Translations: every screen reads its texts from a catalog (`i18n/en.tsv`, 981 rows). German,
  French, Spanish, Japanese, Korean and Chinese catalogs, machine-translated and not yet
  reviewed. Language picker with an automatic setting.
- 11 skins shared with the other craft apps, each with a light and a dark partner
  (View > Skin). Charts and all screens take their colours from the skin. Ctrl + mouse wheel
  zooms the window.
- Welcome screen: three starts (planner, portfolio, terminal), three readiness checks, a
  remembered "show on startup" choice. Help > Welcome Screen... opens it again.
- Welcome screen and first steps, 2026-12-30: the welcome screen has a header band with a
  drawn chart, a picture on each starter card and filled main buttons; the "Plan my finances"
  card asks for the country (Austria or USA) and opens the Planner for it. The pills and the
  Enter button stay in view when the window is small. The Planner Overview starts with the
  guide "Make this plan yours": three steps (pay, month, cushion and debts), each ticked when
  its numbers differ from the worked example, with a button to its tab and a "Hide this guide"
  choice that is saved with the plan. The overview tiles fill the width in even rows, carry a
  colour stripe, and the emergency fund tile shows a progress bar.
- Planner, 2026-12-30: while the Planner is open the market ribbon, the news wire, the command
  bar and the index list are hidden, so the plan has the whole window. The language picker
  sits in the menu bar there, and a plan that cannot be saved is reported at the top of the
  Planner. The other desks are unchanged. `--screenshot` opens the window maximised.
- Plan report, 2026-12-30: Planner > Export report writes the whole plan, in the window's
  language, to `Documents\MoneyCraft\`. The web page is written by MoneyCraft; PDF and Word are
  made by WordCraft, the Excel workbook (one sheet per section, amounts as numbers) by
  GridCraft, the designed PDF and the DesignCraft document by DesignCraft, each through the
  app's command-line tool and only when the app is installed. Also from the command line:
  `moneycraft --export-plan PATH [--designed] [--example]`. Kinds, how the apps are found and
  the limits: `docs/EXPORTS.md`.
- Plans, 2026-12-30, nothing built: `docs/HOUSING_PLAN.md` (a housing planner inside
  MoneyCraft, in eleven slices) and `docs/HOUSING_APP_ALTERNATIVE.md` (the same as its own
  app). No figure in them is sourced yet.
- Housing, 2026-12-31, first slice: Planner > Housing asks where you live now and what you
  are thinking about, takes the monthly costs of the home and shows the total, the share of
  net pay and what is left, with a warning level you choose. Also as the topic
  `housing_cost` (`moneycraft-cli plan housing_cost`, `finance_plan`), as a tile on the
  Overview, a fourth step in the first-run guide and a section in the report. The other
  slices of `docs/HOUSING_PLAN.md` are not built.
- Housing, 2026-12-31, slices H2 and H3: Planner > Housing has "Moving out and sharing" (cash
  needed on day one, months of saving, rent split by room size and bills by head; the deposit
  assumed as usual in Austria or at the legal cap in England when none is typed) and "Energy
  offers" (today's contract against up to two offers, first year and after, from typed
  prices). Topics `moving` and `energy`; lines in the Housing section of the report; seven
  languages (59 rows).
- Housing, 2026-12-31, slices H4 and H5: Planner > Housing has "Buying a home": the side costs
  of a purchase line by line (Austria: Grunderwerbsteuer, land register fees, agent limit;
  United Kingdom: Stamp Duty Land Tax; USA: typed closing costs against the usual range), the
  loan and own funds needed, the monthly payment, interest, payoff, a rate-rise test, the
  largest loan for your income and the reference points of the country. Topics `purchase`
  and `mortgage`; lines in the report; seven languages (67 rows).
- Housing, 2026-12-31, slices H6 to H10: the Housing tab has a bar of sections. New: "Rent or
  buy" (topic `rent_or_buy`), Vienna's Wohn-Ticket checklist and cooperative flats (topics
  `wohn_ticket`, `coop_flat`), "New build and house" (topic `new_build`), "Inherited home"
  (topic `inherited_home`), and for the United Kingdom Council Tax, leasehold, energy cap,
  Lifetime ISA and shared ownership (topic `uk_home`). 27 planner topics. Lines in the report;
  seven languages (194 rows). `--plan-tab housing:PART` opens a part of the tab.
- Long illness, 2026-12-31: Planner > Safety has a card "If you fall ill for a long time" for
  all three countries: who pays in which order, for how many weeks, about how much per month,
  the waiting period for the Austrian invalidity pension, how long the cash lasts, and the
  steps with deadlines. Also as the topic `sickness` and as a report section once the answers
  are changed. Pensions and US disability insurance are named without an amount.
- More pension rules for Austria and the United Kingdom (Planner > Retirement, topic
  `pension_extras`): Ausgleichszulage, Schwerarbeitspension, Langzeitversichertenpension,
  Fruehstarterbonus, Kindererziehungszeiten, Pensionssplitting and Teilpension; Pension Credit,
  voluntary contributions for missing years with cost and payback, National Insurance credits
  and deferring. Each with how well your answers fit and the official page.
- Work in change (Planner > Safety, topic `work`): what a pay cut does to the plan, what a
  retraining costs against your cash, a basic income as a line of income, the Austrian
  Weiterbildungszeit, and links to published occupation outlooks with their dates
  (`docs/WORK_SOURCES.md`). The app shows no forecast figures and gives no verdict on a job.
  Both cards in seven languages (61 rows).
- Losing a job, 2026-12-31: Planner > Safety has a card "If you lose your job" for all three
  countries: the benefit per month, for how many weeks, the wait at the start, what follows
  (Notstandshilfe, Universal Credit), statutory redundancy pay in the United Kingdom, the
  share of take-home pay it replaces, how long the cash lasts, and a numbered list of steps
  with deadlines. Also as the topic `job_loss` and as a report section once the answers are
  changed. USA: five example states or your own weekly figure.
- Support finder, 2026-12-31, first part: Planner > Support for Austria with Vienna. A few
  answers about the household give a list of public support that looks likely or is worth
  checking: Ausgleichszulage, pension bonus, Wiener Mindestsicherung, prescription fee
  exemption and cap, ORF fee exemption with the social tariff for electricity, Kulturpass,
  Mobilpass, Pflegegeld, Behindertenpass, the refund of social insurance contributions and
  senior tickets. Each entry has its income limit, an amount where one can be worked out,
  where to apply and its official page; little-used ones are marked. Also as the topic
  `support` (`moneycraft-cli plan support --country at`, `finance_plan`) and as a section
  of the report. Second part, same day: the United Kingdom (20 entries, rules of England for
  2026 to 2027 with the Scottish replacements named: Pension Credit, Universal Credit, Council
  Tax discounts, winter payments, help with NHS costs, bus pass, disability and carer
  payments) and the USA (17 entries, federal only: SSI, Medicare Savings Programs, Extra
  Help, SNAP, LIHEAP, Lifeline, tax credits, health cover after a job loss, Medicaid for
  long-term care). New answers: savings, Scotland, caring for someone. Not built: other
  Austrian cities and Laender, Wales and Northern Ireland, US state rules.
- United Kingdom, 2026-12-31: a third country in the Planner, in pounds, for the tax year
  6 April 2026 to 5 April 2027. Income: income tax (England, Wales, Northern Ireland),
  National Insurance and the workplace pension contribution. Retirement: State Pension age
  from the date of birth, the new State Pension from qualifying years or from the official
  forecast, putting it off, and a pension pot with the tax-free lump sum. On the command line
  and in `finance_plan` as `--country uk`. Scottish income tax by a tick box (`docs/TAX_SOURCES_UK_SCOTLAND.md`). Not built: student finance, any
  other tax year. Sources in `docs/PENSION_SOURCES_UK.md`, `docs/SOCIAL_SOURCES_*.md` (read
  from official pages, not yet checked by a second reader, the social ones not yet used by
  the app) and the plan in `docs/UK_AND_SOCIAL_PLAN.md`.
- Housing sources, 2026-12-30: official pages read and recorded with quotes in
  `docs/HOUSING_SOURCES_AT_RENT.md`, `_AT_BUY.md`, `_AT_VIENNA.md`, `_US.md` and `_UK.md`.
  Not yet checked by a second reader; not yet used by the app.
- Excel workbook of the plan report, 2026-12-31: rebuilt with a summary sheet (key figures,
  spending per group with a chart, links to every sheet), a coloured and formatted sheet
  per section, a cash flow sheet and a PivotTable of it. Layout and limits:
  `docs/EXPORTS.md`.
- Planner, USA: a Health tab and the topic `health` (`moneycraft-cli plan health --country us`,
  MCP `finance_plan`), added 2026-12-30. From the plan's premium, deductible, coinsurance and
  out-of-pocket maximum it shows a typical year and the worst year, checks whether the plan
  counts for a health savings account, applies the HSA limit, and shows the federal tax a
  pre-tax premium and an HSA save. Legal limits for 2026 and 2027 are from IRS Rev. Proc.
  2025-19 and 2026-24 and the CMS guidance of January 29, 2026 (`docs/TAX_SOURCES_US.md`,
  sections 7 and 7a). Not calculated: copays, care outside the network, premium tax credits,
  Medicare, Medicaid. The tab is hidden for Austria.
- Planner, USA, 2026-12-30: the Income tab and `plan salary` take the health insurance premium
  and the worker's own HSA contribution off the take-home pay, with the tax they save. New
  input fields `health_premium`, `health_premium_pretax`, `hsa_contribution` and
  `hsa_via_payroll`; the report shows both amounts. A tick box on the Income tab switches it
  off. The pre-tax treatment of the premium is now sourced from IRS Publication 15-B (2026),
  and IRS Notice 2026-5 is cited for bronze and catastrophic Marketplace plans counting for an
  HSA from 2026 (`docs/TAX_SOURCES_US.md`, section 7a).
- Planner, USA, 2026-12-30: a Student loans tab and the topic `student_loan`
  (`moneycraft-cli plan student_loan --country us`, MCP `finance_plan`). For one balance, rate
  and income it compares four federal repayment plans (Standard, Tiered Standard, Repayment
  Assistance Plan, Income-Based Repayment): payment now, months, total paid, interest, and any
  balance forgiven at the end. It shows which plans are closed to borrowers with a loan from
  July 1, 2026 on, and works out the student loan interest deduction with its income limits
  for 2026 and 2027. Figures are from StudentAid.gov, the HHS poverty guidelines, IRS Rev.
  Proc. 2025-32 and 2026-35 (`docs/TAX_SOURCES_US.md`, section 10). Not calculated: parent PLUS
  and consolidation loans, PAYE, ICR, Public Service Loan Forgiveness, private loans. The tab
  is hidden for Austria.
- Planner overview: a card that points to UbiCraft, in all seven languages.
- Command Palette: an entry that opens the Planner.
- Help: a Money Basics tab with the five steps and a short summary per country.
- Start options for the desktop app: `--workspace`, `--country`, `--plan-tab`, `--skin`,
  `--lang`, `--welcome`, `--screenshot`.
- Documents: `docs/TOOLS.md`, `docs/ARCHITECTURE.md`, `docs/DEVELOPMENT.md`,
  `docs/MONEY_BASICS_AT.md`, `docs/MONEY_BASICS_US.md`, `docs/i18n.md`, `docs/gaps.md`,
  `llms.txt`, a `justfile`, and this changelog.

### Changed

- Planner inputs on the command line and over MCP refuse a field name they do not know.
- Austria, retirement: a field for the regular pension age (women born 1964 to June 1968 have
  60.5 to 64.5); the bonus for working longer stops after three years.
- A new ledger is created in the app data folder, not in the folder the program was started
  from. A ledger already in the start folder is still used. `status` shows the file.
- The AI workflow, backtester and derivatives screens and the news wire say in the window that
  they show example data.
- The header no longer shows a port. Nothing listens on port 14117.
- `HELP.md` uses the seven standard headings; `PRD.md` moved into `docs/PRD.md`.
- The app starts on the Planner (before: the wealth simulator).
- The README has a dated status, a feature matrix (Implemented / Partial / Planned) and
  screenshots. The earlier README text is kept in the file.
- The window title and the banner say MoneyCraft; the name of another company's terminal was
  removed from the interface texts.
- The UI code is split into one module per screen.

### Fixed

- The status bar no longer overlaps its own text, and toolbars wrap on narrow windows.
- The Austrian monthly tax base uses the unrounded social insurance amount, which matches the
  Ministry of Finance calculator to the cent in the tested cases.
- Dialogs and collapsing sections keep fixed ids, so they should keep their position and open
  state when the language changes (not yet tested with a live switch).
- The Wealth screen fits the window at the default size.
- Removed the unused dependencies `rusqlite` and `thiserror` from the manifests.
- `docs/commands.md` lists the Command Palette commands; the fleet commands and i18n gates pass.
- README and HELP point to UbiCraft for scenario planning of the whole economy.
- Austrian retirement counts single months: 0.425 % per month before or after the regular age,
  and the earliest start follows the date of birth (62, rising to 63 for people born from April
  1965). Sources: APG section 5 and the Pensionsversicherung page, in `docs/TAX_SOURCES_AT.md`.
  Before this, 62 was offered to everyone, which is no longer the rule.
- A test shows that every dialog keeps its window when the language changes.

## 0.7.0 - 2026-12-22 (pre-release)

Changes since v0.1.0.

### Added

- Paper trading only. Live orders are refused, and nothing here is financial advice.
- Your real holdings in a local ledger, with import and valuation.
- Stock universe, 20 currencies, and Yahoo prices delayed by 15 minutes.
- Paper broker in the core, the CLI and MCP.
- Menu bar, Help, operator manual, and a readable light theme.
- An MCP bundle for Claude Desktop.
- First per-user installer.

### Changed

- MCP server: the protocol version is negotiated with the client instead of being hardcoded,
  so clients on an older protocol can connect.

## 0.1.0 - 2026-11-06 (alpha, pre-release)

First published version. Its contents were not recorded in a changelog.
