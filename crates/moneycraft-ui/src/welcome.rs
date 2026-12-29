//! The welcome screen on the craft "3-3-1" pattern: one line that says what
//! MoneyCraft is, three starter cards of one click each, three readiness pills
//! that report what was checked just now, and a remembered "show on startup"
//! choice. Drawn over the app in the colours of the active skin; Escape closes
//! it and the Help menu opens it again.

use crate::planner_state::{self, PlannerState};
use crate::skin::{self, Palette};
use crate::{tl, tlf, ActiveDialog, ActiveWorkspace, HelpTab, MoneyCraftGui};
use egui::{pos2, vec2, Align2, Color32, RichText, Stroke};
use moneycraft_core::planner::Country;

/// What was picked on the welcome screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WelcomeAction {
    Plan,
    Track,
    Markets,
    Help,
    Enter,
}

/// Whether the screen is open, and the remembered checkbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WelcomeState {
    pub open: bool,
    show_on_startup: bool,
}

/// The file that says "do not show on startup", in the app's data folder.
#[cfg(not(target_arch = "wasm32"))]
fn flag_path() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("XDG_CONFIG_HOME"))
        .map(std::path::PathBuf::from)?;
    Some(base.join("moneycraft").join("welcome_hide.flag"))
}

#[cfg(not(target_arch = "wasm32"))]
fn write_choice(path: &std::path::Path, show: bool) -> std::io::Result<()> {
    if show {
        return match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        };
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, b"hide")
}

/// Remembers the checkbox. The browser build has no file to keep it in.
fn save_choice(show: bool) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = flag_path().ok_or_else(|| "no folder for application data".to_string())?;
        write_choice(&path, show).map_err(|e| e.to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = show;
        Ok(())
    }
}

impl WelcomeState {
    /// Closed, with the remembered choice for the checkbox.
    pub fn load() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let hidden = flag_path().is_some_and(|path| path.exists());
        #[cfg(target_arch = "wasm32")]
        let hidden = false;
        Self {
            open: false,
            show_on_startup: !hidden,
        }
    }

    /// Closed and never read from disk: for tests and embedded use.
    pub fn closed() -> Self {
        Self {
            open: false,
            show_on_startup: true,
        }
    }

    /// Opens the screen unless that was turned off.
    pub fn open_on_startup(&mut self) {
        self.open = self.show_on_startup;
    }
}

impl MoneyCraftGui {
    /// The three things checked now: whether each is there, and in words.
    fn welcome_readiness(&self) -> [(bool, String); 3] {
        let newest = planner_state::newest_year(Country::At);
        let year = planner_state::clock_year().unwrap_or(newest);
        let has_rules = [Country::At, Country::Us]
            .iter()
            .all(|country| planner_state::years(*country).contains(&year));
        [
            if has_rules {
                (true, tlf!("ui.welcome.pill.rules_ok", year = year))
            } else {
                (
                    false,
                    tlf!("ui.welcome.pill.rules_old", year = year, used = newest),
                )
            },
            if self.market_data.is_some() {
                (true, tl!("ui.welcome.pill.feed_ok").to_string())
            } else {
                (false, tl!("ui.welcome.pill.feed_missing").to_string())
            },
            if PlannerState::is_saved() {
                (true, tl!("ui.welcome.pill.plan_saved").to_string())
            } else {
                (false, tl!("ui.welcome.pill.plan_example").to_string())
            },
        ]
    }

    /// Draws the welcome screen when it is open and does what was picked.
    pub(crate) fn render_welcome(&mut self, ctx: &egui::Context) {
        if !self.welcome.open {
            return;
        }
        let pal = skin::palette(ctx);
        let ready = self.welcome_readiness();
        let mut show = self.welcome.show_on_startup;
        let action = draw(ctx, &pal, &ready, &mut show);
        if show != self.welcome.show_on_startup {
            self.welcome.show_on_startup = show;
            if let Err(error) = save_choice(show) {
                self.status_message = tlf!("ui.plan.save_failed", error = error);
            }
        }
        let Some(action) = action else {
            return;
        };
        self.welcome.open = false;
        match action {
            WelcomeAction::Enter => {}
            WelcomeAction::Help => {
                self.help_tab = HelpTab::GettingStarted;
                self.active_dialog = Some(ActiveDialog::ProjectDocs);
            }
            WelcomeAction::Plan => self.active_workspace = ActiveWorkspace::Planner,
            WelcomeAction::Track => {
                self.active_workspace = ActiveWorkspace::PortfolioLedger;
                self.fetch_portfolio();
            }
            WelcomeAction::Markets => {
                self.active_workspace = ActiveWorkspace::Terminal;
                self.fetch_market_feed();
            }
        }
    }
}

