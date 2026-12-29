# Money basics for Austria

A plain-language guide to planning your own money as an employee in Austria. Amounts are in EUR.
Every section ends with the MoneyCraft Planner tab that does the sum for you.

## 1. How to read this guide

- Everything here is an estimate for planning. It is not tax advice, not investment advice and
  not a pension statement.
- Tax years: MoneyCraft has rule tables for 2026 and 2027 only. Another year is refused; figures
  of one year are never used for another. The figures were read from official pages on 2026-12-29.
- Every tax figure comes from [TAX_SOURCES_AT.md](TAX_SOURCES_AT.md), which gives the official
  source and a quote for each one. This guide links its sections instead of repeating web
  addresses. Read its list [Not found or uncertain](TAX_SOURCES_AT.md#not-found-or-uncertain)
  before you rely on a number.
- The worked examples are real output of the calculator (`moneycraft-cli plan ...`).

The calculator assumes an employee (Angestellte, a salaried worker) with 14 equal salaries a
year, no children, and the default settings of the Finance Ministry's Brutto-Netto-Rechner
(gross-to-net calculator). Not covered:

- Familienbonus Plus (the tax credit for children), Pendlerpauschale (the commuter allowance)
  and benefits in kind (Sachbezug).
- Sonderausgaben (special expenses you can deduct). The source file could not confirm whether a
  flat 60 EUR Sonderausgabenpauschale still applies, so it is not applied.
- The Arbeitnehmerveranlagung (the yearly tax assessment you file after the year). It can refund
  more to low earners, for example through the Zuschlag zum Verkehrsabsetzbetrag. Only the
  monthly payroll is modelled.
- The net pension. The pension is shown gross; health insurance and wage tax still come off.
- The cost of care in old age (help at home, nursing homes) and the Pflegegeld.
- The insurance months needed for the early pension, and its protected cases.
- The step-by-step rise of the retirement age for women born 1964 to 1968 is not worked out
  from a date of birth: enter your own regular pension age on the Retirement tab (65 unless
  you change it).
- Self-employment, several jobs, and anything outside a plain employment contract.

In MoneyCraft: the Overview tab shows your results side by side and what to do next.

## 2. From gross to net pay

Your contract states a gross salary (brutto). Two things come off before the money reaches your
account: Sozialversicherung (social insurance) and Lohnsteuer (wage tax).

### Social insurance

Social insurance is a fixed share of gross pay. The employee rates are the same in 2026 and 2027
([section 4](TAX_SOURCES_AT.md#4-social-insurance-employee-share-angestellte)):

| Part | What it pays for | Employee rate, 2026 and 2027 |
| --- | --- | --- |
| Krankenversicherung | health insurance | 3.87 % |
| Pensionsversicherung | public pension | 10.25 % |
| Arbeitslosenversicherung | unemployment insurance | 2.95 % |
| Arbeiterkammerumlage | chamber of labour levy | 0.50 % |
| Wohnbaufoerderungsbeitrag | housing subsidy levy | 0.50 % (Vienna 0.75 %) |
| Total on regular pay | | 18.07 % |
| Total on the 13th and 14th salary | no chamber levy, no housing levy | 17.07 % |

The 17.07 % comes from a secondary source for 2026, and no explicit official statement was found
for 2027. The Vienna total of 18.32 % is also from a secondary source. Contributions stop at a
ceiling, the Hoechstbeitragsgrundlage (highest contribution base); pay above it carries no
further social insurance. Low pay gets a lower unemployment insurance rate.

| Figure | 2026 | 2027 |
| --- | --- | --- |
| Hoechstbeitragsgrundlage per month | 6,930.00 | 7,410.00 |
| Ceiling for the 13th and 14th salary together, per year | 13,860.00 | 14,820.00 |
| Unemployment insurance rate on low monthly pay | up to 2,225: 0 %; up to 2,427: 1 %; up to 2,630: 2 % | job that existed on 2026-12-31: up to 2,327: 0.5 %; up to 2,539: 1.5 %; up to 2,751: 2.5 %. Newer job: up to 2,327: 1 %; up to 2,539: 2 % |

The Geringfuegigkeitsgrenze is the marginal employment limit: 551.10 EUR a month in 2026 and in
2027. At or below it you pay no employee contributions, so net equals gross, and the calculator
flags that such a job alone gives no pension or health cover.

### Wage tax

Wage tax is charged on what is left after social insurance. The yearly amount runs through the
Einkommensteuertarif (income tax tariff). Each rate applies only to the part of income inside
its band, so a raise is taxed at the higher rate only on the part that reaches the higher band
([section 1](TAX_SOURCES_AT.md#1-einkommensteuertarif)).

| Rate | Yearly income 2026 | Yearly income 2027 |
| --- | --- | --- |
| 0 % | up to 13,539 | up to 13,846 |
| 20 % | 13,539 to 21,992 | 13,846 to 22,491 |
| 30 % | 21,992 to 36,458 | 22,491 to 37,285 |
| 40 % | 36,458 to 70,365 | 37,285 to 71,960 |
| 48 % | 70,365 to 104,859 | 71,960 to 107,236 |
| 50 % | 104,859 to 1,000,000 | 107,236 to 1,000,000 |
| 55 % | over 1,000,000 | over 1,000,000 |

Every employee gets ([section 2](TAX_SOURCES_AT.md#2-absetzbetraege-and-flat-deductions-every-employee-gets)):

| Figure | 2026 | 2027 |
| --- | --- | --- |
| Werbungskostenpauschale (flat work expenses, taken off the taxable income) | 132 | 132 |
| Verkehrsabsetzbetrag (transport credit, taken off the tax itself) | 496 | 508 |

The calculator's order: monthly gross minus social insurance, times 12, minus the
Werbungskostenpauschale, through the tariff, minus the Verkehrsabsetzbetrag, divided by 12.

### The 13th and 14th salary

Most Austrian employees are paid 14 times a year. The two extra salaries are holiday pay and
Christmas pay; in law they are "sonstige Bezuege" (other pay). They are taxed lower because the
law does not send them through the tariff above. It sets fixed rates for them
([section 3](TAX_SOURCES_AT.md#3-sonstige-bezuege-13th-and-14th-salary-sec-67-estg)):

| Part of the year's 13th and 14th salary, after social insurance | Rate, 2026 and 2027 |
| --- | --- |
| first 620 | 0 % |
| next 24,380 | 6 % |
| next 25,000 | 27 % |
| next 33,333 | 35.75 % |
| above 83,333 | taxed like regular pay |

The fixed rates apply only inside the Jahressechstel (one sixth of the year's regular pay). With
14 equal salaries the two extra salaries are exactly that sixth. If the Jahressechstel is at most
2,615 EUR (2026) or 2,675 EUR (2027), no fixed-rate tax is due at all. For amounts above 83,333
the calculator uses a flat 50 % as a simplification.

### Worked example: 3,500 EUR gross a month, 2026

Run from the repo root in PowerShell 7. The result is an estimate for a job outside Vienna.

```powershell
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan salary --country at --year 2026 --json '{"gross_monthly": 3500}'
```

| Payslip | Gross | Social insurance | Wage tax | Net |
| --- | --- | --- | --- | --- |
| Regular month (12 times) | 3,500.00 | 632.45 | 406.72 | 2,460.83 |
| 13th salary | 3,500.00 | 597.45 | 136.95 | 2,765.60 |
| 14th salary | 3,500.00 | 597.45 | 174.15 | 2,728.40 |
| Whole year | 49,000.00 | 8,784.30 | 5,191.74 | 35,023.96 |

Spread over twelve months the net is 2,918.66 EUR a month. Social insurance and wage tax together
take 28.5 % of gross pay. On top of the salary the employer pays 749.70 EUR a year into your
Abfertigung neu (section 8). With `--year 2027` the regular month nets 2,471.11 EUR and the year
35,147.32 EUR; the 13th and 14th salary stay the same.

Check against the official calculator: for 4,000 EUR gross in 2026 outside Vienna, MoneyCraft
returns net 2,724.79 a month, 3,155.37 for the 13th, 3,118.17 for the 14th and 38,971.02 for the
year, the same figures as the Ministry's calculator
([section 10](TAX_SOURCES_AT.md#10-bmf-brutto-netto-rechner-results)).

In MoneyCraft: the Income tab turns your gross salary into the three payslips and the yearly net.

## 3. A budget that works

A budget answers one question: where does the net pay go? Sort a month's spending into three
piles. Needs: rent, energy, food, insurance, transport, minimum debt payments. Wants: everything
you choose and could drop. Saving: savings, investments and extra debt payments.

The 50/30/20 guide suggests 50 % for needs, 30 % for wants and 20 % for saving. Treat it as a
starting point, not a rule. In an expensive city needs can take well over half, and that is not a
failure. What matters is that the piles add up to no more than your income and that the saving
pile is not empty. If more goes out than comes in, MoneyCraft marks the budget as overspent. Fix
that before anything else in this guide.

Example from the calculator: net income 2,600 EUR, needs 1,400, wants 700, saving 400. The
savings rate is 15.4 %, and 100 EUR is not assigned. The 50/30/20 reference for this income is
1,300 / 780 / 520.

In MoneyCraft: the Budget tab compares your three piles with the 50/30/20 reference.

## 4. The emergency fund

An emergency fund is cash for the unplanned: a lost job, a broken boiler, a dental bill. Common
advice is 3 to 6 months of essential costs. Count the needs pile from your budget, not your full
spending. Keep it where you can reach it within days and where its value does not swing: an
instant-access savings account (Tagesgeld), not shares or funds. It is insurance, not an
investment.

Interest on bank deposits is taxed with Kapitalertragsteuer (KESt, the capital income tax) at
25 % in 2026 ([section 5](TAX_SOURCES_AT.md#5-kapitalertragsteuer-kest)). No 2027-specific source
was read; the law text has no end date.

Example from the calculator: essential costs 1,800 EUR a month, 6 months wanted, 2,000 EUR in
cash, 300 EUR saved a month. The target is 10,800 EUR, 8,800 is missing, today's cash covers 1.1
months, and the target is reached in 30 months.

In MoneyCraft: the Safety tab shows the target, the gap and the months until you get there.

## 5. Debt

List every debt with its balance, its yearly interest rate and its minimum monthly payment. Pay
all the minimums. Then aim every spare euro at one debt at a time. When that debt is gone, its
payment moves to the next one. There are two ways to pick the order. Highest interest first: you
pay the least interest in total. Smallest balance first: the first debt disappears soonest, which
helps some people keep going.

Example from the calculator: a card (3,000 EUR at 19 %, minimum 90), a store credit (800 EUR at
12 %, minimum 40) and a car loan (9,000 EUR at 7 %, minimum 220), with 150 EUR extra a month.
Both orders are debt-free after 29 months. Highest interest first costs 1,411.19 EUR in interest,
smallest balance first 1,456.40 EUR.

Why expensive debt comes before investing: paying off a debt at 19 % is a certain 19 % "return".
No investment promises that. MoneyCraft's Overview advice uses 8 % interest as the line above
which a debt counts as expensive. If your payments do not even cover the interest, the calculator
says so and shows how much is missing each month.

In MoneyCraft: the Safety tab compares both orders and shows the interest you will pay.

## 6. Net worth

Net worth is what you own minus what you owe. Add up accounts, savings, investments and property
at today's value. Subtract loans, the mortgage and card balances. Example from the calculator:
savings 12,000 EUR and funds 8,000 EUR, a car loan of 9,000 EUR. Net worth: 11,000 EUR. The
single number matters less than its direction. Note it a few times a year. If it rises, your plan
works, whatever the budget felt like that month.

In MoneyCraft: the Net worth tab adds up what you own and what you owe, grouped by kind.

## 7. Saving for goals and long-term saving

For a goal with a date (a car, a deposit, a sabbatical), prices will have risen by the time you
get there. This is inflation. Example from the calculator: a goal that costs 20,000 EUR today,
needed in 60 months, with 2,000 EUR already saved, a 3 % yearly return and 2.5 % inflation. The
goal will cost about 22,628 EUR, and you need to save about 314 EUR a month. The return and the
inflation are your assumptions, not forecasts. "Nominal" is the number on the statement. "Real"
is what that number buys in today's prices. For anything longer than a few years, look at the
real figure.

Gains are taxed with KESt. For 2026 the rate is 25 % on interest from bank deposits (savings
book, current account) and 27.5 % on dividends, fund income and realised gains on securities.
As in section 4, no 2027-specific source was read
([section 5](TAX_SOURCES_AT.md#5-kapitalertragsteuer-kest)).

Example from the calculator: 5,000 EUR to start, 300 EUR a month for 20 years, 5 % yearly return,
2.5 % inflation, 27.5 % tax on gains. You pay in 77,000 EUR. The end balance is about 116,136
EUR, which buys what about 70,874 EUR buys today. Tax paid: about 14,845 EUR. With the tax set to
0 the end balance would be about 136,873 EUR. The plan taxes the gains every year, which is a
cautious simplification. The 5 % is an assumption; real returns vary and can be negative.

The rule table also lists two state-supported products that the Planner does not model
([8](TAX_SOURCES_AT.md#8-bausparen), [9](TAX_SOURCES_AT.md#9-praemienbeguenstigte-zukunftsvorsorge)):

| Product and its state premium | 2026 | 2027 |
| --- | --- | --- |
| Bausparen (building society saving) | 1.5 % on deposits up to 1,200 a year | 1.5 % on deposits up to 1,200 a year |
| Praemienbeguenstigte Zukunftsvorsorge (subsidised retirement saving) | 4.25 % on up to 3,817.04 a year, at most 162.22 (marked provisional in the source) | not published on the read date |

In MoneyCraft: the Goals tab gives the monthly amount for a dated goal, and the Savings tab shows long-term growth after tax and inflation.

## 8. Retirement

### The Pensionskonto

The Pensionskonto (pension account) is your personal record with the public pension insurance
([section 7](TAX_SOURCES_AT.md#7-pensionskonto)):

- For each calendar year, 1.78 % of your gross pay of that year is credited. This rate is the
  Kontoprozentsatz (account rate). Pay above the Hoechstbeitragsgrundlage does not count.
- The yearly credit is the Teilgutschrift (partial credit). All of them together are the
  Gesamtgutschrift (total credit), which your account statement shows.
- Past credits are revalued every year with the Aufwertungszahl (revaluation factor), which
  follows wage growth: 1.073 for 2026 and 1.046 for 2027.
- The total credit is your yearly gross pension at the regular retirement age. Divided by 14 it
  is the monthly gross pension. Pensions are paid 14 times a year.

### Retirement age, deductions and bonuses

- The Regelpensionsalter (regular retirement age) is 65 for men and for women born from 1 July
  1968. For women born 1964 to 1968 it rises in half-year steps from 60 to 65: 60.5 for those
  born January to June 1964, then half a year more for each later half-year of birth. Since
  2026-12-29 the Retirement tab has a field "Your regular pension age" for this (on the
  command line: `regular_age`); deduction and bonus are measured from it.
- Retiring early costs up to 5.1 % of the pension for each 12 months before the regular age.
  Retiring late adds 5.1 % a year, at most 15.3 %. The law counts this per month: 0.425 % for
  each month, and since 2026-12-29 the planner does too (field "Extra months", on the command
  line `retire_months`).
- The early pension (Korridorpension) starts at 62 only for people born before 1964. For those
  born later the age rises by two months per quarter of birth, to 63 for everyone born from
  1 April 1965. The planner takes this from the year and month of birth (`birth_year`,
  `birth_month`). It does not check the insurance months the early pension needs.
- The calculator covers retirement ages 62 to 68; 62 is the start of the Korridorpension
  (corridor pension). It always takes the full 5.1 % for each early year, although the source
  says "up to", so an early result may be on the low side. It does not check whether you are
  entitled to retire early.

### Abfertigung neu

Abfertigung neu (the new severance scheme) is money your employer pays for you on top of your
salary: 1.53 % of your pay in 2026 and 2027, into a Betriebliche Vorsorgekasse (company provision
fund). Neither the marginal employment limit nor the contribution ceiling applies to it. A
lump-sum payout is taxed at 6 % wage tax. No wage tax is due if it is transferred to an insurer
for an annuity or to a Pensionskasse (pension fund)
([section 6](TAX_SOURCES_AT.md#6-abfertigung-neu-betriebliche-vorsorge)).

### Worked example: age 35, 3,500 EUR gross a month, 2026 rules

```powershell
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan retirement --country at --year 2026 --json '{"age": 35, "retire_age": 65, "gross_monthly": 3500, "pension_credit_now": 4000}'
```

The input says: 35 years old, a Gesamtgutschrift of 4,000 EUR so far, the same pay until
retirement. Each year of work earns a credit of 872.20 EUR. Everything is in today's money, the
pension is gross, and the yearly revaluation is not applied separately. The other two columns
change only `retire_age`.

| Result (estimate) | Retire at 62 | Retire at 65 | Retire at 68 |
| --- | --- | --- | --- |
| Total credit at retirement | 27,549.40 | 30,166.00 | 32,782.60 |
| Deduction or bonus | -15.3 % | 0 % | +15.3 % |
| Gross pension per year | 23,334.34 | 30,166.00 | 37,798.34 |
| Gross pension per payment (14 a year) | 1,666.74 | 2,154.71 | 2,699.88 |
| Abfertigung neu balance, no return assumed | 20,241.90 | 22,491.00 | 24,740.10 |
| Abfertigung neu as a lump sum after 6 % tax | 19,027.39 | 21,141.54 | 23,255.69 |

In MoneyCraft: the Retirement tab estimates the gross pension and the Abfertigung neu for the retirement age you choose.

## 9. Order of operations, and where to get real advice

1. Spend less than you earn. The budget shows whether you do.
2. Build the emergency fund: 3 to 6 months of essential costs.
3. Pay off expensive debt.
4. Take an employer match where there is one (the Austrian planner has no input for one).
5. Then save for the long term, with money you will not need for years.

For a decision that depends on your personal case, ask a tax adviser or one of the official
bodies behind the figures. [TAX_SOURCES_AT.md](TAX_SOURCES_AT.md) has their web addresses.

- Bundesministerium fuer Finanzen (BMF, the Finance Ministry): tax tariff, credits, the
  Steuerbuch (yearly tax guide) and the Brutto-Netto-Rechner. The law text itself is in the
  Rechtsinformationssystem des Bundes (RIS, the federal legal database).
- Dachverband der Sozialversicherungstraeger (umbrella body of the social insurers) and the
  Oesterreichische Gesundheitskasse (OeGK, the health insurance fund): contribution rates.
- Pensionsversicherung (the public pension insurer): Pensionskonto and retirement ages.
- oesterreich.gv.at and the Unternehmensserviceportal (USP): official government portals.

In MoneyCraft: the Overview tab shows this order and which step is next for you.
