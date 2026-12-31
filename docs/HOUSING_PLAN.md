# MoneyCraft: housing planner - plan

Written: 2026-12-30 (date read from the system clock)
Last reviewed: 2026-12-30
Status: PLANNED. Nothing in this document is built. No figure in it has been sourced yet.
Read against the code at commit f4fc45d.

Sister document: [HOUSING_APP_ALTERNATIVE.md](HOUSING_APP_ALTERNATIVE.md) (the same topic
as a separate craft app). The decision for now is: build it inside MoneyCraft.

## How to read this plan

- "Must be sourced" means: the figure or rule is not known to this plan. Someone has to
  open the official page named, read it, and record the value with a short quote, the way
  `docs/TAX_SOURCES_US.md` does. Until then the feature shows no number for it.
- "Unverified background" marks a general statement written from memory. It explains why
  a feature is planned. It must not reach the app or the help text before it is sourced.
- No web page was opened when this plan was written (2026-12-30). The official pages were
  read afterwards; see "Status" below. Where a section still says "not read" or "must be
  sourced", look in the source file first.
- German terms are written with ae, oe, ue.

## Status on 2026-12-31

Built: slices H1 to H11, each with the parts left out that are listed below. Planner > Housing asks the two onboarding questions, takes the
monthly costs and shows the total, the share of net income and what is left. The topic
`housing_cost` does the same from the command line and MCP. Since H6 the tab has a bar of sections, one per part. No part is listed
on the tab as "planned". H2 (topic `moving`) uses two source figures: the usual Austrian deposit
of 3 gross monthly rents and the English deposit cap. H3 (topic `energy`) uses typed prices
only; not built from it: typical use without a bill, the split of the yearly running-cost
statement, the district heating price build-up.
H4 (topic `mortgage`) shows the Austrian lending guidance and the US marks as reference
points, not limits; it has one fixed rate, no Bauspardarlehen, no mortgage insurance cost.
H5 (topic `purchase`) works out the Austrian tax and register fees and the Stamp Duty Land
Tax; not built from it: flat or house and new-build or existing as inputs, VAT in the price
of a new-build, family transfers, Scotland and Wales, US state and county taxes.
H6 (topic `rent_or_buy`): no tax on a sale, no US mortgage interest deduction, one rate for
every year; the Austrian rent caps are a note. H7 (topics `wohn_ticket`, `coop_flat`): the
five access conditions and the income limits of 2026 and 2027 are checked; not built: the
bonus points, the documents to bring, Wohnbeihilfe, the income check for the city loan, the
comparison with a purchase, any province but Vienna. H8 (topic `new_build`): the payment
stages of the Bautraegervertragsgesetz; not built: provincial subsidies, building cost
levels, connection charges, payment stages by date. H9 (topic `inherited_home`): Austrian
Grunderwerbsteuer in steps and the upper end of the register fee; not built: tax on rent and
on a sale, estate taxes, UK rules. H10 (topic `uk_home`): Council Tax typed or the Wandsworth
band table, energy at the Ofgem cap, Lifetime ISA, shared ownership; not built: a council
housing checklist, Right to Buy, Local Housing Allowance, Scotland, Wales, Northern Ireland.
H11 was done with H1 to H5: every part adds its lines to the Housing section of the report.

Sources read on 2026-12-30, each value with its page and a quote:

| File | Covers |
| :--- | :--- |
| [HOUSING_SOURCES_AT_RENT.md](HOUSING_SOURCES_AT_RENT.md) | Austria, renting: Betriebskosten list, deposit, agent fees, Richtwert, rent caps, fixed terms |
| [HOUSING_SOURCES_AT_BUY.md](HOUSING_SOURCES_AT_BUY.md) | Austria, buying: transfer tax, land register fees, agent cap, lending guidance, sale tax, new-build payment plans |
| [HOUSING_SOURCES_AT_VIENNA.md](HOUSING_SOURCES_AT_VIENNA.md) | Vienna: municipal and cooperative flats, income limits, district heating, energy tariffs |
| [HOUSING_SOURCES_US.md](HOUSING_SOURCES_US.md) | USA: loan limits, mortgage insurance, closing costs, tax rules for owners, cost burden |
| [HOUSING_SOURCES_UK.md](HOUSING_SOURCES_UK.md) | United Kingdom: stamp duty, council tax, energy cap, deposits, renters' rights, social housing |

These files were written by research agents and have not been checked line by line by a
second reader. Many quotes came through a page-to-text tool. Each file ends with what was
not found or is uncertain. Check a value against its page before it reaches the app.

Findings that change this plan:

- Vienna replaced its allocation system for municipal flats on 22 September 2026 (bonus
  points instead of grounds of need). Slice H7 must be built on the new rules; what this
  plan says about the old ones is out of date.
- The Austrian land register fee exemption for a first home ended on 1 July 2026. Slice H5
  must not offer it for new purchases.
- The Austrian lending rule (KIM-V: 90 % loan to value, 40 % debt service, 35 years) was
  binding only until 30 June 2025 and is guidance since. Slice H4 may show it as a
  reference, not as a limit.
- E-Control's tariff data is not open data; access is on request under its own terms.
  Slice H3 cannot compare suppliers automatically. It can take the user's own prices.
