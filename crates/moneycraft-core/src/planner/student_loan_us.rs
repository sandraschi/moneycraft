//! US federal student loans: what each repayment plan costs, and the
//! student loan interest deduction.
//!
//! Plans: the Standard plan with a 10-year period (loans from before July 1,
//! 2026), the Tiered Standard Plan, the Repayment Assistance Plan (RAP) and
//! Income-Based Repayment (IBR). The figures were read on 2026-12-30 from
//! StudentAid.gov, the HHS poverty guidelines and two IRS revenue
//! procedures; `docs/TAX_SOURCES_US.md`, section 10, holds the quotes.
//!
//! An estimate for planning. Not calculated: parent PLUS and consolidation
//! loans, the PAYE and ICR plans (both end by July 1, 2028), Graduated and
//! Extended plans, Public Service Loan Forgiveness, deferment, forbearance,
//! default, private loans, and tax on a forgiven balance.

use super::rules::bracket_tax;
use super::rules_us::{FilingStatus, UsRules};
use super::{clean, clean_rate};
use serde::{Deserialize, Serialize};

/// Fixed interest rates of Direct Loans by borrower.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct FederalLoanRates {
    /// First disbursement on or after this day ...
    pub from: &'static str,
    /// ... and before this day.
    pub before: &'static str,
    /// Direct Subsidized and Unsubsidized Loans, undergraduates.
    pub undergraduate: f64,
    /// Direct Unsubsidized Loans, graduate or professional students.
    pub graduate: f64,
    /// Direct PLUS Loans.
    pub plus: f64,
    /// Loan fee taken from each disbursement, Subsidized and Unsubsidized.
    pub loan_fee: f64,
    /// Loan fee of Direct PLUS Loans.
    pub plus_loan_fee: f64,
}

/// The newest published rates. Rates for loans first disbursed from July 1,
/// 2027 were not published when this was read.
pub const FEDERAL_RATES: FederalLoanRates = FederalLoanRates {
    from: "2026-07-01",
    before: "2027-07-01",
    undergraduate: 0.0652,
    graduate: 0.0807,
    plus: 0.0907,
    loan_fee: 0.01057,
    plus_loan_fee: 0.04228,
};

/// HHS poverty guideline 2026 for the 48 contiguous states and the District
/// of Columbia: one person, and each further person. Alaska and Hawaii have
/// higher guidelines, which are not used here.
pub const POVERTY_GUIDELINE_2026: (f64, f64) = (15_960.0, 5_680.0);

/// Lowest monthly payment of the Standard and the Tiered Standard plan.
const FIXED_MINIMUM: f64 = 50.0;
/// RAP: lowest monthly payment, cut per dependent, and the principal the
/// government tops up to each month.
const RAP_MINIMUM: f64 = 10.0;
const RAP_PER_DEPENDENT: f64 = 50.0;
const RAP_MATCH: f64 = 50.0;
/// RAP: yearly base payment up to 10,000 of income.
const RAP_FLAT_BASE: f64 = 120.0;
const RAP_MONTHS: u32 = 360;
/// IBR: income above this multiple of the poverty guideline is discretionary.
const IBR_POVERTY_MULTIPLE: f64 = 1.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RepaymentPlan {
    /// Fixed payments over 10 years; only for loans from before July 1, 2026.
    Standard,
    /// Fixed payments over 10 to 25 years by balance.
    TieredStandard,
    /// Repayment Assistance Plan: 1 % to 10 % of income, up to 30 years.
    Rap,
    /// Income-Based Repayment: 10 % or 15 % of discretionary income.
    Ibr,
}

