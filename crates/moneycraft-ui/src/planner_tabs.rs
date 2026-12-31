//! Planner tabs: budget, safety (emergency fund and debt), net worth, goals,
//! savings and retirement.

use crate::i18n::{money, percent};
use crate::planner_state::PlannerState;
use crate::planner_ui::{
    amount, bar, card, estimate_footer, headline, hint, line, line_in, rate, rows, warning, whole,
};
use crate::skin::{self, Palette};
use crate::ws_planner::{net_pay_monthly, symbol, two};
use crate::{tl, tlf};
use egui::{RichText, Ui};
use moneycraft_core::planner::{
    at_retirement, at_rules, budget, debt_payoff, emergency_fund, goal, net_worth, savings,
    us_retirement, us_rules, Country, Debt, Item, SavingsReport, Strategy,
};

/// "3 years 4 months" from a number of months.
pub(crate) fn duration(months: u32) -> String {
    if months < 12 {
        tlf!("ui.plan.months", months = months)
    } else {
        tlf!(
            "ui.plan.years_months",
            years = months / 12,
            months = months % 12
        )
    }
}

pub(crate) fn budget_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let net_pay = net_pay_monthly(state);
    let housing = crate::planner_housing::cost_report(state).monthly;
    let plan = state.plan();
    let report = budget(&plan.budget);
    let shown = plan.budget.clone();
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.budget.inputs"), |ui| {
                rows(ui, "plan_budget_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.budget.income"),
                        &mut plan.budget.net_income,
                        sym,
                    );
                    amount(ui, tl!("ui.plan.budget.needs"), &mut plan.budget.needs, sym);
                    amount(ui, tl!("ui.plan.budget.wants"), &mut plan.budget.wants, sym);
                    amount(
                        ui,
                        tl!("ui.plan.budget.saving"),
                        &mut plan.budget.saving,
                        sym,
                    );
                });
                hint(ui, tl!("ui.plan.budget.needs_hint"));
                // Needs is not overwritten: the Housing tab only reports in.
                hint(
                    ui,
                    tlf!("ui.plan.budget.housing", amount = money(housing, sym, 0)),
                );
                if let Some(net) = net_pay {
                    if ui
                        .small_button(tlf!(
                            "ui.plan.budget.take_income",
                            amount = money(net, sym, 0)
                        ))
                        .clicked()
                    {
                        plan.budget.net_income = net.round();
                    }
                }
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.budget.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.budget.leftover"),
                    money(report.leftover, sym, 0),
                    if report.overspent { pal.bad } else { pal.good },
                );
                if report.overspent {
                    warning(ui, pal, tl!("ui.plan.budget.overspent"));
                }
                let parts = [
                    ("ui.plan.budget.needs", shown.needs, pal.info, 0.50),
                    ("ui.plan.budget.wants", shown.wants, pal.special, 0.30),
                    ("ui.plan.budget.saving", shown.saving, pal.good, 0.20),
                ];
                for (index, (id, value, color, guide)) in parts.into_iter().enumerate() {
                    ui.label(tlf!(
                        "ui.plan.budget.share",
                        name = crate::i18n::tl(id),
                        amount = money(value, sym, 0),
                        share = percent(report.split[index], 0),
                        guide = percent(guide, 0),
                        guide_amount = money(report.reference_50_30_20[index], sym, 0)
                    ));
                    bar(ui, report.split[index], color);
                }
                hint(ui, tl!("ui.plan.budget.rule"));
            });
        },
    );
}