- District heating in Vienna has no choice of supplier; its price is set by decision of
  the Landeshauptmann. H3 treats it as a given price, not a comparison.

## 1. Goal

A person can see what their home costs now, what the next home would cost, and whether
renting or buying leaves them better off over the years, with the rules of the place they
live in.

Who it is for:

- People at a change point: moving out of the parents' home, leaving a shared flat,
  choosing between a private rental, a cooperative flat and buying, planning a house,
  or deciding what to do with an inherited flat or house.
- Employees in Austria (Vienna first) and the USA, because the Planner already knows their
  net pay. London and the UK come later (section 6).

What it will not do:

- No legal advice and no tax advice. Results are estimates for planning, with the same
  note the Planner uses today (`ESTIMATE_NOTE` in `planner/api.rs`).
- No property listings, no search, no links to offers.
- No valuation of a flat or a house. The user types the price or the value.
- No decision on eligibility. For public housing and subsidies it shows a checklist from
  the published rules and says "check with the office".
- No scraping of energy tariffs or mortgage offers. The user types the offers; the app
  compares them.
- No contract review (rental contract, purchase contract, loan contract).

## 2. The onboarding question

Sandra's list mixes two things: where a person lives now, and what they are planning.
The plan keeps them apart as two short questions on one card.

### Question 1: where do you live now?

| Answer | Example in Sandra's words | Type name (proposed) |
| :--- | :--- | :--- |
| Shared flat | student share | `SharedFlat` |
| With parents | hotel mama | `WithParents` |
| Private rental | small rental | `PrivateRental` |
| Public housing | Gemeindewohnung, Wiener Wohnen | `PublicHousing` |
| Cooperative flat | Genossenschaftswohnung | `CoopFlat` |
| Own home, loan running | bought flat or house | `OwnerWithLoan` |
| Own home, no loan | inherited Altbauwohnung or house | `OwnerNoLoan` |
| Not set | question skipped | `NotSet` |

### Question 2: what are you thinking about? (several answers allowed)

| Answer | Example in Sandra's words | Type name (proposed) |
| :--- | :--- | :--- |
| Stay as I am | - | `Stay` |
| Move out, first own flat | leaving hotel mama or the share | `MoveOut` |
| Apply for public housing | register in Wiener Wohnen | `ApplyPublic` |
| Cooperative flat | Genossenschaftswohnung | `Coop` |
| Rent privately | small rental | `Rent` |
| Buy a flat | flat in a newbuild project | `BuyFlat` |
| Build or buy a house | Einfamilienhaus in the burbs | `House` |
| Decide about an inherited home | Altbauwohnung or house inherited | `Inherited` |

### What each answer switches on

"Section" means a section of the Housing tab (section 7). A section that is not switched
on is still reachable; it is only not offered first.

| Answer | Sections offered first | Fields asked | Not shown |
| :--- | :--- | :--- | :--- |
| `SharedFlat` | Monthly cost, Sharing, Moving out | own share of rent and bills, deposit paid | Mortgage |
| `WithParents` | Moving out, Monthly cost (what I pay at home) | contribution at home, savings for the move | Mortgage, Energy |
| `PrivateRental` | Monthly cost, Energy, Rent or buy | rent, running costs, heating type, contract end | - |
| `PublicHousing` | Monthly cost, Energy | rent, running costs | Rent or buy is offered second |
| `CoopFlat` | Monthly cost, Energy, Cooperative flat | monthly charge, entry contribution paid, year moved in | - |
| `OwnerWithLoan` | Monthly cost, Mortgage, Energy | loan balance, rate, fixed until, value typed by the user | Rent or buy |
| `OwnerNoLoan` | Monthly cost, Energy, Inherited home | running costs, repair reserve, value typed by the user | Mortgage |
| Plan `ApplyPublic` | Public housing checklist (Vienna only) | household size, years at the address, income from the Income tab | - |
| Plan `Coop` | Cooperative flat | entry contribution, monthly charge, own funds | - |
| Plan `BuyFlat` | Mortgage, Purchase side costs, Rent or buy | price, own funds, rate | - |
| Plan `House` | House project, Mortgage, Purchase side costs | land, building budget, own funds, commute | - |
| Plan `Inherited` | Inherited home | value, costs of keeping, rent it could earn | - |

Where it is asked: on the first section of the Housing tab, and through a fourth step in
the Planner's first-run guide (section 7.5). Not on the welcome card: that card must stay
one click per button (welcome standard, 3-3-1 pattern).

## 3. Slices

The repo works in slices. Every slice has the same five parts and ships alone:

1. Core model and tests in `crates/moneycraft-core/src/planner/housing/`.
2. A topic in `planner::api::run`, which gives the CLI (`moneycraft-cli plan <topic>`) and
   the MCP tool `finance_plan` the same numbers.
3. A section of the Housing tab in `moneycraft-ui`.
4. Catalog rows in seven languages plus the two pseudo-locales (`i18n/*.tsv`).
5. Docs: sources with quotes, `docs/gaps.md` rows for what is left out, the README feature
   matrix row (Planned, then Partial), `HELP.md`, `CHANGELOG.md`, `docs/TOOLS.md`,
   screenshots taken maximised.

Order and dependencies:

