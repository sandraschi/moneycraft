# MoneyCraft: United Kingdom, social provision and work - plan

Written: 2026-12-31 (date read from the system clock). Asked for by Sandra on 2026-12-31:
the UK as a country with state pension rules; unemployment rules and procedures for all
countries; invalidity; Ausgleichszulage; an explanation of Austrian social provision;
little-known support such as the Vienna Kulturpass and help for senior citizens; and
employment and career paths in view of AI, with a link to a basic income.

Status: sources read, nothing built yet. This file is the order of work.

## 1. Sources

Read on 2026-12-31 from official pages, each value with its page and a quote:

| File | Covers |
| :--- | :--- |
| [PENSION_SOURCES_UK.md](PENSION_SOURCES_UK.md) | New State Pension, pension age timetable, deferral, credits, Pension Credit, workplace pensions |
| [SOCIAL_SOURCES_UK.md](SOCIAL_SOURCES_UK.md) | Jobseeker's Allowance, Universal Credit, redundancy, sick pay, disability, smaller entitlements |
| [SOCIAL_SOURCES_AT_WORK.md](SOCIAL_SOURCES_AT_WORK.md) | Arbeitslosengeld, Notstandshilfe, Krankengeld, invalidity, Schwerarbeit, Weiterbildungszeit, Teilpension |
| [SOCIAL_SOURCES_AT_SUPPORT.md](SOCIAL_SOURCES_AT_SUPPORT.md) | Ausgleichszulage, Mindestsicherung, Pflegegeld, exemptions, Kulturpass, Mobilpass, senior and family support |
| [SOCIAL_SOURCES_US.md](SOCIAL_SOURCES_US.md) | Unemployment insurance, COBRA, SSDI, SSI, Medicare help, smaller entitlements |
| [HOUSING_SOURCES_UK.md](HOUSING_SOURCES_UK.md), section 11 | UK income tax and National Insurance 2026 to 2027 |

These files were written by research agents and have not been checked line by line by a
second reader. Each ends with what was not found. Known gaps: several US sites refused
automated reading (SNAP limits, SSDI credit counts, LIHEAP); Wiener Linien prices for the
Mobilpass; UK income tax for 2027 to 2028; Scottish income tax.

Rule, as for the tax tables: a figure reaches the app only with its source, for the year
it was published for. Nothing is carried forward to another year.

## 2. Slices, in order

| Slice | What the user gets | Needs |
| :--- | :--- | :--- |
| U1 | UK pay and pension from the command line and MCP: `salary`, `retirement`, `rules` with `--country uk` | PENSION_SOURCES_UK, HOUSING_SOURCES_UK 11 |
| U2 | UK as the third country in the Planner: Income, Budget, Safety, Housing, Net worth, Goals, Savings, Retirement in pounds; report and exports | U1 |
| S1 | Support finder: "what am I entitled to", per country, filtered by a few answers, with a "little known" group (Kulturpass first) | SOCIAL_SOURCES_AT_SUPPORT, _UK, _US |
| S2 | Losing a job: what you get, for how long, and the steps to take, per country | SOCIAL_SOURCES_AT_WORK, _UK, _US |
| S3 | Sickness and invalidity: what applies, in which order, how to apply | same |
| S4 | Austrian pension extras: Ausgleichszulage check, Schwerarbeit and long insurance, child-raising months, Teilpension | SOCIAL_SOURCES_AT_WORK, _AT_SUPPORT |
| S5 | UK pension extras: Pension Credit check, filling gaps with voluntary contributions, deferring | PENSION_SOURCES_UK |
| W1 | Work and income shocks: "what if my pay drops or stops", retraining cost and public support, a basic income line in the budget with a hand-over to UbiCraft | S2; published occupation studies, to be sourced |

Each slice is built, checked and committed on its own. U1 and U2 come first because the
UK is asked for by name and S1 to S5 need the country to exist.

## 3. U1 and U2: the United Kingdom

Decisions:

- `Country::Uk`, currency pounds (`Currency::Gbp`), paper A4.
- Tax year 2026 to 2027 is entered as year 2026 (the year it starts, 6 April 2026).
  Year 2027 is not offered for UK pay: the 2027 to 2028 income tax and National
  Insurance figures were not read. The proposed State Pension rate for 2027 to 2028 is
  shown as "proposed" in the rules, not used in the estimate.
- Scope: England, Wales and Northern Ireland rates of income tax. Scotland has its own
  bands, which were not read; the Income tab says so.
- Pay: gross yearly pay, less a workplace pension contribution as a share of qualifying
  earnings (default 5 %, taken before income tax, not before National Insurance; this is
  one of several schemes in use and the tab says which one is assumed), Personal Allowance
  with its taper above 100,000, three bands, employee National Insurance category A.
  Shown: net per year and month, employer National Insurance and employer pension
  contribution as cost to the employer. Not built: student loan repayments, Marriage
  Allowance, benefits in kind, the High Income Child Benefit Charge, Scottish rates.