fn debts_editor(ui: &mut Ui, debts: &mut Vec<Debt>, sym: &str) {
    let mut remove = None;
    egui::Grid::new("plan_debts")
        .num_columns(5)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            for id in [
                "ui.plan.debt.col.name",
                "ui.plan.debt.col.balance",
                "ui.plan.debt.col.rate",
                "ui.plan.debt.col.minimum",
            ] {
                ui.label(RichText::new(crate::i18n::tl(id)).weak());
            }
            ui.end_row();
            for (index, debt) in debts.iter_mut().enumerate() {
                ui.add_sized([130.0, 20.0], egui::TextEdit::singleline(&mut debt.name));
                ui.add(
                    egui::DragValue::new(&mut debt.balance)
                        .speed(10.0)
                        .range(0.0..=1.0e9)
                        .suffix(format!(" {sym}")),
                );
                let mut shown = debt.apr * 100.0;
                if ui
                    .add(
                        egui::DragValue::new(&mut shown)
                            .speed(0.05)
                            .range(0.0..=100.0)
                            .max_decimals(2)
                            .suffix(" %"),
                    )
                    .changed()
                {
                    debt.apr = shown / 100.0;
                }
                ui.add(
                    egui::DragValue::new(&mut debt.minimum)
                        .speed(1.0)
                        .range(0.0..=1.0e7)
                        .suffix(format!(" {sym}")),
                );
                if ui.small_button(tl!("ui.plan.remove")).clicked() {
                    remove = Some(index);
                }
                ui.end_row();
            }
        });
    if let Some(index) = remove {
        debts.remove(index);
    }
    if ui.small_button(tl!("ui.plan.debt.add")).clicked() {
        debts.push(Debt {
            name: tl!("ui.plan.debt.new_name").to_string(),
            ..Default::default()
        });
    }
}

pub(crate) fn safety_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let plan = state.plan();
    let fund = emergency_fund(&plan.emergency);
    let payoff = debt_payoff(&plan.debt);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.emergency.title"), |ui| {
                rows(ui, "plan_emergency_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.emergency.costs"),
                        &mut plan.emergency.monthly_costs,
                        sym,
                    );
                    ui.label(tl!("ui.plan.emergency.months"));
                    ui.add(
                        egui::DragValue::new(&mut plan.emergency.months_wanted)
                            .speed(0.1)
                            .range(1.0..=24.0)
                            .max_decimals(0),
                    );
                    ui.end_row();
                    amount(
                        ui,
                        tl!("ui.plan.emergency.cash"),
                        &mut plan.emergency.cash_now,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.emergency.saving"),
                        &mut plan.emergency.monthly_saving,
                        sym,
                    );
                });
                ui.add_space(8.0);
                let covered = fund.months_covered >= plan.emergency.months_wanted;
                headline(
                    ui,
                    tl!("ui.plan.emergency.covered"),
                    tlf!(
                        "ui.plan.tile.emergency_value",
                        have = format!("{:.1}", fund.months_covered),
                        want = format!("{:.0}", plan.emergency.months_wanted)
                    ),
                    if covered { pal.good } else { pal.warn },
                );
                let share = if fund.target > 0.0 {
                    plan.emergency.cash_now / fund.target
                } else {
                    1.0
                };
                bar(ui, share, if covered { pal.good } else { pal.warn });
                rows(ui, "plan_emergency_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.emergency.target"),
                        money(fund.target, sym, 0),
                    );
                    line(ui, tl!("ui.plan.emergency.gap"), money(fund.gap, sym, 0));
                    let when = match fund.months_to_target {
                        Some(0) => tl!("ui.plan.emergency.reached").to_string(),
                        Some(months) => duration(months),
                        None => tl!("ui.plan.never").to_string(),
                    };
                    line(ui, tl!("ui.plan.emergency.when"), when);
                });
                hint(
                    ui,
                    match country {
                        Country::At => tl!("ui.plan.emergency.hint_at"),
                        Country::Us => tl!("ui.plan.emergency.hint_us"),
                        Country::Uk => tl!("ui.plan.emergency.hint_uk"),
                    },
                );
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.debt.title"), |ui| {
                debts_editor(ui, &mut plan.debt.debts, sym);
                ui.add_space(6.0);
                rows(ui, "plan_debt_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.debt.extra"),
                        &mut plan.debt.extra_monthly,
                        sym,
                    );
                });
                ui.horizontal_wrapped(|ui| {
                    ui.radio_value(
                        &mut plan.debt.strategy,
                        Strategy::Avalanche,
                        tl!("ui.plan.debt.avalanche"),
                    );
                    ui.radio_value(
                        &mut plan.debt.strategy,
                        Strategy::Snowball,
                        tl!("ui.plan.debt.snowball"),
                    );
                });
                ui.add_space(8.0);
                if plan.debt.debts.is_empty() {
                    ui.label(RichText::new(tl!("ui.plan.tile.no_debt")).color(pal.good));
                    return;
                }
                match payoff.months {
                    Some(months) => headline(
                        ui,
                        tl!("ui.plan.tile.debt_free"),
                        duration(months),
                        pal.good,
                    ),
                    None => {
                        headline(
                            ui,
                            tl!("ui.plan.tile.debt_free"),
                            tl!("ui.plan.never"),
                            pal.bad,
                        );
                        if let Some(missing) = payoff.never.filter(|m| *m > 0.0) {
                            warning(
                                ui,
                                pal,
                                tlf!("ui.plan.debt.never", amount = money(missing, sym, 0)),
                            );
                        }
                    }
                }
                rows(ui, "plan_debt_out", |ui| {
                    line_in(
                        ui,
                        tl!("ui.plan.debt.interest"),
                        money(payoff.total_interest, sym, 0),
                        pal.bad,
                    );
                    line(
                        ui,
                        tl!("ui.plan.debt.payment"),
                        money(payoff.monthly_payment, sym, 0),
                    );
                    line(ui, tl!("ui.plan.debt.order"), payoff.order.join(", "));
                });
                hint(ui, tl!("ui.plan.debt.hint"));
            });
        },
    );
    crate::planner_job_loss::job_loss_card(ui, state, pal);
    crate::planner_sickness::sickness_card(ui, state, pal);
    crate::planner_work::work_card(ui, state, pal);
}

