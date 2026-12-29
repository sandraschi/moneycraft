//! Skins: the shared craft skin engine (craft-biz-ui) on native builds, a
//! plain dark and light pair in the browser build.
//!
//! Screens never pick RGB values for text. They ask [`palette`] for a role
//! (accent, good, bad, warn, info, special); every role is adjusted to read at
//! 4.5:1 or better on both the canvas and the card of the active skin.

use egui::Color32;

/// The colours of the active skin, by role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub is_light: bool,
    pub canvas: Color32,
    pub panel: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    /// Headings, the current selection, the brand colour of the skin.
    pub accent: Color32,
    /// Gains, success, "ready".
    pub good: Color32,
    /// Losses, errors, danger.
    pub bad: Color32,
    /// Caution, estimates, things to check.
    pub warn: Color32,
    /// Neutral facts and links.
    pub info: Color32,
    /// Highlights that are none of the above (AI, historic data).
    pub special: Color32,
}

/// Lowest contrast allowed for a role colour used as text.
pub const MIN_ROLE_CONTRAST: f32 = 4.5;

/// WCAG contrast ratio of two opaque colours.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    fn lum(c: Color32) -> f32 {
        let ch = |v: u8| {
            let s = f32::from(v) / 255.0;
            if s <= 0.03928 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
    }
    let (hi, lo) = if lum(a) >= lum(b) {
        (lum(a), lum(b))
    } else {
        (lum(b), lum(a))
    };
    (hi + 0.05) / (lo + 0.05)
}

/// `color` at the given opacity (0 to 255), for fills and washes.
pub fn alpha(color: Color32, opacity: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), opacity)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) * (1.0 - t) + f32::from(y) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// `color` moved toward white (dark skins) or black (light skins) just far
/// enough to reach `MIN_ROLE_CONTRAST` on both backgrounds.
fn readable(color: Color32, canvas: Color32, card: Color32, is_light: bool) -> Color32 {
    let toward = if is_light {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    let ok = |c: Color32| {
        contrast(c, canvas) >= MIN_ROLE_CONTRAST && contrast(c, card) >= MIN_ROLE_CONTRAST
    };
    (0..=20)
        .map(|step| mix(color, toward, step as f32 / 20.0))
        .find(|c| ok(*c))
        .unwrap_or(toward)
}

impl Palette {
    /// Builds a palette from the surface and text colours of a skin; the role
    /// colours start from MoneyCraft's market hues and are made readable.
    #[allow(clippy::too_many_arguments)]
    pub fn from_surfaces(
        is_light: bool,
        canvas: Color32,
        panel: Color32,
        card: Color32,
        border: Color32,
        text: Color32,
        text_dim: Color32,
        accent: Color32,
    ) -> Self {
        let (good, bad, warn, info, special) = if is_light {
            (
                Color32::from_rgb(0, 120, 52),
                Color32::from_rgb(190, 18, 48),
                Color32::from_rgb(145, 100, 0),
                Color32::from_rgb(0, 110, 140),
                Color32::from_rgb(103, 55, 170),
            )
        } else {
            (
                Color32::from_rgb(0, 230, 118),
                Color32::from_rgb(255, 82, 110),
                Color32::from_rgb(255, 214, 0),
                Color32::from_rgb(0, 229, 255),
                Color32::from_rgb(179, 136, 255),
            )
        };
        let fix = |c| readable(c, canvas, card, is_light);
        Self {
            is_light,
            canvas,
            panel,
            card,
            border,
            text,
            text_dim,
            accent: fix(accent),
            good: fix(good),
            bad: fix(bad),
            warn: fix(warn),
            info: fix(info),
            special: fix(special),
        }
    }

    /// `color` adjusted to read on this skin's canvas and card. For data
    /// colours beyond the six roles (extra chart series).
    pub fn readable(&self, color: Color32) -> Color32 {
        readable(color, self.canvas, self.card, self.is_light)
    }

    /// The plain dark palette: the browser build, and hosts that embed the
    /// screens without a skin.
    pub fn plain_dark() -> Self {
        Self::from_surfaces(
            false,
            Color32::from_rgb(10, 13, 20),
            Color32::from_rgb(8, 10, 16),
            Color32::from_rgb(20, 25, 36),
            Color32::from_rgb(58, 68, 88),
            Color32::from_rgb(242, 246, 252),
            Color32::from_rgb(203, 213, 225),
            Color32::from_rgb(255, 179, 0),
        )
    }

    /// The plain light palette.
    pub fn plain_light() -> Self {
        Self::from_surfaces(
            true,
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(246, 248, 251),
            Color32::from_rgb(255, 255, 255),
            Color32::from_rgb(150, 160, 175),
            Color32::from_rgb(12, 16, 24),
            Color32::from_rgb(60, 70, 86),
            Color32::from_rgb(155, 88, 0),
        )
    }
}

fn palette_id() -> egui::Id {
    egui::Id::unique("moneycraft_palette")
}

fn remember(ctx: &egui::Context, palette: Palette) {
    ctx.data_mut(|d| d.insert_temp(palette_id(), palette));
}

/// The palette of the active skin. In a host that never applied one (an
/// embedding app), a plain palette that follows the host's dark or light mode.
pub fn palette(ctx: &egui::Context) -> Palette {
    ctx.data(|d| d.get_temp::<Palette>(palette_id()))
        .unwrap_or_else(|| {
            if ctx.global_style().visuals.dark_mode {
                Palette::plain_dark()
            } else {
                Palette::plain_light()
            }
        })
}

fn plain_visuals(p: &Palette) -> egui::Visuals {
    let mut v = if p.is_light {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    v.override_text_color = Some(p.text);
    v.weak_text_color = Some(p.text_dim);
    v.panel_fill = p.canvas;
    v.window_fill = p.panel;
    v.faint_bg_color = p.panel;
    v.extreme_bg_color = if p.is_light { Color32::WHITE } else { p.canvas };
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, p.text);
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, p.border);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, p.text);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, p.text);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.5, p.text);
    v
}