- State pension: qualifying years so far plus the years until pension age, capped at 35;
  under 10 years gives nothing; amount = full weekly rate x years / 35. Pension age from
  the date of birth by the official table (66, the monthly steps to 67, 67, the steps to
  68, 68). Deferring adds 1 % for every 9 weeks. Not built: the starting amount for
  records before 2016 and the contracted-out deduction; the tab tells people with such
  records to use the official forecast and offers a field for the forecast amount.
- Workplace pension: balance now, contributions as a share of qualifying earnings
  (employee and employer, minimum 5 % and 3 %), return and inflation as assumptions,
  balance at retirement in today's money, a quarter tax-free up to the official cap.
- Tabs for the UK: all except Health and Student loans (US only today). UK student loan
  repayment plans are a later slice.
- Housing tab: works as it is; the example is in pounds.

Code: `planner/rules_uk.rs`, `planner/salary_uk.rs`, UK parts in `planner/retirement_uk.rs`;
`planner::api` gains the country; `PlannerState.uk`; every `match` on the country gets a
third arm. New strings in seven languages in the same change.

## 4. S1: support finder

A list of entitlements per country. Each entry: what it is, who qualifies (age, income
limit as a number, household, place), what it gives, how and where to apply, how long it
lasts, and its source. A few answers filter the list: age, net income per month,
household size, city (Vienna has its own entries), pension or not, disability or care
need. Entries are marked "likely", "check" or "not for you"; the app never says a person
is entitled, only that the published conditions look met.

Groups: income top-ups, health costs, housing and energy, getting around, culture and
learning, family, care. A "little known" mark is set by hand for entries with low uptake;
the Vienna Kulturpass is the first: free entry to partner museums and a ticket quota at
theatres, cinemas and concert halls, for people under the income limit, issued by the
listed offices for one year (two for pensioners).

Austria first (with Vienna), then the UK, then the USA where the sources have gaps.

The data lives in the core crate as a table with sources, the same way the tax rules do,
so the command line and MCP can answer "what could this household claim".

## 5. S2 and S3: losing a job, sickness, invalidity

