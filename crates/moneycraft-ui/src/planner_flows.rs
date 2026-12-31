//! The month as money in and money out, for the workbook export: its cash
//! flow sheet, the PivotTable of it and the chart on the summary sheet.

use crate::housing_state::cost_input;
use crate::planner_state::PlannerState;
use crate::tl;
use moneycraft_core::planner::{BookLabels, Country, Flow};

/// Income first, then spending as negative amounts: every housing cost on
/// its own row, the rest of the needs, wants and saving. Housing is taken
/// out of the needs, so the rows add up to the budget's "not yet assigned"
/// as long as housing is not larger than the needs.
pub(crate) fn flows(state: &PlannerState) -> Vec<Flow> {
    let budget = match state.country {
        Country::At => &state.at.budget,
        Country::Us => &state.us.budget,
    };
    let cost = cost_input(state);
    let housing = tl!("ui.plan.tab.housing");
    let mut out = vec![Flow::new(
        tl!("ui.plan.tab.income"),
        tl!("ui.plan.budget.income"),
        budget.net_income.max(0.0),
    )];
    let mut housing_sum = 0.0;
    for (label, value) in [
        (tl!("ui.plan.house.rent"), cost.rent_or_loan),
        (tl!("ui.plan.house.running"), cost.running_costs),
        (tl!("ui.plan.house.heating"), cost.heating),
        (tl!("ui.plan.house.electricity"), cost.electricity),
        (tl!("ui.plan.house.internet"), cost.internet_phone),
        (tl!("ui.plan.house.insurance"), cost.insurance),
        (tl!("ui.plan.house.reserve"), cost.repair_reserve),
        (tl!("ui.plan.house.other"), cost.other),
    ] {
        if value.is_finite() && value > 0.0 {
            housing_sum += value;
            out.push(Flow::new(housing, label, -value));
        }
    }
    let needs = tl!("ui.plan.budget.needs");
    let other_needs = (budget.needs - housing_sum).max(0.0);
    if other_needs > 0.0 {
        out.push(Flow::new(
            needs,
            tl!("ui.plan.book.other_needs"),
            -other_needs,
        ));
    }
    for (label, value) in [
        (tl!("ui.plan.budget.wants"), budget.wants),
        (tl!("ui.plan.budget.saving"), budget.saving),
    ] {
        if value.is_finite() && value > 0.0 {
            out.push(Flow::new(label, label, -value));
        }
    }
    out
}

/// The workbook's own sheet names and heads in the active language.
pub(crate) fn book_labels() -> BookLabels {
    BookLabels {
        summary: tl!("ui.plan.book.summary").to_string(),
        key_figures: tl!("ui.plan.book.key_figures").to_string(),
        contents: tl!("ui.plan.book.contents").to_string(),
        outgoings: tl!("ui.plan.book.outgoings").to_string(),
        cash_flow: tl!("ui.plan.book.cash_flow").to_string(),
        by_group: tl!("ui.plan.book.by_group").to_string(),
        group: tl!("ui.plan.book.group").to_string(),
        per_month: tl!("ui.plan.house.monthly").to_string(),
        per_year: tl!("ui.plan.house.yearly").to_string(),
        total: tl!("ui.plan.book.total").to_string(),
        flow_note: tl!("ui.plan.book.flow_note").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use moneycraft_core::planner::budget;

    #[test]
    fn the_rows_add_up_to_what_the_budget_has_not_assigned() {
        for country in [Country::At, Country::Us] {
            let state = PlannerState {
                country,
                ..Default::default()
            };
            let plan = if country == Country::Us {
                &state.us
            } else {
                &state.at
            };
            let total: f64 = flows(&state).iter().map(|flow| flow.monthly).sum();
            assert!((total - budget(&plan.budget).leftover).abs() < 1e-9);
        }
    }

    #[test]
    fn housing_is_listed_item_by_item_and_taken_out_of_needs() {
        let state = PlannerState::default();
        let rows = flows(&state);
        let housing = tl!("ui.plan.tab.housing");
        let spent: f64 = rows
            .iter()
            .filter(|flow| flow.group == housing)
            .map(|flow| flow.monthly)
            .sum();
        assert_eq!(spent, -985.0);
        let other = rows
            .iter()
            .find(|flow| flow.item == tl!("ui.plan.book.other_needs"))
            .map(|flow| flow.monthly);
        // Needs of 1400 in the example, less 985 for housing.
        assert_eq!(other, Some(-415.0));
        assert!(rows.first().is_some_and(|flow| flow.monthly > 0.0));
    }

    #[test]
    fn housing_above_the_needs_leaves_no_negative_row() {
        let mut state = PlannerState::default();
        state.at.budget.needs = 500.0;
        assert!(flows(&state)
            .iter()
            .all(|flow| flow.item != tl!("ui.plan.book.other_needs")));
    }
}