/// Holds the skin choice and applies it once a frame.
pub struct SkinHost {
    #[cfg(not(target_arch = "wasm32"))]
    state: craft_biz_ui::skins::SkinState,
    #[cfg(target_arch = "wasm32")]
    light: bool,
}

#[cfg(not(target_arch = "wasm32"))]
impl SkinHost {
    /// The skin saved in `%LOCALAPPDATA%\moneycraft\skin.json`, or the
    /// default skin.
    pub fn load() -> Self {
        Self {
            state: craft_biz_ui::skins::SkinState::load("moneycraft"),
        }
    }

    /// The default skin, never written to disk. For tests and embedding hosts.
    pub fn unsaved() -> Self {
        Self {
            state: craft_biz_ui::skins::SkinState {
                app: String::new(),
                ..Default::default()
            },
        }
    }

    pub fn palette(&self) -> Palette {
        let p = self.state.palette();
        Palette::from_surfaces(
            p.is_light,
            p.canvas,
            p.chassis,
            p.card_fill,
            p.card_border,
            p.text_primary,
            p.text_secondary,
            p.accent_a,
        )
    }

    pub fn apply(&self, ctx: &egui::Context) {
        self.state.apply_to_ctx(ctx);
        remember(ctx, self.palette());
    }

    pub fn is_light(&self) -> bool {
        self.state.skin.is_light()
    }

    /// Switches between the current skin and its light or dark partner.
    pub fn toggle_light(&mut self) {
        self.state.toggle_daylight();
    }

    pub fn set_light(&mut self, light: bool) {
        if self.is_light() != light {
            self.toggle_light();
        }
    }

    /// `(key, name, selected)` for every skin, for a menu.
    pub fn choices(&self) -> Vec<(String, &'static str, bool)> {
        craft_biz_ui::skins::SkinId::ALL
            .iter()
            .map(|&skin| (format!("{skin:?}"), skin.label(), skin == self.state.skin))
            .collect()
    }