Per country: an estimate where the rule is a formula (Austria: basic amount as a share of
daily net income, family supplements, duration by age and insured years, then
Notstandshilfe; UK: New Style Jobseeker's Allowance and Universal Credit standard
allowance with the taper; USA: state law, with the five example states from the source
file and a field for the user's own state figure) and a checklist of steps with deadlines
(Austria: report to the AMS at the latest on the first day without work, MeinAMS, the
waiting period after quitting, the side-job restriction since 2026; UK: claim online, the
five-week wait and the advance; USA: file with the state, weekly certification, COBRA and
the Marketplace window). The result feeds the Safety tab: months the plan holds on the
benefit plus the emergency fund.

Sickness and invalidity are explained as a sequence (employer's sick pay, then the
insurance benefit, then rehabilitation or pension) with amounts where published.

## 6. W1: work, AI and a basic income

What can be sourced is shown; what is forecast is labelled as a named study with its date.

- Income shock: a switch on the Budget and Safety tabs, "pay drops by X %" or "pay stops",
  using S2.
- Retraining: cost of a course and months without pay against the public support of the
  country (Austria: Weiterbildungszeit and AMS support; UK and USA to be sourced).
- Occupation outlook: only as links to published estimates (OECD, ILO, AMS, BLS), with
  the publication date. The app gives no verdict on a person's job.
- Basic income: one line in the budget, "with a basic income of X per month", and the
  existing card that opens UbiCraft for the modelling.

Hiring and career paths as advice are not planned: there is no official source for them.

## 7. Open questions for Sandra

1. UK scope: answered by Sandra on 2026-12-31: include Scotland. Built as a tick box on the
   Income tab (`docs/TAX_SOURCES_UK_SCOTLAND.md`).
2. Support finder: answered by Sandra on 2026-12-31: Vienna only; other cities and Laender
   are to be done and the app says so.
3. W1: answered by Sandra on 2026-12-31: links only. The app links to published occupation
   studies and shows no forecast figures.

## 8. Status, 2026-12-31

- U1 and U2 are built and pushed: `--country uk` for `salary`, `retirement` and `rules`,
  and the United Kingdom in the Planner with its own Income and Retirement tabs, example
  plan, report sections and welcome button. Built as decided in section 3, with England,
  Wales and Northern Ireland only, until question 1 is answered.
- S1, first part, is built: the support finder for Austria with Vienna
  (`crates/moneycraft-core/src/planner/support/`, Planner > Support, topic `support`).
  15 entries. Found while building:
  - One income figure is compared with every limit. The offices count income differently
    (the Ausgleichszulage counts the gross pension, the Kulturpass counts transfers, the
    OBS deducts rent). The tab says what to count; the entries say "likely", never "yes".
  - Figures read for 2026 only (Mindestsicherung, Kulturpass, prescription fee cap, ticket
    prices) are used for 2027 too and the entry shows "Figures of 2026".
  - The ORF limit for 2026 is worked out as the Ausgleichszulage standard plus 12 %, the
    rule the OBS page states; the 2027 result matches the published table to the cent.
  - The pension bonus for a couple with 30 to 39 contribution years has no figure in the
    sources; such a household gets "worth checking" without a limit.
  - Children are taken as under 14 for the Kulturpass factor (0.3); a child over 14 counts
    0.5 there and is not asked for.
- S1, second part, is built (2026-12-31): the support finder for the United Kingdom
  (`support/uk.rs`, 20 entries) and the USA (`support/us.rs`, 17 entries), on the same tab
  and topic. Three answers were added: savings, Scotland, caring for someone. Found while
  building:
  - United Kingdom: rules of England, tax year 2026 to 2027. Scotland is a tick box: it
    changes the bus pass (from 60) and the winter payments, and every entry names its
    Scottish replacement. Wales and Northern Ireland are named where the sources name them
    and are otherwise not worked out.
  - State Pension age is taken as reached at 67, or at 66 when a State Pension is drawn; at
    66 without one the entries tied to it come as "worth checking".
  - Universal Credit is worked out without help with rent and with the income taken as
    take-home pay; above the point where that reaches zero the entry stays "worth checking",
    because help with rent moves the limit.
  - Pension Credit: each 500 of savings above 10,000 counts as 1 a week; a part of 500 is
    not counted (inference, the page does not say).
  - Free prescriptions in Scotland could not be confirmed: nhsinform.scot refuses automated
    reading (403, tried twice on 2026-12-31). The entry says so.
  - USA: federal programs only. For programs the states run (SNAP, LIHEAP, Weatherization)
    no income limit was readable, so "worth checking" is triggered by a yardstick of this
    app: a federal test is met (SSI, Medicare Savings Programs, Extra Help, 135 % of the
    poverty guideline for one person) or the income is below the EITC limit for the
    household. The poverty guideline is known for one person only (derived from the
    Lifeline figure of 21,546 at 135 %).
  - The SSI and Medicare Savings resource limits used for 2026 are the ones read as
    effective 1 January 2027 (SSI) and for 2026 (Medicare Savings).
  - No UK or US entry carries the "little known" mark: the pages read give no take-up
    figures, and the mark is not set on a guess.
- S2 is built (2026-12-31): `planner/job_loss.rs`, topic `job_loss`, Planner > Safety >
  "If you lose your job", report section. Found while building:
  - Austria: the AMS takes the pay of the months before the last 12; the estimate takes
    today's pay. The net income is worked out with the app's own tax table for the year.
    The highest assessment basis (6,825, special payments included) was found for 2026 only
    and is used for 2027 too. The top-up for a low benefit follows the two ceilings (60 %,
    80 % with family supplements).
  - United Kingdom: Jobseeker's Allowance is taken off Universal Credit, so the higher of
    the two is shown. Two years with the employer stand in for the National Insurance
    condition. Redundancy pay counts full years back from today's age.
  - USA: the federal table gives a formula for California, Texas and Massachusetts only;
    for California the lower end (one twenty-sixth) is used. Massachusetts is taken as half
    the weekly wage of the high quarter. Other states need the person's own figure.
  - The result does not change the emergency fund card; it reads its costs and cash.
- S3 is built (2026-12-31): `planner/sickness.rs`, topic `sickness`, Planner > Safety >
  "If you fall ill for a long time", report section. Found while building:
  - Austria: the Krankengeld page gives shares of an assessment basis but no ceiling and no
    worked example. The estimate takes the monthly pay up to the general contribution
    ceiling, reads the supplement for special payments as a basis raised by one sixth, and
    applies the wage tax rule of the page (30 a day free, 20 % above). Rehabilitationsgeld
    and the pension have no published formula that works without the insurance record.
  - United Kingdom: ESA is taken off Universal Credit, so the higher is shown, as for job
    loss. The assessment outcome cannot be predicted; the last line is the favourable case
    and says so.
  - USA: the sources name no federal sick pay and only California's state program; SSDI has
    no formula in the sources. Three lines, one amount (SSI).
- Built on 2026-12-31: S4 and S5 as "More pension rules" (topic `pension_extras`), W1 as "Work in change" (topic `work`) with links only. Open in them: Savings Credit, the contracted-out deduction, widow and orphan pensions; retraining support in the UK and the USA is linked, not worked out; no IMF report and nothing for Scotland, Wales and Northern Ireland was read for W1.
