# MoneyCraft craft-standards overhaul - design

Created: 2026-12-29. Approved by Sandra in chat on 2026-12-29 ("Build the design as proposed;
Austria and USA stay separate modes"; the USA side is for US users of the app).

## Intent

MoneyCraft works as a market terminal but has fallen behind the craft app standards, and its
personal finance side is one euro-only inflation simulator. Bring the app to the current craft
standards (translations, skins, welcome screen, help, README stack) and make it useful for
personal finance planning for two kinds of user: someone living in Austria and someone living in
the USA.

## Goals

1. Every user-visible string comes from a catalog. Seven fleet locales (en, de, fr, es, ja, ko,
   zh) plus `en-XA` and `ar-XB`, on the pinned `craft-i18n` engine with stable `@id` keys, a
   language picker with "Auto", and `docs/i18n.md` listing each locale as
   `machine, unreviewed` until a person reviews it.
2. Skins from the shared `craft-biz-ui` skin set, with the light/dark toggle, readable in every
   skin. The six hand-picked colour functions go; colours come from the skin palette.
3. A welcome screen on the 3-3-1 pattern: cards "Plan my finances", "Track my holdings",
   "Explore markets"; pills from real checks (ledger file opened, market feed last answered,
   AI chat model chosen).
4. A Planner workspace with a country switch, Austria or USA. The switch sets currency, the
   product names and the tax rules. The two countries are separate modes; there is no
   cross-border plan.
5. In-app help rewritten to the seven Help Center sections, plus a plain-language "money
   basics" part per country. The full README stack, with screenshots taken from the app.

## The Planner

Six tools, each a pure function in `moneycraft-core` with tests, shown as tabs in one workspace:

| Tool | Inputs | Result |
|---|---|---|
| Budget | income, fixed costs, variable costs, savings | savings rate, what is left, a 50/30/20 comparison |
| Emergency fund | monthly costs, months wanted, current cash, monthly saving | target, gap, months to reach it |
| Net worth | assets and debts by kind | total, split, change against the last saved snapshot |
| Goals | target amount, date, start amount, expected return | monthly amount needed, in today's money and nominal |
| Debt payoff | debts with balance, rate, minimum; extra payment | payoff order (avalanche and snowball), date, interest paid |
| Retirement | age, retirement age, income, savings, contributions, expected return, inflation | projected pot and yearly income at retirement, after tax and in today's money |

Country rules the tools use:

- **Austria:** gross-to-net salary (income tax brackets, social insurance, 13th and 14th
  salary), Pensionskonto estimate from the contribution base, Abfertigung neu contributions,
  KESt on interest and investment gains, the Bausparer and Festgeld products the existing
  simulator already has.
- **USA:** federal income tax brackets and standard deduction by filing status, FICA,
  401(k) and IRA / Roth IRA contribution limits with catch-up, employer match, long-term
  capital gains brackets, a Social Security estimate from average earnings. State income tax is
  a single rate the user enters; state rules are not modelled.

The existing inflation and savings simulator stays, moved into the Planner as its Austrian
"Savings and inflation" tab, and gets a US twin (checking, high-yield savings, CDs).

## Anti-goals

- No number from memory. Every rate, bracket and limit lives in one data table per country and
  tax year, with the source and the date it was read. The app shows the tax year and the source
  beside any result that uses it.
- Not tax advice. Each Planner result carries a one-line "estimate, not tax or investment
  advice" note. No product recommendations, no "you should buy".
- No invented precision: the Pensionskonto and Social Security figures are labelled estimates
  with the simplifications listed in help.
- No deleted content: existing docs are moved and extended, not dropped.

## Non-goals

Cross-border plans, US state tax rules, tax filing, bank import, and any change to the market
terminal's features beyond translating and skinning what is there.

## Approaches

1. **Shell first, then the Planner, then the docs (chosen).** Split the 4,868-line UI file into
   one module per workspace, move the strings to the catalog, add skins and the welcome screen,
   then build the Planner on the clean shell, then write the docs from the finished app. Each
   block ends green and committed, so a lost session resumes from the plan.
2. Planner first on the old shell. Shows new features sooner, but every new screen would be
   written with literals and old colours and then rewritten.
3. Rewrite the UI crate from the craft scaffold. Cleanest result, but discards working
   terminal screens that only need translating and skinning.

## Constraints

- Fleet rules: 10 files per commit, `.bak` copies before a 3+ file edit, LF, no em dash, ASCII
  in UI source, work on `master`, one agent per repo, another agent verifies.
- `moneycraft-ui` also builds for the browser (`apps/moneycraft-web`). Whatever the skin and
  i18n crates need must compile for `wasm32`, or sit behind a `cfg` with a plain fallback.
- Source files stay under 800 lines; the UI split is a prerequisite, not polish.
- egui 0.37; `craft-i18n` at the rev in CRAFT_SHARED_CRATES.md; `craft-biz-ui` at the rev
  devcraft uses, recorded in `docs/DEVELOPMENT.md`.

## Calls made by the builder (Claude), not decided by Sandra

- The three welcome cards and three pills named above.
- The six Planner tools and their inputs.
- State income tax as one user-entered rate.
- Tax tables for the tax years 2026 and 2027 if both are published at build time, else the
  newest published year only.
- Translations for the six non-English locales are machine translations by the building agent
  and are marked unreviewed.

## Order of work

1. Split the UI file into modules (no behaviour change; tests before and after).
2. i18n engine and catalogs.
3. Skins and light/dark.
4. Welcome screen.
5. Planner core (rules tables, six tools, tests).
6. Planner workspace UI, plus MCP/CLI commands for the six tools.
7. Help, README stack, screenshots, gates file, justfile.
8. Gates, session log, plan tick.