    /// Selects a skin by a key from [`SkinHost::choices`]. False when unknown.
    pub fn select(&mut self, key: &str) -> bool {
        let found = craft_biz_ui::skins::SkinId::ALL
            .iter()
            .copied()
            .find(|skin| format!("{skin:?}") == key);
        if let Some(skin) = found {
            self.state.select(skin);
        }
        found.is_some()
    }

    pub fn name(&self) -> &'static str {
        self.state.skin.label()
    }

    /// The key of the active skin, as [`SkinHost::select`] takes it.
    pub fn key(&self) -> String {
        format!("{:?}", self.state.skin)
    }

    /// Paints the skin's backdrop behind the central content.
    pub fn backdrop(&self, ui: &egui::Ui) {
        let time = if self.state.animate_backdrop {
            ui.input(|i| i.time) as f32
        } else {
            0.0
        };
        craft_biz_ui::skins::paint_backdrop(
            ui,
            &self.state.palette(),
            self.state.backdrop,
            time,
            0.0,
            self.state.backdrop_intensity * 0.5,
        );
    }
}

#[cfg(target_arch = "wasm32")]
impl SkinHost {
    pub fn load() -> Self {
        Self { light: false }
    }

    pub fn unsaved() -> Self {
        Self { light: false }
    }

    pub fn palette(&self) -> Palette {
        if self.light {
            Palette::plain_light()
        } else {
            Palette::plain_dark()
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let p = self.palette();
        ctx.set_visuals(plain_visuals(&p));
        remember(ctx, p);
    }

    pub fn is_light(&self) -> bool {
        self.light
    }

    pub fn toggle_light(&mut self) {
        self.light = !self.light;
    }

    pub fn set_light(&mut self, light: bool) {
        self.light = light;
    }

    pub fn choices(&self) -> Vec<(String, &'static str, bool)> {
        vec![
            ("dark".to_string(), "Dark", !self.light),
            ("light".to_string(), "Light", self.light),
        ]
    }

    pub fn select(&mut self, key: &str) -> bool {
        match key {
            "dark" => self.light = false,
            "light" => self.light = true,
            _ => return false,
        }
        true
    }

    pub fn name(&self) -> &'static str {
        if self.light {
            "Light"
        } else {
            "Dark"
        }
    }

    pub fn key(&self) -> String {
        if self.light { "light" } else { "dark" }.to_string()
    }

    pub fn backdrop(&self, _ui: &egui::Ui) {}
}

/// Applies a plain palette to a context without a skin host (tests, hosts).
pub fn apply_plain(ctx: &egui::Context, light: bool) {
    let p = if light {
        Palette::plain_light()
    } else {
        Palette::plain_dark()
    };
    ctx.set_visuals(plain_visuals(&p));
    remember(ctx, p);
}

/// Loads the craft fonts (Segoe UI, symbol and emoji fallbacks, system CJK
/// faces). Returns true when Chinese, Japanese and Korean faces were all
/// found, so those languages can be offered. Call it once, in the creation
/// closure, before the first frame.
#[cfg(not(target_arch = "wasm32"))]
pub fn install_fonts(ctx: &egui::Context) -> bool {
    craft_biz_ui::theme::install_fonts(ctx);
    craft_biz_ui::theme::cjk_fonts_found().len() == 3
}

/// The browser build keeps egui's bundled fonts, which have no CJK glyphs.
#[cfg(target_arch = "wasm32")]
pub fn install_fonts(_ctx: &egui::Context) -> bool {
    false
}

/// Ctrl + mouse wheel changes the interface zoom, between 60 % and 250 %.
/// Call once a frame before any panel is drawn.
pub fn wheel_zoom(ctx: &egui::Context) {
    // With Ctrl held egui reports the wheel as a zoom factor (as it does a
    // touchpad pinch) and no longer as scrolling.
    let factor = ctx.input(|i| i.zoom_delta());
    if (factor - 1.0).abs() > f32::EPSILON {
        ctx.set_zoom_factor((ctx.zoom_factor() * factor).clamp(0.6, 2.5));
    }
}
