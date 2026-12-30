# Personal finance planner

The Planner models employee personal finance for **Austria (EUR)** and the **USA (USD)** for tax years **2026** and **2027**. Every tax figure names its tax year and official source.

![Net pay for Austria showing regular, 13th and 14th payslips](../screenshots/planner-income-at.png)

## Income

- **Austria**: computes net take-home pay across the three kinds of payslip (regular month, 13th and 14th salary) after social insurance and wage tax.
- **USA**: computes federal income tax (standard deduction), Social Security and Medicare. State and local income taxes are not yet included.
- Click **Use this net income in the budget** so your monthly budget starts from your real net pay instead of a guess.

## Budget, Emergency Fund and Debt Payoff

- **Budget**: splits monthly net pay into needs, wants and saving against the 50/30/20 guide and warns when outflows exceed income.
- **Safety (Emergency Fund & Debts)**: calculates how many months it takes to fill your emergency cushion, and compares two debt payoff strategies side by side:
  - **Highest interest first (avalanche)**: costs the least total interest.
  - **Smallest balance first (snowball)**: clears one debt soonest.

## USA-specific tabs: Health and Student Loans

- **Health (USA only)**: enter premium, deductible, coinsurance and out-of-pocket maximum to see a typical year, a worst year, your HSA contribution limit, and pre-tax savings. (In Austria, health insurance is already part of social insurance on the Income tab.)
- **Student loans (USA only)**: enter federal student loan balances and interest rates to compare **Standard**, **Tiered Standard**, **RAP** and **IBR** plans by current payment, years, total paid and interest, plus the student loan interest deduction.

## Net Worth, Goals, Savings and Retirement

![Retirement estimate for the USA](../screenshots/planner-retirement-us.png)

- **Net worth**: adds up what you own and what you owe.
- **Goals & Savings**: projects long-term saving after tax and inflation in today's money. For short-term goals under 5 years, keep expected return near your savings rate; for US 401(k)/IRA accounts on the Savings tab, set tax on gains to `0`.
- **Retirement**:
  - **Austria**: estimates the Austrian pension account (shown gross, before health insurance and wage tax) and severance fund (`Abfertigung neu`, net of 6% tax).
  - **USA**: estimates 401(k), IRA and rough Social Security (assuming 35 working years at today's pay; check `ssa.gov` for your exact record).

## Exporting your plan

Choose **Planner -> Export report** (or run `moneycraft --export-plan plan.html`) to export to `Documents\MoneyCraft\`. Standalone HTML requires no extra apps; PDF/Word, Excel and DesignCraft layouts use WordCraft, GridCraft and DesignCraft when installed (see [docs/EXPORTS.md](../EXPORTS.md)).