impl RepaymentPlan {
    pub const ALL: [Self; 4] = [Self::Standard, Self::TieredStandard, Self::Rap, Self::Ibr];
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UsStudentLoanInput {
    /// What is owed today on federal Direct Loans.
    pub balance: f64,
    /// Yearly interest rate, 0.0652 for 6.52 %. Zero means not known: the
    /// newest undergraduate rate is used.
    pub rate: f64,
    /// Adjusted gross income of the year (with the spouse's on a joint return).
    pub agi: f64,
    pub filing_status: FilingStatus,
    /// Dependents claimed on the tax return, for RAP.
    pub dependents: u32,
    /// People in the household, for IBR. Zero means: the borrower, a spouse
    /// on a joint return, and the dependents.
    pub family_size: u32,
    /// Any loan was first disbursed on or after July 1, 2026. Then only the
    /// Tiered Standard Plan and RAP are open, for all Direct Loans.
    pub new_loan_from_july_2026: bool,
    /// The first loan was taken before July 1, 2014: IBR then takes 15 % of
    /// discretionary income for 25 years instead of 10 % for 20 years.
    pub borrowed_before_july_2014: bool,
    /// Expected yearly rise of the income, 0.03 for 3 %.
    pub income_growth: f64,
}

/// What one plan costs from today to the last payment.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlanCost {
    pub plan: RepaymentPlan,
    /// The borrower may use this plan under the rules entered.
    pub available: bool,
    pub monthly_first: f64,
    pub monthly_last: f64,
    /// Months with a payment.
    pub months: u32,
    pub total_paid: f64,
    pub total_interest: f64,
    /// Balance left at the end of the plan's period and discharged.
    pub forgiven: f64,
    /// RAP: interest the payment did not cover and the government waived.
    pub interest_waived: f64,
    /// RAP: principal the government paid to bring the month to 50.
    pub principal_matched: f64,
    /// Interest paid in the first twelve months.
    pub first_year_interest: f64,
    /// Student loan interest deduction for that first year.
    pub deduction: f64,
    /// Federal income tax the deduction saves.
    pub tax_saved: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct UsStudentLoanReport {
    pub tax_year: u16,
    pub rate_used: f64,
    /// No rate was entered; the newest undergraduate rate stands in.
    pub rate_assumed: bool,
    pub federal_rates: FederalLoanRates,
    pub family_size: u32,
    /// 150 % of the poverty guideline for the family size: income up to
    /// here is left out of the IBR payment.
    pub ibr_protected_income: f64,
    /// Repayment period of the Tiered Standard Plan for this balance.
    pub tiered_years: u32,
    pub plans: Vec<PlanCost>,
    /// Of the plans open to the borrower: the one with the lowest total paid,
    /// and the one with the lowest first payment.
    pub lowest_total: Option<RepaymentPlan>,
    pub lowest_payment: Option<RepaymentPlan>,
    pub deduction_max: f64,
    /// Income where the deduction starts to shrink, and where it is gone.
    pub deduction_phase_out: (f64, f64),
}

/// Repayment period of the Tiered Standard Plan by outstanding principal.
pub fn tiered_years(balance: f64) -> u32 {
    if balance < 25_000.0 {
        10
    } else if balance < 50_000.0 {
        15
    } else if balance < 100_000.0 {
        20
    } else {
        25
    }
}

/// RAP monthly payment: a share of the income that rises with the income,
/// divided by 12, less 50 per dependent, at least 10.
pub fn rap_monthly(agi: f64, dependents: u32) -> f64 {
    let agi = clean(agi);
    let base = if agi <= 10_000.0 {
        RAP_FLAT_BASE
    } else {
        // 1 % above 10,000, one point more per further 10,000, 10 % above 100,000.
        let percent = ((agi / 10_000.0).ceil() - 1.0).min(10.0);
        agi * percent / 100.0
    };
    (base / 12.0 - RAP_PER_DEPENDENT * f64::from(dependents)).max(RAP_MINIMUM)
}

/// The fixed monthly payment that repays `balance` in `months`.
fn level_payment(balance: f64, monthly_rate: f64, months: u32) -> f64 {
    let n = f64::from(months);
    let payment = if monthly_rate > 0.0 {
        balance * monthly_rate / (1.0 - (1.0 + monthly_rate).powf(-n))
    } else {
        balance / n
    };
    payment.max(FIXED_MINIMUM)
}

/// The student loan interest deduction for `interest` paid in a year, after
/// the income phase-out. `magi` is the income before this deduction.
pub fn student_interest_deduction(
    interest: f64,
    magi: f64,
    status: FilingStatus,
    rules: &UsRules,
) -> f64 {
    let (start, end) = rules.student_interest_phase_out(status);
    let before = clean(interest).min(rules.student_interest_max);
    let cut = ((clean(magi) - start) / (end - start)).clamp(0.0, 1.0);
    before * (1.0 - cut)
}

/// Running totals of one plan.
struct Run {
    first: f64,
    last: f64,
    months: u32,
    paid: f64,
    interest: f64,
    forgiven: f64,
    waived: f64,
    matched: f64,
    first_year_interest: f64,
}

impl Run {
    fn new() -> Self {
        Self {
            first: 0.0,
            last: 0.0,
            months: 0,
            paid: 0.0,
            interest: 0.0,
            forgiven: 0.0,
            waived: 0.0,
            matched: 0.0,
            first_year_interest: 0.0,
        }
    }