| No. | Slice | Countries | Needs | Sourced figures needed |
| :--- | :--- | :--- | :--- | :--- |
| H1 | Your home: situation and monthly cost | AT, US | - | none |
| H2 | Moving out and sharing | AT, US | H1 | few |
| H3 | Running costs and energy | AT first, US plain | H1 | some |
| H4 | Mortgage and affordability | AT, US | H1 | some |
| H5 | Purchase side costs | AT, US | H4 | many |
| H6 | Rent or buy over time | AT, US | H4, H5 | some |
| H7 | Vienna: public housing and cooperative flats | AT (Vienna) | H1 | many |
| H8 | New-build flat and house project | AT, US plain | H4, H5 | many |
| H9 | Inherited home | AT, US partial | H1, H5 | many |
| H10 | United Kingdom as a country, London housing | UK | all above | very many |
| H11 | Housing in the report exports | all | report export | none |

**H1 is the first slice.** It needs no sourced figure, it gives the other slices their
state and their tab, and it is useful alone.

### H1 - Your home: situation and monthly cost

- User enters: the two answers from section 2; rent or loan payment; running costs
  (Betriebskosten); heating; electricity; internet and phone; household insurance; a
  monthly reserve for repairs (owners); other.
- User gets: housing cost per month and per year; the share of net income (net income from
  the Income tab or the budget); what is fixed and what moves with use; a warning when the
  share is above a level the user sets.
- Countries: AT and US, same sums.
- Must be sourced: nothing for the sums. For the help text only: what counts as
  Betriebskosten in Austria (the list in the Mietrechtsgesetz, read in the RIS legal
  information system) and that the list applies only to some flats.
- Left out: no built-in "housing should cost at most x % of income" rule. A rule of thumb
  is not an official figure. The user sets the level.

### H2 - Moving out and sharing

- User enters: deposit asked, agent fee if any, first furnishing, moving costs, overlap
  months with two rents; for a share: total rent and bills, number of people, room sizes.
- User gets: cash needed on day one; months of saving to get there (reuses `goal` from
  `planner/goals.rs`); a fair split of rent by room size and of bills by head; the monthly
  cost after the move next to the cost today.
- Countries: AT and US.
- Must be sourced: Austria - the legal limit or usual practice for the deposit (Kaution),
  and who pays the agent fee for rentals (unverified background: the party who orders the
  agent pays, since a law change some years ago; law and date must be read in RIS or on
  oesterreich.gv.at). USA - deposit limits are state law; not modelled, the user types the
  deposit.
- Left out: student grants and housing benefits (Studienbeihilfe, Wohnbeihilfe). They get
  a `docs/gaps.md` row.

### H3 - Running costs and energy

- User enters: floor area; heating type (district heating / Fernwaerme, gas, heat pump,
  electricity, oil or pellets); yearly use in kWh from the last bill, or "I do not know";
  up to three offers per energy (base fee per year, price per kWh, first-year bonus,
  binding period).
- User gets: yearly and monthly cost per offer; cost in year one and from year two, so a
  bonus does not hide the real price; the saving from switching; for running costs a split
  into items when the user types the yearly statement.
- Countries: AT first. US: the same calculator with typed prices, no state tables.
- Must be sourced:
  - Whether E-Control publishes its tariff data in a form the app may use (open data,
    terms of use). Until read: the app only names the E-Control tariff calculator and the
    user types the offers.
  - Typical electricity and gas use by household size or floor area, if "I do not know" is
    to give a number (E-Control or Statistik Austria). Without a source that option shows
    no number and asks for the bill.
  - District heating in Vienna: how the price is built (base price, energy price, metering
    fee) and whether the customer can choose a supplier (unverified background: usually
    there is one supplier per network; source: the supplier's published price sheet and
    the price authority).
  - Heating need by building age or energy certificate class (Energieausweis; OIB
    guideline 6), only if an estimate from floor area is wanted.
  - USA: average residential prices per state (U.S. Energy Information Administration),
    only if a default is wanted.
- Left out: no live tariffs, no switching service, no smart-meter import in this slice
  (see section 7.7 for HomeCraft), no solar or feed-in, no energy subsidies.

### H4 - Mortgage and affordability

- User enters: loan amount or price and own funds; interest rate; fixed or variable; term;
  extra payments; for affordability: net income (from the Income tab), other debts (from
  the Safety tab), the share of income the user accepts for housing.
- User gets: monthly payment; total interest; balance year by year; the payment if the
  rate rises by the points the user sets; the largest loan and price that fit the income;
  the own funds still missing.
- Countries: AT and US. The sums are the same; the limits differ.
- Must be sourced:
  - Austria: whether a binding rule or a supervisory guideline on loan-to-value, debt
    service share and term applies in the year shown (Finanzmarktaufsicht, FMA; the
    financial market stability board). Unverified background: such a rule existed and its
    status changed; do not write any figure before reading the FMA page.
  - USA: the ability-to-repay and qualified-mortgage rule (Consumer Financial Protection
    Bureau), conforming loan limits (Federal Housing Finance Agency), when private
    mortgage insurance is required and when it ends (CFPB), FHA loan terms (HUD).
  - Bauspardarlehen terms, only if modelled as a loan type (the wealth screen already has
    a Bausparer as a savings product).
- Left out: no offers from banks, no credit score, no Fremdwaehrungskredit, no
  interest-only loans in the first version.

### H5 - Purchase side costs