fn items_editor(ui: &mut Ui, id: &str, items: &mut Vec<Item>, sym: &str, new_name: &str) {
    let mut remove = None;
    egui::Grid::new(id)
        .num_columns(3)
        .spacing([10.0, 6.0])
        .show(ui, |ui| {
            for (index, item) in items.iter_mut().enumerate() {
                ui.add(egui::TextEdit::singleline(&mut item.kind).desired_width(160.0));
                ui.add(
                    egui::DragValue::new(&mut item.amount)
                        .speed(50.0)
                        .range(0.0..=1.0e10)
                        .suffix(format!(" {sym}")),
                );
                if ui.small_button(tl!("ui.plan.remove")).clicked() {
                    remove = Some(index);
                }
                ui.end_row();
            }
        });
    if let Some(index) = remove {
        items.remove(index);
    }
    if ui.small_button(tl!("ui.plan.add_row")).clicked() {
        items.push(Item {
            kind: new_name.to_string(),
            amount: 0.0,
        });
    }
}

pub(crate) fn net_worth_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let plan = state.plan();
    let report = net_worth(&plan.net_worth);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.worth.assets"), |ui| {
                items_editor(
                    ui,
                    "plan_assets",
                    &mut plan.net_worth.assets,
                    sym,
                    tl!("ui.plan.worth.new_asset"),
                );
                hint(ui, tl!("ui.plan.worth.assets_hint"));
            });
            card(ui, tl!("ui.plan.worth.debts"), |ui| {
                items_editor(
                    ui,
                    "plan_worth_debts",
                    &mut plan.net_worth.debts,
                    sym,
                    tl!("ui.plan.worth.new_debt"),
                );
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.worth.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.tile.net_worth"),
                    money(report.total, sym, 0),
                    if report.total >= 0.0 {
                        pal.good
                    } else {
                        pal.bad
                    },
                );
                rows(ui, "plan_worth_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.worth.assets"),
                        money(report.assets_total, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.worth.debts"),
                        money(report.debts_total, sym, 0),
                        pal.bad,
                    );
                });
                ui.add_space(8.0);
                for (kind, value) in &report.assets_by_kind {
                    let share = if report.assets_total > 0.0 {
                        value / report.assets_total
                    } else {
                        0.0
                    };
                    ui.label(format!(
                        "{kind}: {} ({})",
                        money(*value, sym, 0),
                        percent(share, 0)
                    ));
                    bar(ui, share, pal.info);
                }
                hint(ui, tl!("ui.plan.worth.hint"));
            });
        },
    );
}

