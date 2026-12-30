//! Drawn decoration shared by the welcome screen and the Planner's guide:
//! card icons, the rising chart behind the welcome header, a filled main
//! button and a step marker. Shapes only, in the colours of the active skin.

use crate::skin::{self, Palette};
use egui::{pos2, vec2, Color32, Pos2, Rect, RichText, Shape, Stroke, Ui};

/// Which picture a starter card carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    /// A checklist: planning.
    Plan,
    /// A stack of coins: what you own.
    Holdings,
    /// Candles of a price chart: markets.
    Markets,
}

/// Black or white, whichever reads better on `fill`.
pub(crate) fn on(fill: Color32) -> Color32 {
    let luma =
        0.299 * f32::from(fill.r()) + 0.587 * f32::from(fill.g()) + 0.114 * f32::from(fill.b());
    if luma > 150.0 {
        Color32::from_rgb(16, 18, 24)
    } else {
        Color32::WHITE
    }
}

/// The main button of a card or screen, filled in `fill`.
pub(crate) fn main_button(ui: &mut Ui, text: &str, fill: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(on(fill)))
            .fill(fill)
            .corner_radius(6)
            .min_size(vec2(0.0, 30.0)),
    )
}

/// A 44 by 44 tile with the card's picture in the card's colour.
pub(crate) fn icon(ui: &mut Ui, kind: Icon, mark: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(44.0, 44.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 10.0, skin::alpha(mark, 34));
    let at = |x: f32, y: f32| pos2(rect.left() + x, rect.top() + y);
    let line = Stroke::new(2.4, mark);
    match kind {
        Icon::Plan => {
            for (row, done) in [(0.0_f32, true), (1.0, true), (2.0, false)] {
                let y = 13.0 + row * 9.0;
                if done {
                    p.circle_filled(at(13.0, y), 3.2, mark);
                } else {
                    p.circle_stroke(at(13.0, y), 2.6, Stroke::new(1.6, mark));
                }
                p.line_segment([at(20.0, y), at(33.0 - row * 3.0, y)], line);
            }
        }
        Icon::Holdings => {
            for (row, width) in [(0.0_f32, 24.0_f32), (1.0, 24.0), (2.0, 24.0)] {
                let top = 26.0 - row * 7.0;
                let coin = Rect::from_min_size(at(10.0, top), vec2(width, 5.0));
                p.rect_filled(coin, 2.5, mark);
            }
            p.circle_stroke(at(30.0, 12.0), 4.0, Stroke::new(1.8, mark));
        }
        Icon::Markets => {
            for (index, (top, bottom, wick_top, wick_bottom)) in [
                (22.0_f32, 31.0_f32, 18.0_f32, 34.0_f32),
                (16.0, 26.0, 12.0, 30.0),
                (11.0, 20.0, 8.0, 24.0),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 12.0 + index as f32 * 10.0;
                p.line_segment(
                    [at(x, wick_top), at(x, wick_bottom)],
                    Stroke::new(1.4, mark),
                );
                let body = Rect::from_min_max(at(x - 3.0, top), at(x + 3.0, bottom));
                p.rect_filled(body, 1.5, mark);
            }
        }
    }
}

/// The shapes of a rising chart inside `rect`: a soft area and its line.
/// Faint on purpose, because text is drawn over it.
pub(crate) fn rising_chart(rect: Rect, pal: &Palette) -> Shape {
    const HEIGHTS: [f32; 9] = [0.18, 0.26, 0.22, 0.38, 0.34, 0.52, 0.48, 0.70, 0.86];
    let left = rect.left() + rect.width() * 0.66;
    let width = rect.right() - left;
    let points: Vec<Pos2> = HEIGHTS
        .iter()
        .enumerate()
        .map(|(index, height)| {
            pos2(
                left + width * index as f32 / (HEIGHTS.len() - 1) as f32,
                rect.bottom() - rect.height() * height,
            )
        })
        .collect();
    let (area, stroke) = if pal.is_light { (26, 70) } else { (30, 90) };
    let mut shapes = Vec::new();
    // One four-cornered piece per step: each piece is convex, the whole area
    // is not.
    for pair in points.windows(2) {
        if let [a, b] = pair {
            shapes.push(Shape::convex_polygon(
                vec![*a, *b, pos2(b.x, rect.bottom()), pos2(a.x, rect.bottom())],
                skin::alpha(pal.accent, area),
                Stroke::NONE,
            ));
        }
    }
    shapes.push(Shape::line(
        points,
        Stroke::new(2.0, skin::alpha(pal.accent, stroke)),
    ));
    Shape::Vec(shapes)
}

/// A round step marker: a tick on the good colour when done, else the number.
pub(crate) fn step_marker(ui: &mut Ui, pal: &Palette, number: usize, done: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    let c = rect.center();
    if done {
        p.circle_filled(c, 12.0, pal.good);
        let tick = Stroke::new(2.4, on(pal.good));
        p.line_segment([c + vec2(-5.0, 0.5), c + vec2(-1.5, 4.0)], tick);
        p.line_segment([c + vec2(-1.5, 4.0), c + vec2(5.5, -4.0)], tick);
    } else {
        p.circle_stroke(c, 11.0, Stroke::new(1.6, pal.accent));
        p.text(
            c,
            egui::Align2::CENTER_CENTER,
            number.to_string(),
            egui::FontId::proportional(14.0),
            pal.accent,
        );
    }
}