- User enters: price; flat or house; new-build or existing; first home or not; agent yes
  or no; loan amount.
- User gets: every side cost as its own line with its source; the total; the own funds
  needed for price share plus side costs.
- Countries: AT and US.
- Must be sourced:
  - Austria: Grunderwerbsteuer (rate and base; Federal Ministry of Finance, BMF), land
    register fee and fee for entering the mortgage (court fees law, read in RIS or on
    oesterreich.gv.at), any time-limited exemption for a first home and its end date,
    agent fee limit for purchases (the estate agents regulation), cost of the contract and
    the trust account (lawyer or notary: no official figure, user types it), VAT in the
    price of a new-build.
  - USA: closing cost items (CFPB closing disclosure explainer); transfer taxes and
    property tax are state and county law: not modelled, the user types them.
- Left out: no state or county tables for the USA; no tax planning.

### H6 - Rent or buy over time

- User enters: rent today and its yearly rise; price, own funds, loan (from H4), side
  costs (from H5); owner running costs and repair reserve; value growth; return on money
  not spent on buying; inflation; years; selling costs.
- User gets: wealth of the renter and of the buyer year by year, in today's money (the
  same after-tax, after-inflation approach as `planner/savings.rs`); the year buying
  overtakes renting, or "never in this period"; which input moves the result most.
- Countries: AT and US.
- Must be sourced:
  - Austria: how rents may rise (index clauses, the kinds of regulated rent, any legal
    cap in force; Mietrechtsgesetz and newer laws in RIS, Federal Ministry of Justice);
    tax on selling a home and the main-residence exemption (BMF).
  - USA: exclusion of gain on the sale of a main home (IRS Topic 701 or Publication 523);
    the mortgage interest deduction is an itemised deduction (IRS Publication 936).
- Left out: USA mortgage interest deduction, because the Planner knows only the standard
  deduction (`docs/gaps.md`: "no itemised deductions"). One return for every year, no bad
  years (same gap as the Savings tab). No forecast of prices or rents: the user sets the
  growth, and the tab shows three cases side by side.

### H7 - Vienna: public housing and cooperative flats

- User enters: household size; years of main residence in Vienna; current living
  situation; household income (from the Income tab); for a cooperative flat: entry
  contribution (Finanzierungsbeitrag), monthly charge, years planned, own funds.
- User gets:
  - Public housing: a checklist against the published conditions (each line: met, not
    met, cannot tell), the documents to bring, and no promise.
  - Cooperative flat: cost over the years next to a private rental and a purchase,
    counting the part of the entry contribution that comes back on moving out; the cost
    of a loan for the entry contribution.
- Countries: AT, city of Vienna. Other Austrian provinces: `not_implemented`, said so.
- Must be sourced:
  - Conditions for the Wiener Wohn-Ticket and for a Gemeindewohnung: residence time,
    income limits by household size, age, residence status, accepted grounds of need
    (Wohnberatung Wien, Wiener Wohnen, wien.gv.at).
  - Income limits for subsidised flats and the year they apply to.
  - Cooperative flats: the yearly write-down of the entry contribution on return and the
    purchase option (Wohnungsgemeinnuetzigkeitsgesetz in RIS; the federation of
    non-profit housing associations).
  - City loans or grants for the entry contribution, housing benefit (City of Vienna,
    MA 50).
- Left out: waiting times (no official figure per case), no application from the app,
  no data sent anywhere.

### H8 - New-build flat and house project

- User enters: for a new-build flat: price, payment stages, completion date, rent paid
  until then. For a house: land price, building budget by trade, side costs, reserve for
  overrun, loan drawn in stages, commute per month.
- User gets: cash needed per stage; the months with two housing costs; total cost with
  reserve; monthly cost after moving in, with the commute; own funds needed.
