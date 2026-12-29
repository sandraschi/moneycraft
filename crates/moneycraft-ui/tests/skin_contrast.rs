//! Every skin keeps text readable: main text 7:1, secondary text and every
//! role colour 4.5:1, on both the canvas and the card.

use egui::Color32;
use moneycraft_ui::skin::{contrast, Palette, SkinHost, MIN_ROLE_CONTRAST};

fn problems(name: &str, p: &Palette) -> Vec<String> {
    let mut out = Vec::new();
    let mut check = |role: &str, color: Color32, min: f32| {
        for (bg_name, bg) in [("canvas", p.canvas), ("card", p.card)] {
            let ratio = contrast(color, bg);
            if ratio < min {
                out.push(format!(
                    "{name}: {role} on {bg_name} is {ratio:.2}, needs {min}"
                ));
            }
        }
    };
    check("text", p.text, 7.0);
    check("text_dim", p.text_dim, 4.5);
    for (role, color) in [
        ("accent", p.accent),
        ("good", p.good),
        ("bad", p.bad),
        ("warn", p.warn),
        ("info", p.info),
        ("special", p.special),
    ] {
        check(role, color, MIN_ROLE_CONTRAST);
    }
    out
}

#[test]
fn contrast_formula_matches_known_values() {
    assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
    assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
}

#[test]
fn the_check_catches_an_unreadable_colour() {
    // Negative control: grey on near-white fails.
    let mut p = Palette::plain_light();
    p.good = Color32::from_rgb(200, 200, 200);
    assert!(problems("control", &p).iter().any(|m| m.contains("good")));
}

#[test]
fn plain_palettes_are_readable() {
    let mut all = problems("plain dark", &Palette::plain_dark());
    all.extend(problems("plain light", &Palette::plain_light()));
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn every_skin_is_readable() {
    let mut host = SkinHost::unsaved();
    let keys: Vec<String> = host.choices().into_iter().map(|(key, _, _)| key).collect();
    assert!(keys.len() >= 2, "expected several skins, got {keys:?}");
    let mut all = Vec::new();
    let mut light = 0;
    for key in &keys {
        assert!(host.select(key), "{key} not selectable");
        let p = host.palette();
        light += usize::from(p.is_light);
        all.extend(problems(key, &p));
    }
    assert!(
        light >= 1 && light < keys.len(),
        "need light and dark skins"
    );
    assert!(all.is_empty(), "{}", all.join("\n"));
}

#[test]
fn toggling_light_switches_and_returns() {
    let mut host = SkinHost::unsaved();
    let before = host.is_light();
    host.toggle_light();
    assert_ne!(host.is_light(), before);
    host.toggle_light();
    assert_eq!(host.is_light(), before);
}