pub(crate) fn goals_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let plan = state.plan();
    let report = goal(&plan.goal);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.goal.inputs"), |ui| {
                rows(ui, "plan_goal_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.goal.target"),
                        &mut plan.goal.target_today,
                        sym,
                    );
                    ui.label(tl!("ui.plan.goal.months"));
                    ui.add(
                        egui::DragValue::new(&mut plan.goal.months)
                            .speed(0.2)
                            .range(0..=600),
                    );
                    ui.end_row();
                    amount(
                        ui,
                        tl!("ui.plan.goal.start"),
                        &mut plan.goal.start_amount,
                        sym,
                    );
                    rate(ui, tl!("ui.plan.return"), &mut plan.goal.annual_return, 0.3);
                    rate(
                        ui,
                        tl!("ui.plan.inflation"),
                        &mut plan.goal.annual_inflation,
                        0.3,
                    );
                });
                hint(ui, tl!("ui.plan.goal.hint"));
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.goal.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.goal.monthly"),
                    money(report.monthly_needed, sym, 0),
                    pal.accent,
                );
                if report.already_due {
                    warning(ui, pal, tl!("ui.plan.goal.due"));
                }
                rows(ui, "plan_goal_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.goal.nominal"),
                        money(report.target_nominal, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.goal.start_grows"),
                        money(report.start_grows_to, sym, 0),
                    );
                });
            });
        },
    );
}

fn growth_chart(ui: &mut Ui, pal: &Palette, report: &SavingsReport) {
    let width = ui.available_width().min(520.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 150.0), egui::Sense::hover());
    let top = report
        .years
        .iter()
        .map(|y| y.balance)
        .fold(1.0_f64, f64::max);
    let count = report.years.len().max(1) as f32;
    let slot = rect.width() / count;
    let painter = ui.painter();
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0, pal.border),
        egui::StrokeKind::Inside,
    );
    for (index, year) in report.years.iter().enumerate() {
        let x = rect.left() + slot * index as f32;
        let height = |value: f64| (value / top) as f32 * (rect.height() - 8.0);
        let nominal = egui::Rect::from_min_max(
            egui::pos2(x + slot * 0.12, rect.bottom() - height(year.balance)),
            egui::pos2(x + slot * 0.50, rect.bottom()),
        );
        let real = egui::Rect::from_min_max(
            egui::pos2(x + slot * 0.50, rect.bottom() - height(year.balance_real)),
            egui::pos2(x + slot * 0.88, rect.bottom()),
        );
        painter.rect_filled(nominal, 1.0, skin::alpha(pal.accent, 150));
        painter.rect_filled(real, 1.0, pal.good);
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tl!("ui.plan.savings.legend_nominal")).color(pal.accent));
        ui.label(RichText::new(tl!("ui.plan.savings.legend_real")).color(pal.good));
    });
}

