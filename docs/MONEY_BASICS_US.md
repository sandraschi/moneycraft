# Money basics for the USA

A plain-language guide to planning your own money as an employee in the USA. Amounts are in USD.
Every section ends with the MoneyCraft Planner tab that does the sum for you.

## 1. How to read this guide

- Everything here is an estimate for planning. It is not tax advice, not investment advice and
  not a benefit statement.
- Tax years: MoneyCraft has rule tables for 2026 and 2027 only. Another year is refused; figures
  of one year are never used for another. The figures were read from IRS and SSA documents on
  2026-12-29.
- Every tax figure comes from [TAX_SOURCES_US.md](TAX_SOURCES_US.md), which gives the official
  source and a quote for each one. This guide links its sections instead of repeating web
  addresses. Read its list [Not found or uncertain](TAX_SOURCES_US.md#9-not-found-or-uncertain)
  before you rely on a number.
- The worked examples are real output of the calculator (`moneycraft-cli plan ...`).

The calculator assumes one job paying wages, the standard deduction, and one of three filing
statuses: Single, Married filing jointly, Head of household. Not covered:

- State and local income taxes. The planner is federal only.
- Tax credits of any kind, itemized deductions, and income other than wages.
- Payroll deductions other than a traditional 401(k), the health insurance premium and your own
  HSA contribution. The Income tab takes the premium and the HSA contribution from the Health
  tab off the take-home pay (you can switch that off on the Income tab); your share of doctor
  and hospital bills is not taken off the pay and belongs in the budget.
- In health insurance: copays, care outside the network, premium tax credits for Marketplace
  plans, Medicare, Medicaid, dental and vision plans, and state rules.
- In student loans: parent PLUS and consolidation loans, the PAYE and ICR plans, Public Service
  Loan Forgiveness, pauses in repayment and private loans. The Student loans tab compares four
  federal repayment plans and works out the interest deduction (section 5, Federal student loans).
- The cost of care in old age (help at home, assisted living, nursing homes).
- The extra deductions for people aged 65 or older. The source file lists them; the calculator
  does not apply them.
- Roth and IRA contributions in the take-home sum. A traditional 401(k) and an HSA are calculated.
- Married filing separately, self-employment, estates and trusts.

In MoneyCraft: the Overview tab shows your results side by side and what to do next.

## 2. From gross to net pay

Gross pay is what the employer pays before anything comes off. This guide covers three federal
deductions: income tax, Social Security tax and Medicare tax. The last two together are FICA.

### Standard deduction

Income tax is not charged on all of your pay. First the standard deduction comes off. What is
left is your taxable income ([section 2](TAX_SOURCES_US.md#2-standard-deduction)).

| Filing status | 2026 | 2027 |
| --- | --- | --- |
| Single | 16,100 | 16,600 |
| Married filing jointly | 32,200 | 33,200 |
| Head of household | 24,150 | 24,925 |

### Federal income tax brackets

Taxable income runs through seven brackets. Each rate applies only to the part of income inside
its bracket, so a raise is taxed at the higher rate only on the part that reaches the higher
bracket ([section 1](TAX_SOURCES_US.md#1-federal-income-tax-brackets)).

| Tax year 2026: rate on taxable income over | Single | Married filing jointly | Head of household |
| --- | --- | --- | --- |
| 10 % | 0 | 0 | 0 |
| 12 % | 12,400 | 24,800 | 17,700 |
| 22 % | 50,400 | 100,800 | 67,450 |
| 24 % | 105,700 | 211,400 | 105,700 |
| 32 % | 201,775 | 403,550 | 201,750 |
| 35 % | 256,225 | 512,450 | 256,200 |
| 37 % | 640,600 | 768,700 | 640,600 |

| Tax year 2027: rate on taxable income over | Single | Married filing jointly | Head of household |
| --- | --- | --- | --- |
| 10 % | 0 | 0 | 0 |
| 12 % | 12,800 | 25,600 | 18,250 |
| 22 % | 52,025 | 104,050 | 69,650 |
| 24 % | 109,125 | 218,250 | 109,100 |
| 32 % | 208,325 | 416,650 | 208,300 |
| 35 % | 264,550 | 529,100 | 264,550 |
| 37 % | 661,375 | 793,650 | 661,350 |

### Social Security and Medicare tax

These are charged on your wages, with no standard deduction
([section 4](TAX_SOURCES_US.md#4-fica)).

| Figure | 2026 | 2027 |
| --- | --- | --- |
| Social Security tax, employee rate | 6.2 % | 6.2 % |
| Wages up to which Social Security tax is charged (wage base) | 184,500 | 192,300 |
| Medicare tax, employee rate, on all wages | 1.45 % | 1.45 % |

High earners pay an Additional Medicare Tax of 0.9 % on wages above 200,000 (Single and Head of
household) or 250,000 (Married filing jointly); the IRS page names no tax year for these.

### Traditional 401(k) contributions

A traditional 401(k) contribution is taken from your pay before income tax. In the calculator it
lowers your taxable income dollar for dollar, up to the legal limit for your age (section 8). It
does not lower Social Security and Medicare tax: those are charged on the full wages.

### Worked example: 85,000 a year, Single, 2026

```powershell
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan salary --country us --year 2026 --json '{"gross_annual": 85000}'
```

Run it from the repo root in PowerShell 7. The input fields are `gross_annual`, `filing_status`
("Single", "MarriedJoint" or "HeadOfHousehold"; Single when left out), `k401_traditional` (per
year) and `age`. The second column adds `"k401_traditional": 8000, "age": 40`.

| Result, tax year 2026 (estimate) | No 401(k) | 8,000 into a traditional 401(k) |
| --- | --- | --- |
| Taxable income | 68,900.00 | 60,900.00 |
| Federal income tax | 9,870.00 | 8,110.00 |
| Social Security tax | 5,270.00 | 5,270.00 |
| Medicare tax | 1,232.50 | 1,232.50 |
| Take-home per year | 68,627.50 | 62,387.50 |
| Take-home per month | 5,718.96 | 5,198.96 |
| Income tax plus FICA as a share of gross | 19.3 % | 17.2 % |

Read the second column like this: 8,000 goes into your retirement account, but your take-home
falls by only 6,240, because the income tax drops by 1,760. In both columns the next dollar of
pay is taxed at 22 %. With `--year 2027` the first column gives federal income tax 9,589.50 and
take-home 68,908.00. Your real paycheck will be lower if your state or city taxes income or if
health premiums come out of your pay.

In MoneyCraft: the Income tab turns your gross pay into taxable income, the three taxes and take-home pay.

### Health insurance costs

Health insurance costs you money in two ways: the premium you pay every month whether you are
ill or not, and your share of the bills when you use care. Four numbers from your plan's Summary
of Benefits and Coverage describe that share:

- Deductible: what you pay in a year before the plan starts to pay.
- Coinsurance: your percentage of each bill after the deductible, for example 20 %.
- Out-of-pocket maximum: the most you pay for covered care in a year. After that the plan pays
  100 %. Premiums do not count toward it.
- Premium: your monthly share. With an employer plan the employer usually pays the larger part.

Plan for two years, not one. A typical year is the premiums plus your share of the bills you
expect. The worst year is the premiums plus the out-of-pocket maximum; that is the number your
emergency fund has to be able to carry.

The law caps the out-of-pocket maximum of Marketplace plans, and it sets what counts as a high
deductible health plan (HDHP), the only kind of plan that allows a health savings account
([section 7 and 7a](TAX_SOURCES_US.md#7-hsa-contribution-limits)):

| Figure (self-only / family) | 2026 | 2027 |
| --- | --- | --- |
| Highest out-of-pocket maximum a Marketplace plan may have | 10,600 / 21,200 | 12,000 / 24,000 |
| HDHP: deductible of at least | 1,700 / 3,400 | 1,750 / 3,500 |
| HDHP: out-of-pocket maximum of at most | 8,500 / 17,000 | 8,700 / 17,400 |
| HSA contribution limit, you and your employer together | 4,400 / 8,750 | 4,500 / 9,000 |

From age 55 the HSA limit is 1,000 higher (the figure of the 2025 IRS publication; see the
source file). Money paid into an HSA is not taxed as income, and paid through payroll it also
escapes Social Security and Medicare tax. It stays yours when you change jobs or plans, and it
can pay the deductible and coinsurance.

Worked example, tax year 2026 (estimate): Single, wages 85,000, a self-only employer plan with a
premium of 150 a month taken before tax, deductible 2,000, coinsurance 20 %, out-of-pocket
maximum 6,000, expected bills of 3,000, and 1,500 a year into an HSA through payroll.

```powershell
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan health --country us --year 2026 --json '{"premium_monthly": 150, "premium_pretax": true, "deductible": 2000, "coinsurance": 0.2, "out_of_pocket_max": 6000, "expected_care": 3000, "hsa_own": 1500, "hsa_via_payroll": true, "age": 35, "gross_annual": 85000}'
```

| Result | Amount |
| --- | --- |
| Premiums per year | 1,800.00 |
| Your share of the expected bills (2,000 plus 20 % of 1,000) | 2,200.00 |
| Typical year | 4,000.00 |
| Worst year (premiums plus the maximum) | 7,800.00 |
| Tax saved by the pre-tax premium and the HSA | 978.45 |
| The plan counts for an HSA; limit for the year | 4,400.00 |

The tax saved is 22 % income tax and 7.65 % Social Security and Medicare tax on 3,300 of pay.
The calculator does not know copays, care outside the network or premium tax credits, so read
your plan documents for those.

In MoneyCraft: the Health tab (USA only) shows the typical year, the worst year, the HSA limit and the tax saved.

## 3. A budget that works

A budget answers one question: where does the take-home pay go? Sort a month's spending into
three piles. Needs: rent, energy, food, insurance, transport, minimum debt payments. Wants:
everything you choose and could drop. Saving: savings, investments and extra debt payments.

The 50/30/20 guide suggests 50 % for needs, 30 % for wants and 20 % for saving. Treat it as a
starting point, not a rule. In an expensive city needs can take well over half, and that is not a
failure. What matters is that the piles add up to no more than your income and that the saving
pile is not empty. If more goes out than comes in, MoneyCraft marks the budget as overspent. Fix
that before anything else in this guide.

Example from the calculator: net income 5,400, needs 2,900, wants 1,500, saving 800. The savings
rate is 14.8 %, and 200 is not assigned. The 50/30/20 reference for this income is
2,700 / 1,620 / 1,080.

In MoneyCraft: the Budget tab compares your three piles with the 50/30/20 reference.

## 4. The emergency fund

An emergency fund is cash for the unplanned: a lost job, a car repair, a medical bill. Common
advice is 3 to 6 months of essential costs. Count the needs pile from your budget, not your full
spending. Keep it where you can reach it within days and where its value does not swing: a
savings account, not stocks or funds. It is insurance, not an investment. How the interest on
such an account is taxed is not covered by the source file, so this guide gives no figure for it.

Example from the calculator: essential costs 1,800 a month, 6 months wanted, 2,000 in cash, 300
saved a month. The target is 10,800, 8,800 is missing, today's cash covers 1.1 months, and the
target is reached in 30 months.

In MoneyCraft: the Safety tab shows the target, the gap and the months until you get there.

## 5. Debt

List every debt with its balance, its yearly interest rate and its minimum monthly payment. Pay
all the minimums. Then aim every spare dollar at one debt at a time. When that debt is gone, its
payment moves to the next one. There are two ways to pick the order. Highest interest first: you
pay the least interest in total. Smallest balance first: the first debt disappears soonest, which
helps some people keep going.

Example from the calculator: a card (3,000 at 19 %, minimum 90), a store card (800 at 12 %,
minimum 40) and a car loan (9,000 at 7 %, minimum 220), with 150 extra a month. Both orders are
debt-free after 29 months. Highest interest first costs 1,411.19 in interest, smallest balance
first 1,456.40.

Why expensive debt comes before investing: paying off a debt at 19 % is a certain 19 % "return".
No investment promises that. MoneyCraft's Overview advice uses 8 % interest as the line above
which a debt counts as expensive. If your payments do not even cover the interest, the calculator
says so and shows how much is missing each month.

In MoneyCraft: the Safety tab compares both orders and shows the interest you will pay.

### Federal student loans

A federal student loan has a fixed interest rate, set by law for the year it is first paid out.
For loans first paid out from July 1, 2026 to June 30, 2027 the rates are 6.52 % for
undergraduates, 8.07 % for graduate and professional students and 9.07 % for PLUS loans. A loan
fee is taken from each payout: 1.057 %, or 4.228 % for PLUS loans.

What you pay each month depends on the repayment plan. The law of July 4, 2025 changed the plans:

| Plan | Monthly payment | How long | Who may use it |
|---|---|---|---|
| Standard | Fixed, at least 50 | 10 years | Loans from before July 1, 2026 |
| Tiered Standard | Fixed, at least 50 | 10 years under 25,000 owed, 15 under 50,000, 20 under 100,000, 25 from 100,000 | All Direct Loan borrowers |
| Repayment Assistance Plan (RAP) | 1 % to 10 % of your adjusted gross income, divided by 12, less 50 per dependent, at least 10 | Until repaid; what is left after 360 payments is forgiven | Most Direct Loan borrowers, not parent PLUS loans |
| Income-Based Repayment (IBR) | 10 % of income above 150 % of the poverty guideline (15 % if you borrowed before July 1, 2014), never more than the 10-year Standard payment | 20 years (25 if you borrowed before July 1, 2014), then the rest is forgiven | Loans from before July 1, 2026 |

If even one of your loans was first paid out on or after July 1, 2026, only the Tiered Standard
Plan and RAP are open, for all your Direct Loans. The older PAYE and ICR plans end by July 1, 2028.

RAP takes a larger share the more you earn: 1 % of income above 10,000, one point more for each
further 10,000, and 10 % above 100,000. At 55,000 that is 5 %: 2,750 a year, 229.17 a month.
On RAP, when your payment does not cover the month's interest, the government waives the rest of
the interest, and it tops up your payment so that the principal falls by at least 50 a month (or
by your payment, if that is under 50). So the balance does not grow while you pay in full and on
time.

Worked example: 30,000 owed at 6.52 %, income 55,000, Single, 2026.

| Plan | Per month at first | Months | Total paid | Interest |
|---|---|---|---|---|
| Standard | 340.95 | 120 | 40,913.92 | 10,913.92 |
| Tiered Standard (15 years) | 261.66 | 180 | 47,099.19 | 17,099.19 |
| RAP | 229.17 | 230 | 52,538.81 | 22,538.81 |
| IBR | 258.83 | 184 | 47,460.54 | 17,460.54 |

The lowest payment is not the cheapest plan: RAP asks 112 less a month than Standard at first
and costs 11,625 more in the end. A lower payment helps when money is tight; a higher one saves
interest.

The student loan interest deduction: you may deduct the interest you paid, up to 2,500 a year,
without itemizing. In 2026 it shrinks from 85,000 of income and is gone at 100,000 (175,000 to
205,000 on a joint return); in 2027 from 90,000 to 105,000 (180,000 to 210,000). It is not allowed
for married filing separately or if someone claims you as a dependent. In the example the first
year's interest on the Standard plan is 1,891.02; deducting it saves 226.92 of federal income tax
(12 % bracket).

A balance that is forgiven at the end may count as taxable income under current IRS rules.

In MoneyCraft: the Student loans tab compares the four plans for your balance and income and
shows the deduction. It takes your income and filing status from the Income tab.

## 6. Net worth

Net worth is what you own minus what you owe. Add up accounts, savings, investments and property
at today's value. Subtract loans, the mortgage and card balances. Example from the calculator:
savings 12,000 and funds 8,000, a car loan of 9,000. Net worth: 11,000. The single number matters
less than its direction: note it a few times a year and check that it rises.

In MoneyCraft: the Net worth tab adds up what you own and what you owe, grouped by kind.

## 7. Saving for goals and long-term saving

For a goal with a date (a car, a down payment, a sabbatical), prices will have risen by the time
you get there. This is inflation. Example from the calculator: a goal that costs 20,000 today,
needed in 60 months, with 2,000 already saved, a 3 % yearly return and 2.5 % inflation. The goal
will cost about 22,628, and you need to save about 314 a month. The return and the inflation are
your assumptions, not forecasts. "Nominal" is the number on the statement. "Real" is what that
number buys in today's prices. For anything longer than a few years, look at the real figure.

### Tax on long-term capital gains

A capital gain is the profit when you sell an investment for more than you paid. Long-term gains
have their own federal rates: 0 %, 15 % or 20 %, depending on your taxable income
([section 3](TAX_SOURCES_US.md#3-long-term-capital-gains-and-net-investment-income-tax)).

| Filing status | 0 % up to, 2026 | 15 % up to, 2026 | 0 % up to, 2027 | 15 % up to, 2027 |
| --- | --- | --- | --- | --- |
| Single | 49,450 | 545,500 | 51,050 | 563,200 |
| Married filing jointly | 98,900 | 613,700 | 102,100 | 633,600 |
| Head of household | 66,200 | 579,600 | 68,350 | 598,400 |

Above the "15 % up to" amount the rate is 20 %. High earners also pay the Net Investment Income
Tax of 3.8 % when their modified adjusted gross income is above 200,000 (Single and Head of
household) or 250,000 (Married filing jointly); the IRS page gives these thresholds without
naming a tax year. The source file does not cover what counts as long-term or how other gains are
taxed, so this guide does not either.

### Tax-advantaged accounts

Inside a 401(k) or an IRA (individual retirement account), growth is not taxed year by year. That
is why these accounts suit long-term saving. The limits are in section 8. In the Savings tab, set
the tax on gains to 0 for money in such an account. Example from the calculator: 5,000 to start,
300 a month for 20 years, 5 % yearly return, 2.5 % inflation, tax on gains 0. You pay in 77,000.
The end balance is about 136,873, which buys what about 83,530 buys today. The 5 % is an
assumption; real returns vary and can be negative. For a taxable account the plan takes the tax
you enter from each year's gains, which is a cautious simplification.

In MoneyCraft: the Goals tab gives the monthly amount for a dated goal, and the Savings tab shows long-term growth after tax and inflation.

## 8. Retirement

### 401(k) and IRA limits

A 401(k) is a retirement account through your employer. An IRA is one you open yourself. The
yearly limits ([section 5](TAX_SOURCES_US.md#5-retirement-plan-limits)):

| Limit | 2026 | 2027 |
| --- | --- | --- |
| 401(k), your own contributions | 24,500 | 25,500 |
| 401(k) catch-up from age 50 | 8,000 | 8,500 |
| 401(k) catch-up at ages 60 to 63 (replaces the age 50 amount) | 11,250 | 11,750 |
| IRA | 7,500 | 7,500 |
| IRA catch-up from age 50 | 1,100 | 1,100 |
| Roth IRA income phase-out, Single and Head of household | 153,000 to 168,000 | 158,000 to 173,000 |
| Roth IRA income phase-out, Married filing jointly | 242,000 to 252,000 | 250,000 to 260,000 |

"Catch-up" means older workers may pay in more: the catch-up amount is added to the base limit.
"Phase-out" means the amount you may pay into a Roth IRA shrinks inside the income range. The
calculator applies the 401(k) limits only. It does not use the IRA figures in a sum, and it does
not model the source file's rule that catch-up contributions of higher earners must be Roth.

### Employer match

Many employers add money to your 401(k) when you contribute. This is the employer match. If you
get one, contribute at least enough to receive all of it: it is part of your pay. Its size and
rules are set by your employer, not by the tax tables, so you enter the yearly amount yourself.

### Social Security

Social Security is the public retirement benefit
([section 6](TAX_SOURCES_US.md#6-social-security-retirement-benefit-formula)).

- It is based on your average indexed monthly earnings over up to 35 of your best years.
- The benefit at full retirement age is 90 % of the first part of that average, 32 % of the
  middle part and 15 % of the rest. The two dividing lines are called bend points. The
  percentages are fixed by law; only the dollar amounts move.
- Full retirement age is 67 for people born in 1960 or later. You can claim as early as 62. Each
  month early cuts the benefit: 5/9 of 1 % for the first 36 months, 5/12 of 1 % for each further
  month. At 62 that is 30 % less.
- Each month you wait after full retirement age adds 2/3 of 1 % (8 % a year) until age 70. At 70
  that is 24 % more.

| Figure | 2026 | 2027 |
| --- | --- | --- |
| Bend points, for people who turn 62 in that year | 1,286 and 7,749 | 1,340 and 8,077 |
| Highest benefit at full retirement age, per month | 4,152 | 4,188 |

The calculator simplifies: it assumes your 35 best years average today's salary (up to the wage
base), and it uses the bend points of the chosen tax year and a full retirement age of 67 for
everyone. Your own statement from the SSA is based on your real earnings record and will differ.

### The 4 % rule of thumb

To turn savings into income, the calculator uses a rule of thumb: withdraw 4 % of the balance a
year. Its limits: it is not in the official sources and it is not a guarantee. The result is
before tax, in today's dollars, and it depends entirely on the return and inflation you entered.
Treat it as a rough size, not as a safe amount.

### Worked example: age 40, 85,000 a year, 2026 rules

```powershell
cargo run -q -p moneycraft-mcp --bin moneycraft-cli -- plan retirement --country us --year 2026 --json '{"age": 40, "retire_age": 67, "salary": 85000, "balance_now": 50000, "employee_contribution": 8000, "employer_match": 2550, "annual_return": 0.06, "annual_inflation": 0.025, "claim_age": 67}'
```

The input says: 40 years old, retiring at 67, 50,000 saved so far, 8,000 a year of your own money
plus 2,550 a year from the employer, a 6 % yearly return and 2.5 % inflation.

| Result, tax year 2026 (estimate) | Value |
| --- | --- |
| Savings at retirement, nominal | 960,725.85 |
| The same in today's dollars | 493,236.39 |
| Monthly income from savings at 4 % a year, today's dollars, before tax | 1,644.12 |
| Social Security at full retirement age, per month | 3,012.40 |

The same run with a different `claim_age`: claiming at 62 gives 2,108 a month (factor 0.70), at
67 it gives 3,012 (factor 1.00), at 70 it gives 3,735 (factor 1.24). Limits of this estimate:
salary, contributions and match stay the same for 27 years, the contribution limit is the one for
your present age, and the return is a constant you chose. Social Security is before tax.

In MoneyCraft: the Retirement tab estimates your savings at retirement, the income they give and Social Security for the claim age you choose.

## 9. Order of operations, and where to get real advice

1. Spend less than you earn. The budget shows whether you do.
2. Build the emergency fund: 3 to 6 months of essential costs.
3. Pay off expensive debt.
4. Take the full employer match where there is one.
5. Then save for the long term, with money you will not need for years.

For a decision that depends on your personal case, ask a tax professional or one of the official
bodies behind the figures. [TAX_SOURCES_US.md](TAX_SOURCES_US.md) has their web addresses.

- Internal Revenue Service (IRS): income tax brackets, standard deduction, capital gains rates,
  retirement plan and HSA limits.
- Social Security Administration (SSA): Social Security and Medicare tax rates, the wage base,
  the benefit formula and the rules for claiming early or late.

In MoneyCraft: the Overview tab shows this order and which step is next for you.