    fn pay(&mut self, payment: f64, interest_part: f64) {
        if self.months == 0 {
            self.first = payment;
        }
        if self.months < 12 {
            self.first_year_interest += interest_part;
        }
        self.last = payment;
        self.months += 1;
        self.paid += payment;
        self.interest += interest_part;
    }
}

/// Fixed payments until the loan is repaid.
fn run_fixed(balance: f64, monthly_rate: f64, months: u32) -> Run {
    let mut run = Run::new();
    let payment = level_payment(balance, monthly_rate, months);
    let mut left = balance;
    // A few months more than planned absorb rounding; the payment covers the interest.
    while left > 0.005 && run.months < months + 12 {
        let interest = left * monthly_rate;
        let pay = payment.min(left + interest);
        left -= pay - interest;
        run.pay(pay, interest);
    }
    run
}

/// RAP: the payment follows the income. Interest the payment does not cover
/// is waived, and the principal falls by at least 50 a month (or by the
/// payment, when that is lower). What is left after 360 payments is discharged.
fn run_rap(balance: f64, monthly_rate: f64, agi: f64, growth: f64, dependents: u32) -> Run {
    let mut run = Run::new();
    let mut left = balance;
    while left > 0.005 && run.months < RAP_MONTHS {
        let income = agi * (1.0 + growth).powi((run.months / 12) as i32);
        let interest = left * monthly_rate;
        let pay = rap_monthly(income, dependents).min(left + interest);
        let interest_paid = pay.min(interest);
        run.waived += interest - interest_paid;
        let principal = pay - interest_paid;
        let matched = (RAP_MATCH.min(pay) - principal)
            .max(0.0)
            .min(left - principal);
        run.matched += matched;
        left -= principal + matched;
        run.pay(pay, interest_paid);
    }
    run.forgiven = left.max(0.0);
    run
}

/// IBR: a share of the income above 150 % of the poverty guideline, never
/// more than the 10-year Standard payment. Unpaid interest stays owed but
/// earns no interest. What is left after 20 or 25 years is discharged.
fn run_ibr(
    balance: f64,
    monthly_rate: f64,
    agi: f64,
    growth: f64,
    protected: f64,
    old_borrower: bool,
) -> Run {
    let (share, months) = if old_borrower {
        (0.15, 300)
    } else {
        (0.10, 240)
    };
    let cap = level_payment(balance, monthly_rate, 120);
    let mut run = Run::new();
    let mut principal = balance;
    let mut owed_interest = 0.0;
    while principal + owed_interest > 0.005 && run.months < months {
        let income = agi * (1.0 + growth).powi((run.months / 12) as i32);
        owed_interest += principal * monthly_rate;
        let due = (share * (income - protected).max(0.0) / 12.0).min(cap);
        let pay = due.min(principal + owed_interest);
        let interest_paid = pay.min(owed_interest);
        owed_interest -= interest_paid;
        principal -= pay - interest_paid;
        run.pay(pay, interest_paid);
    }
    run.forgiven = (principal + owed_interest).max(0.0);
    run
}

pub fn us_student_loan(input: &UsStudentLoanInput, rules: &UsRules) -> UsStudentLoanReport {
    let balance = clean(input.balance);
    let entered_rate = clean_rate(input.rate).clamp(0.0, 0.5);
    let rate_assumed = entered_rate <= 0.0;
    let rate = if rate_assumed {
        FEDERAL_RATES.undergraduate
    } else {
        entered_rate
    };
    let monthly_rate = rate / 12.0;
    let agi = clean(input.agi);
    let growth = clean_rate(input.income_growth).clamp(-0.2, 0.2);
    let status = input.filing_status;
    let family_size = if input.family_size > 0 {
        input.family_size
    } else {
        1 + u32::from(status == FilingStatus::MarriedJoint) + input.dependents
    };
    let protected = IBR_POVERTY_MULTIPLE
        * (POVERTY_GUIDELINE_2026.0 + POVERTY_GUIDELINE_2026.1 * f64::from(family_size - 1));
    let tiered = tiered_years(balance);
    let taxable = (agi - rules.standard_deduction(status)).max(0.0);
    let brackets = rules.brackets(status);

    let plans: Vec<PlanCost> = RepaymentPlan::ALL
        .into_iter()
        .map(|plan| {
            let run = if balance <= 0.0 {
                Run::new()
            } else {
                match plan {
                    RepaymentPlan::Standard => run_fixed(balance, monthly_rate, 120),
                    RepaymentPlan::TieredStandard => run_fixed(balance, monthly_rate, tiered * 12),
                    RepaymentPlan::Rap => {
                        run_rap(balance, monthly_rate, agi, growth, input.dependents)
                    }
                    RepaymentPlan::Ibr => run_ibr(
                        balance,
                        monthly_rate,
                        agi,
                        growth,
                        protected,
                        input.borrowed_before_july_2014,
                    ),
                }
            };
            let deduction = student_interest_deduction(run.first_year_interest, agi, status, rules);
            PlanCost {
                plan,
                available: match plan {
                    RepaymentPlan::Standard | RepaymentPlan::Ibr => !input.new_loan_from_july_2026,
                    RepaymentPlan::TieredStandard | RepaymentPlan::Rap => true,
                },
                monthly_first: run.first,
                monthly_last: run.last,
                months: run.months,
                total_paid: run.paid,
                total_interest: run.interest,
                forgiven: run.forgiven,
                interest_waived: run.waived,
                principal_matched: run.matched,
                first_year_interest: run.first_year_interest,
                deduction,
                tax_saved: bracket_tax(brackets, taxable)
                    - bracket_tax(brackets, (taxable - deduction).max(0.0)),
            }
        })
        .collect();

    let open = || plans.iter().filter(|p| p.available && balance > 0.0);
    let lowest_total = open()
        .min_by(|a, b| a.total_paid.total_cmp(&b.total_paid))
        .map(|p| p.plan);
    let lowest_payment = open()
        .min_by(|a, b| a.monthly_first.total_cmp(&b.monthly_first))
        .map(|p| p.plan);

    UsStudentLoanReport {
        tax_year: rules.year,
        rate_used: rate,
        rate_assumed,
        federal_rates: FEDERAL_RATES,
        family_size,
        ibr_protected_income: protected,
        tiered_years: tiered,
        plans,
        lowest_total,
        lowest_payment,
        deduction_max: rules.student_interest_max,
        deduction_phase_out: rules.student_interest_phase_out(status),
    }
}