pub(crate) fn savings_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let sym = symbol(state);
    let country = state.country;
    let plan = state.plan();
    let report = savings(&plan.savings);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.savings.inputs"), |ui| {
                rows(ui, "plan_savings_in", |ui| {
                    amount(
                        ui,
                        tl!("ui.plan.savings.start"),
                        &mut plan.savings.start_amount,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.savings.monthly"),
                        &mut plan.savings.monthly,
                        sym,
                    );
                    whole(ui, tl!("ui.plan.years"), &mut plan.savings.years, 1..=60);
                    rate(
                        ui,
                        tl!("ui.plan.return"),
                        &mut plan.savings.annual_return,
                        0.3,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.inflation"),
                        &mut plan.savings.annual_inflation,
                        0.3,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.savings.tax"),
                        &mut plan.savings.tax_on_gains,
                        0.6,
                    );
                });
                hint(
                    ui,
                    match country {
                        Country::At => tl!("ui.plan.savings.hint_at"),
                        Country::Us => tl!("ui.plan.savings.hint_us"),
                        Country::Uk => tl!("ui.plan.savings.hint_uk"),
                    },
                );
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.savings.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.savings.real"),
                    money(report.end_balance_real, sym, 0),
                    pal.good,
                );
                rows(ui, "plan_savings_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.savings.nominal"),
                        money(report.end_balance, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.savings.paid_in"),
                        money(report.paid_in, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.savings.gains"),
                        money(report.gains, sym, 0),
                    );
                    line_in(
                        ui,
                        tl!("ui.plan.savings.tax_paid"),
                        money(report.tax_paid, sym, 0),
                        pal.bad,
                    );
                });
                ui.add_space(8.0);
                growth_chart(ui, pal, &report);
                hint(ui, tl!("ui.plan.savings.caveat"));
            });
        },
    );
}

pub(crate) fn retirement_tab(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    match state.country {
        Country::At => retirement_at(ui, state, pal),
        Country::Us => retirement_us(ui, state, pal),
        Country::Uk => crate::planner_uk::retirement_tab(ui, state, pal),
    }
    crate::planner_pension_extras::pension_extras_card(ui, state, pal);
}

fn retirement_at(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.at.year;
    let Some(rules) = at_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let input = &mut state.at_retirement;
    let report = at_retirement(input, rules);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.retire.inputs"), |ui| {
                rows(ui, "plan_retire_at_in", |ui| {
                    whole(ui, tl!("ui.plan.age"), &mut input.age, 16..=80);
                    whole(
                        ui,
                        tl!("ui.plan.retire.age"),
                        &mut input.retire_age,
                        60..=68,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.retire.at.months"),
                        &mut input.retire_months,
                        0..=11,
                    );
                    // 0 in the saved plan means not entered yet.
                    if input.birth_year == 0 {
                        input.birth_year = u32::from(year).saturating_sub(input.age);
                    }
                    if input.birth_month == 0 {
                        input.birth_month = 12;
                    }
                    whole(
                        ui,
                        tl!("ui.plan.retire.at.birth_year"),
                        &mut input.birth_year,
                        1940..=2015,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.retire.at.birth_month"),
                        &mut input.birth_month,
                        1..=12,
                    );
                    // 0 in the saved plan means the general age of the rules.
                    if input.regular_age <= 0.0 {
                        input.regular_age = f64::from(rules.regelpensionsalter);
                    }
                    ui.label(tl!("ui.plan.retire.at.regular_age"));
                    ui.add(
                        egui::DragValue::new(&mut input.regular_age)
                            .speed(0.05)
                            .range(60.0..=f64::from(rules.regelpensionsalter))
                            .fixed_decimals(1),
                    );
                    ui.end_row();
                    amount(
                        ui,
                        tl!("ui.plan.income.at.gross"),
                        &mut input.gross_monthly,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.retire.at.credit"),
                        &mut input.pension_credit_now,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.retire.at.bv"),
                        &mut input.bv_balance_now,
                        sym,
                    );
                    rate(
                        ui,
                        tl!("ui.plan.retire.at.bv_return"),
                        &mut input.bv_return,
                        0.2,
                    );
                });
                hint(ui, tl!("ui.plan.retire.at.regular_age_hint"));
                hint(ui, tl!("ui.plan.retire.at.corridor_hint"));
                hint(ui, tl!("ui.plan.retire.at.credit_hint"));
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.retire.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.retire.at.pension"),
                    money(report.gross_pension_monthly, sym, 0),
                    pal.good,
                );
                rows(ui, "plan_retire_at_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.retire.at.yearly"),
                        money(report.gross_pension_yearly, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.at.replacement"),
                        percent(report.replacement_rate, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.years_to_go"),
                        format!("{:.1}", f64::from(report.months_to_go) / 12.0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.at.earliest"),
                        tlf!(
                            "ui.plan.retire.at.age_value",
                            years = report.earliest_months / 12,
                            months = report.earliest_months % 12
                        ),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.at.yearly_credit"),
                        money(report.yearly_credit, sym, 2),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.at.adjustment"),
                        format!("{:+.1} %", report.adjustment * 100.0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.at.bv_then"),
                        money(report.bv_balance_at_retirement, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.at.bv_net"),
                        money(report.bv_lump_sum_net, sym, 0),
                    );
                });
                warning(ui, pal, tl!("ui.plan.retire.at.gross_note"));
                hint(ui, tl!("ui.plan.retire.today_money"));
            });
        },
    );
    estimate_footer(ui, year, rules.sources);
}

