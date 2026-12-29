//! Small building blocks of the Planner screens: cards, input rows, result
//! rows, a progress bar and the source list.

use crate::skin::{self, Palette};
use crate::{tl, tlf};
use egui::{Color32, RichText, Ui};
use moneycraft_core::planner::Source;

/// A titled card in the skin's card colours.
pub(crate) fn card(ui: &mut Ui, title: &str, add: impl FnOnce(&mut Ui)) {
    let pal = skin::palette(ui.ctx());
    egui::Frame::new()
        .fill(pal.card)
        .stroke(egui::Stroke::new(1.0, pal.border))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).color(pal.accent).strong().size(16.0));
            ui.add_space(6.0);
            // Content wider than the card scrolls inside it and never runs
            // off the window.
            egui::ScrollArea::horizontal().id_salt(title).show(ui, add);
        });
    ui.add_space(10.0);
}

/// Two-column grid for input or result rows.
pub(crate) fn rows(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([18.0, 7.0])
        .show(ui, add);
}

/// A money input row.
pub(crate) fn amount(ui: &mut Ui, label: &str, value: &mut f64, symbol: &str) {
    ui.label(label);
    ui.add(
        egui::DragValue::new(value)
            .speed(10.0)
            .range(0.0..=1.0e9)
            .max_decimals(2)
            .suffix(format!(" {symbol}")),
    );
    ui.end_row();
}

/// A percentage input row; the value is a fraction (0.05 is 5 %).
pub(crate) fn rate(ui: &mut Ui, label: &str, value: &mut f64, max: f64) {
    ui.label(label);
    let mut shown = *value * 100.0;
    let changed = ui
        .add(
            egui::DragValue::new(&mut shown)
                .speed(0.05)
                .range(-20.0..=max * 100.0)
                .max_decimals(2)
                .suffix(" %"),
        )
        .changed();
    if changed {
        *value = shown / 100.0;
    }
    ui.end_row();
}

/// A whole-number input row (ages, years, months).
pub(crate) fn whole(
    ui: &mut Ui,
    label: &str,
    value: &mut u32,
    range: std::ops::RangeInclusive<u32>,
) {
    ui.label(label);
    ui.add(egui::DragValue::new(value).speed(0.1).range(range));
    ui.end_row();
}

/// A result row.
pub(crate) fn line(ui: &mut Ui, label: &str, value: impl Into<String>) {
    ui.label(RichText::new(label).weak());
    ui.label(RichText::new(value).strong());
    ui.end_row();
}

/// A result row in a role colour.
pub(crate) fn line_in(ui: &mut Ui, label: &str, value: impl Into<String>, color: Color32) {
    ui.label(RichText::new(label).weak());
    ui.label(RichText::new(value).strong().color(color));
    ui.end_row();
}

/// The headline number of a card.
pub(crate) fn headline(ui: &mut Ui, label: &str, value: impl Into<String>, color: Color32) {
    ui.label(RichText::new(label).weak());
    ui.label(RichText::new(value).color(color).strong().size(26.0));
    ui.add_space(4.0);
}

/// A filled bar for a share between 0 and 1.
pub(crate) fn bar(ui: &mut Ui, fraction: f64, color: Color32) {
    let pal = skin::palette(ui.ctx());
    let width = ui.available_width().min(420.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 10.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 5.0, skin::alpha(pal.border, 110));
    let mut filled = rect;
    filled.set_width(rect.width() * fraction.clamp(0.0, 1.0) as f32);
    ui.painter().rect_filled(filled, 5.0, color);
    ui.add_space(4.0);
}

/// A sentence of guidance under the numbers.
pub(crate) fn hint(ui: &mut Ui, text: impl Into<String>) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).weak());
}

/// A sentence that needs attention.
pub(crate) fn warning(ui: &mut Ui, pal: &Palette, text: impl Into<String>) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).color(pal.warn));
}

/// "Estimate, not tax advice", the tax year and the official sources.
pub(crate) fn estimate_footer(ui: &mut Ui, year: u16, sources: &[Source]) {
    let pal = skin::palette(ui.ctx());
    ui.label(RichText::new(tlf!("ui.plan.estimate_note", year = year)).color(pal.warn));
    egui::CollapsingHeader::new(tlf!("ui.plan.sources_title", year = year))
        .id_salt(("plan_sources", year, sources.len()))
        .show(ui, |ui| {
            for source in sources {
                ui.hyperlink_to(source.label, source.url);
            }
            ui.label(RichText::new(tl!("ui.plan.sources_file")).weak());
        });
}
