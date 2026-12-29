//! Shared pieces of the per-country rule tables.
//!
//! A rule table holds the official figures of one tax year. Every figure was
//! read from the page named in its `Source`; `docs/TAX_SOURCES_AT.md` and
//! `docs/TAX_SOURCES_US.md` hold the quote for each one. No figure is
//! estimated or carried forward to a year it was not published for.

use serde::Serialize;

/// Where a group of figures was read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Source {
    pub label: &'static str,
    pub url: &'static str,
}

/// One step of a progressive tariff: income above `over` is taxed at `rate`
/// until the next step begins.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Bracket {
    pub over: f64,
    pub rate: f64,
}

/// Tax on `taxable` under a progressive tariff. Brackets are in rising order.
pub fn bracket_tax(brackets: &[Bracket], taxable: f64) -> f64 {
    let taxable = super::clean(taxable);
    let mut tax = 0.0;
    for (i, b) in brackets.iter().enumerate() {
        if taxable <= b.over {
            break;
        }
        let top = brackets.get(i + 1).map_or(f64::INFINITY, |next| next.over);
        tax += (taxable.min(top) - b.over) * b.rate;
    }
    tax
}

/// The rate on the next unit of income at `taxable`.
pub fn marginal_rate(brackets: &[Bracket], taxable: f64) -> f64 {
    let taxable = super::clean(taxable);
    brackets
        .iter()
        .rev()
        .find(|b| taxable >= b.over)
        .map_or(0.0, |b| b.rate)
}