fn retirement_us(ui: &mut Ui, state: &mut PlannerState, pal: &Palette) {
    let year = state.us.year;
    let Some(rules) = us_rules(year) else {
        warning(ui, pal, tlf!("ui.plan.no_rules", year = year));
        return;
    };
    let sym = symbol(state);
    let input = &mut state.us_retirement;
    let report = us_retirement(input, rules);
    two(
        ui,
        |ui| {
            card(ui, tl!("ui.plan.retire.inputs"), |ui| {
                rows(ui, "plan_retire_us_in", |ui| {
                    whole(ui, tl!("ui.plan.age"), &mut input.age, 16..=80);
                    whole(
                        ui,
                        tl!("ui.plan.retire.age"),
                        &mut input.retire_age,
                        50..=80,
                    );
                    amount(ui, tl!("ui.plan.income.us.gross"), &mut input.salary, sym);
                    amount(
                        ui,
                        tl!("ui.plan.retire.us.balance"),
                        &mut input.balance_now,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.retire.us.contribution"),
                        &mut input.employee_contribution,
                        sym,
                    );
                    amount(
                        ui,
                        tl!("ui.plan.retire.us.match"),
                        &mut input.employer_match,
                        sym,
                    );
                    rate(ui, tl!("ui.plan.return"), &mut input.annual_return, 0.3);
                    rate(
                        ui,
                        tl!("ui.plan.inflation"),
                        &mut input.annual_inflation,
                        0.3,
                    );
                    whole(
                        ui,
                        tl!("ui.plan.retire.us.claim_age"),
                        &mut input.claim_age,
                        62..=70,
                    );
                });
                hint(ui, tl!("ui.plan.retire.us.match_hint"));
            });
        },
        |ui| {
            card(ui, tl!("ui.plan.retire.result"), |ui| {
                headline(
                    ui,
                    tl!("ui.plan.retire.us.income"),
                    money(
                        report.social_security_monthly + report.savings_income_monthly,
                        sym,
                        0,
                    ),
                    pal.good,
                );
                rows(ui, "plan_retire_us_out", |ui| {
                    line(
                        ui,
                        tl!("ui.plan.retire.us.social_security"),
                        money(report.social_security_monthly, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.us.from_savings"),
                        money(report.savings_income_monthly, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.us.balance_real"),
                        money(report.balance_real, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.us.balance_nominal"),
                        money(report.balance_at_retirement, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.years_to_go"),
                        report.years_to_go.to_string(),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.us.full_amount"),
                        money(report.pia_monthly, sym, 0),
                    );
                    line(
                        ui,
                        tl!("ui.plan.retire.us.claim_factor"),
                        percent(report.claim_factor, 0),
                    );
                });
                if report.contribution_capped {
                    warning(
                        ui,
                        pal,
                        tlf!(
                            "ui.plan.retire.us.capped",
                            limit = money(report.contribution_used, sym, 0)
                        ),
                    );
                }
                hint(ui, tl!("ui.plan.retire.us.assumptions"));
                hint(ui, tl!("ui.plan.retire.today_money"));
            });
        },
    );
    estimate_footer(ui, year, rules.sources);
}