fn draw(
    ctx: &egui::Context,
    pal: &Palette,
    ready: &[(bool, String); 3],
    show_on_startup: &mut bool,
) -> Option<WelcomeAction> {
    let mut action = None;
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        action = Some(WelcomeAction::Enter);
    }
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("welcome_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            // Takes the clicks, so nothing behind it is hit by accident.
            let (rect, _) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
            let dim = if pal.is_light { 120 } else { 175 };
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(dim));
        });
    let width = (screen.width() - 96.0).clamp(420.0, 860.0);
    egui::Window::new("welcome")
        .id(egui::Id::unique("welcome_window"))
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .default_width(width)
        .max_height(screen.height() - 80.0)
        .frame(
            egui::Frame::new()
                .corner_radius(10)
                .fill(pal.panel)
                .stroke(Stroke::new(1.2, pal.border))
                .inner_margin(egui::Margin::same(24)),
        )
        .show(ctx, |ui| {
            ui.set_width(width - 48.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                identity(ui, pal);
                ui.add_space(12.0);
                ui.separator();
                ui.add_space(10.0);
                let cards = [
                    (
                        tl!("ui.welcome.plan.title"),
                        tl!("ui.welcome.plan.text"),
                        tl!("ui.welcome.plan.button"),
                        pal.accent,
                        WelcomeAction::Plan,
                    ),
                    (
                        tl!("ui.welcome.track.title"),
                        tl!("ui.welcome.track.text"),
                        tl!("ui.welcome.track.button"),
                        pal.good,
                        WelcomeAction::Track,
                    ),
                    (
                        tl!("ui.welcome.markets.title"),
                        tl!("ui.welcome.markets.text"),
                        tl!("ui.welcome.markets.button"),
                        pal.info,
                        WelcomeAction::Markets,
                    ),
                ];
                // Side by side when there is room, stacked on a narrow window.
                if ui.available_width() >= 600.0 {
                    ui.columns(3, |cols| {
                        for (col, (title, text, button, mark, pick)) in cols.iter_mut().zip(cards) {
                            if starter_card(col, pal, title, text, button, mark) {
                                action = Some(pick);
                            }
                        }
                    });
                } else {
                    for (title, text, button, mark, pick) in cards {
                        if starter_card(ui, pal, title, text, button, mark) {
                            action = Some(pick);
                        }
                        ui.add_space(8.0);
                    }
                }
                ui.add_space(12.0);
                ui.horizontal_wrapped(|ui| {
                    for (ok, text) in ready {
                        pill(ui, pal, *ok, text);
                    }
                });
                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.checkbox(
                        show_on_startup,
                        RichText::new(tl!("ui.welcome.show_on_startup")).color(pal.text),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let enter = RichText::new(tl!("ui.welcome.enter"))
                            .size(14.5)
                            .strong()
                            .color(pal.text);
                        if ui.button(enter).clicked() {
                            action = Some(WelcomeAction::Enter);
                        }
                        if ui.button(tl!("ui.welcome.help")).clicked() {
                            action = Some(WelcomeAction::Help);
                        }
                    });
                });
            });
        });
    action
}

fn identity(ui: &mut egui::Ui, pal: &Palette) {
    ui.horizontal(|ui| {
        emblem(ui, pal);
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tl!("product.name"))
                        .size(24.0)
                        .strong()
                        .color(pal.text),
                );
                ui.label(
                    RichText::new(tlf!(
                        "ui.welcome.version",
                        version = env!("CARGO_PKG_VERSION")
                    ))
                    .color(pal.text_dim),
                );
            });
            ui.label(
                RichText::new(tl!("ui.welcome.identity"))
                    .size(14.5)
                    .color(pal.text),
            );
        });
    });
}

/// One starter card; true when its button was clicked.
fn starter_card(
    ui: &mut egui::Ui,
    pal: &Palette,
    title: &str,
    text: &str,
    button: &str,
    mark: Color32,
) -> bool {
    egui::Frame::new()
        .fill(pal.card)
        .stroke(Stroke::new(1.0, pal.border))
        .corner_radius(8)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                ui.set_min_size(vec2(ui.available_width(), 150.0));
                // The colour marks the card; the text keeps the readable colour.
                let (bar, _) = ui.allocate_exact_size(vec2(34.0, 4.0), egui::Sense::hover());
                ui.painter().rect_filled(bar, 2.0, mark);
                ui.label(RichText::new(title).size(15.5).strong().color(pal.text));
                ui.add_space(4.0);
                ui.label(RichText::new(text).size(13.0).color(pal.text));
                ui.add_space(8.0);
                ui.button(button).clicked()
            })
            .inner
        })
        .inner
}

