//! Net worth: what is owned minus what is owed, grouped by kind.

use super::clean;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Item {
    /// Free text chosen by the user: "Cash", "Home", "Mortgage".
    pub kind: String,
    pub amount: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NetWorthInput {
    pub assets: Vec<Item>,
    pub debts: Vec<Item>,
    /// Total of the last saved snapshot, if there is one.
    pub previous_total: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct NetWorthReport {
    pub total: f64,
    pub assets_total: f64,
    pub debts_total: f64,
    /// Assets by kind, largest first.
    pub assets_by_kind: Vec<(String, f64)>,
    /// Debts by kind, largest first.
    pub debts_by_kind: Vec<(String, f64)>,
    pub change: Option<f64>,
}

fn grouped(items: &[Item]) -> (f64, Vec<(String, f64)>) {
    let mut by_kind: BTreeMap<String, f64> = BTreeMap::new();
    for item in items {
        let amount = clean(item.amount);
        if amount > 0.0 {
            *by_kind.entry(item.kind.trim().to_string()).or_insert(0.0) += amount;
        }
    }
    let total = by_kind.values().sum();
    let mut list: Vec<(String, f64)> = by_kind.into_iter().collect();
    list.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    (total, list)
}

pub fn net_worth(input: &NetWorthInput) -> NetWorthReport {
    let (assets_total, assets_by_kind) = grouped(&input.assets);
    let (debts_total, debts_by_kind) = grouped(&input.debts);
    let total = assets_total - debts_total;
    NetWorthReport {
        total,
        assets_total,
        debts_total,
        assets_by_kind,
        debts_by_kind,
        change: input
            .previous_total
            .filter(|p| p.is_finite())
            .map(|p| total - p),
    }
}