- Countries: AT; US with typed figures only.
- Must be sourced: the legal payment plan for flats bought before completion
  (Bautraegervertragsgesetz in RIS); provincial housing subsidies for Vienna, Lower
  Austria and Burgenland (each province's housing subsidy office); connection and
  development charges (municipal: user types them). The commuter allowance is an open
  gap of the Income tab and stays one.
- Left out: no building cost per square metre unless an official level figure is found
  (unverified background: Statistik Austria publishes cost and price indices, not prices
  per square metre). No energy standard planning, no plot search.

### H9 - Inherited home

- User enters: value typed by the user; loan left on it, if any; costs of keeping it;
  renovation budget; rent it could earn; share owned.
- User gets: three paths side by side - live in it, let it, sell it - as money per month
  and wealth after the chosen years; the cash needed first (transfer costs, renovation).
- Countries: AT; US partial.
- Must be sourced: Austria - Grunderwerbsteuer on a transfer within the family and the
  land register fee (BMF, RIS); tax on rental income and on a later sale (BMF). USA -
  basis of inherited property (IRS Publication 551) and rental income (IRS Publication
  527); estate and inheritance taxes are partly state law: not modelled.
- Left out: no estate planning, no division among heirs, no valuation. Tax lines that are
  not sourced show "not calculated" and are named in `docs/gaps.md`.

### H10 - United Kingdom as a country, London housing

See section 6 for what a new country needs. Housing parts once the country exists:

- Stamp Duty Land Tax and first-time buyer relief (HMRC, GOV.UK); Scotland and Wales have
  their own land taxes (Revenue Scotland, Welsh Revenue Authority): `not_implemented` at
  first.
- Council tax (set by each council: user types band and amount), leasehold service charge
  and ground rent, energy price cap (Ofgem), shared ownership and savings schemes for
  first-time buyers (GOV.UK), mortgage lending limits (Financial Conduct Authority, Bank
  of England).
- Social housing: rules are set by each council; a checklist only if one London borough
  is chosen as the worked case.

### H11 - Housing in the report exports

- Report exports exist since 2026-12-30 ([EXPORTS.md](EXPORTS.md)): web page, and PDF,
  Word, workbook and designed layout through installed craft apps. The report is built in
  `crates/moneycraft-ui/src/planner_report.rs` (`build`), one `ReportSection` per tab.
- This slice adds a Housing section there: the lines and tables the Housing tab shows,
  with its scope notes. The workbook then gets a Housing sheet without further work.

## 4. Feature list by group

| Group | Feature | Slice |
| :--- | :--- | :--- |
| Situation | Living situation and plans | H1 |
| Situation | Housing cost per month, share of net income | H1 |
| Change | Cash needed to move out; deposit, agent, furnishing | H2 |
| Change | Fair split in a shared flat | H2 |
| Running costs | Betriebskosten statement by item | H3 |
| Running costs | Heating by type; electricity; offers compared over two years | H3 |
| Finance | Loan payment, balance by year, rate rise test, extra payments | H4 |
| Finance | Largest loan and price that fit the income | H4 |
| Buying | Side costs line by line with sources; own funds needed | H5 |
| Decision | Rent or buy, year by year, three cases | H6 |
| Vienna | Public housing checklist | H7 |
| Vienna | Cooperative flat with entry contribution, against rental and purchase | H7 |
| Projects | New-build flat payment stages; house budget with reserve | H8 |
| Inheritance | Live in it, let it or sell it | H9 |
| Country | United Kingdom, London | H10 |
| Output | Housing pages in the report | H11 |

## 5. Country differences

Every cell below is unverified background unless a slice has sourced it. The table says
what the model must be able to express, not what the rules are.

| Topic | Vienna / Austria | USA | London / UK |
| :--- | :--- | :--- | :--- |
| In the Planner today | Yes (`Country::At`, EUR) | Yes (`Country::Us`, USD) | No (section 6) |
| Public housing | Large city-owned stock, open to broad income groups; access by residence time and income limit (to be sourced, H7) | Small, for low incomes, long waiting lists; rent vouchers | Scarce, by need, rules per council |
| Middle form between rent and own | Cooperative flat with an entry contribution, part of it returned | Housing co-ops exist in some cities; not modelled | Shared ownership (part buy, part rent) |
| Rent rules | Several kinds of regulated and free rent, index clauses | State and city law; mostly free | Mostly free; short contracts |
| Usual loan | Fixed for some years or variable; rule on own funds to be sourced | Long fixed rate; mortgage insurance with low own funds | Short fixed periods, then a new rate |
| Tax on buying | Grunderwerbsteuer plus register fees | Transfer taxes by state; closing costs | Stamp duty by price band; different in Scotland and Wales |
| Yearly tax on owning | Low land tax | Property tax by county, often large | Council tax, also paid by tenants |
| Tax help for owners | Little | Interest deduction (itemised), gain exclusion on sale | Gain relief on the main home |
| Running costs | Betriebskosten statement from the landlord or manager | HOA fees for flats; utilities paid directly | Service charge and ground rent on leaseholds |
| Heating | District heating common in Vienna, gas in old buildings | Gas, electricity, oil by region | Mostly gas |
| Energy market | Supplier choice for electricity and gas; regulator has a tariff calculator | By state; many have no choice | Supplier choice under a price cap |
| Level of the rules | Federal law plus province (subsidies) plus city (public housing) | Federal plus state plus county | UK plus nation plus council |

Consequence for the model: a country is not enough. Housing needs a place below the
country. Proposed: `HousingPlace` with `AtVienna`, `AtOther`, `UsAny` at first. The salary
input for Austria already has a `vienna` flag (seen in the MCP tool example in
`crates/moneycraft-mcp/src/mcp_tools.rs`), so the idea is not new to the code.

## 6. What adding London and the UK needs

The Planner has two countries, and several places list them by hand.

| Place | Change |
| :--- | :--- |
| `planner/mod.rs` | `Country::Uk`, `Currency::Gbp`, `code()`, `symbol()` |
| `planner/api.rs` | `parse_country` accepts "uk"; every `match parse_country(...)` gets a UK arm or a clear "not for the UK" error, as `health` does for Austria today |
| New `planner/rules_uk.rs` | Rule table per tax year with sources; `UK_YEARS`. The UK tax year does not match the calendar year (unverified background), so `pick_year` and the year picker need a rule for that |
| New salary module | Income tax, National Insurance, pension auto-enrolment, student loan plans: a full slice of its own, sourced from HMRC and GOV.UK |
| `planner_state.rs` | `PlannerState.uk: CountryPlan`, `CountryPlan::example` for GBP, `newest_year`, `years`, `plan()` |
| `PlanTab::shown_for` | Which tabs exist for the UK (Health and Loans are US only today) |
| `planner_guide.rs` | `steps_done` matches on the country |
| `welcome.rs` | A third country button on the "Plan my finances" card; `welcome_readiness` checks rule tables for `[Country::At, Country::Us]` and must include the UK |
| `i18n/*.tsv` | Country name, currency, every UK term, in seven languages |
| Docs | `docs/TAX_SOURCES_UK.md`, `docs/MONEY_BASICS_UK.md`, README matrix, HELP, gaps |
| Regions | Scotland and Wales differ in income tax and land tax (unverified background): England first, the rest `not_implemented` |

Because `Country` is matched without a catch-all arm in the files read, the compiler will
list most places once the variant is added. The work is large mainly because of sourcing.

## 7. How it fits the code

### 7.1 Core: `crates/moneycraft-core/src/planner/housing/`

A directory, not flat files next to `budget.rs`, so the topic can be lifted out later
(see the alternative plan). All files stay under 600 lines.

| File (new) | Holds | Country |
| :--- | :--- | :--- |
| `housing/mod.rs` | `LivingSituation`, `HousingPlan` (plans, several), `HousingPlace`, re-exports | all |
| `housing/cost.rs` | `HousingCostInput`, `HousingCostReport`, `housing_cost()` | all |
| `housing/moving.rs` | `MoveOutInput`, `MoveOutReport`, `ShareInput`, `ShareReport` | all |
| `housing/energy.rs` | `HeatingType`, `EnergyOffer`, `EnergyInput`, `EnergyReport` | all |
| `housing/mortgage.rs` | `MortgageInput`, `MortgageReport`, `AffordInput`, `AffordReport` | all |
| `housing/rent_vs_buy.rs` | `RentBuyInput`, `RentBuyReport`, `RentBuyYear` | all |
| `housing/rules_at.rs` | `AtHousingRules` per year: side cost rates, deposit rule, lending rule, each with a `Source` | AT |
| `housing/rules_us.rs` | `UsHousingRules` per year: federal items only | US |
| `housing/purchase_at.rs`, `purchase_us.rs` | `PurchaseInput`, `PurchaseReport` with one line per cost | AT, US |
| `housing/vienna.rs` | `PublicHousingInput`, `PublicHousingCheck`, `CoopInput`, `CoopReport` | AT Vienna |
| `housing/project.rs` | `NewBuildInput`, `HouseProjectInput`, reports | AT, US plain |
| `housing/inherited.rs` | `InheritedInput`, `InheritedReport` | AT, US partial |

Conventions taken from the code read:

- Pure functions over plain inputs, no clock, no file, no network (`planner/mod.rs` doc).
- Inputs: `#[derive(Default, Serialize, Deserialize)]` with
  `#[serde(default, deny_unknown_fields)]`, like `UsStudentLoanInput`.
- Amounts through `clean()`, rates through `clean_rate()`.
- Sourced figures live in a rule table with `Source { label, url }` from
  `planner/rules.rs`; no figure is carried to a year it was not published for.
- Each module's doc comment lists what is not calculated, like `student_loan_us.rs`.
- Housing rule tables are separate from `AtRules` and `UsRules`. Reason: tax tables change
  on 1 January; housing rules change on other dates. Each housing figure carries
  "valid from" and "read on".
- Housing code may use `planner::rules`, `clean`, `clean_rate`, `goal`, `savings`. It must
  not use the ledger, the feed, the broker or the command enum.

### 7.2 Topics in `planner::api::run`

`TOPICS` is a fixed-size array of 11 names; it grows with each slice. The MCP schema in
`crates/moneycraft-mcp/src/mcp_tools.rs` lists the topics by hand in an `enum` and must be
kept in step (a test that compares it with `TOPICS` is worth adding in H1).

| Topic (proposed) | Slice | Country needed | Wrapper |
| :--- | :--- | :--- | :--- |
| `housing_cost` | H1 | no | `plain` |
| `move_out`, `flat_share` | H2 | no | `plain` |
| `energy` | H3 | no | `plain` |
| `mortgage` | H4 | no for the payment, yes for limits | `plain` / `with_rules` |
| `purchase_costs` | H5 | yes | `with_rules` |
| `rent_vs_buy` | H6 | yes | `with_rules` |
| `public_housing`, `coop_flat` | H7 | yes, AT only; US gets a clear error with a hint | `with_rules` |
| `house_project` | H8 | yes | `with_rules` |
| `inherited_home` | H9 | yes | `with_rules` |

`with_rules` takes a tax year. Housing topics pass the year whose housing table is used
and the housing sources. A topic that exists for one country only answers the other with
an error and a hint, as `health` and `student_loan` do.

### 7.3 Planner tab or new workspace

Recommended: one new tab, `PlanTab::Housing`, with its own strip of sections inside.

- The Planner has ten tabs today. One more tab is fine; eight more are not.
- The tab needs the country, the tax year, the net income and the debts, which the Planner
  already holds. A separate workspace would have to reach into the same state.
- The Planner already has the whole window to itself (commit e1693fe).

Changes in `planner_state.rs`: `PlanTab::Housing` between `Safety` and `Health`; `ALL` and
`KEYS` grow from 10 to 11 (key `housing`); `label_id` gets `ui.plan.tab.housing`;
`shown_for` stays true for both countries. The screenshot runner takes tab names from
`PlanTab::KEYS` (`app.rs`), so `housing` works there without more code.

New UI files (each under 600 lines; `planner_tabs.rs` is already 890 lines and gets
nothing added): `planner_housing.rs` (section strip, situation card, monthly cost),
`planner_housing_energy.rs`, `planner_housing_loan.rs`, `planner_housing_buy.rs`,
`planner_housing_vienna.rs`, `planner_housing_project.rs`. They use the helpers of
`planner_ui.rs` (`card`, `rows`, `amount`, `rate`, `line`, `warning`, `estimate_footer`),
as `planner_loans.rs` does.

### 7.4 State

New file `crates/moneycraft-ui/src/housing_state.rs`:

- `HousingState { section, at: HousingInputs, us: HousingInputs }`
- `HousingInputs { situation, plans, place, cost, move_out, share, energy, mortgage,
  purchase, rent_buy, vienna, project, inherited }` with `HousingInputs::example(country)`
  as a worked example, like `CountryPlan::example`.

One new field in `PlannerState`: `pub housing: HousingState`. `PlannerState` has
`#[serde(default)]`, so a `planner.json` written before the change still loads. The file
stays `%LOCALAPPDATA%\moneycraft\planner.json`. Keeping all housing inputs in one struct
is what makes a later lift-out cheap.

Values taken from other tabs, never typed twice: net income (Income tab or
`CountryPlan.budget.net_income`), other debts (`CountryPlan.debt`), filing status (USA).
`planner_loans.rs` shows the pattern: it fills the input from the Income tab before the
call.

### 7.5 First-run guide

`planner_guide.rs` has three steps and `steps_done` returns `[bool; 3]`; the progress text
takes `total = 3`; three tests pin this. Change: a fourth step "Your home" that opens
`PlanTab::Housing`. It is ticked when the situation is set or the monthly cost differs
from the example. The array becomes `[bool; 4]`, the three-column layout becomes four
columns or two by two, and the tests are extended. New rows: `ui.plan.guide.home.title`,
`ui.plan.guide.home.text`.

### 7.6 Welcome card

`welcome.rs` keeps its three starter cards and the two country buttons. No housing
question there. Two small changes: the text of the "Plan my finances" card may name
housing, and with H10 a third country button appears. `welcome_readiness` could later
check that a housing rule table exists for the chosen year; not in H1.

### 7.7 Effect on existing tabs

| Tab | Today | Change |
| :--- | :--- | :--- |
| Overview | Six tiles and a to-do list | A seventh tile "Housing: x per month, y % of net income", or it replaces a weaker tile; one to-do line when the share is above the user's level |
| Budget | `BudgetInput { net_income, needs, wants, saving }`, one number for needs | Shows "of which housing" under needs, read from the Housing tab. Needs is not overwritten. A later option: a `housing` field in `BudgetInput` (compatible, because of `serde(default)`) |
| Safety | Emergency fund and debt list | The mortgage is not put into the debt payoff list: the payoff orders are meant for consumer debts. A hint says so |
| Net worth | Free-text `Item { kind, amount }` lists | A button "Add my home and its loan" writes two rows once. It does not keep them in step afterwards; a note says so |
| Goals | One goal | A button "Save for the own funds" fills the goal with the amount from H4 or H5. Stays one goal (open gap) |
| Savings | After tax and inflation | Rent or buy reuses the same approach, so the two tabs agree |
| Retirement | Pension estimates | No change. Living rent-free in old age is a `docs/gaps.md` row |

`docs/gaps.md` already has this kind of row for student loans ("The Student loans tab
stands alone"). Housing must not add a second island: the Budget line and the Overview
tile are part of H1.

Later, outside these slices: HomeCraft (the smart-home app, section 9) records energy use
in its own database and has a CLI. The Energy section could read last year's kWh from it
instead of asking for the bill. Which command gives that number was not checked.

### 7.8 Texts and docs

- Every label is a catalog row first, ids under `ui.plan.house.*`, in `i18n/en.tsv` and
  the six translations plus `en-XA` and `ar-XB`. German housing terms are the originals
  (Betriebskosten, Genossenschaftswohnung), not back-translations. The translations stay
  machine-made and unreviewed; for legal terms that matters more than elsewhere.
- New source files in the format of `docs/TAX_SOURCES_US.md` (read-on date, table of
  source documents with short names, then tables with item, year, value, URL, quote, and a
  "Not found or uncertain" section): `docs/HOUSING_SOURCES_AT.md`,
  `docs/HOUSING_SOURCES_US.md`, later `docs/HOUSING_SOURCES_UK.md`.
- `docs/MONEY_BASICS_AT.md` and `docs/MONEY_BASICS_US.md` get a housing chapter per slice.

## 8. Risks and open questions for Sandra

Risks:

| Risk | Effect | Answer in the plan |
| :--- | :--- | :--- |
| Sourcing load | H5, H7, H8, H9 each need many figures from several offices | H1 to H4 need few; they ship first |
| Rules change during the year | A figure is right in January and wrong in July | Each housing figure has "valid from" and "read on"; a stale table shows a notice |
| Rules below country level | Province, state, county, council | `HousingPlace`; everything else is typed by the user or `not_implemented` |
| It reads as advice | A user acts on a checklist as if it were a decision | Checklist wording, estimate note, no "you qualify" |
| Tab overload | The Planner gets hard to scan | One tab, sections offered by the onboarding answers |
| Scope without end | "Kitchen sink" never ships | Slices; each one ends with a matrix row and gaps rows |
| Translations of legal terms | Wrong term in a language | Originals for German; a gaps row for the rest |

Open questions, each with a recommendation:

1. One question or two in the onboarding (where I live / what I plan)?
   Recommendation: two, on one card, the second with several answers.
2. A tab inside the Planner or its own desk in the DESKS bar?
   Recommendation: a tab, `PlanTab::Housing`, with sections inside.
3. Vienna only, or all of Austria, for H7?
   Recommendation: Vienna only; other provinces answer `not_implemented`.
4. UK: a full country (net pay first) or "housing only" with typed net income?
   Recommendation: full country, as its own project after H9. A half country breaks the
   Income tab and the Overview.
5. Energy offers: typed by the user, or fetched?
   Recommendation: typed. Fetching only if E-Control data may be used and after reading
   its terms.
6. Should the housing cost overwrite "needs" in the budget?
   Recommendation: no. Show "of which housing"; add a `housing` field to the budget later.
7. Estimates from floor area when the bill is unknown (energy, running costs)?
   Recommendation: only with an official figure; otherwise ask for the bill.
8. Name of the tab: "Housing" (Wohnen) or "Home"?
   Recommendation: "Housing". "Home" collides with HomeCraft, the smart-home app.
9. May the first version leave out the USA mortgage interest deduction?
   Recommendation: yes, with a gaps row, until itemised deductions exist.
10. Read energy use from HomeCraft?
    Recommendation: later, as its own small slice, after checking its CLI.

## 9. Existing apps checked on 2026-12-30

Searched: `GOLIATH_MENAGERIE.md`, folder names in `D:\Dev\repos` and
`D:\Dev\repos\_upstream` (home, house, estate, immo, wohn, rent, property, mortgage,
energy), `%LOCALAPPDATA%\Programs\HomeCraft`, the launcher catalog source, and the GitHub
repo lists of `sandraschi` and `storytold`.

| Found | What it is | Covers housing finance? |
| :--- | :--- | :--- |
| HomeCraft (installed 0.5.2, source `D:\Dev\repos\homecraft`) | Smart-home app: devices, plugs, lights, cameras, climate, energy history, automations. Its README calls it the Home Assistant replacement | No. It measures energy use; it does not plan housing costs |
| `home-assistant-mcp` | Superseded by HomeCraft (per the HomeCraft README) | No |
| `rentalshopcraft` | Equipment rental shop, archived into ShopCraft | No |
| `myhomecontrol`, `myhomeserver`, `nest-protect-mcp` (GitHub names) | Not opened; by name, home control and a smoke detector | Not checked |
| `_upstream` | No folder with a housing name | No |

Result: no existing app covers rent or buy, mortgages, purchase costs or public housing.

## 10. Sources to read, per slice

This table was written before any page was opened ("not read" then). The pages have since
been read; addresses, values and quotes are in the five `HOUSING_SOURCES_*.md` files named
under "Status" above. The table stays as the list of what each slice needs.

| Slice | Source | For |
| :--- | :--- | :--- |
| H1 | RIS (Austrian legal information system): Mietrechtsgesetz | List of Betriebskosten, for the help text |
| H2 | RIS; oesterreich.gv.at | Deposit, agent fee for rentals |
| H3 | E-Control | Tariff calculator, data terms, typical use |
| H3 | Vienna district heating supplier price sheet; price authority | How district heating is priced |
| H3 | OIB guideline 6; Statistik Austria | Heating need by building, only if estimates are wanted |
| H3 | U.S. Energy Information Administration | Average prices by state, only if defaults are wanted |
| H4 | FMA; financial market stability board | Lending rule or guideline in force |
| H4 | CFPB; FHFA; HUD | Ability to repay, loan limits, mortgage insurance, FHA |
| H5 | BMF; RIS (court fees law, estate agents regulation); oesterreich.gv.at | Grunderwerbsteuer, register fees, exemptions, agent fee |
| H5 | CFPB | Closing cost items |
| H6 | RIS; Federal Ministry of Justice | How rents may rise |
| H6 | BMF | Tax on selling a home, main-residence exemption |
| H6 | IRS Topic 701, Publications 523 and 936 | Gain exclusion, interest deduction |
| H7 | Wohnberatung Wien; Wiener Wohnen; wien.gv.at | Wohn-Ticket conditions, income limits |
| H7 | RIS: Wohnungsgemeinnuetzigkeitsgesetz; federation of non-profit housing associations | Entry contribution, write-down, purchase option |
| H7 | City of Vienna, MA 50 | Loans for the entry contribution, housing benefit |
| H8 | RIS: Bautraegervertragsgesetz | Payment stages |
| H8 | Housing subsidy offices of Vienna, Lower Austria, Burgenland | Subsidies for building |
| H9 | BMF; RIS | Transfer within the family, rental income, sale |
| H9 | IRS Publications 551 and 527 | Basis of inherited property, rental income |
| H10 | HMRC and GOV.UK | Income tax, National Insurance, stamp duty, reliefs |
| H10 | Ofgem; FCA; Bank of England; one London council | Price cap, lending limits, council tax, social housing rules |