/// A readiness pill: rim and dot in the good colour when the thing is there,
/// in the warning colour when it is not.
fn pill(ui: &mut egui::Ui, pal: &Palette, ok: bool, text: &str) {
    let rim = if ok { pal.good } else { pal.warn };
    // Measured before it is placed, so a row of pills wraps on a small screen.
    let (before, after) = (28.0, 11.0);
    let mut job = egui::text::LayoutJob::simple_singleline(
        text.to_string(),
        egui::FontId::proportional(12.5),
        pal.text,
    );
    job.wrap =
        egui::text::TextWrapping::truncate_at_width(ui.max_rect().width() - before - after - 2.0);
    let galley = ui.painter().layout_job(job);
    let size = vec2(before + galley.size().x + after, 28.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::hover());
    let p = ui.painter();
    p.rect(
        rect,
        10.0,
        pal.card,
        Stroke::new(1.4, rim),
        egui::StrokeKind::Inside,
    );
    p.circle_filled(rect.left_center() + vec2(16.0, 0.0), 4.2, rim);
    let at = pos2(
        rect.left() + before,
        rect.center().y - galley.size().y / 2.0,
    );
    p.galley(at, galley, pal.text);
    response.on_hover_text(text);
}

/// The emblem: a coin behind three rising bars, drawn as shapes.
fn emblem(ui: &mut egui::Ui, pal: &Palette) {
    let (rect, _) = ui.allocate_exact_size(vec2(60.0, 60.0), egui::Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 10.0, pal.card);
    p.rect_stroke(
        rect,
        10.0,
        Stroke::new(1.5, pal.border),
        egui::StrokeKind::Inside,
    );
    let coin = rect.center() + vec2(8.0, -8.0);
    p.circle_filled(coin, 14.0, skin::alpha(pal.warn, 70));
    p.circle_stroke(coin, 14.0, Stroke::new(2.0, pal.warn));
    p.circle_stroke(coin, 9.5, Stroke::new(1.0, pal.warn));
    let base = rect.bottom() - 11.0;
    for (index, height) in [12.0_f32, 21.0, 31.0].into_iter().enumerate() {
        let left = rect.left() + 11.0 + index as f32 * 13.0;
        let bar = egui::Rect::from_min_max(pos2(left, base - height), pos2(left + 9.0, base));
        p.rect_filled(bar, 2.0, pal.good);
    }
    p.line_segment(
        [
            pos2(rect.left() + 8.0, base),
            pos2(rect.right() - 8.0, base),
        ],
        Stroke::new(1.5, pal.text_dim),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn the_choice_is_kept_as_a_file_and_undone_by_removing_it() {
        let dir = std::env::temp_dir().join(format!("moneycraft-welcome-{}", std::process::id()));
        let path = dir.join("moneycraft").join("welcome_hide.flag");
        assert!(
            write_choice(&path, true).is_ok(),
            "nothing to remove is fine"
        );
        assert!(!path.exists());
        assert!(write_choice(&path, false).is_ok());
        assert!(path.exists());
        assert!(write_choice(&path, true).is_ok());
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Runs three frames of the screen, the first of them with `events`.
    fn run(size: egui::Vec2, events: Vec<egui::Event>) -> (Option<WelcomeAction>, usize) {
        let ctx = egui::Context::default();
        let pal = Palette::plain_dark();
        let ready = [
            (true, "a".to_string()),
            (false, "b".to_string()),
            (true, "c".to_string()),
        ];
        let mut picked = None;
        let mut shapes = 0;
        let mut events = Some(events);
        for _ in 0..3 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(pos2(0.0, 0.0), size)),
                events: events.take().unwrap_or_default(),
                ..Default::default()
            };
            let mut show = true;
            let mut out = ctx.run_ui(input, |ui| {
                if let Some(action) = draw(ui.ctx(), &pal, &ready, &mut show) {
                    picked = Some(action);
                }
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        (picked, shapes)
    }

    #[test]
    fn it_draws_and_waits_when_nothing_is_pressed() {
        let (picked, shapes) = run(vec2(1280.0, 800.0), Vec::new());
        assert_eq!(picked, None);
        assert!(shapes > 0);
    }

    #[test]
    fn it_draws_on_a_small_window() {
        let (picked, shapes) = run(vec2(520.0, 420.0), Vec::new());
        assert_eq!(picked, None);
        assert!(shapes > 0);
    }

    #[test]
    fn escape_enters_the_app() {
        let escape = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        let (picked, _) = run(vec2(1280.0, 800.0), vec![escape]);
        assert_eq!(picked, Some(WelcomeAction::Enter));
    }
}
